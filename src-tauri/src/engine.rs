use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

use crate::audio::AudioRouter;
use crate::importer::{delete_user_song, import_score_file};
use crate::score::{load_catalog, load_song, resolve_data_dir, user_songs_dir};
use crate::settings::{apply_patch, load_settings};
use crate::types::{
    AppSettings, AutoMidiNote, BootstrapPayload, EngineSnapshot, HandRole, ImportSongResponse,
    LogEventPayload, MidiOutputInfo, SettingsPatch, SongCatalogItem, SongData,
};
use tauri::Manager;

#[derive(Clone)]
struct ActiveAutoNote {
    midi_transposed: u8,
    hand: u8,
    web_code: String,
    t_off: f64,
}

struct PlaybackState {
    is_playing: bool,
    current_ms: f64,
    total_duration_ms: f64,
    next_idx: usize,
    last_measure: u32,
    active_auto: Vec<ActiveAutoNote>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            is_playing: false,
            current_ms: 0.0,
            total_duration_ms: 0.0,
            next_idx: 0,
            last_measure: 1,
            active_auto: Vec::new(),
        }
    }
}

struct InputState {
    space_sustain: bool,
    user_code_to_midi: HashMap<String, u8>,
    mouse_midis: HashSet<u8>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            space_sustain: false,
            user_code_to_midi: HashMap::new(),
            mouse_midis: HashSet::new(),
        }
    }
}

struct EngineInner {
    app: Option<AppHandle>,
    data_dir: Option<PathBuf>,
    settings: AppSettings,
    catalog: Vec<SongCatalogItem>,
    song: Option<SongData>,
    playback: PlaybackState,
    input: InputState,
}

pub struct AppEngine {
    inner: Mutex<EngineInner>,
    audio: AudioRouter,
    play_cv: Condvar,
    play_lock: Mutex<()>,
}

fn normalize_code(code: &str) -> &str {
    match code {
        "F13" => "PrintScreen",
        "F14" => "ScrollLock",
        "F15" => "Pause",
        other => other,
    }
}

fn clamp_midi(midi: u8, transpose: i32) -> u8 {
    (midi as i32 + transpose).clamp(21, 108) as u8
}

/// Unified EveryonePiano velocity: 40 for LH accompaniment, 60 for RH melody.
fn velocity_for_hand(hand: HandRole) -> u8 {
    match hand {
        HandRole::Lh => 40,
        HandRole::Rh | HandRole::Both | HandRole::Unused => 60,
    }
}

fn hand_role_from_u8(hand: u8) -> HandRole {
    if hand == 1 {
        HandRole::Lh
    } else {
        HandRole::Rh
    }
}

impl AppEngine {
    pub fn new() -> Arc<Self> {
        let settings = load_settings();
        let initial_sf2 = settings.soundfont_path.as_ref().map(PathBuf::from).filter(|p| p.is_file());
        let audio = AudioRouter::new(initial_sf2, settings.volume);
        if settings.always_sustain {
            audio.set_sustain(true);
        }
        if settings.selected_midi_id != "native" && settings.selected_midi_id != "pianissimo" {
            let _ = audio.select_midi_output(&settings.selected_midi_id);
        }

        let engine = Arc::new(Self {
            inner: Mutex::new(EngineInner {
                app: None,
                data_dir: None,
                settings,
                catalog: Vec::new(),
                song: None,
                playback: PlaybackState::default(),
                input: InputState::default(),
            }),
            audio,
            play_cv: Condvar::new(),
            play_lock: Mutex::new(()),
        });

        Self::spawn_playback_thread(Arc::clone(&engine));
        engine
    }

