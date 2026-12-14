use super::ports::{Audio, Events, ParseScore, Repository};
use crate::{
    domain::{
        active_notes::{ActiveNotes, Effect},
        keymap::{Input, Key},
        playback::PlaybackSession,
        score::Score,
    },
    types::*,
};
use std::{
    sync::{atomic::AtomicU64, mpsc, Arc, Condvar, Mutex},
    time::Instant,
};

pub(crate) struct KeyTrace {
    pub id: u64,
    pub message_age_ms: u32,
    pub received_at: Instant,
    pub vk: u16,
    pub scan: u16,
    pub flags: u16,
}

#[derive(Default)]
pub(super) struct State {
    pub settings: AppSettings,
    pub catalog: Vec<SongCatalogItem>,
    pub playback: PlaybackSession,
    pub notes: ActiveNotes,
    pub input: Input,
    pub seq: u64,
    pub selection: u64,
    pub audio_label: String,
    pub has_bridge: bool,
    pub last_tick: Option<Instant>,
    pub closing: bool,
}

pub(super) struct Batch {
    pub effects: Vec<Effect>,
    pub snapshot: Option<EngineSnapshot>,
    pub log: Option<LogEventPayload>,
    pub shutdown: bool,
}

pub(crate) struct AppEngine {
    pub(super) state: Mutex<State>,
    pub(super) repository: Mutex<Box<dyn Repository>>,
    pub(super) parse: ParseScore,
    pub(super) audio: Arc<dyn Audio>,
    pub(super) wake: Condvar,
    pub(super) imports: Mutex<()>,
    pub(super) switch: Mutex<()>,
    pub(super) latest_output: AtomicU64,
    pub(super) latest_font: AtomicU64,
    pub(super) audio_error: bool,
    pub(super) migration_error: Option<String>,
    dispatch: mpsc::Sender<Batch>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
}

fn dispatch(rx: mpsc::Receiver<Batch>, audio: Arc<dyn Audio>, events: Arc<dyn Events>) {
    for batch in rx {
        for effect in batch.effects {
            audio.apply(effect);
        }
        if let Some(s) = batch.snapshot {
            events.snapshot(s);
        }
        if let Some(log) = batch.log {
            events.log(log);
        }
        if batch.shutdown {
            break;
        }
    }
    audio.reset();
}

impl AppEngine {
    pub fn new(
        repository: Box<dyn Repository>,
        parse: ParseScore,
        audio: Arc<dyn Audio>,
        events: Arc<dyn Events>,
        settings: AppSettings,
        migration_error: Option<String>,
        audio_error: bool,
    ) -> Result<Arc<Self>, String> {
        let catalog = repository.catalog()?;
        let song = if catalog
            .iter()
            .any(|item| item.slug == settings.selected_slug)
        {
            Some(Score::new(repository.load(
                &settings.selected_slug,
                settings.layout,
                settings.mode,
            )?))
        } else {
            None
        };
        let mut state = State {
            catalog,
            settings,
            audio_label: audio.label(),
            has_bridge: audio.available(),
            ..Default::default()
        };
        if song.is_none() {
            state.settings.selected_slug.clear();
        }
        state.playback.select(song, &mut state.notes);
        let (tx, rx) = mpsc::channel();
        let output = audio.clone();
        let worker = std::thread::Builder::new()
            .name("piano-dispatch".into())
            .spawn(move || dispatch(rx, output, events))
            .map_err(|e| e.to_string())?;
        let engine = Arc::new(Self {
            state: Mutex::new(state),
            repository: Mutex::new(repository),
            parse,
            audio,
            wake: Condvar::new(),
            imports: Mutex::new(()),
            switch: Mutex::new(()),
            latest_output: AtomicU64::new(0),
            latest_font: AtomicU64::new(0),
            migration_error,
            audio_error,
            dispatch: tx,
            worker: Mutex::new(Some(worker)),
        });
        engine.start_clock()?;
        Ok(engine)
    }

    // All producers enqueue under the same state lock. No backend I/O or Tauri emit
    // happens here. The single consumer preserves both effect and snapshot order.
    pub(super) fn publish(&self, s: &mut State, trace: Option<KeyUiTrace>) -> EngineSnapshot {
        let mut snap = s.snapshot();
        snap.key_trace = trace;
        if !s.closing {
            self.enqueue(Batch {
                effects: s.notes.drain(),
                snapshot: Some(snap.clone()),
                log: None,
                shutdown: false,
            });
        }
        snap
    }

