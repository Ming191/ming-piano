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
        let active_backend: Arc<dyn SoundBackend> = Arc::clone(&native_synth) as Arc<dyn SoundBackend>;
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
        self.panic();
        let next: Arc<dyn SoundBackend> = if id == "native" || id.is_empty() {
            Arc::clone(&self.native_synth) as Arc<dyn SoundBackend>
        } else if id == "pianissimo" {
            let res = self.resource_dir.read().unwrap().clone();
            Arc::new(PianissimoBackend::spawn(res.as_deref())?)
        } else {
            Arc::new(MidiOutBackend::connect(id)?)
        };
        *self.active_backend.write().unwrap() = next;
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

    pub fn panic(&self) {
        self.active_backend.read().unwrap().panic();
    }
}
