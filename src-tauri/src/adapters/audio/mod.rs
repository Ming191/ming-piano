pub mod builtin_synth;
pub mod cpal_backend;
pub mod midi_backend;
pub mod pianissimo_bridge;

use crate::types::MidiOutputInfo;
use cpal_backend::CpalSynthBackend;
use midi_backend::MidiOutBackend;
use pianissimo_bridge::{find_bridge_exe, find_pianissimo_dll, PianissimoBackend};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

pub trait SoundBackend: Send + Sync {
    fn healthy(&self) -> bool {
        true
    }
    fn kind(&self) -> &'static str;
    fn note_on(&self, midi: u8, vel: u8);
    fn note_off(&self, midi: u8);
    fn set_sustain(&self, on: bool);
    fn re_pedal(&self);
    fn set_volume(&self, volume: f32);
    fn panic(&self);
}

use crate::{application::ports::Audio, domain::active_notes::Effect};

pub struct AudioRouter {
    native: Mutex<Option<Arc<CpalSynthBackend>>>,
    active_backend: RwLock<Option<Arc<dyn SoundBackend>>>,
    resource_dir: Option<PathBuf>,
    font: Mutex<Option<PathBuf>>,
}

impl AudioRouter {
    pub fn new(resource_dir: Option<PathBuf>) -> Self {
        Self {
            native: Mutex::new(None),
            active_backend: RwLock::new(None),
            resource_dir,
            font: Mutex::new(None),
        }
    }

    fn native(&self) -> Result<Arc<CpalSynthBackend>, String> {
        let mut current = self.native.lock().unwrap();
        if let Some(driver) = current.as_ref().filter(|d| d.healthy()) {
            return Ok(driver.clone());
        }
        let driver = Arc::new(CpalSynthBackend::new(0.0)?);
        if let Some(path) = self.font.lock().unwrap().as_deref() {
            driver.load_soundfont(Some(path))?;
        }
        *current = Some(driver.clone());
        Ok(driver)
    }

    fn switch_output(
        &self,
        open: impl FnOnce() -> Result<Arc<dyn SoundBackend>, String>,
    ) -> Result<(), String> {
        let next = open()?;
        if !next.healthy() {
            return Err("Output did not start".into());
        }
        let old = {
            let mut active = self.active_backend.write().unwrap();
            if let Some(old) = active.as_ref() {
                old.panic();
            }
            active.replace(next)
        };
        drop(old);
        Ok(())
    }
}

impl Audio for AudioRouter {
    fn apply(&self, effect: Effect) {
        let active = self.active_backend.read().unwrap();
        let Some(output) = active.as_ref() else {
            return;
        };
        match effect {
            Effect::On(p, v) => output.note_on(p, v),
            Effect::Off(p) => output.note_off(p),
            Effect::Sustain(on) => output.set_sustain(on),
            Effect::RePedal => output.re_pedal(),
            Effect::Volume(v) => output.set_volume(v),
        }
    }
    fn outputs(&self) -> Vec<MidiOutputInfo> {
        MidiOutBackend::list_outputs()
    }
    fn select(&self, id: &str) -> Result<(), String> {
        self.switch_output(|| match id {
            "native" => Ok(self.native()?),
            "pianissimo" => Ok(Arc::new(PianissimoBackend::spawn(
                self.resource_dir.as_deref(),
            )?)),
            _ => Ok(Arc::new(MidiOutBackend::connect(id)?)),
        })
    }
    fn load(&self, path: Option<PathBuf>) -> Result<(), String> {
        // Explicit replacement must not reopen the previous (possibly missing) SF2.
        let mut native = self.native.lock().unwrap();
        if let Some(driver) = native.as_ref().filter(|d| d.healthy()) {
            driver.load_soundfont(path.as_deref())?;
        } else {
            let driver = Arc::new(CpalSynthBackend::new(0.0)?);
            driver.load_soundfont(path.as_deref())?;
            *native = Some(driver);
        }
        *self.font.lock().unwrap() = path;
        Ok(())
    }
    fn label(&self) -> String {
        self.active_backend
            .read()
            .unwrap()
            .as_ref()
            .map_or("unavailable", |a| a.kind())
            .to_owned()
    }
    fn available(&self) -> bool {
        find_pianissimo_dll().is_some() && find_bridge_exe(self.resource_dir.as_deref()).is_some()
    }
    fn failed(&self) -> bool {
        self.active_backend
            .try_read()
            .is_ok_and(|active| active.as_ref().is_some_and(|out| !out.healthy()))
    }
    fn reset(&self) {
        if let Some(old) = self.active_backend.write().unwrap().take() {
            old.panic();
        }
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
        let router = AudioRouter::new(None);
        let old = Arc::new(TestOutput::default());
        *router.active_backend.write().unwrap() = Some(old.clone());
        router.apply(Effect::On(60, 60));

        router
            .switch_output(|| {
                // Playback can submit a note while the output driver is opening.
                router.apply(Effect::On(64, 60));
                Ok(Arc::new(TestOutput::default()))
            })
            .unwrap();
        router.apply(Effect::Off(64));

        let remaining = old.0.lock().unwrap().clone();
        assert!(remaining.is_empty(), "old output still holds {remaining:?}");
    }

    #[test]
    fn failed_output_open_does_not_clear_current_notes() {
        let router = AudioRouter::new(None);
        let old = Arc::new(TestOutput::default());
        *router.active_backend.write().unwrap() = Some(old.clone());
        router.apply(Effect::On(60, 60));

        assert!(router
            .switch_output(|| Err("output unavailable".into()))
            .is_err());
        assert!(old.0.lock().unwrap().contains(&60));
        router.apply(Effect::Off(60));
        assert!(old.0.lock().unwrap().is_empty());
    }
}
