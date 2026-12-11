mod input;
mod library;
mod playback;

use crate::audio::AudioRouter;
use crate::db::{migrate_legacy_json, open_default_db, save_settings_to_db};
use crate::settings::{apply_patch, load_settings};
use crate::types::{
    AppSettings, BootstrapPayload, EngineSnapshot, ImportSongResponse, KeyUiTrace, LayoutMode, LogEventPayload,
    MidiOutputInfo, PlayMode, SettingsPatch, SongSelectionPayload,
};
use input::InputController;
use library::SongLibrary;
use playback::PlaybackController;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub(crate) struct KeyTrace {
    pub id: u64,
    pub message_age_ms: u32,
    pub received_at: Instant,
    pub vk: u16,
    pub scan: u16,
    pub flags: u16,
}

struct EngineInner {
    app: Option<AppHandle>,
    db: Connection,
    settings: AppSettings,
    library: SongLibrary,
    playback: PlaybackController,
    input: InputController,
}

pub struct AppEngine {
    inner: Mutex<EngineInner>,
    audio: AudioRouter,
    play_cv: Condvar,
    play_lock: Mutex<()>,
    seq: AtomicU64,
    migration_error: Option<String>,
}

impl AppEngine {
    pub fn new() -> Arc<Self> {
        let mut db = open_default_db().expect("failed to open SQLite database");
        let migration_error = migrate_legacy_json(&mut db).err();
        let settings = load_settings(&db);
        let initial_sf2 = settings
            .soundfont_path
            .as_ref()
            .map(PathBuf::from)
            .filter(|p| p.is_file());
        let audio = AudioRouter::new(initial_sf2, settings.volume);
        if settings.always_sustain {
            audio.set_sustain(true);
        }
        if settings.selected_midi_id != "native" && settings.selected_midi_id != "pianissimo" {
            let _ = audio.select_output(&settings.selected_midi_id);
        }

        let engine = Arc::new(Self {
            inner: Mutex::new(EngineInner {
                app: None,
                db,
                settings,
                library: SongLibrary::new(),
                playback: PlaybackController::default(),
                input: InputController::default(),
            }),
            audio,
            play_cv: Condvar::new(),
            play_lock: Mutex::new(()),
            seq: AtomicU64::new(0),
            migration_error,
        });

        Self::spawn_playback_thread(Arc::clone(&engine));
        engine
    }

    pub fn attach_app(self: &Arc<Self>, app: AppHandle) {
        self.audio.set_resource_dir(app.path().resource_dir().ok());

        let should_start_pianissimo = {
            let mut guard = self.inner.lock().unwrap();
            let slug = guard.settings.selected_slug.clone();
            let layout = guard.settings.layout;
            let mode = guard.settings.mode;
            let EngineInner {
                ref db,
                ref mut library,
                ref mut playback,
                ..
            } = *guard;
            library.init(&app, db, &slug, layout, mode);
            let song_clone = library.active_song.clone();
            playback.reset_for_song(song_clone.as_ref(), &self.audio);
            guard.app = Some(app);
            guard.settings.selected_midi_id == "pianissimo"
        };

        if should_start_pianissimo {
            let eng = Arc::clone(self);
            std::thread::spawn(move || {
                let _ = eng.select_midi_output("pianissimo".to_string());
            });
        }
    }

    fn spawn_playback_thread(engine: Arc<Self>) {
        std::thread::Builder::new()
            .name("ming-piano-playback".to_string())
            .spawn(move || {
                let mut last_tick = Instant::now();
                let mut last_emit = Instant::now();

                loop {
                    let is_playing = { engine.inner.lock().unwrap().playback.is_playing };
                    if !is_playing {
                        let lock = engine.play_lock.lock().unwrap();
                        let _ = engine.play_cv.wait_timeout(lock, Duration::from_millis(250));
                        last_tick = Instant::now();
                        continue;
                    }

                    std::thread::sleep(Duration::from_millis(8));
                    let now = Instant::now();
                    let dt_ms = now.duration_since(last_tick).as_secs_f64() * 1000.0;
                    last_tick = now;

                    let snapshot_to_emit = {
                        let mut guard = engine.inner.lock().unwrap();
                        if !guard.playback.is_playing {
                            None
                        } else {
                            let changed = {
                                let EngineInner {
                                    ref settings,
                                    ref library,
                                    ref mut playback,
                                    ref input,
                                    ..
                                } = *guard;

                                playback.advance(
                                    dt_ms,
                                    settings.speed,
                                    settings.transpose,
                                    settings.always_sustain,
                                    input.space_sustain,
                                    library.active_song.as_ref(),
                                    &engine.audio,
                                )
                            };

                            if changed || now.duration_since(last_emit) >= Duration::from_millis(16)
                            {
                                last_emit = now;
                                guard
                                    .app
                                    .as_ref()
                                    .map(|a| (a.clone(), engine.build_snapshot(&guard)))
                            } else {
                                None
                            }
                        }
                    };

                    if let Some((app, snap)) = snapshot_to_emit {
                        let _ = app.emit("engine-state", snap);
                    }
                }
            })
            .ok();
    }

