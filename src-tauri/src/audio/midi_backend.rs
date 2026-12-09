use super::SoundBackend;
use crate::types::MidiOutputInfo;
use midir::{MidiOutput, MidiOutputConnection};
use std::sync::Mutex;

pub struct MidiOutBackend {
    conn: Mutex<MidiOutputConnection>,
}

impl MidiOutBackend {
    pub fn list_outputs() -> Vec<MidiOutputInfo> {
        let Ok(midi_out) = MidiOutput::new("ming-piano-list") else {
            return Vec::new();
        };
        midi_out
            .ports()
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let name = midi_out
                    .port_name(p)
                    .unwrap_or_else(|_| format!("MIDI Port {}", i));
                MidiOutputInfo {
                    id: format!("tauri-midi-{}", i),
                    name,
                }
            })
            .collect()
    }

    pub fn connect(id: &str) -> Result<Self, String> {
        let idx: usize = id
            .strip_prefix("tauri-midi-")
            .ok_or_else(|| "Invalid MIDI port id".to_string())?
            .parse()
            .map_err(|_| "Invalid MIDI port index".to_string())?;

        let midi_out = MidiOutput::new("ming-piano-out").map_err(|e| e.to_string())?;
        let ports = midi_out.ports();
        let port = ports.get(idx).ok_or_else(|| "MIDI port not found".to_string())?;
        let conn = midi_out
            .connect(port, "ming-piano-conn")
            .map_err(|e| e.to_string())?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn send(&self, bytes: [u8; 3]) {
        if let Ok(mut guard) = self.conn.lock() {
            let _ = guard.send(&bytes);
        }
    }
}

impl SoundBackend for MidiOutBackend {
    fn kind(&self) -> &'static str {
        "midi"
    }

    fn note_on(&self, midi: u8, vel: u8) {
        self.send([0x90, midi & 0x7F, vel.clamp(1, 127)]);
    }

    fn note_off(&self, midi: u8) {
        self.send([0x80, midi & 0x7F, 0]);
    }

    fn set_sustain(&self, on: bool) {
        self.send([0xB0, 64, if on { 127 } else { 0 }]);
    }

    fn re_pedal(&self) {
        self.send([0xB0, 64, 0]);
        self.send([0xB0, 64, 127]);
    }

    fn set_volume(&self, volume: f32) {
        let cc = ((volume.clamp(0.0, 1.0) * 127.0).round() as u8).min(127);
        self.send([0xB0, 7, cc]);
    }

    fn panic(&self) {
        self.send([0xB0, 64, 0]);
        self.send([0xB0, 123, 0]);
    }
}
