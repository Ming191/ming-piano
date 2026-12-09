use crate::types::{HandRole, KeymapEntry, LayoutMode, PlayMode, ScoreNote, SongCatalogItem, SongData, SongVariant};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
struct RawNote {
    t_on: f64,
    t_off: f64,
    midi: u8,
    hand: u8, // 0 = RH, 1 = LH
    vel: u8,
    measure: u32,
    lyric: String,
}

#[derive(Clone, Debug)]
struct RawScore {
    title: String,
    bpm: f64,
    time_sig: [u32; 2],
    measure_chords: HashMap<String, Vec<String>>,
    measure_lyrics: HashMap<String, String>,
    notes: Vec<RawNote>,
}

fn scancode_to_web_code(sc: u32) -> Option<&'static str> {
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

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if (ch == ' ' || ch == '-' || ch == '_') && !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() {
        "imported_song".to_string()
    } else {
        out
    }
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

fn build_song_variant(raw: &RawScore, slug: &str, layout: LayoutMode, mode: PlayMode) -> SongData {
    let mut notes: Vec<RawNote> = match mode {
        PlayMode::Full => raw.notes.clone(),
        PlayMode::Accomp => {
            // Keep LH notes + harmonic support notes (or lowest/chordal notes if single hand)
            let lh: Vec<RawNote> = raw.notes.iter().filter(|n| n.hand == 1).cloned().collect();
            if lh.len() >= 8 {
                lh
            } else {
                raw.notes.clone()
            }
        }
    };
    notes.sort_by(|a, b| a.t_on.partial_cmp(&b.t_on).unwrap_or(std::cmp::Ordering::Equal).then(a.midi.cmp(&b.midi)));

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

    // Assign any unmapped pitches (like sharps/flats) to overflow scancodes
    let overflow_pool: Vec<u32> = overflow
        .iter()
        .copied()
        .filter(|sc| !sc_to_midi.contains_key(sc))
        .collect();
    let mut overflow_iter = overflow_pool.into_iter();
    let mut missing_midis: Vec<(u8, u8)> = Vec::new();
    let mut seen_pair: HashSet<(u8, u8)> = HashSet::new();
    for n in &notes {
        let has = if n.hand == 0 {
            rh_midi_to_sc.contains_key(&n.midi)
        } else {
            lh_midi_to_sc.contains_key(&n.midi)
        };
        if !has && seen_pair.insert((n.hand, n.midi)) {
            missing_midis.push((n.hand, n.midi));
        }
    }

    for (hand, midi) in missing_midis {
        // First check if the other hand already has this pitch
        let other = if hand == 0 {
            lh_midi_to_sc.get(&midi).copied()
        } else {
            rh_midi_to_sc.get(&midi).copied()
        };
        if let Some(sc) = overflow_iter.next() {
            sc_to_midi.insert(sc, midi);
            if hand == 0 {
                rh_midi_to_sc.insert(midi, sc);
            } else {
                lh_midi_to_sc.insert(midi, sc);
            }
        } else if let Some(sc) = other {
            if hand == 0 {
                rh_midi_to_sc.insert(midi, sc);
            } else {
                lh_midi_to_sc.insert(midi, sc);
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

fn parse_eop(path: &Path) -> Result<RawScore, String> {
    let enc = fs::read(path).map_err(|e| e.to_string())?;
    let plain: Vec<u8> = enc
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ ((0x71 + (i & 3) + ((i >> 2) & 7)) & 0xFF) as u8)
        .collect();

    if plain.len() < 52 + 388 || &plain[0..13] != b"EveryonePiano" {
        return Err("Invalid .eop file header".to_string());
    }

    let u32_at = |off: usize| -> u32 {
        u32::from_le_bytes([plain[off], plain[off + 1], plain[off + 2], plain[off + 3]])
    };

    let ts_num = u32_at(20).max(1);
    let ts_den = u32_at(24).max(1);
    let bpm = (u32_at(28).max(40)) as f64;
    let tab_len = u32_at(40) as usize;
    let ev_len = u32_at(44) as usize;

    let tab_off = 52 + 388;
    let ev_off = tab_off + tab_len;
    if ev_off + ev_len > plain.len() || tab_len < 32 {
        return Err("Corrupted .eop offsets".to_string());
    }

    // Parse keymap table: 4-byte length + 28-byte header + N * 52-byte entries
    let mut sc_to_midi: HashMap<u32, (u8, u8)> = HashMap::new();
    let kmf_start = tab_off + 4 + 28;
    let kmf_end = tab_off + tab_len;
    let mut pos = kmf_start;
    while pos + 52 <= kmf_end {
        let sc = u32::from_le_bytes([plain[pos + 4], plain[pos + 5], plain[pos + 6], plain[pos + 7]]) & 0xFFFF;
        let hand_flag = u32::from_le_bytes([plain[pos + 8], plain[pos + 9], plain[pos + 10], plain[pos + 11]]);
        let func_id = plain[pos + 33];
        let midi = plain[pos + 34];
        if func_id == 0 && (21..=108).contains(&midi) {
            let hand = if hand_flag == 1 { 1 } else { 0 };
            sc_to_midi.insert(sc, (midi, hand));
        }
        pos += 52;
    }

    // Parse 16-byte events: f64 t_ms, u8 status, u8 scancode, u8 vel, 5 bytes pad
    let mut active: HashMap<u32, (f64, u8)> = HashMap::new();
    let mut raw_notes: Vec<RawNote> = Vec::new();
    let ms_per_measure = (60_000.0 / bpm) * (ts_num as f64) * (4.0 / ts_den as f64);

    let mut ep = ev_off;
    while ep + 16 <= ev_off + ev_len {
        let t_ms = f64::from_le_bytes([
            plain[ep], plain[ep + 1], plain[ep + 2], plain[ep + 3],
            plain[ep + 4], plain[ep + 5], plain[ep + 6], plain[ep + 7],
        ]);
        let status = plain[ep + 8];
        let sc = plain[ep + 9] as u32;
        let vel = plain[ep + 10];
        ep += 16;

        if status == 0x90 && vel > 0 {
            active.insert(sc, (t_ms, vel));
        } else if status == 0x80 || (status == 0x90 && vel == 0) {
            if let Some((t_on, on_vel)) = active.remove(&sc) {
                if let Some(&(midi, hand)) = sc_to_midi.get(&sc) {
                    let measure = ((t_on - 2000.0).max(0.0) / ms_per_measure).floor() as u32 + 1;
                    raw_notes.push(RawNote {
                        t_on,
                        t_off: (t_ms).max(t_on + 40.0),
                        midi,
                        hand,
                        vel: on_vel,
                        measure,
                        lyric: String::new(),
                    });
                }
            }
        }
    }

    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "EOP Song".to_string());

    Ok(RawScore {
        title,
        bpm,
        time_sig: [ts_num, ts_den],
        measure_chords: HashMap::new(),
        measure_lyrics: HashMap::new(),
        notes: raw_notes,
    })
}

fn parse_midi(path: &Path) -> Result<RawScore, String> {
    let data = fs::read(path).map_err(|e| e.to_string())?;
    let smf = Smf::parse(&data).map_err(|e| format!("Invalid MIDI: {:?}", e))?;
    let ppq = match smf.header.timing {
        Timing::Metrical(t) => t.as_int() as f64,
        Timing::Timecode(fps, sub) => (fps.as_f32() * sub as f32) as f64,
    }
    .max(1.0);

    let mut tempo_us: f64 = 500_000.0; // 120 BPM default
    let mut ts = [4_u32, 4_u32];
    let mut first_tempo_found = false;
    let mut first_ts_found = false;

    // Collect tempo map from track 0 (or all tracks)
    let mut tempos: Vec<(u64, f64)> = vec![(0, 500_000.0)];
    for track in &smf.tracks {
        let mut tick: u64 = 0;
        for ev in track {
            tick += ev.delta.as_int() as u64;
            if let TrackEventKind::Meta(meta) = ev.kind {
                match meta {
                    MetaMessage::Tempo(t) => {
                        let us = t.as_int() as f64;
                        if !first_tempo_found {
                            tempo_us = us;
                            first_tempo_found = true;
                        }
                        tempos.push((tick, us));
                    }
                    MetaMessage::TimeSignature(n, d, _, _) if !first_ts_found => {
                        ts = [n as u32, 1_u32 << d];
                        first_ts_found = true;
                    }
                    _ => {}
                }
            }
        }
    }
    tempos.sort_by_key(|x| x.0);

    let tick_to_ms = |target_tick: u64| -> f64 {
        let mut ms = 2000.0; // 2s lead-in like EOP
        let mut last_tick = 0_u64;
        let mut cur_us = tempos[0].1;
        for &(t, us) in &tempos {
            if t >= target_tick {
                break;
            }
            if t > last_tick {
                ms += ((t - last_tick) as f64 / ppq) * (cur_us / 1000.0);
                last_tick = t;
            }
            cur_us = us;
        }
        ms + ((target_tick - last_tick) as f64 / ppq) * (cur_us / 1000.0)
    };

    let bpm = (60_000_000.0 / tempo_us).round();
    let ticks_per_measure = ppq * (ts[0] as f64) * (4.0 / ts[1].max(1) as f64);
    let mut raw_notes: Vec<RawNote> = Vec::new();
    let multi_track = smf.tracks.len() > 2;

    for (track_idx, track) in smf.tracks.iter().enumerate() {
        let mut tick: u64 = 0;
        let mut open: HashMap<(u8, u8), (u64, u8)> = HashMap::new();
        for ev in track {
            tick += ev.delta.as_int() as u64;
            if let TrackEventKind::Midi { channel, message } = ev.kind {
                let ch = channel.as_int();
                if ch == 9 {
                    continue; // skip percussion
                }
                match message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        let k = key.as_int();
                        open.insert((ch, k), (tick, vel.as_int()));
                    }
                    MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. } => {
                        let k = key.as_int();
                        if let Some((start_tick, on_vel)) = open.remove(&(ch, k)) {
                            let t_on = tick_to_ms(start_tick);
                            let t_off = tick_to_ms(tick).max(t_on + 50.0);
                            let hand = if multi_track && track_idx >= 2 {
                                1
                            } else if k < 60 {
                                1
                            } else {
                                0
                            };
                            let measure = (start_tick as f64 / ticks_per_measure).floor() as u32 + 1;
                            raw_notes.push(RawNote {
                                t_on,
                                t_off,
                                midi: k.clamp(21, 108),
                                hand,
                                vel: on_vel,
                                measure,
                                lyric: String::new(),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "MIDI Song".to_string());

    Ok(RawScore {
        title,
        bpm,
        time_sig: ts,
        measure_chords: HashMap::new(),
        measure_lyrics: HashMap::new(),
        notes: raw_notes,
    })
}

fn pitch_to_midi(step: &str, alter: i32, octave: i32) -> Option<u8> {
    let base = match step {
        "C" => 0,
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => return None,
    };
    let midi = (octave + 1) * 12 + base + alter;
    if (21..=108).contains(&midi) {
        Some(midi as u8)
    } else {
        None
    }
}

fn parse_musicxml(path: &Path) -> Result<RawScore, String> {
    let xml_text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let doc = roxmltree::Document::parse(&xml_text).map_err(|e| format!("Invalid XML: {}", e))?;

    let mut title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "MusicXML Song".to_string());

    for node in doc.descendants() {
        if node.has_tag_name("work-title") || node.has_tag_name("movement-title") {
            if let Some(t) = node.text().map(str::trim).filter(|s| !s.is_empty()) {
                title = t.to_string();
                break;
            }
        }
    }

    let mut bpm = 120.0_f64;
    let mut ts = [4_u32, 4_u32];
    let mut divisions = 1.0_f64;
    let mut cur_ms = 2000.0_f64; // 2s lead-in
    let mut raw_notes: Vec<RawNote> = Vec::new();
    let mut measure_chords: HashMap<String, Vec<String>> = HashMap::new();
    let mut measure_lyrics: BTreeMap<u32, Vec<String>> = BTreeMap::new();

    if let Some(part) = doc.descendants().find(|n| n.has_tag_name("part")) {
        for measure in part.children().filter(|n| n.has_tag_name("measure")) {
            let m_num: u32 = measure
                .attribute("number")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);

            let measure_start_ms = cur_ms;
            let mut cursor_ms = measure_start_ms;
            let mut last_note_start_ms = measure_start_ms;
            let mut max_measure_ms = measure_start_ms;

            for child in measure.children() {
                if child.has_tag_name("attributes") {
                    for attr in child.children() {
                        if attr.has_tag_name("divisions") {
                            if let Some(d) = attr.text().and_then(|s| s.trim().parse::<f64>().ok()) {
                                divisions = d.max(1.0);
                            }
                        } else if attr.has_tag_name("time") {
                            let beats = attr.children().find(|c| c.has_tag_name("beats")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<u32>().ok());
                            let beat_type = attr.children().find(|c| c.has_tag_name("beat-type")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<u32>().ok());
                            if let (Some(b), Some(bt)) = (beats, beat_type) {
                                ts = [b, bt];
                            }
                        }
                    }
                } else if child.has_tag_name("direction") {
                    for d in child.descendants() {
                        if d.has_tag_name("sound") {
                            if let Some(t) = d.attribute("tempo").and_then(|s| s.parse::<f64>().ok()) {
                                if t > 10.0 {
                                    bpm = t;
                                }
                            }
                        }
                    }
                } else if child.has_tag_name("harmony") {
                    let root = child
                        .descendants()
                        .find(|n| n.has_tag_name("root-step"))
                        .and_then(|n| n.text())
                        .unwrap_or("");
                    let kind = child
                        .descendants()
                        .find(|n| n.has_tag_name("kind"))
                        .and_then(|n| n.attribute("text").or_else(|| n.text()))
                        .unwrap_or("");
                    if !root.is_empty() {
                        measure_chords
                            .entry(m_num.to_string())
                            .or_default()
                            .push(format!("{}{}", root, kind));
                    }
                } else if child.has_tag_name("backup") {
                    let dur = child.children().find(|c| c.has_tag_name("duration")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
                    let dur_ms = (dur / divisions) * (60_000.0 / bpm);
                    cursor_ms = (cursor_ms - dur_ms).max(measure_start_ms);
                } else if child.has_tag_name("forward") {
                    let dur = child.children().find(|c| c.has_tag_name("duration")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
                    let dur_ms = (dur / divisions) * (60_000.0 / bpm);
                    cursor_ms += dur_ms;
                    if cursor_ms > max_measure_ms {
                        max_measure_ms = cursor_ms;
                    }
                } else if child.has_tag_name("note") {
                    let is_chord = child.children().any(|c| c.has_tag_name("chord"));
                    let is_rest = child.children().any(|c| c.has_tag_name("rest"));
                    let dur = child.children().find(|c| c.has_tag_name("duration")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(divisions);
                    let dur_ms = ((dur / divisions) * (60_000.0 / bpm)).max(40.0);
                    let start_ms = if is_chord { last_note_start_ms } else { cursor_ms };
                    let staff: u32 = child.children().find(|c| c.has_tag_name("staff")).and_then(|c| c.text()).and_then(|s| s.trim().parse().ok()).unwrap_or(1);

                    let lyric = child
                        .children()
                        .find(|c| c.has_tag_name("lyric"))
                        .and_then(|l| l.children().find(|c| c.has_tag_name("text")))
                        .and_then(|t| t.text())
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();

                    if !lyric.is_empty() {
                        measure_lyrics.entry(m_num).or_default().push(lyric.clone());
                    }

                    if !is_rest {
                        if let Some(pitch) = child.children().find(|c| c.has_tag_name("pitch")) {
                            let step = pitch.children().find(|c| c.has_tag_name("step")).and_then(|c| c.text()).unwrap_or("C").trim();
                            let alter = pitch.children().find(|c| c.has_tag_name("alter")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(0);
                            let octave = pitch.children().find(|c| c.has_tag_name("octave")).and_then(|c| c.text()).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(4);
                            if let Some(midi) = pitch_to_midi(step, alter, octave) {
                                let hand = if staff >= 2 { 1 } else { 0 };
                                raw_notes.push(RawNote {
                                    t_on: start_ms,
                                    t_off: start_ms + dur_ms,
                                    midi,
                                    hand,
                                    vel: if hand == 0 { 60 } else { 40 },
                                    measure: m_num,
                                    lyric,
                                });
                            }
                        }
                    }

                    if !is_chord {
                        last_note_start_ms = start_ms;
                        cursor_ms = start_ms + dur_ms;
                        if cursor_ms > max_measure_ms {
                            max_measure_ms = cursor_ms;
                        }
                    }
                }
            }
            cur_ms = max_measure_ms;
        }
    }

    let lyrics_map: HashMap<String, String> = measure_lyrics
        .into_iter()
        .map(|(m, words)| (m.to_string(), words.join(" ")))
        .collect();

    Ok(RawScore {
        title,
        bpm,
        time_sig: ts,
        measure_chords,
        measure_lyrics: lyrics_map,
        notes: raw_notes,
    })
}

pub fn import_score_file(
    source_path: &Path,
    user_songs_dir: &Path,
) -> Result<(SongCatalogItem, Vec<SongData>), String> {
    let ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let raw = match ext.as_str() {
        "eop" => parse_eop(source_path)?,
        "mid" | "midi" => parse_midi(source_path)?,
        "musicxml" | "xml" => parse_musicxml(source_path)?,
        _ => return Err(format!("Unsupported format: .{}", ext)),
    };

    if raw.notes.is_empty() {
        return Err("No playable notes found in file".to_string());
    }

    fs::create_dir_all(user_songs_dir).map_err(|e| e.to_string())?;
    let slug = slugify(&raw.title);
    let mut variants = Vec::new();
    let mut songs = Vec::new();

    for layout in [LayoutMode::Tkl, LayoutMode::Full] {
        for mode in [PlayMode::Full, PlayMode::Accomp] {
            let song = build_song_variant(&raw, &slug, layout, mode);
            let layout_str = match layout {
                LayoutMode::Tkl => "tkl",
                LayoutMode::Full => "full",
            };
            let mode_str = match mode {
                PlayMode::Full => "full",
                PlayMode::Accomp => "accomp",
            };
            let fname = format!("{}_{}_{}.json", slug, layout_str, mode_str);
            let out_path = user_songs_dir.join(&fname);
            let json = serde_json::to_string(&song).map_err(|e| e.to_string())?;
            fs::write(out_path, json).map_err(|e| e.to_string())?;
            variants.push(SongVariant {
                layout,
                mode,
                file: format!("user/{}", fname),
                note_count: song.notes.len(),
            });
            songs.push(song);
        }
    }

    let catalog_item = SongCatalogItem {
        slug: slug.clone(),
        title: raw.title,
        is_custom: true,
        variants,
    };

    // Update user_catalog.json
    let cat_path = user_songs_dir.join("user_catalog.json");
    let mut user_cat: Vec<SongCatalogItem> = fs::read_to_string(&cat_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    user_cat.retain(|c| c.slug != slug);
    user_cat.push(catalog_item.clone());
    if let Ok(cat_json) = serde_json::to_string_pretty(&user_cat) {
        let _ = fs::write(cat_path, cat_json);
    }

    Ok((catalog_item, songs))
}

pub fn delete_user_song(slug: &str, user_songs_dir: &Path) -> Result<(), String> {
    let cat_path = user_songs_dir.join("user_catalog.json");
    let mut user_cat: Vec<SongCatalogItem> = fs::read_to_string(&cat_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let prev_len = user_cat.len();
    user_cat.retain(|c| c.slug != slug);
    if user_cat.len() == prev_len {
        return Err("Bài hát mặc định không thể xóa".to_string());
    }

    for layout in ["tkl", "full"] {
        for mode in ["full", "accomp"] {
            let p = user_songs_dir.join(format!("{}_{}_{}.json", slug, layout, mode));
            let _ = fs::remove_file(p);
        }
    }

    let cat_json = serde_json::to_string_pretty(&user_cat).map_err(|e| e.to_string())?;
    fs::write(cat_path, cat_json).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::import_score_file;
    use std::path::Path;

    #[test]
    fn imports_musicxml_midi_and_eop_if_present() {
        let tmp = std::env::temp_dir().join("ming_piano_import_test");
        let _ = std::fs::remove_dir_all(&tmp);

        let xml_path = Path::new(r"e:\eop\congidephon.musicxml");
        if xml_path.is_file() {
            let (cat, songs) = import_score_file(xml_path, &tmp).expect("MusicXML import failed");
            assert_eq!(songs.len(), 4);
            assert!(!songs[0].notes.is_empty());
            assert_eq!(cat.variants.len(), 4);
        }

        let mid_path = Path::new(r"e:\eop\D B_o Thi Tit H_m Nay M_a - Grey D  quynhon20.mid");
        if mid_path.is_file() {
            let (_, songs) = import_score_file(mid_path, &tmp).expect("MIDI import failed");
            assert_eq!(songs.len(), 4);
            assert!(!songs[0].notes.is_empty());
        }

        let eop_path = Path::new(r"e:\eop\OpenPiano\Dont-Panic-Cun-Kou-Wu-Lao-Er.eop");
        if eop_path.is_file() {
            let (_, songs) = import_score_file(eop_path, &tmp).expect("EOP import failed");
            assert_eq!(songs.len(), 4);
            assert!(!songs[0].notes.is_empty());
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
