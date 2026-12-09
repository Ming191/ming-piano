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
        let mut cur_ms = 2000.0_f64;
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
}
