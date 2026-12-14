use super::SoundBackend;
use crate::types::MidiOutputInfo;
use midir::{MidiOutput, MidiOutputConnection};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

pub struct MidiOutBackend {
    conn: Mutex<MidiOutputConnection>,
    failed: AtomicBool,
}

impl MidiOutBackend {
    pub fn list_outputs() -> Vec<MidiOutputInfo> {
        let Ok(midi_out) = MidiOutput::new("ming-piano-list") else {
            return Vec::new();
        };
        midi_out
            .ports()
            .iter()
            .filter_map(|p| {
                let name = midi_out.port_name(p).ok()?;
                let id = p.id();
                (!id.is_empty()).then(|| MidiOutputInfo {
                    id: format!("midi:{id}"),
                    name,
                })
            })
            .collect()
    }

    pub fn connect(id: &str) -> Result<Self, String> {
        let expected = id
            .strip_prefix("midi:")
            .filter(|s| !s.is_empty())
            .ok_or("Invalid MIDI device ID")?;
        let midi_out = MidiOutput::new("ming-piano-out").map_err(|e| e.to_string())?;
        let ports = midi_out.ports();
        let mut matched = ports.iter().filter(|p| p.id() == expected);
        let port = matched.next().ok_or("MIDI port unavailable")?;
        if matched.next().is_some() {
            return Err("MIDI identity is ambiguous".into());
        }
        let conn = midi_out
            .connect(port, "ming-piano-conn")
            .map_err(|e| e.to_string())?;

        Ok(Self {
            conn: Mutex::new(conn),
            failed: AtomicBool::new(false),
        })
    }

    fn send(&self, bytes: [u8; 3]) {
        if !self.conn.lock().is_ok_and(|mut c| c.send(&bytes).is_ok()) {
            self.failed.store(true, Ordering::Release);
        }
    }
}

impl SoundBackend for MidiOutBackend {
    fn healthy(&self) -> bool {
        !self.failed.load(Ordering::Acquire)
    }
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
