use super::{RawNote, RawScore, ScoreParser};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

pub struct MusicXmlParser;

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

impl ScoreParser for MusicXmlParser {
    fn parse(&self, path: &Path) -> Result<RawScore, String> {
        let xml_text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        // roxmltree skips external DTDs; keep DTDs that declare entities disabled.
        let options = roxmltree::ParsingOptions {
            allow_dtd: !xml_text.contains("<!ENTITY"),
            ..Default::default()
        };
        let doc = roxmltree::Document::parse_with_options(&xml_text, options)
            .map_err(|e| format!("Invalid XML: {}", e))?;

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

        let mut ts = [4_u32, 4_u32];
        let mut tempos = vec![(0.0_f64, 120.0_f64)];
        let mut raw_notes: Vec<RawNote> = Vec::new();
        let mut measure_chords: HashMap<String, Vec<String>> = HashMap::new();
        let mut measure_lyrics: BTreeMap<u32, Vec<String>> = BTreeMap::new();

        let parts: Vec<_> = doc
            .root_element()
            .children()
            .filter(|n| n.has_tag_name("part"))
            .collect();
        let two_single_staff_parts = parts.len() == 2
            && parts.iter().all(|part| {
                !part.descendants().any(|n| {
                    (n.has_tag_name("staff") || n.has_tag_name("staves"))
                        && n.text()
                            .and_then(|s| s.trim().parse::<u32>().ok())
                            .unwrap_or(1)
                            > 1
                })
            });
        for (part_index, part) in parts.iter().enumerate() {
            let mut divisions = 1.0_f64;
            let mut measure_start = 0.0_f64;
            let mut ties: HashMap<(_, _, _), Vec<usize>> = HashMap::new();
            for measure in part.children().filter(|n| n.has_tag_name("measure")) {
                let m_num: u32 = measure
                    .attribute("number")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);

                let mut cursor = measure_start;
                let mut last_note_start = measure_start;
                let mut measure_end = measure_start;

                for child in measure.children() {
                    if child.has_tag_name("attributes") {
                        for attr in child.children() {
                            if attr.has_tag_name("divisions") {
                                if let Some(d) =
                                    attr.text().and_then(|s| s.trim().parse::<f64>().ok())
                                {
                                    divisions = d.max(1.0);
                                }
                            } else if attr.has_tag_name("time") {
                                let beats = attr
                                    .children()
                                    .find(|c| c.has_tag_name("beats"))
                                    .and_then(|c| c.text())
                                    .and_then(|s| s.trim().parse::<u32>().ok());
                                let beat_type = attr
                                    .children()
                                    .find(|c| c.has_tag_name("beat-type"))
                                    .and_then(|c| c.text())
                                    .and_then(|s| s.trim().parse::<u32>().ok());
                                if let (Some(b), Some(bt)) = (beats, beat_type) {
                                    ts = [b, bt];
                                }
                            }
                        }
                    } else if child.has_tag_name("direction") {
                        for d in child.descendants() {
                            if d.has_tag_name("sound") {
                                if let Some(t) =
                                    d.attribute("tempo").and_then(|s| s.parse::<f64>().ok())
                                {
                                    if t.is_finite() && t > 10.0 {
                                        let offset = child
                                            .children()
                                            .find(|n| n.has_tag_name("offset"))
                                            .and_then(|n| n.text())
                                            .and_then(|s| s.trim().parse::<f64>().ok())
                                            .filter(|n| n.is_finite())
                                            .unwrap_or(0.0);
                                        tempos.push(((cursor + offset / divisions).max(0.0), t));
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
                        let dur = child
                            .children()
                            .find(|c| c.has_tag_name("duration"))
                            .and_then(|c| c.text())
                            .and_then(|s| s.trim().parse::<f64>().ok())
                            .unwrap_or(0.0);
                        cursor = (cursor - dur / divisions).max(measure_start);
                    } else if child.has_tag_name("forward") {
                        let dur = child
                            .children()
                            .find(|c| c.has_tag_name("duration"))
                            .and_then(|c| c.text())
                            .and_then(|s| s.trim().parse::<f64>().ok())
                            .unwrap_or(0.0);
                        cursor += dur / divisions;
                        measure_end = measure_end.max(cursor);
                    } else if child.has_tag_name("note") {
                        // Grace ornaments have no metrical duration. Do not move the
                        // main voice cursor or make a following chord anchor to one.
                        if child.children().any(|n| n.has_tag_name("grace")) {
                            continue;
                        }
                        let is_chord = child.children().any(|c| c.has_tag_name("chord"));
                        let is_rest = child.children().any(|c| c.has_tag_name("rest"));
                        let dur = child
                            .children()
                            .find(|c| c.has_tag_name("duration"))
                            .and_then(|c| c.text())
                            .and_then(|s| s.trim().parse::<f64>().ok())
                            .unwrap_or(divisions);
                        let start = if is_chord { last_note_start } else { cursor };
                        let end = start + (dur / divisions).max(0.0);
                        let staff: u32 = child
                            .children()
                            .find(|c| c.has_tag_name("staff"))
                            .and_then(|c| c.text())
                            .and_then(|s| s.trim().parse().ok())
                            .unwrap_or(1);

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
                            if let Some(pitch) = child.children().find(|c| c.has_tag_name("pitch"))
                            {
                                let step = pitch
                                    .children()
                                    .find(|c| c.has_tag_name("step"))
                                    .and_then(|c| c.text())
                                    .unwrap_or("C")
                                    .trim();
                                let alter = pitch
                                    .children()
                                    .find(|c| c.has_tag_name("alter"))
                                    .and_then(|c| c.text())
                                    .and_then(|s| s.trim().parse::<i32>().ok())
                                    .unwrap_or(0);
                                let octave = pitch
                                    .children()
                                    .find(|c| c.has_tag_name("octave"))
                                    .and_then(|c| c.text())
                                    .and_then(|s| s.trim().parse::<i32>().ok())
                                    .unwrap_or(4);
                                if let Some(midi) = pitch_to_midi(step, alter, octave) {
                                    // shortcut: two single-staff parts use score order for hands; use instrument metadata when more mappings are needed.
                                    let hand = if staff >= 2
                                        || (two_single_staff_parts && part_index == 1)
                                    {
                                        1
                                    } else {
                                        0
                                    };
                                    let voice = child
                                        .children()
                                        .find(|c| c.has_tag_name("voice"))
                                        .and_then(|c| c.text())
                                        .unwrap_or("1");
                                    let tie_key = (voice, staff, midi);
                                    let has_tie = |kind| {
                                        child.children().any(|c| {
                                            c.has_tag_name("tie")
                                                && c.attribute("type") == Some(kind)
                                        })
                                    };
                                    let mut chain = ties
                                        .remove(&tie_key)
                                        .filter(|indices| {
                                            has_tie("stop")
                                                && indices.last().is_some_and(|&i| {
                                                    (raw_notes[i].t_off - start).abs() < 1e-7
                                                })
                                        })
                                        .unwrap_or_default();
                                    let tied_from_previous = !chain.is_empty();
                                    if has_tie("start") {
                                        chain.push(raw_notes.len());
                                        ties.insert(tie_key, chain);
                                    } else {
                                        for i in chain {
                                            raw_notes[i].t_off = end;
                                        }
                                    }
                                    raw_notes.push(RawNote {
                                        t_on: start,
                                        t_off: end,
                                        tied_from_previous,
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
                            last_note_start = start;
                            cursor = end;
                        }
                        measure_end = measure_end.max(end);
                    }
                }
                measure_start = measure_end;
            }
        }

        tempos.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut elapsed = 2000.0;
        let mut timeline = vec![(0.0, elapsed, 120.0)];
        for (beat, bpm) in tempos.into_iter().skip(1) {
            let (prev_beat, _, prev_bpm) = timeline[timeline.len() - 1];
            elapsed += (beat - prev_beat) * 60_000.0 / prev_bpm;
            timeline.push((beat, elapsed, bpm));
        }
        let to_ms = |beat: f64| {
            let idx = timeline.partition_point(|&(start, _, _)| start <= beat);
            let (start, ms, bpm) = timeline[idx.saturating_sub(1)];
            ms + (beat - start) * 60_000.0 / bpm
        };
        for note in &mut raw_notes {
            note.t_on = to_ms(note.t_on);
            note.t_off = to_ms(note.t_off).max(note.t_on + 40.0);
        }
        let bpm = timeline[timeline.len() - 1].2;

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
}