    fn build_snapshot(&self, guard: &EngineInner) -> EngineSnapshot {
        EngineSnapshot {
            seq: self.seq.fetch_add(1, Ordering::SeqCst) + 1,
            key_trace: None,
            is_playing: guard.playback.is_playing,
            current_ms: guard.playback.current_ms,
            total_duration_ms: guard.playback.total_duration_ms,
            current_measure: guard.playback.current_measure(guard.library.active_song.as_ref()),
            sustain: guard.settings.always_sustain || guard.input.space_sustain,
            audio_backend: self.audio.backend_label(),
            soundfont_name: self.audio.soundfont_name(),
            pianissimo_available: self.audio.pianissimo_available(),
            auto_codes: guard.playback.auto_codes(),
            auto_midis: guard.playback.auto_midis(),
            user_codes: guard.input.active_codes(),
            user_midis: guard.input.active_midis(),
        }
    }

    fn emit_snapshot(&self, guard: &EngineInner) -> EngineSnapshot {
        let snap = self.build_snapshot(guard);
        if let Some(ref app) = guard.app {
            let _ = app.emit("engine-state", snap.clone());
        }
        snap
    }

    fn emit_log(&self, guard: &EngineInner, level: &str, event: &str, detail: String) {
        if let Some(ref app) = guard.app {
            let _ = app.emit(
                "engine-log",
                LogEventPayload {
                    level: level.to_string(),
                    event: event.to_string(),
                    detail,
                },
            );
        }
    }

    fn persist_after_action(&self, guard: &EngineInner) {
        if let Err(error) = save_settings_to_db(&guard.db, &guard.settings) {
            self.emit_log(guard, "error", "settings-save", error);
        }
    }

    pub fn get_bootstrap(&self) -> BootstrapPayload {
        let guard = self.inner.lock().unwrap();
        BootstrapPayload {
            settings: guard.settings.clone(),
            catalog: guard.library.catalog.clone(),
            song: guard.library.active_song.clone(),
            midi_outputs: AudioRouter::list_midi_outputs(),
            snapshot: self.build_snapshot(&guard),
            migration_error: self.migration_error.clone(),
        }
    }

    pub fn select_song(
        &self,
        slug: String,
        layout: LayoutMode,
        mode: PlayMode,
    ) -> Result<SongSelectionPayload, String> {
        let mut guard = self.inner.lock().unwrap();
        let song = guard.library.load_variant(&guard.db, &slug, layout, mode)?;

        {
            let EngineInner {
                ref mut playback,
                ref mut library,
                ref db,
                ref mut settings,
                ..
            } = *guard;
            apply_patch(
                db,
                settings,
                SettingsPatch {
                    selected_slug: Some(slug),
                    layout: Some(layout),
                    mode: Some(mode),
                    ..Default::default()
                },
            )?;
            playback.reset_for_song(Some(&song), &self.audio);
            library.active_song = Some(song.clone());
        }

        self.emit_snapshot(&guard);
        Ok(SongSelectionPayload {
            song,
        })
    }

    pub fn import_song_dialog(&self) -> Result<Option<ImportSongResponse>, String> {
        let picked = rfd::FileDialog::new()
            .add_filter(
                "Score (MusicXML, MIDI, EOP)",
                &["musicxml", "xml", "mid", "midi", "eop"],
            )
            .pick_file();
        let Some(path) = picked else {
            return Ok(None);
        };
        Ok(Some(self.import_song_path(path)?))
    }

