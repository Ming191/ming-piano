use super::{
    engine::AppEngine,
    ports::{Audio, Events},
};
use crate::{
    adapters::{
        importer::prepare_score,
        persistence::{db, SqliteLibrary},
    },
    domain::active_notes::Effect,
    types::*,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

#[derive(Default)]
struct Recorder {
    effects: Mutex<Vec<Effect>>,
    seq: Mutex<Vec<u64>>,
}

impl Audio for Recorder {
    fn apply(&self, e: Effect) {
        self.effects.lock().unwrap().push(e);
    }
    fn outputs(&self) -> Vec<MidiOutputInfo> {
        vec![]
    }
    fn select(&self, id: &str) -> Result<(), String> {
        if id == "gone" {
            Err("offline".into())
        } else {
            Ok(())
        }
    }
    fn load(&self, _: Option<PathBuf>) -> Result<(), String> {
        Ok(())
    }
    fn label(&self) -> String {
        "test".into()
    }
    fn available(&self) -> bool {
        false
    }
    fn failed(&self) -> bool {
        false
    }
    fn reset(&self) {}
}

impl Events for Recorder {
    fn snapshot(&self, s: EngineSnapshot) {
        self.seq.lock().unwrap().push(s.seq);
    }
    fn log(&self, _: LogEventPayload) {}
}

fn setup() -> (Arc<AppEngine>, Arc<Recorder>) {
    let recorder = Arc::new(Recorder::default());
    let repo = SqliteLibrary {
        db: db::open_db_at(Path::new(":memory:")).unwrap(),
        data_dir: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../public/data")),
    };
    let engine = AppEngine::new(
        Box::new(repo),
        prepare_score,
        recorder.clone(),
        recorder.clone(),
        AppSettings {
            selected_midi_id: "native".into(),
            ..Default::default()
        },
        None,
        false,
    )
    .unwrap();
    (engine, recorder)
}

struct Fixture(PathBuf);
impl Fixture {
    fn new(count: usize) -> Self {
        let path = std::env::temp_dir().join(format!(
            "ming-architecture-{}-{count}.musicxml",
            std::process::id()
        ));
        let xml = format!(
            r#"<score-partwise><work><work-title>Study {count}</work-title></work><part id="P1"><measure number="1">{}</measure></part></score-partwise>"#,
            "<note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>"
                .repeat(count)
        );
        std::fs::write(&path, xml).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn stale_import_stores_only_and_failed_output_keeps_active_device() {
    let (engine, _) = setup();
    let generation = engine.selection_generation();
    let selection = engine
        .select_song("test".into(), LayoutMode::Full, PlayMode::Full)
        .unwrap();
    let fixture = Fixture::new(3);
    let result = engine.import_song_path(&fixture.0, generation).unwrap();
    assert!(!result.selected && result.song.is_none() && result.seq > selection.seq);
    assert!(result.catalog.iter().any(|s| s.title == "Study 3"));
    let stale = engine.output_ticket();
    let newest = engine.output_ticket();
    assert!(engine.select_midi_output("gone".into(), newest).is_err());
    assert!(matches!(
        engine.select_midi_output("stale".into(), stale),
        Err(super::devices::DeviceError::Superseded)
    ));
    let current = engine.get_bootstrap();
    assert_eq!(current.settings.selected_slug, "test");
    assert_eq!(current.snapshot.selected_midi_id, "native");
    engine.shutdown();
}

#[test]
fn mixed_tick_and_input_preserve_dispatch_order() {
    let (engine, recorder) = setup();
    engine
        .select_song("test".into(), LayoutMode::Full, PlayMode::Full)
        .unwrap();
    engine.seek_ms(22625.0);
    engine.piano_note(7, 76, true);
    engine.play_toggle().unwrap();
    // Wait for the actual playback worker, not an assumed OS sleep duration.
    let deadline = Instant::now() + Duration::from_secs(3);
    while !engine
        .get_bootstrap()
        .snapshot
        .auto_midis
        .iter()
        .any(|n| n.midi == 76)
    {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(3));
    }
    engine.stop_playback();
    engine.piano_note(7, 76, false);
    engine.shutdown();
    let seq = recorder.seq.lock().unwrap();
    assert!(seq.windows(2).all(|pair| pair[0] < pair[1]));
    let effects = recorder.effects.lock().unwrap();
    let pitch = effects
        .iter()
        .filter(|e| matches!(e, Effect::On(76, _) | Effect::Off(76)))
        .collect::<Vec<_>>();
    assert!(
        matches!(
            pitch.as_slice(),
            [
                Effect::On(76, _),
                Effect::On(76, _),
                Effect::On(76, _),
                Effect::Off(76)
            ]
        ),
        "{pitch:?}"
    );
}

#[test]
#[ignore = "offline import timing harness; run explicitly with --ignored --nocapture"]
fn import_timing() {
    for count in [1000, 5000, 10000] {
        let fixture = Fixture::new(count);
        let mut times = Vec::new();
        let mut waits = Vec::new();
        for _ in 0..3 {
            let (engine, _) = setup();
            let done = AtomicBool::new(false);
            std::thread::scope(|scope| {
                let job = scope.spawn(|| {
                    let started = Instant::now();
                    let result = engine.import_song_path(&fixture.0, engine.selection_generation());
                    let total = started.elapsed();
                    done.store(true, Ordering::Release);
                    result.unwrap();
                    total
                });
                while !done.load(Ordering::Acquire) {
                    let probe = Instant::now();
                    let guard = engine.state.lock().unwrap();
                    let wait = probe.elapsed();
                    drop(guard);
                    waits.push(wait);
                    std::thread::sleep(Duration::from_millis(1));
                }
                times.push(job.join().unwrap());
            });
            engine.shutdown();
        }
        times.sort();
        waits.sort();
        eprintln!("{count} notes, total [min median max]: {times:?}, sampled state lock n={} median={:?} max={:?}",waits.len(),waits[waits.len()/2],waits.last().unwrap());
    }
}
