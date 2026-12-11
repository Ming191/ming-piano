use super::{RawNote, RawScore};
use crate::types::{HandRole, KeymapEntry, LayoutMode, PlayMode, ScoreNote, SongData};
use std::collections::{HashMap, HashSet};

pub(crate) fn scancode_to_web_code(sc: u32) -> Option<&'static str> {
    Some(match sc {
        0x01 => "Escape",
        0x02 => "Digit1", 0x03 => "Digit2", 0x04 => "Digit3", 0x05 => "Digit4",
        0x06 => "Digit5", 0x07 => "Digit6", 0x08 => "Digit7", 0x09 => "Digit8",
        0x0A => "Digit9", 0x0B => "Digit0", 0x0C => "Minus", 0x0D => "Equal",
        0x0E => "Backspace", 0x0F => "Tab",
        0x10 => "KeyQ", 0x11 => "KeyW", 0x12 => "KeyE", 0x13 => "KeyR", 0x14 => "KeyT",
        0x15 => "KeyY", 0x16 => "KeyU", 0x17 => "KeyI", 0x18 => "KeyO", 0x19 => "KeyP",
        0x1A => "BracketLeft", 0x1B => "BracketRight", 0x1C => "Enter",
        0x1D => "ControlLeft",
        0x1E => "KeyA", 0x1F => "KeyS", 0x20 => "KeyD", 0x21 => "KeyF", 0x22 => "KeyG",
        0x23 => "KeyH", 0x24 => "KeyJ", 0x25 => "KeyK", 0x26 => "KeyL",
        0x27 => "Semicolon", 0x28 => "Quote", 0x29 => "Backquote",
        0x2A => "ShiftLeft", 0x2B => "Backslash",
        0x2C => "KeyZ", 0x2D => "KeyX", 0x2E => "KeyC", 0x2F => "KeyV", 0x30 => "KeyB",
        0x31 => "KeyN", 0x32 => "KeyM", 0x33 => "Comma", 0x34 => "Period", 0x35 => "Slash",
        0x36 => "ShiftRight", 0x37 => "NumpadMultiply", 0x38 => "AltLeft", 0x39 => "Space",
        0x3A => "CapsLock",
        0x3B => "F1", 0x3C => "F2", 0x3D => "F3", 0x3E => "F4", 0x3F => "F5", 0x40 => "F6",
        0x41 => "F7", 0x42 => "F8", 0x43 => "F9", 0x44 => "F10", 0x57 => "F11", 0x58 => "F12",
        0x45 => "NumLock", 0x46 => "ScrollLock",
        0x47 => "Numpad7", 0x48 => "Numpad8", 0x49 => "Numpad9", 0x4A => "NumpadSubtract",
        0x4B => "Numpad4", 0x4C => "Numpad5", 0x4D => "Numpad6", 0x4E => "NumpadAdd",
        0x4F => "Numpad1", 0x50 => "Numpad2", 0x51 => "Numpad3", 0x52 => "Numpad0", 0x53 => "NumpadDecimal",
        0x9C => "NumpadEnter", 0xB5 => "NumpadDivide",
        0xB8 => "AltRight", 0x9D => "ControlRight", 0xDB => "MetaLeft", 0xDC => "MetaRight", 0xDD => "ContextMenu",
        0xC7 => "Home", 0xC8 => "ArrowUp", 0xC9 => "PageUp",
        0xCB => "ArrowLeft", 0xCD => "ArrowRight",
        0xCF => "End", 0xD0 => "ArrowDown", 0xD1 => "PageDown",
        0xD2 => "Insert", 0xD3 => "Delete",
        0xB7 => "PrintScreen", 0xC5 => "Pause",
        _ => return None,
    })
}

