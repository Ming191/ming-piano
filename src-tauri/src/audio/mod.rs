pub mod builtin_synth;
pub mod cpal_backend;
pub mod midi_backend;
pub mod pianissimo_bridge;

use crate::types::MidiOutputInfo;
use cpal_backend::CpalSynthBackend;
use midi_backend::MidiOutBackend;
use pianissimo_bridge::{find_bridge_exe, find_pianissimo_dll, PianissimoBackend};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

pub trait SoundBackend: Send + Sync {
    fn kind(&self) -> &'static str;
    fn note_on(&self, midi: u8, vel: u8);
    fn note_off(&self, midi: u8);
    fn set_sustain(&self, on: bool);
    fn re_pedal(&self);
    fn set_volume(&self, volume: f32);
    fn panic(&self);
}

pub struct AudioRouter {
    native_synth: Arc<CpalSynthBackend>,
    active_backend: RwLock<Arc<dyn SoundBackend>>,
    resource_dir: RwLock<Option<PathBuf>>,
}

impl AudioRouter {
    pub fn new(initial_sf2: Option<PathBuf>, initial_volume: f32) -> Self {
        let native_synth = Arc::new(CpalSynthBackend::new(initial_sf2, initial_volume));
        let active_backend: Arc<dyn SoundBackend> =
            Arc::clone(&native_synth) as Arc<dyn SoundBackend>;
        Self {
            native_synth,
            active_backend: RwLock::new(active_backend),
            resource_dir: RwLock::new(None),
        }
    }

    pub fn set_resource_dir(&self, dir: Option<PathBuf>) {
        *self.resource_dir.write().unwrap() = dir;
    }

    pub fn pianissimo_available(&self) -> bool {
        let res = self.resource_dir.read().unwrap().clone();
        find_pianissimo_dll().is_some() && find_bridge_exe(res.as_deref()).is_some()
    }

    pub fn list_midi_outputs() -> Vec<MidiOutputInfo> {
        MidiOutBackend::list_outputs()
    }

    pub fn select_output(&self, id: &str) -> Result<(), String> {
        self.switch_output(|| {
            if id == "native" || id.is_empty() {
                Ok(Arc::clone(&self.native_synth) as Arc<dyn SoundBackend>)
            } else if id == "pianissimo" {
                let res = self.resource_dir.read().unwrap().clone();
                Ok(Arc::new(PianissimoBackend::spawn(res.as_deref())?))
            } else {
                Ok(Arc::new(MidiOutBackend::connect(id)?))
            }
        })
    }

    fn switch_output(
        &self,
        open: impl FnOnce() -> Result<Arc<dyn SoundBackend>, String>,
    ) -> Result<(), String> {
        let next = open()?;
        let mut active = self.active_backend.write().unwrap();
        active.panic();
        *active = next;
        Ok(())
    }

    pub fn backend_label(&self) -> String {
        self.active_backend.read().unwrap().kind().to_string()
    }

    pub fn soundfont_name(&self) -> Option<String> {
        self.native_synth.soundfont_name()
    }

    pub fn load_soundfont(&self, path: Option<PathBuf>) -> Result<(), String> {
        self.native_synth.load_soundfont(path)
    }

    pub fn note_on(&self, midi: u8, vel: u8) {
        self.active_backend.read().unwrap().note_on(midi, vel);
    }

    pub fn note_off(&self, midi: u8) {
        self.active_backend.read().unwrap().note_off(midi);
    }

    pub fn set_sustain(&self, on: bool) {
        self.active_backend.read().unwrap().set_sustain(on);
    }

    pub fn re_pedal(&self) {
        self.active_backend.read().unwrap().re_pedal();
    }

    pub fn set_volume(&self, volume: f32) {
        self.active_backend.read().unwrap().set_volume(volume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeSet, sync::Mutex};

    #[derive(Default)]
    struct TestOutput(Mutex<BTreeSet<u8>>);

    impl SoundBackend for TestOutput {
        fn kind(&self) -> &'static str {
            "test"
        }
        fn note_on(&self, midi: u8, _: u8) {
            self.0.lock().unwrap().insert(midi);
        }
        fn note_off(&self, midi: u8) {
            self.0.lock().unwrap().remove(&midi);
        }
        fn set_sustain(&self, _: bool) {}
        fn re_pedal(&self) {}
        fn set_volume(&self, _: f32) {}
        fn panic(&self) {
            self.0.lock().unwrap().clear();
        }
    }

    #[test]
    fn note_played_during_output_open_does_not_stick_on_old_output() {
        let router = AudioRouter::new(None, 0.0);
        let old = Arc::new(TestOutput::default());
        *router.active_backend.write().unwrap() = old.clone();
        router.note_on(60, 60);

        router
            .switch_output(|| {
                // Playback can submit a note while the output driver is opening.
                router.note_on(64, 60);
                Ok(Arc::new(TestOutput::default()))
            })
            .unwrap();
        router.note_off(64);

        let remaining = old.0.lock().unwrap().clone();
        assert!(remaining.is_empty(), "old output still holds {remaining:?}");
    }

    #[test]
    fn failed_output_open_does_not_clear_current_notes() {
        let router = AudioRouter::new(None, 0.0);
        let old = Arc::new(TestOutput::default());
        *router.active_backend.write().unwrap() = old.clone();
        router.note_on(60, 60);

        assert!(router
            .switch_output(|| Err("output unavailable".into()))
            .is_err());
        assert!(old.0.lock().unwrap().contains(&60));
        router.note_off(60);
        assert!(old.0.lock().unwrap().is_empty());
    }
}
