use super::{RawNote, RawScore, ScoreParser};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub struct EopParser;

impl ScoreParser for EopParser {
    fn parse(&self, path: &Path) -> Result<RawScore, String> {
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

        let mut sc_to_midi: HashMap<u32, (u8, u8)> = HashMap::new();
        let kmf_start = tab_off + 4 + 28;
        let kmf_end = tab_off + tab_len;
        let mut pos = kmf_start;
        while pos + 52 <= kmf_end {
            let sc = u32::from_le_bytes([
                plain[pos + 4],
                plain[pos + 5],
                plain[pos + 6],
                plain[pos + 7],
            ]) & 0xFFFF;
            let hand_flag = u32::from_le_bytes([
                plain[pos + 8],
                plain[pos + 9],
                plain[pos + 10],
                plain[pos + 11],
            ]);
            let func_id = plain[pos + 33];
            let midi = plain[pos + 34];
            if func_id == 0 && (21..=108).contains(&midi) {
                let hand = if hand_flag == 1 { 1 } else { 0 };
                sc_to_midi.insert(sc, (midi, hand));
            }
            pos += 52;
        }

        let mut active: HashMap<u32, (f64, u8)> = HashMap::new();
        let mut raw_notes: Vec<RawNote> = Vec::new();
        let ms_per_measure = (60_000.0 / bpm) * (ts_num as f64) * (4.0 / ts_den as f64);

        let mut ep = ev_off;
        while ep + 16 <= ev_off + ev_len {
            let t_ms = f64::from_le_bytes([
                plain[ep],
                plain[ep + 1],
                plain[ep + 2],
                plain[ep + 3],
                plain[ep + 4],
                plain[ep + 5],
                plain[ep + 6],
                plain[ep + 7],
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
                        let measure =
                            ((t_on - 2000.0).max(0.0) / ms_per_measure).floor() as u32 + 1;
                        raw_notes.push(RawNote {
                            t_on,
                            t_off: t_ms.max(t_on + 40.0),
                            tied_from_previous: false,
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
}