    pub fn import_song_path(&self, path: PathBuf) -> Result<ImportSongResponse, String> {
        let mut guard = self.inner.lock().unwrap();
        let layout = guard.settings.layout;
        let mode = guard.settings.mode;
        let (title, slug, song) = {
            let EngineInner {
                ref mut db,
                ref mut library,
                ref mut playback,
                ref mut settings,
                ..
            } = *guard;
            let (item, song) = library.import_file(db, &path, layout, mode)?;
            let slug = item.slug.clone();
            playback.reset_for_song(Some(&song), &self.audio);
            settings.selected_slug = slug.clone();
            (item.title, slug, song)
        };
        self.persist_after_action(&guard);
        let catalog = guard.library.catalog.clone();
        self.emit_log(
            &guard,
            "info",
            "import",
            format!("Imported {} ({})", title, slug),
        );
        self.emit_snapshot(&guard);
        Ok(ImportSongResponse {
            catalog,
            song,
            slug,
        })
    }

    pub fn delete_song(&self, slug: String) -> Result<ImportSongResponse, String> {
        let mut guard = self.inner.lock().unwrap();
        let selected_slug = guard.settings.selected_slug.clone();
        let layout = guard.settings.layout;
        let mode = guard.settings.mode;

        let (next_slug, song) = {
            let EngineInner {
                ref db,
                ref mut library,
                ref mut playback,
                ref mut settings,
                ..
            } = *guard;
            library.delete_custom(db, &slug)?;
            let next_slug = if selected_slug == slug {
                library
                    .catalog
                    .first()
                    .map(|c| c.slug.clone())
                    .unwrap_or_else(|| "camonnguoidathuccungtoi".to_string())
            } else {
                selected_slug
            };
            let song = library.load_variant(db, &next_slug, layout, mode)?;
            library.active_song = Some(song.clone());
            playback.reset_for_song(Some(&song), &self.audio);
            settings.selected_slug = next_slug.clone();
            (next_slug, song)
        };
        self.persist_after_action(&guard);

        let catalog = guard.library.catalog.clone();
        self.emit_log(&guard, "info", "delete", format!("Deleted {}", slug));
        self.emit_snapshot(&guard);
        Ok(ImportSongResponse {
            catalog,
            song,
            slug: next_slug,
        })
    }

    pub fn update_settings(&self, patch: SettingsPatch) -> Result<AppSettings, String> {
        let mut guard = self.inner.lock().unwrap();
        let prev_transpose = guard.settings.transpose;
        {
            let EngineInner {
                ref db,
                ref mut settings,
                ..
            } = *guard;
            apply_patch(db, settings, patch)?;
        }

        self.audio.set_volume(guard.settings.volume);
        self.audio
            .set_sustain(guard.settings.always_sustain || guard.input.space_sustain);

        if guard.settings.transpose != prev_transpose {
            for n in guard.playback.active_auto.drain(..) {
                self.audio.note_off(n.midi_transposed);
            }
        }

        self.emit_snapshot(&guard);
        Ok(guard.settings.clone())
    }

    pub fn list_midi_outputs(&self) -> Vec<MidiOutputInfo> {
        AudioRouter::list_midi_outputs()
    }

    pub fn select_midi_output(&self, id: String) -> Result<EngineSnapshot, String> {
        self.audio.select_output(&id)?;
        let mut guard = self.inner.lock().unwrap();
        guard.settings.selected_midi_id = id.clone();
        self.persist_after_action(&guard);
        self.audio
            .set_sustain(guard.settings.always_sustain || guard.input.space_sustain);
        self.audio.set_volume(guard.settings.volume);
        self.emit_log(&guard, "audio", "midiOut", format!("selected={}", id));
        Ok(self.emit_snapshot(&guard))
    }

    pub fn load_soundfont(&self, path: Option<String>) -> Result<EngineSnapshot, String> {
        self.audio.load_soundfont(path.as_ref().map(PathBuf::from))?;
        let mut guard = self.inner.lock().unwrap();
        guard.settings.soundfont_path = path.clone();
        self.persist_after_action(&guard);
        self.emit_log(
            &guard,
            "audio",
            "soundfont",
            path.unwrap_or_else(|| "builtin".to_string()),
        );
        Ok(self.emit_snapshot(&guard))
    }

    pub fn play_toggle(&self) -> EngineSnapshot {
        let mut guard = self.inner.lock().unwrap();
        if guard.playback.is_playing {
            guard.playback.stop_and_release(&self.audio);
        } else {
            if guard.playback.current_ms >= guard.playback.total_duration_ms {
                guard.playback.current_ms = 0.0;
                guard.playback.next_idx = 0;
            }
            if guard.settings.always_sustain {
                self.audio.set_sustain(true);
            }
            guard.playback.is_playing = true;
            self.play_cv.notify_all();
        }
        self.emit_snapshot(&guard)
    }