fn key_label(sc: u32) -> String {
    match sc {
        0x01 => "Esc", 0x02 => "1", 0x03 => "2", 0x04 => "3", 0x05 => "4",
        0x06 => "5", 0x07 => "6", 0x08 => "7", 0x09 => "8", 0x0A => "9",
        0x0B => "0", 0x0C => "-", 0x0D => "=", 0x0E => "Bksp", 0x0F => "Tab",
        0x10 => "Q", 0x11 => "W", 0x12 => "E", 0x13 => "R", 0x14 => "T",
        0x15 => "Y", 0x16 => "U", 0x17 => "I", 0x18 => "O", 0x19 => "P",
        0x1A => "[", 0x1B => "]", 0x1C => "Enter", 0x1D => "LCtrl",
        0x1E => "A", 0x1F => "S", 0x20 => "D", 0x21 => "F", 0x22 => "G",
        0x23 => "H", 0x24 => "J", 0x25 => "K", 0x26 => "L", 0x27 => ";",
        0x28 => "'", 0x29 => "~", 0x2A => "LShift", 0x2B => "\\",
        0x2C => "Z", 0x2D => "X", 0x2E => "C", 0x2F => "V", 0x30 => "B",
        0x31 => "N", 0x32 => "M", 0x33 => ",", 0x34 => ".", 0x35 => "/",
        0x36 => "RShift", 0x37 => "Num*", 0x38 => "LAlt", 0x39 => "Space",
        0x3A => "Caps", 0x45 => "NumLk", 0x46 => "Rec",
        0x47 => "Num7", 0x48 => "Num8", 0x49 => "Num9", 0x4A => "Num-",
        0x4B => "Num4", 0x4C => "Num5", 0x4D => "Num6", 0x4E => "Num+",
        0x4F => "Num1", 0x50 => "Num2", 0x51 => "Num3", 0x52 => "Num0", 0x53 => "Num.",
        0x9C => "NumEnt", 0x9D => "RCtrl", 0xB5 => "Num/", 0xB7 => "Play",
        0xB8 => "RAlt", 0xC5 => "Stop", 0xC7 => "Home", 0xC8 => "Up",
        0xC9 => "PgUp", 0xCB => "Left", 0xCD => "Right", 0xCF => "End",
        0xD0 => "Down", 0xD1 => "PgDn", 0xD2 => "Ins", 0xD3 => "Del",
        0xDB => "LWin", 0xDC => "RWin", 0xDD => "App",
        _ => "?",
    }
    .to_string()
}

fn midi_name(midi: u8) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let oct = (midi as i32 / 12) - 1;
    format!("{}{}", NAMES[(midi % 12) as usize], oct)
}

const TKL_LH_KEYS: &[(u32, u8)] = &[
    (0x02, 72), (0x03, 74), (0x04, 76), (0x05, 77), (0x06, 79), (0x07, 81), (0x08, 83),
    (0x10, 60), (0x11, 62), (0x12, 64), (0x13, 65), (0x14, 67), (0x15, 69), (0x16, 71),
    (0x1E, 48), (0x1F, 50), (0x20, 52), (0x21, 53), (0x22, 55), (0x23, 57), (0x24, 59),
    (0x2C, 36), (0x2D, 38), (0x2E, 40), (0x2F, 41), (0x30, 43), (0x31, 45), (0x32, 47),
];

const TKL_RH_KEYS: &[(u32, u8)] = &[
    (0xB8, 55), (0xDC, 57), (0xDD, 59), (0x9D, 60),
    (0xCB, 62), (0xD0, 64), (0xCD, 65), (0xC8, 67),
    (0xD3, 69), (0xCF, 71), (0xD1, 72),
    (0xD2, 74), (0xC7, 76), (0xC9, 77),
    (0xB7, 79), (0x46, 81), (0xC5, 83),
    (0x36, 84), (0x1C, 86), (0x2B, 88),
];

const TKL_OVERFLOW: &[u32] = &[
    0x29, 0x0F, 0x3A, 0x2A, 0x38, 0xDB, 0x1D, 0x0E, 0x28, 0x1B, 0x0D, 0x35, 0x27, 0x1A, 0x0C,
    0x34, 0x26, 0x19, 0x0B, 0x33, 0x25, 0x18, 0x0A, 0x17, 0x09,
];

const FULL_LH_KEYS: &[(u32, u8)] = &[
    (0x02, 72), (0x03, 74), (0x04, 76), (0x05, 77), (0x06, 79), (0x07, 81), (0x08, 83),
    (0x09, 84), (0x0A, 86), (0x0B, 88), (0x0C, 89), (0x0D, 91),
    (0x10, 60), (0x11, 62), (0x12, 64), (0x13, 65), (0x14, 67), (0x15, 69), (0x16, 71),
    (0x17, 72), (0x18, 74), (0x19, 76), (0x1A, 77), (0x1B, 79), (0x2B, 81),
    (0x1E, 48), (0x1F, 50), (0x20, 52), (0x21, 53), (0x22, 55), (0x23, 57), (0x24, 59),
    (0x25, 60), (0x26, 62), (0x27, 64), (0x28, 65),
    (0x2C, 36), (0x2D, 38), (0x2E, 40), (0x2F, 41), (0x30, 43), (0x31, 45), (0x32, 47),
    (0x33, 48), (0x34, 50), (0x35, 52),
];

