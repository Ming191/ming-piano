use super::{RawNote, RawScore, ScoreParser};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub struct MidiParser;

impl ScoreParser for MidiParser {
    fn parse(&self, path: &Path) -> Result<RawScore, String> {
        let data = fs::read(path).map_err(|e| e.to_string())?;
        let smf = Smf::parse(&data).map_err(|e| format!("Invalid MIDI: {:?}", e))?;
        let ppq = match smf.header.timing {
            Timing::Metrical(t) => t.as_int() as f64,
            Timing::Timecode(fps, sub) => (fps.as_f32() * sub as f32) as f64,
        }
        .max(1.0);

        let mut tempo_us: f64 = 500_000.0;
        let mut first_tempo_found = false;
        let mut signatures = vec![(0, [4_u32, 4_u32])];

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
                        MetaMessage::TimeSignature(n, d, _, _) => {
                            if let Some(denominator) = 1_u32.checked_shl(d.into()).filter(|_| n > 0)
                            {
                                signatures.push((tick, [n.into(), denominator]));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        tempos.sort_by_key(|x| x.0);

        let tick_to_ms = |target_tick: u64| -> f64 {
            if let Timing::Timecode(..) = smf.header.timing {
                return 2000.0 + target_tick as f64 * 1000.0 / ppq;
            }
            let mut ms = 2000.0;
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
        signatures.sort_by_key(|&(tick, _)| tick);
        let ts = signatures[signatures.partition_point(|&(tick, _)| tick == 0) - 1].1;
        let ticks_per_measure = |[n, d]: [u32; 2]| ppq * f64::from(n) * 4.0 / f64::from(d);
        let mut meters = vec![(0, 1_u32, ticks_per_measure(ts))];
        let mut previous_signature = ts;
        for (tick, signature) in signatures.into_iter().filter(|&(tick, _)| tick != 0) {
            if signature == previous_signature {
                continue;
            }
            let (start, measure, length) = *meters.last().unwrap();
            let elapsed = ((tick - start) as f64 / length).ceil() as u32;
            meters.push((
                tick,
                measure.saturating_add(elapsed),
                ticks_per_measure(signature),
            ));
            previous_signature = signature;
        }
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
                        continue;
                    }
                    match message {
                        MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                            open.insert((ch, key.as_int()), (tick, vel.as_int()));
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
                                let measure = if let Timing::Timecode(..) = smf.header.timing {
                                    // shortcut: timecode measures use the first tempo; integrate tempo changes when measure maps are supported.
                                    ((t_on - 2000.0)
                                        / (tempo_us / 1000.0 * ts[0] as f64 * 4.0
                                            / ts[1].max(1) as f64))
                                        .floor() as u32
                                        + 1
                                } else {
                                    let i = meters
                                        .partition_point(|&(start, _, _)| start <= start_tick);
                                    let (start, first_measure, length) = meters[i - 1];
                                    first_measure.saturating_add(
                                        ((start_tick - start) as f64 / length).floor() as u32,
                                    )
                                };
                                raw_notes.push(RawNote {
                                    t_on,
                                    t_off,
                                    tied_from_previous: false,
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
}
