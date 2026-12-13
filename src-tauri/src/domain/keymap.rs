use super::active_notes::{ActiveNotes, Effect, Token};
use crate::types::{HandRole, SongData};
use std::collections::BTreeSet;

pub fn transpose_pitch(pitch: u8, transpose: i32) -> u8 {
    (pitch as i32 + transpose).clamp(21, 108) as u8
}

pub fn velocity(hand: HandRole) -> u8 {
    if hand == HandRole::Lh {
        40
    } else {
        60
    }
}

// Match the virtual piano's representative key independently of Rust HashMap order.
fn pointer_velocity(song: Option<&SongData>, pitch: u8) -> u8 {
    song.into_iter()
        .flat_map(|s| s.keymap.iter())
        .filter(|(code, entry)| code.as_str() != "Space" && entry.midi == pitch)
        .min_by_key(|(code, entry)| {
            (
                entry.hand == HandRole::Unused,
                entry.scancode,
                code.as_str(),
            )
        })
        .map_or(if pitch < 60 { 40 } else { 60 }, |(_, entry)| {
            velocity(entry.hand)
        })
}

#[derive(Default)]
pub struct Input {
    suspended: bool,
    pedals: BTreeSet<bool>,
}

impl Input {
    pub fn sustain(&self, always: bool) -> bool {
        always || !self.pedals.is_empty()
    }

    pub fn key(
        &mut self,
        notes: &mut ActiveNotes,
        song: Option<&SongData>,
        event: Key<'_>,
        transpose: i32,
        always: bool,
    ) -> Result<(), &'static str> {
        let Key {
            code,
            down,
            physical,
        } = event;
        if down && self.suspended {
            return Err("keyboard-suspended");
        }
        if code == "Space" {
            let changed = if down {
                self.pedals.insert(physical)
            } else {
                self.pedals.remove(&physical)
            };
            if !changed {
                return Err(if down { "already-held" } else { "not-held" });
            }
            notes.push(Effect::Sustain(self.sustain(always)));
            return Ok(());
        }
        let token = Token::Key {
            code: code.into(),
            physical,
        };
        if !down {
            return notes.release(&token).then_some(()).ok_or("not-held");
        }
        let entry = song.ok_or("no-song")?.keymap.get(code).ok_or("unmapped")?;
        notes
            .press(
                token,
                transpose_pitch(entry.midi, transpose),
                velocity(entry.hand),
            )
            .then_some(())
            .ok_or("already-held")
    }

    pub fn suspend(&mut self, suspended: bool, notes: &mut ActiveNotes, always: bool) -> bool {
        self.suspended = suspended;
        suspended && self.release_input(notes, always)
    }

    pub fn release_input(&mut self, notes: &mut ActiveNotes, always: bool) -> bool {
        let released = notes.clear_where(|t| !matches!(t, Token::Playback(_)));
        if !self.pedals.is_empty() {
            self.pedals.clear();
            notes.push(Effect::Sustain(always));
            return true;
        }
        released
    }

    pub fn pointer(
        &self,
        notes: &mut ActiveNotes,
        song: Option<&SongData>,
        id: i32,
        pitch: u8,
        down: bool,
    ) -> bool {
        let token = Token::Pointer(id);
        let held = notes.pitch(&token);
        if !down {
            return held == Some(pitch) && notes.release(&token);
        }
        if self.suspended || !(21..=108).contains(&pitch) || held == Some(pitch) {
            return false;
        }
        notes.release(&token);
        notes.press(token, pitch, pointer_velocity(song, pitch))
    }
}

pub struct Key<'a> {
    pub code: &'a str,
    pub down: bool,
    pub physical: bool,
}