    fn enqueue(&self, batch: Batch) {
        if self.dispatch.send(batch).is_err() {
            eprintln!("engine dispatcher disconnected");
        }
    }

    pub(super) fn log(&self, level: &str, event: &str, detail: String) {
        self.enqueue(Batch {
            effects: Vec::new(),
            snapshot: None,
            log: Some(LogEventPayload {
                level: level.into(),
                event: event.into(),
                detail,
            }),
            shutdown: false,
        });
    }

    pub fn update_settings(&self, patch: SettingsPatch) -> Result<AppSettings, String> {
        let db = self.repository.lock().unwrap();
        let mut next = self.state.lock().unwrap().settings.clone();
        db.patch(&mut next, patch)?;
        let mut s = self.state.lock().unwrap();
        let s = &mut *s;
        if next.transpose != s.settings.transpose {
            s.playback.rewind_held(&mut s.notes);
        }
        if next.volume != s.settings.volume {
            s.notes.push(Effect::Volume(next.volume));
        }
        if next.always_sustain != s.settings.always_sustain {
            s.notes
                .push(Effect::Sustain(s.input.sustain(next.always_sustain)));
        }
        s.settings = next.clone();
        self.publish(s, None);
        Ok(next)
    }

    pub fn pc_key(&self, raw_code: &str, down: bool, source: &str, trace: Option<KeyTrace>) {
        let start = Instant::now();
        let mut guard = self.state.lock().unwrap();
        let locked = Instant::now();
        let s = &mut *guard;
        let outcome = s.input.key(
            &mut s.notes,
            s.playback.song(),
            Key {
                code: raw_code,
                down,
                physical: source == "raw_input",
            },
            s.settings.transpose,
            s.settings.always_sustain,
        );
        let processed = Instant::now();
        let seq = outcome.is_ok().then(|| {
            let info = trace.as_ref().map(|t| KeyUiTrace {
                id: t.id,
                code: raw_code.into(),
                down,
                sent_ms: std::time::UNIX_EPOCH
                    .elapsed()
                    .unwrap_or_default()
                    .as_millis() as u64,
            });
            self.publish(s, info).seq
        });
        let backend = trace.as_ref().map(|_| s.audio_label.clone());
        drop(guard);
        if down && outcome.is_ok() {
            self.log("input", "keyDown", format!("{raw_code} [{source}]"));
        }
        if let (Some(trace), Some(backend)) = (trace, backend) {
            let emitted = Instant::now();
            let direction = if down { "down" } else { "up" };
            let result = outcome.err().unwrap_or("accepted");
            let unix_ms = std::time::UNIX_EPOCH
                .elapsed()
                .unwrap_or_default()
                .as_millis();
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

    pub fn set_keyboard_suspended(&self, suspended: bool) {
        let mut s = self.state.lock().unwrap();
        let s = &mut *s;
        if s.input
            .suspend(suspended, &mut s.notes, s.settings.always_sustain)
        {
            self.publish(s, None);
        }
    }

    #[cfg(windows)]
    pub fn release_keyboard(&self) {
        let mut s = self.state.lock().unwrap();
        let s = &mut *s;
        if s.input
            .release_input(&mut s.notes, s.settings.always_sustain)
        {
            self.publish(s, None);
        }
    }

    pub fn piano_note(&self, id: i32, midi: u8, down: bool) {
        let mut s = self.state.lock().unwrap();
        let s = &mut *s;
        if s.input
            .pointer(&mut s.notes, s.playback.song(), id, midi, down)
        {
            self.publish(s, None);
        }
    }

    pub fn shutdown(&self) {
        let _switch = self.switch.lock().unwrap();
        {
            let mut s = self.state.lock().unwrap();
            if s.closing {
                return;
            }
            s.closing = true;
            s.notes.clear_where(|_| true);
            self.enqueue(Batch {
                effects: s.notes.drain(),
                snapshot: None,
                log: None,
                shutdown: true,
            });
            self.wake.notify_all();
        }
        if let Some(worker) = self.worker.lock().unwrap().take() {
            let _ = worker.join();
        }
    }
}