const FULL_RH_KEYS: &[(u32, u8)] = &[
    (0xD2, 89), (0xC7, 91), (0xC9, 93),
    (0xD3, 84), (0xCF, 86), (0xD1, 88),
    (0xC8, 53), (0xCB, 48), (0xD0, 50), (0xCD, 52),
    (0x45, 77), (0xB5, 79), (0x37, 81), (0x4A, 83),
    (0x47, 71), (0x48, 72), (0x49, 74),
    (0x4B, 65), (0x4C, 67), (0x4D, 69), (0x4E, 76),
    (0x4F, 60), (0x50, 62), (0x51, 64),
    (0x52, 55), (0x53, 57), (0x9C, 59),
];

const FULL_OVERFLOW: &[u32] = &[
    0x1C, 0x36, 0x9D, 0xB8, 0xDD, 0xDC, 0x29, 0x0F, 0x3A, 0x2A, 0x38, 0x0E, 0x1D, 0xDB,
    0xB7, 0x46, 0xC5,
];

fn is_black(midi: u8) -> bool {
    matches!(midi % 12, 1 | 3 | 6 | 8 | 10)
}

/// Find the smallest transposition in -6..=6 that minimizes black-key notes
/// (e.g. Db major with 5 flats -> -1 semitone to C major with 0 black keys).
fn best_transpose_to_white(notes: &[RawNote]) -> i32 {
    if notes.is_empty() {
        return 0;
    }
    let current_blacks = notes.iter().filter(|n| is_black(n.midi)).count();
    // Only auto-normalize when the song has heavy accidentals (> 25% black keys)
    if current_blacks * 4 <= notes.len() {
        return 0;
    }
    let mut best_t = 0;
    let mut best_score = (current_blacks, 0_i32);
    for t in -6..=6 {
        let blacks = notes
            .iter()
            .filter(|n| is_black((n.midi as i32 + t).clamp(21, 108) as u8))
            .count();
        let score = (blacks, t.abs());
        if score < best_score {
            best_score = score;
            best_t = t;
        }
    }
    best_t
}

fn fold_to_playable_range(midi: u8, hand: u8, layout: LayoutMode) -> u8 {
    let mut m = midi as i32;
    let (min_m, max_m) = match (layout, hand) {
        (LayoutMode::Tkl, 0) => (55, 88), // G3..E6
        (LayoutMode::Tkl, _) => (36, 83), // C2..B5
        (LayoutMode::Full, 0) => (48, 93),
        (LayoutMode::Full, _) => (36, 91),
    };
    while m > max_m {
        m -= 12;
    }
    while m < min_m {
        m += 12;
    }
    m.clamp(21, 108) as u8
}