pub(crate) fn scancode_to_web_code(sc: u32) -> Option<&'static str> {
    Some(match sc {
        0x01 => "Escape",
        0x02 => "Digit1",
        0x03 => "Digit2",
        0x04 => "Digit3",
        0x05 => "Digit4",
        0x06 => "Digit5",
        0x07 => "Digit6",
        0x08 => "Digit7",
        0x09 => "Digit8",
        0x0A => "Digit9",
        0x0B => "Digit0",
        0x0C => "Minus",
        0x0D => "Equal",
        0x0E => "Backspace",
        0x0F => "Tab",
        0x10 => "KeyQ",
        0x11 => "KeyW",
        0x12 => "KeyE",
        0x13 => "KeyR",
        0x14 => "KeyT",
        0x15 => "KeyY",
        0x16 => "KeyU",
        0x17 => "KeyI",
        0x18 => "KeyO",
        0x19 => "KeyP",
        0x1A => "BracketLeft",
        0x1B => "BracketRight",
        0x1C => "Enter",
        0x1D => "ControlLeft",
        0x1E => "KeyA",
        0x1F => "KeyS",
        0x20 => "KeyD",
        0x21 => "KeyF",
        0x22 => "KeyG",
        0x23 => "KeyH",
        0x24 => "KeyJ",
        0x25 => "KeyK",
        0x26 => "KeyL",
        0x27 => "Semicolon",
        0x28 => "Quote",
        0x29 => "Backquote",
        0x2A => "ShiftLeft",
        0x2B => "Backslash",
        0x2C => "KeyZ",
        0x2D => "KeyX",
        0x2E => "KeyC",
        0x2F => "KeyV",
        0x30 => "KeyB",
        0x31 => "KeyN",
        0x32 => "KeyM",
        0x33 => "Comma",
        0x34 => "Period",
        0x35 => "Slash",
        0x36 => "ShiftRight",
        0x37 => "NumpadMultiply",
        0x38 => "AltLeft",
        0x39 => "Space",
        0x3A => "CapsLock",
        0x3B => "F1",
        0x3C => "F2",
        0x3D => "F3",
        0x3E => "F4",
        0x3F => "F5",
        0x40 => "F6",
        0x41 => "F7",
        0x42 => "F8",
        0x43 => "F9",
        0x44 => "F10",
        0x57 => "F11",
        0x58 => "F12",
        0x45 => "NumLock",
        0x46 => "ScrollLock",
        0x47 => "Numpad7",
        0x48 => "Numpad8",
        0x49 => "Numpad9",
        0x4A => "NumpadSubtract",
        0x4B => "Numpad4",
        0x4C => "Numpad5",
        0x4D => "Numpad6",
        0x4E => "NumpadAdd",
        0x4F => "Numpad1",
        0x50 => "Numpad2",
        0x51 => "Numpad3",
        0x52 => "Numpad0",
        0x53 => "NumpadDecimal",
        0x9C => "NumpadEnter",
        0xB5 => "NumpadDivide",
        0xB8 => "AltRight",
        0x9D => "ControlRight",
        0xDB => "MetaLeft",
        0xDC => "MetaRight",
        0xDD => "ContextMenu",
        0xC7 => "Home",
        0xC8 => "ArrowUp",
        0xC9 => "PageUp",
        0xCB => "ArrowLeft",
        0xCD => "ArrowRight",
        0xCF => "End",
        0xD0 => "ArrowDown",
        0xD1 => "PageDown",
        0xD2 => "Insert",
        0xD3 => "Delete",
        0xB7 => "PrintScreen",
        0xC5 => "Pause",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_keys_one_pitch_releasing_after_transpose_uses_original_pitch() {
        let song: SongData = serde_json::from_str(include_str!(
            "../../../public/data/camonnguoidathuccungtoi_tkl_full.json"
        ))
        .unwrap();
        let mut input = Input::default();
        let mut notes = ActiveNotes::default();
        for (code, down, transpose) in [
            ("Digit5", true, 0),
            ("PrintScreen", true, 0),
            ("Digit5", false, 12),
        ] {
            input
                .key(
                    &mut notes,
                    Some(&song),
                    Key {
                        code,
                        down,
                        physical: true,
                    },
                    transpose,
                    false,
                )
                .unwrap();
        }
        assert_eq!(notes.drain(), [Effect::On(79, 60), Effect::On(79, 60)]);
        input.release_input(&mut notes, false);
        assert_eq!(notes.drain(), [Effect::Off(79)]);
    }

    #[test]
    fn suspension_releases_space_and_input_not_playback() {
        let mut input = Input::default();
        let mut notes = ActiveNotes::default();
        let space = || Key {
            code: "Space",
            down: true,
            physical: true,
        };
        notes.press(Token::Playback(0), 60, 60);
        input.key(&mut notes, None, space(), 0, false).unwrap();
        assert!(input.suspend(true, &mut notes, false));
        assert!(!input.sustain(false));
        assert_eq!(
            input.key(&mut notes, None, space(), 0, false),
            Err("keyboard-suspended")
        );
        assert_eq!(
            notes.drain(),
            [
                Effect::On(60, 60),
                Effect::Sustain(true),
                Effect::Sustain(false)
            ]
        );
        input.suspend(false, &mut notes, false);
        assert!(input.key(&mut notes, None, space(), 0, false).is_ok());
    }

    #[test]
    fn same_pitch_pointers_and_stale_slide_release() {
        let input = Input::default();
        let mut notes = ActiveNotes::default();
        for id in [1, 2] {
            assert!(input.pointer(&mut notes, None, id, 60, true));
        }
        assert!(input.pointer(&mut notes, None, 1, 62, true));
        assert!(!input.pointer(&mut notes, None, 1, 60, false));
        assert!(input.pointer(&mut notes, None, 2, 60, false));
        assert_eq!(
            notes.drain(),
            [
                Effect::On(60, 60),
                Effect::On(60, 60),
                Effect::On(62, 60),
                Effect::Off(60)
            ]
        );
        assert_eq!(notes.pitch(&Token::Pointer(1)), Some(62));
    }

    #[test]
    fn d3_velocity_uses_the_played_key_then_scancode() {
        let mut song: SongData =
            serde_json::from_str(include_str!("../../../public/data/test_full_full.json")).unwrap();
        let mut low = song.keymap.values().next().unwrap().clone();
        low.midi = 50;
        low.hand = HandRole::Lh;
        low.scancode = 30;
        let mut high = low.clone();
        high.hand = HandRole::Rh;
        high.scancode = 31;
        for entries in [
            [("A", low.clone()), ("B", high.clone())],
            [("B", high), ("A", low)],
        ] {
            song.keymap = entries
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect();
            assert_eq!(pointer_velocity(Some(&song), 50), 40);
            song.keymap.get_mut("A").unwrap().hand = HandRole::Unused;
            assert_eq!(pointer_velocity(Some(&song), 50), 60);
        }
    }
}