    pub fn stop_playback(&self) -> EngineSnapshot {
        let mut guard = self.inner.lock().unwrap();
        guard.playback.stop_and_release(&self.audio);
        guard.playback.current_ms = 0.0;
        guard.playback.next_idx = 0;
        self.emit_snapshot(&guard)
    }

    pub fn seek_ms(&self, ms: f64) -> EngineSnapshot {
        let mut guard = self.inner.lock().unwrap();
        let EngineInner {
            ref library,
            ref mut playback,
            ..
        } = *guard;
        playback.seek(ms, library.active_song.as_ref(), &self.audio);
        self.emit_snapshot(&guard)
    }

    pub fn pc_key(&self, raw_code: &str, down: bool, source: &str, trace: Option<KeyTrace>) {
        let start = trace.as_ref().map(|_| Instant::now());
        let mut guard = self.inner.lock().unwrap();
        let locked = start.map(|_| Instant::now());
        let outcome = if down {
            let transpose = guard.settings.transpose;
            let EngineInner { ref library, ref mut input, .. } = *guard;
            input.key_down(raw_code, library.active_song.as_ref(), transpose, &self.audio)
                .map(Some)
        } else {
            let always_sustain = guard.settings.always_sustain;
            if guard.input.key_up(raw_code, always_sustain, &self.audio) {
                Ok(None)
            } else {
                Err("not-held")
            }
        };
        let processed = start.map(|_| Instant::now());
        if let Ok(Some((code, detail))) = &outcome {
            self.emit_log(&guard, "input", "keyDown", format!("{code} -> {detail} [{source}]"));
        }
        let seq = outcome.is_ok().then(|| {
            let Some(trace) = &trace else { return self.emit_snapshot(&guard).seq };
            let mut snap = self.build_snapshot(&guard);
            snap.key_trace = Some(KeyUiTrace {
                id: trace.id,
                code: raw_code.to_owned(),
                down,
                sent_ms: std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis() as u64,
            });
            let seq = snap.seq;
            if let Some(app) = &guard.app {
                let _ = app.emit("engine-state", snap);
            }
            seq
        });
        if let (Some(trace), Some(start), Some(locked), Some(processed)) = (trace, start, locked, processed) {
            let emitted = Instant::now();
            let backend = self.audio.backend_label();
            drop(guard);
            let direction = if down { "down" } else { "up" };
            let result = outcome.err().unwrap_or("accepted");
            let unix_ms = std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis();
            eprintln!(
                "[key-trace] unix_ms={unix_ms} id={} {raw_code} {direction} vk={:#04x} scan={:#04x} flags={:#04x} result={result} seq={seq:?} backend={backend} msg_age_ms={} dispatch_us={} lock_us={} engine_us={} emit_us={}",
                trace.id, trace.vk, trace.scan, trace.flags, trace.message_age_ms,
                start.duration_since(trace.received_at).as_micros(),
                locked.duration_since(start).as_micros(),
                processed.duration_since(locked).as_micros(),
                emitted.duration_since(processed).as_micros(),
            );
        }
    }

    #[cfg(windows)]
    pub fn release_keyboard(&self) {
        let mut guard = self.inner.lock().unwrap();
        let always_sustain = guard.settings.always_sustain;
        if guard.input.release_keyboard(always_sustain, &self.audio) {
            self.emit_snapshot(&guard);
        }
    }

    pub fn piano_note_on(&self, midi: u8) {
        let mut guard = self.inner.lock().unwrap();
        let EngineInner {
            ref library,
            ref mut input,
            ..
        } = *guard;
        if let Some(vel) = input.piano_note_on(midi, library.active_song.as_ref(), &self.audio) {
            self.emit_log(&guard, "input", "pianoOn", format!("midi {} vel {}", midi, vel));
            self.emit_snapshot(&guard);
        }
    }

    pub fn piano_note_off(&self, midi: u8) {
        let mut guard = self.inner.lock().unwrap();
        if guard.input.piano_note_off(midi, &self.audio) {
            self.emit_snapshot(&guard);
        }
    }

    pub fn shutdown(&self) {
        let mut guard = self.inner.lock().unwrap();
        guard.playback.stop_and_release(&self.audio);
        drop(guard);
        let _ = self.audio.select_output("native");
    }
}
