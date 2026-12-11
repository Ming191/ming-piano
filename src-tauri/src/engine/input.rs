use super::playback::{clamp_midi, velocity_for_hand};
use crate::audio::AudioRouter;
use crate::types::{HandRole, SongData};
use std::collections::{HashMap, HashSet};

fn normalize_code(code: &str) -> &str {
    match code {
        "F13" => "PrintScreen",
        "F14" => "ScrollLock",
        "F15" => "Pause",
        other => other,
    }
}

#[derive(Default)]
pub struct InputController {
    pub space_sustain: bool,
    pub user_code_to_midi: HashMap<String, u8>,
    pub mouse_midis: HashSet<u8>,
}

impl InputController {
    pub fn key_down(
        &mut self,
        raw_code: &str,
        song: Option<&SongData>,
        transpose: i32,
        audio: &AudioRouter,
    ) -> Result<(String, String), &'static str> {
        let code = normalize_code(raw_code).to_string();

        if code == "Space" {
            if !self.space_sustain {
                self.space_sustain = true;
                audio.set_sustain(true);
                return Ok((code, "sustain down (Space)".to_string()));
            }
            return Err("already-held");
        }

        if self.user_code_to_midi.contains_key(&code) {
            return Err("already-held");
        }

        let entry = song.ok_or("no-song")?.keymap.get(&code).ok_or("unmapped")?;
        let midi = clamp_midi(entry.midi, transpose);
        let vel = velocity_for_hand(entry.hand);

        audio.note_on(midi, vel);
        self.user_code_to_midi.insert(code.clone(), midi);
        Ok((code, format!("{} (midi {}, vel {})", entry.note_name, midi, vel)))
    }

    pub fn key_up(&mut self, raw_code: &str, always_sustain: bool, audio: &AudioRouter) -> bool {
        let code = normalize_code(raw_code);

        if code == "Space" {
            if self.space_sustain {
                self.space_sustain = false;
                audio.set_sustain(always_sustain);
                return true;
            }
            return false;
        }

        if let Some(midi) = self.user_code_to_midi.remove(code) {
            audio.note_off(midi);
            return true;
        }
        false
    }

    #[cfg(windows)]
    pub fn release_keyboard(&mut self, always_sustain: bool, audio: &AudioRouter) -> bool {
        let changed = self.space_sustain || !self.user_code_to_midi.is_empty();
        for (_, midi) in self.user_code_to_midi.drain() {
            if !self.mouse_midis.contains(&midi) {
                audio.note_off(midi);
            }
        }
        if std::mem::take(&mut self.space_sustain) {
            audio.set_sustain(always_sustain);
        }
        changed
    }

    pub fn piano_note_on(
        &mut self,
        midi: u8,
        song: Option<&SongData>,
        audio: &AudioRouter,
    ) -> Option<u8> {
        let m = midi.clamp(21, 108);
        if !self.mouse_midis.insert(m) {
            return None;
        }
        let hand = song
            .and_then(|s| s.keymap.values().find(|k| k.midi == m).map(|k| k.hand))
            .unwrap_or(if m < 60 { HandRole::Lh } else { HandRole::Rh });
        let vel = velocity_for_hand(hand);
        audio.note_on(m, vel);
        Some(vel)
    }

    pub fn piano_note_off(&mut self, midi: u8, audio: &AudioRouter) -> bool {
        let m = midi.clamp(21, 108);
        if self.mouse_midis.remove(&m) {
            audio.note_off(m);
            return true;
        }
        false
    }

    pub fn active_codes(&self) -> Vec<String> {
        self.user_code_to_midi.keys().cloned().collect()
    }

    pub fn active_midis(&self) -> Vec<u8> {
        let mut set: HashSet<u8> = self.user_code_to_midi.values().copied().collect();
        for &m in &self.mouse_midis {
            set.insert(m);
        }
        set.into_iter().collect()
    }
}