    pub fn attach_app(self: &Arc<Self>, app: AppHandle) {
        let data_dir = resolve_data_dir(&app);
        let user_dir = user_songs_dir();
        let res_dir = app.path().resource_dir().ok();
        self.audio.set_resource_dir(res_dir);

        let mut guard = self.inner.lock().unwrap();
        guard.app = Some(app);
        guard.data_dir = data_dir.clone();

        let should_start_pianissimo = guard.settings.selected_midi_id == "pianissimo";

        guard.catalog = load_catalog(data_dir.as_deref(), &user_dir);
        let slug = guard.settings.selected_slug.clone();
        let layout = guard.settings.layout;
        let mode = guard.settings.mode;
        if let Ok(song) = load_song(data_dir.as_deref(), &user_dir, &slug, layout, mode) {
            let total = song
                .notes
                .iter()
                .map(|n| n.t_off)
                .fold(0.0_f64, f64::max);
            guard.playback.total_duration_ms = total;
            guard.playback.last_measure = song.notes.first().map(|n| n.measure).unwrap_or(1);
            guard.song = Some(song);
        }

        if should_start_pianissimo {
            drop(guard);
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
                    let is_playing = {
                        let guard = engine.inner.lock().unwrap();
                        guard.playback.is_playing
                    };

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

                    let mut should_emit = false;
                    let mut snapshot_to_emit: Option<(AppHandle, EngineSnapshot)> = None;

                    {
                        let mut guard = engine.inner.lock().unwrap();
                        if !guard.playback.is_playing {
                            continue;
                        }
                        let speed = guard.settings.speed;
                        let transpose = guard.settings.transpose;
                        let auto_sustain = guard.settings.always_sustain;

                        guard.playback.current_ms += dt_ms * speed;
                        let cur_ms = guard.playback.current_ms;

                        // Release expired auto notes
                        let mut expired_midis = Vec::new();
                        guard.playback.active_auto.retain(|n| {
                            if cur_ms >= n.t_off {
                                expired_midis.push(n.midi_transposed);
                                false
                            } else {
                                true
                            }
                        });
                        for m in expired_midis {
                            engine.audio.note_off(m);
                            should_emit = true;
                        }

                        // Trigger new notes up to cur_ms
                        let mut triggered = Vec::new();
                        {
                            let EngineInner {
                                ref song,
                                ref mut playback,
                                ..
                            } = *guard;
                            if let Some(ref song) = song {
                                while playback.next_idx < song.notes.len() {
                                    let note = &song.notes[playback.next_idx];
                                    if note.t_on > cur_ms {
                                        break;
                                    }
                                    let midi_t = clamp_midi(note.midi, transpose);
                                    let vel = velocity_for_hand(hand_role_from_u8(note.hand));
                                    if note.measure != playback.last_measure {
                                        playback.last_measure = note.measure;
                                        if auto_sustain {
                                            engine.audio.re_pedal();
                                        }
                                    }
                                    triggered.push((
                                        midi_t,
                                        vel,
                                        ActiveAutoNote {
                                            midi_transposed: midi_t,
                                            hand: note.hand,
                                            web_code: note.web_code.clone(),
                                            t_off: note.t_off,
                                        },
                                    ));
                                    playback.next_idx += 1;
                                }
                            }
                        }

                        if !triggered.is_empty() {
                            should_emit = true;
                            for (midi_t, vel, active) in triggered {
                                engine.audio.note_on(midi_t, vel);
                                guard.playback.active_auto.push(active);
                            }
                        }

                        // Check end of song
                        if cur_ms >= guard.playback.total_duration_ms && guard.playback.total_duration_ms > 0.0 {
                            guard.playback.is_playing = false;
                            guard.playback.current_ms = 0.0;
                            guard.playback.next_idx = 0;
                            for n in guard.playback.active_auto.drain(..) {
                                engine.audio.note_off(n.midi_transposed);
                            }
                            if !auto_sustain && !guard.input.space_sustain {
                                engine.audio.set_sustain(false);
                            }
                            should_emit = true;
                        }

                        if should_emit || now.duration_since(last_emit) >= Duration::from_millis(16) {
                            if let Some(ref app) = guard.app {
                                snapshot_to_emit = Some((app.clone(), Self::build_snapshot(&guard, &engine.audio)));
                                last_emit = now;
                            }
                        }
                    }

                    if let Some((app, snap)) = snapshot_to_emit {
                        let _ = app.emit("engine-state", snap);
                    }
                }
            })
            .ok();
    }

    fn build_snapshot(guard: &EngineInner, audio: &AudioRouter) -> EngineSnapshot {
        let current_ms = guard.playback.current_ms;
        let current_measure = guard
            .song
            .as_ref()
            .and_then(|s| {
                let mut m = s.notes.first().map(|n| n.measure).unwrap_or(1);
                for n in &s.notes {
                    if n.t_on <= current_ms + 40.0 {
                        m = n.measure;
                    } else {
                        break;
                    }
                }
                Some(m)
            })
            .unwrap_or(1);

        let auto_codes: Vec<String> = guard
            .playback
            .active_auto
            .iter()
            .map(|n| n.web_code.clone())
            .collect();
        let auto_midis: Vec<AutoMidiNote> = guard
            .playback
            .active_auto
            .iter()
            .map(|n| AutoMidiNote {
                midi: n.midi_transposed,
                hand: n.hand,
            })
            .collect();

        let user_codes: Vec<String> = guard.input.user_code_to_midi.keys().cloned().collect();
        let mut user_midis_set: HashSet<u8> = guard.input.user_code_to_midi.values().copied().collect();
        for &m in &guard.input.mouse_midis {
            user_midis_set.insert(m);
        }
        let user_midis: Vec<u8> = user_midis_set.into_iter().collect();

        EngineSnapshot {
            is_playing: guard.playback.is_playing,
            current_ms,
            total_duration_ms: guard.playback.total_duration_ms,
            current_measure,
            sustain: guard.settings.always_sustain || guard.input.space_sustain,
            audio_backend: audio.backend_label(),
            soundfont_name: audio.soundfont_name(),
            pianissimo_available: audio.pianissimo_available(),
            auto_codes,
            auto_midis,
            user_codes,
            user_midis,
        }
    }

    fn emit_snapshot(&self, guard: &EngineInner) {
        if let Some(ref app) = guard.app {
            let snap = Self::build_snapshot(guard, &self.audio);
            let _ = app.emit("engine-state", snap);
        }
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

    pub fn get_bootstrap(&self) -> BootstrapPayload {
        let guard = self.inner.lock().unwrap();
        BootstrapPayload {
            settings: guard.settings.clone(),
            catalog: guard.catalog.clone(),
            song: guard.song.clone(),
            midi_outputs: AudioRouter::list_midi_outputs(),
            snapshot: Self::build_snapshot(&guard, &self.audio),
        }
    }

    pub fn select_song(&self, slug: String, layout: crate::types::LayoutMode, mode: crate::types::PlayMode) -> Result<SongData, String> {
        let mut guard = self.inner.lock().unwrap();
        // Stop current playback cleanly
        guard.playback.is_playing = false;
        guard.playback.current_ms = 0.0;
        guard.playback.next_idx = 0;
        for n in guard.playback.active_auto.drain(..) {
            self.audio.note_off(n.midi_transposed);
        }

        let dir = guard.data_dir.clone();
        let user_dir = user_songs_dir();
        let song = load_song(dir.as_deref(), &user_dir, &slug, layout, mode)?;

        let total = song.notes.iter().map(|n| n.t_off).fold(0.0_f64, f64::max);
        guard.playback.total_duration_ms = total;
        guard.playback.last_measure = song.notes.first().map(|n| n.measure).unwrap_or(1);

        apply_patch(
            &mut guard.settings,
            SettingsPatch {
                selected_slug: Some(slug),
                layout: Some(layout),
                mode: Some(mode),
                ..Default::default()
            },
        );
        guard.song = Some(song.clone());
        self.emit_snapshot(&guard);
        Ok(song)
    }

    pub fn import_song_dialog(&self) -> Result<Option<ImportSongResponse>, String> {
        let picked = rfd::FileDialog::new()
            .add_filter("Score (MusicXML, MIDI, EOP)", &["musicxml", "xml", "mid", "midi", "eop"])
            .pick_file();
        let Some(path) = picked else {
            return Ok(None);
        };
        let res = self.import_song_path(path)?;
        Ok(Some(res))
    }

    pub fn import_song_path(&self, path: PathBuf) -> Result<ImportSongResponse, String> {
        let user_dir = user_songs_dir();
        let (item, _variants) = import_score_file(&path, &user_dir)?;
        let slug = item.slug.clone();

        let mut guard = self.inner.lock().unwrap();
        guard.playback.is_playing = false;
        guard.playback.current_ms = 0.0;
        guard.playback.next_idx = 0;
        for n in guard.playback.active_auto.drain(..) {
            self.audio.note_off(n.midi_transposed);
        }

        let data_dir = guard.data_dir.clone();
        guard.catalog = load_catalog(data_dir.as_deref(), &user_dir);
        let layout = guard.settings.layout;
        let mode = guard.settings.mode;
        let song = load_song(data_dir.as_deref(), &user_dir, &slug, layout, mode)?;

        let total = song.notes.iter().map(|n| n.t_off).fold(0.0_f64, f64::max);
        guard.playback.total_duration_ms = total;
        guard.playback.last_measure = song.notes.first().map(|n| n.measure).unwrap_or(1);

        apply_patch(
            &mut guard.settings,
            SettingsPatch {
                selected_slug: Some(slug.clone()),
                ..Default::default()
            },
        );
        guard.song = Some(song.clone());
        let catalog = guard.catalog.clone();
        self.emit_log(&guard, "info", "import", format!("Imported {} ({})", item.title, slug));
        self.emit_snapshot(&guard);
        Ok(ImportSongResponse { catalog, song, slug })
    }

    pub fn delete_song(&self, slug: String) -> Result<ImportSongResponse, String> {
        let user_dir = user_songs_dir();
        delete_user_song(&slug, &user_dir)?;

        let mut guard = self.inner.lock().unwrap();
        let data_dir = guard.data_dir.clone();
        guard.catalog = load_catalog(data_dir.as_deref(), &user_dir);

        let next_slug = if guard.settings.selected_slug == slug {
            guard.playback.is_playing = false;
            guard.playback.current_ms = 0.0;
            guard.playback.next_idx = 0;
            for n in guard.playback.active_auto.drain(..) {
                self.audio.note_off(n.midi_transposed);
            }
            guard
                .catalog
                .first()
                .map(|c| c.slug.clone())
                .unwrap_or_else(|| "camonnguoidathuccungtoi".to_string())
        } else {
            guard.settings.selected_slug.clone()
        };

        let layout = guard.settings.layout;
        let mode = guard.settings.mode;
        let song = load_song(data_dir.as_deref(), &user_dir, &next_slug, layout, mode)?;
        let total = song.notes.iter().map(|n| n.t_off).fold(0.0_f64, f64::max);
        guard.playback.total_duration_ms = total;
        guard.playback.last_measure = song.notes.first().map(|n| n.measure).unwrap_or(1);

        apply_patch(
            &mut guard.settings,
            SettingsPatch {
                selected_slug: Some(next_slug.clone()),
                ..Default::default()
            },
        );
        guard.song = Some(song.clone());
        let catalog = guard.catalog.clone();
        self.emit_log(&guard, "info", "delete", format!("Deleted {}", slug));
        self.emit_snapshot(&guard);
        Ok(ImportSongResponse {
            catalog,
            song,
            slug: next_slug,
        })
    }

    pub fn update_settings(&self, patch: SettingsPatch) -> AppSettings {
        let mut guard = self.inner.lock().unwrap();
        let prev_transpose = guard.settings.transpose;
        apply_patch(&mut guard.settings, patch);

        self.audio.set_volume(guard.settings.volume);
        let sustain_on = guard.settings.always_sustain || guard.input.space_sustain;
        self.audio.set_sustain(sustain_on);

        if guard.settings.transpose != prev_transpose {
            // Release held notes if transpose changed mid-hold
            for n in guard.playback.active_auto.drain(..) {
                self.audio.note_off(n.midi_transposed);
            }
        }

        let updated = guard.settings.clone();
        self.emit_snapshot(&guard);
        updated
    }

    pub fn list_midi_outputs(&self) -> Vec<MidiOutputInfo> {
        AudioRouter::list_midi_outputs()
    }

    pub fn select_midi_output(&self, id: String) -> Result<EngineSnapshot, String> {
        self.audio.select_midi_output(&id)?;
        let mut guard = self.inner.lock().unwrap();
        apply_patch(
            &mut guard.settings,
            SettingsPatch {
                selected_midi_id: Some(id.clone()),
                ..Default::default()
            },
        );
        let sustain_on = guard.settings.always_sustain || guard.input.space_sustain;
        self.audio.set_sustain(sustain_on);
        self.audio.set_volume(guard.settings.volume);
        self.emit_log(&guard, "audio", "midiOut", format!("selected={}", id));
        let snap = Self::build_snapshot(&guard, &self.audio);
        self.emit_snapshot(&guard);
        Ok(snap)
    }

    pub fn load_soundfont(&self, path: Option<String>) -> Result<EngineSnapshot, String> {
        let path_buf = path.as_ref().map(PathBuf::from);
        self.audio.load_soundfont(path_buf)?;
        let mut guard = self.inner.lock().unwrap();
        apply_patch(
            &mut guard.settings,
            SettingsPatch {
                soundfont_path: Some(path.clone()),
                ..Default::default()
            },
        );
        self.emit_log(
            &guard,
            "audio",
            "soundfont",
            path.unwrap_or_else(|| "builtin".to_string()),
        );
        let snap = Self::build_snapshot(&guard, &self.audio);
        self.emit_snapshot(&guard);
        Ok(snap)
    }

    pub fn play_toggle(&self) -> EngineSnapshot {
        let mut guard = self.inner.lock().unwrap();
        if guard.playback.is_playing {
            guard.playback.is_playing = false;
            for n in guard.playback.active_auto.drain(..) {
                self.audio.note_off(n.midi_transposed);
            }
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
        let snap = Self::build_snapshot(&guard, &self.audio);
        self.emit_snapshot(&guard);
        snap
    }

    pub fn stop_playback(&self) -> EngineSnapshot {
        let mut guard = self.inner.lock().unwrap();
        guard.playback.is_playing = false;
        guard.playback.current_ms = 0.0;
        guard.playback.next_idx = 0;
        for n in guard.playback.active_auto.drain(..) {
            self.audio.note_off(n.midi_transposed);
        }
        let snap = Self::build_snapshot(&guard, &self.audio);
        self.emit_snapshot(&guard);
        snap
    }

    pub fn seek_ms(&self, ms: f64) -> EngineSnapshot {
        let mut guard = self.inner.lock().unwrap();
        let clamped = ms.clamp(0.0, guard.playback.total_duration_ms.max(0.0));
        for n in guard.playback.active_auto.drain(..) {
            self.audio.note_off(n.midi_transposed);
        }
        guard.playback.current_ms = clamped;
        {
            let EngineInner {
                ref song,
                ref mut playback,
                ..
            } = *guard;
            if let Some(ref song) = song {
                let mut idx = 0;
                while idx < song.notes.len() && song.notes[idx].t_on < clamped {
                    idx += 1;
                }
                playback.next_idx = idx;
                playback.last_measure = song
                    .notes
                    .get(idx)
                    .or_else(|| song.notes.last())
                    .map(|n| n.measure)
                    .unwrap_or(1);
            } else {
                playback.next_idx = 0;
            }
        }
        let snap = Self::build_snapshot(&guard, &self.audio);
        self.emit_snapshot(&guard);
        snap
    }

    pub fn pc_key_down(&self, raw_code: &str, source: &str) {
        let code = normalize_code(raw_code).to_string();
        let mut guard = self.inner.lock().unwrap();

        if code == "Space" {
            if !guard.input.space_sustain {
                guard.input.space_sustain = true;
                self.audio.set_sustain(true);
                self.emit_log(&guard, "input", "sustain", "down (Space)".to_string());
                self.emit_snapshot(&guard);
            }
            return;
        }

        if guard.input.user_code_to_midi.contains_key(&code) {
            return;
        }

        let Some(ref song) = guard.song else {
            return;
        };
        let Some(entry) = song.keymap.get(&code) else {
            return;
        };
        let midi = clamp_midi(entry.midi, guard.settings.transpose);
        let vel = velocity_for_hand(entry.hand);
        let note_name = entry.note_name.clone();

        self.audio.note_on(midi, vel);
        guard.input.user_code_to_midi.insert(code.clone(), midi);
        self.emit_log(
            &guard,
            "input",
            "keyDown",
            format!("{} -> {} (midi {}, vel {}) [{}]", code, note_name, midi, vel, source),
        );
        self.emit_snapshot(&guard);
    }

    pub fn pc_key_up(&self, raw_code: &str, _source: &str) {
        let code = normalize_code(raw_code).to_string();
        let mut guard = self.inner.lock().unwrap();

        if code == "Space" {
            if guard.input.space_sustain {
                guard.input.space_sustain = false;
                let keep = guard.settings.always_sustain;
                self.audio.set_sustain(keep);
                self.emit_snapshot(&guard);
            }
            return;
        }

        if let Some(midi) = guard.input.user_code_to_midi.remove(&code) {
            self.audio.note_off(midi);
            self.emit_snapshot(&guard);
        }
    }

    pub fn piano_note_on(&self, midi: u8) {
        let mut guard = self.inner.lock().unwrap();
        let m = midi.clamp(21, 108);
        if guard.input.mouse_midis.insert(m) {
            let hand = guard
                .song
                .as_ref()
                .and_then(|s| s.keymap.values().find(|k| k.midi == m).map(|k| k.hand))
                .unwrap_or(if m < 60 { HandRole::Lh } else { HandRole::Rh });
            let vel = velocity_for_hand(hand);
            self.audio.note_on(m, vel);
            self.emit_log(&guard, "input", "pianoOn", format!("midi {} vel {}", m, vel));
            self.emit_snapshot(&guard);
        }
    }

    pub fn piano_note_off(&self, midi: u8) {
        let mut guard = self.inner.lock().unwrap();
        let m = midi.clamp(21, 108);
        if guard.input.mouse_midis.remove(&m) {
            self.audio.note_off(m);
            self.emit_snapshot(&guard);
        }
    }
}
