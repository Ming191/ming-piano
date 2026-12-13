use super::engine::AppEngine;
use crate::types::EngineSnapshot;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

impl AppEngine {
    pub(super) fn start_clock(self: &Arc<Self>) -> Result<(), String> {
        let engine = Arc::downgrade(self);
        std::thread::Builder::new()
            .name("piano-playback".into())
            .spawn(move || {
                let mut last_emit = Instant::now();
                let mut health = Instant::now();
                while let Some(engine) = engine.upgrade() {
                    if health.elapsed() >= Duration::from_millis(250) {
                        engine.check_device();
                        health = Instant::now();
                    }
                    let guard = engine.state.lock().unwrap();
                    if guard.closing {
                        break;
                    }
                    if !guard.playback.is_playing() {
                        let _idle = engine.wake.wait_timeout(guard, Duration::from_millis(250));
                        continue;
                    }
                    let (mut guard, _) = engine
                        .wake
                        .wait_timeout(guard, Duration::from_millis(8))
                        .unwrap();
                    let s = &mut *guard;
                    if s.closing || !s.playback.is_playing() {
                        continue;
                    }
                    let now = Instant::now();
                    let elapsed = now.duration_since(s.last_tick.replace(now).unwrap_or(now));
                    let changed = s.playback.advance(
                        elapsed,
                        s.settings.speed,
                        s.settings.transpose,
                        s.settings.always_sustain,
                        &mut s.notes,
                    );
                    if changed || now.duration_since(last_emit) >= Duration::from_millis(16) {
                        last_emit = now;
                        engine.publish(s, None);
                    }
                }
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub fn play_toggle(&self) -> Result<EngineSnapshot, &'static str> {
        let mut guard = self.state.lock().unwrap();
        let s = &mut *guard;
        s.playback.toggle(&mut s.notes)?;
        s.last_tick = Some(Instant::now());
        self.wake.notify_one();
        Ok(self.publish(s, None))
    }

    pub fn stop_playback(&self) -> EngineSnapshot {
        let mut guard = self.state.lock().unwrap();
        let s = &mut *guard;
        s.playback.stop(&mut s.notes);
        self.publish(s, None)
    }

    pub fn seek_ms(&self, ms: f64) -> EngineSnapshot {
        let mut guard = self.state.lock().unwrap();
        let s = &mut *guard;
        s.playback.seek(ms, &mut s.notes);
        s.last_tick = Some(Instant::now());
        self.publish(s, None)
    }
}