pub fn build_song_variant(raw: &RawScore, slug: &str, layout: LayoutMode, mode: PlayMode) -> SongData {
    let mut notes: Vec<RawNote> = match mode {
        PlayMode::Full => raw.notes.clone(),
        PlayMode::Accomp => {
            let lh: Vec<RawNote> = raw.notes.iter().filter(|n| n.hand == 1).cloned().collect();
            if lh.len() >= 8 { lh } else { raw.notes.clone() }
        }
    };
    let shift = best_transpose_to_white(&raw.notes);
    for n in &mut notes {
        let shifted = (n.midi as i32 + shift).clamp(21, 108) as u8;
        n.midi = fold_to_playable_range(shifted, n.hand, layout);
    }
    notes.sort_by(|a, b| {
        a.t_on
            .partial_cmp(&b.t_on)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.midi.cmp(&b.midi))
    });

    let (lh_base, rh_base, overflow) = match layout {
        LayoutMode::Tkl => (TKL_LH_KEYS, TKL_RH_KEYS, TKL_OVERFLOW),
        LayoutMode::Full => (FULL_LH_KEYS, FULL_RH_KEYS, FULL_OVERFLOW),
    };

    let mut sc_to_midi: HashMap<u32, u8> = HashMap::new();
    let mut rh_midi_to_sc: HashMap<u8, u32> = HashMap::new();
    let mut lh_midi_to_sc: HashMap<u8, u32> = HashMap::new();

    for &(sc, m) in lh_base {
        sc_to_midi.insert(sc, m);
        lh_midi_to_sc.entry(m).or_insert(sc);
    }
    for &(sc, m) in rh_base {
        sc_to_midi.insert(sc, m);
        rh_midi_to_sc.entry(m).or_insert(sc);
    }

    let used_midis_rh: HashSet<u8> = notes.iter().filter(|n| n.hand == 0).map(|n| n.midi).collect();
    let used_midis_lh: HashSet<u8> = notes.iter().filter(|n| n.hand == 1).map(|n| n.midi).collect();

    let overflow_pool: Vec<u32> = overflow
        .iter()
        .copied()
        .filter(|sc| !sc_to_midi.contains_key(sc))
        .collect();
    let mut overflow_iter = overflow_pool.into_iter();
    let mut seen_pair: HashSet<(u8, u8)> = HashSet::new();

    for n in &notes {
        let has = if n.hand == 0 {
            rh_midi_to_sc.contains_key(&n.midi)
        } else {
            lh_midi_to_sc.contains_key(&n.midi)
        };
        if has || !seen_pair.insert((n.hand, n.midi)) {
            continue;
        }

        // 1. Prefer replacing an unused adjacent natural key (e.g. F4 -> F#4) to preserve key order
        let mut assigned_sc = None;
        if is_black(n.midi) {
            let natural_below = n.midi - 1;
            let (hand_map, hand_used) = if n.hand == 0 {
                (&mut rh_midi_to_sc, &used_midis_rh)
            } else {
                (&mut lh_midi_to_sc, &used_midis_lh)
            };
            if !hand_used.contains(&natural_below) {
                if let Some(sc) = hand_map.remove(&natural_below) {
                    sc_to_midi.insert(sc, n.midi);
                    hand_map.insert(n.midi, sc);
                    assigned_sc = Some(sc);
                }
            }
        }
        if assigned_sc.is_some() {
            continue;
        }

        // 2. Otherwise use overflow pool or share with the other hand
        let other = if n.hand == 0 {
            lh_midi_to_sc.get(&n.midi).copied()
        } else {
            rh_midi_to_sc.get(&n.midi).copied()
        };
        if let Some(sc) = overflow_iter.next() {
            sc_to_midi.insert(sc, n.midi);
            if n.hand == 0 {
                rh_midi_to_sc.insert(n.midi, sc);
            } else {
                lh_midi_to_sc.insert(n.midi, sc);
            }
        } else if let Some(sc) = other {
            if n.hand == 0 {
                rh_midi_to_sc.insert(n.midi, sc);
            } else {
                lh_midi_to_sc.insert(n.midi, sc);
            }
        }
    }

    let mut sc_hands: HashMap<u32, HashSet<u8>> = HashMap::new();
    let mut score_notes: Vec<ScoreNote> = Vec::with_capacity(notes.len());
    for n in notes {
        let sc = if n.hand == 0 {
            rh_midi_to_sc.get(&n.midi).or_else(|| lh_midi_to_sc.get(&n.midi)).copied()
        } else {
            lh_midi_to_sc.get(&n.midi).or_else(|| rh_midi_to_sc.get(&n.midi)).copied()
        }
        .unwrap_or(0);

        if sc != 0 {
            sc_hands.entry(sc).or_default().insert(n.hand);
        }
        let web_code = scancode_to_web_code(sc).unwrap_or("").to_string();
        score_notes.push(ScoreNote {
            t_on: (n.t_on * 10.0).round() / 10.0,
            t_off: (n.t_off * 10.0).round() / 10.0,
            tied_from_previous: n.tied_from_previous,
            midi: n.midi,
            note_name: midi_name(n.midi),
            hand: n.hand,
            vel: n.vel,
            scancode: sc,
            web_code,
            key_label: key_label(sc),
            measure: n.measure,
            lyric: n.lyric,
        });
    }

    let mut keymap: HashMap<String, KeymapEntry> = HashMap::new();
    for (sc, midi) in sc_to_midi {
        let Some(web_code) = scancode_to_web_code(sc) else {
            continue;
        };
        let hands = sc_hands.get(&sc);
        let hand = match hands {
            Some(set) if set.contains(&0) && set.contains(&1) => HandRole::Both,
            Some(set) if set.contains(&0) => HandRole::Rh,
            Some(set) if set.contains(&1) => HandRole::Lh,
            _ => HandRole::Unused,
        };
        keymap.insert(
            web_code.to_string(),
            KeymapEntry {
                scancode: sc,
                key_label: key_label(sc),
                midi,
                note_name: midi_name(midi),
                hand,
            },
        );
    }

    let layout_str = match layout {
        LayoutMode::Tkl => "tkl",
        LayoutMode::Full => "full",
    };
    let mode_str = match mode {
        PlayMode::Full => "full",
        PlayMode::Accomp => "accomp",
    };

    SongData {
        id: format!("{}_{}_{}", slug, layout_str, mode_str),
        title: raw.title.clone(),
        bpm: raw.bpm,
        time_sig: raw.time_sig,
        layout,
        mode,
        measure_chords: raw.measure_chords.clone(),
        measure_lyrics: raw.measure_lyrics.clone(),
        keymap,
        notes: score_notes,
    }
}
