use super::engine::AppEngine;
use crate::{
    domain::active_notes::Effect,
    types::{EngineSnapshot, MidiOutputInfo},
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub enum DeviceError {
    Superseded,
    Unavailable(String),
}

enum Change {
    Output(String),
    Font(Option<String>),
}

fn current(counter: &AtomicU64, ticket: u64) -> Result<(), DeviceError> {
    if counter.load(Ordering::Acquire) == ticket {
        Ok(())
    } else {
        Err(DeviceError::Superseded)
    }
}

impl AppEngine {
    pub(super) fn check_device(&self) {
        let Ok(_switch) = self.switch.try_lock() else {
            return;
        };
        if !self.audio.failed() {
            return;
        }
        self.audio.reset();
        let mut s = self.state.lock().unwrap();
        s.settings.selected_midi_id.clear();
        s.audio_label = "unavailable".into();
        self.publish(&mut s, None);
        drop(s);
        self.log("error", "audio-lost", "Output disconnected".into());
    }

    pub fn list_midi_outputs(&self) -> Vec<MidiOutputInfo> {
        self.audio.outputs()
    }

    pub fn output_ticket(&self) -> u64 {
        self.latest_output.fetch_add(1, Ordering::AcqRel) + 1
    }
    pub fn font_ticket(&self) -> u64 {
        self.latest_font.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn select_midi_output(
        &self,
        id: String,
        ticket: u64,
    ) -> Result<EngineSnapshot, DeviceError> {
        self.change_device(Change::Output(id), &self.latest_output, ticket)
    }

    pub fn load_soundfont(
        &self,
        path: Option<String>,
        ticket: u64,
    ) -> Result<EngineSnapshot, DeviceError> {
        self.change_device(Change::Font(path), &self.latest_font, ticket)
    }

    fn change_device(
        &self,
        change: Change,
        counter: &AtomicU64,
        ticket: u64,
    ) -> Result<EngineSnapshot, DeviceError> {
        let _switch = self.switch.lock().unwrap();
        current(counter, ticket)?;
        if self.state.lock().unwrap().closing {
            return Err(DeviceError::Superseded);
        }
        match &change {
            Change::Output(id) => self.audio.select(id),
            Change::Font(path) => self.audio.load(path.as_ref().map(Into::into)),
        }
        .map_err(DeviceError::Unavailable)?;
        let label = self.audio.label();
        let db = self.repository.lock().unwrap();
        let mut s = self.state.lock().unwrap();
        let replay = match change {
            Change::Output(id) => {
                s.settings.selected_midi_id = id;
                true
            }
            Change::Font(path) => {
                s.settings.soundfont_path = path;
                s.settings.selected_midi_id == "native"
            }
        };
        s.audio_label = label;
        let settings = s.settings.clone();
        if replay {
            let sustain = s.input.sustain(settings.always_sustain);
            s.notes.push(Effect::Volume(settings.volume));
            s.notes.push(Effect::Sustain(sustain));
            for effect in s.notes.replay() {
                s.notes.push(effect);
            }
        }
        let snapshot = self.publish(&mut s, None);
        drop(s);
        if db.save(&settings).is_err() {
            self.log(
                "error",
                "settings-save",
                "Device changed but settings were not saved".into(),
            );
        }
        Ok(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn superseded_device_request_never_opens() {
        let latest = AtomicU64::new(2);
        assert!(matches!(current(&latest, 1), Err(DeviceError::Superseded)));
        assert!(current(&latest, 2).is_ok());
    }
}
