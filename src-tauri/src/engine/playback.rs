use crate::audio::AudioRouter;
use crate::types::{AutoMidiNote, HandRole, SongData};

#[derive(Clone)]
pub struct ActiveAutoNote {
    pub midi_transposed: u8,
    pub hand: u8,
    pub web_code: String,
    pub t_off: f64,
}

pub fn clamp_midi(midi: u8, transpose: i32) -> u8 {
    (midi as i32 + transpose).clamp(21, 108) as u8
}

/// Unified EveryonePiano velocity: 40 for LH accompaniment, 60 for RH melody.
pub fn velocity_for_hand(hand: HandRole) -> u8 {
    match hand {
        HandRole::Lh => 40,
        HandRole::Rh | HandRole::Both | HandRole::Unused => 60,
    }
}

pub fn hand_role_from_u8(hand: u8) -> HandRole {
    if hand == 1 {
        HandRole::Lh
    } else {
        HandRole::Rh
    }
}

pub struct PlaybackController {
    pub is_playing: bool,
    pub current_ms: f64,
    pub total_duration_ms: f64,
    pub next_idx: usize,
    pub last_measure: u32,
    pub active_auto: Vec<ActiveAutoNote>,
}

impl Default for PlaybackController {
    fn default() -> Self {
        Self {
            is_playing: false,
            current_ms: 0.0,
            total_duration_ms: 0.0,
            next_idx: 0,
            last_measure: 1,
            active_auto: Vec::new(),
        }
    }
}

impl PlaybackController {
    pub fn reset_for_song(&mut self, song: Option<&SongData>, audio: &AudioRouter) {
        self.stop_and_release(audio);
        self.current_ms = 0.0;
        self.next_idx = 0;
        if let Some(s) = song {
            self.total_duration_ms = s.notes.iter().map(|n| n.t_off).fold(0.0_f64, f64::max);
            self.last_measure = s.notes.first().map(|n| n.measure).unwrap_or(1);
        } else {
            self.total_duration_ms = 0.0;
            self.last_measure = 1;
        }
    }

    pub fn stop_and_release(&mut self, audio: &AudioRouter) {
        self.is_playing = false;
        for n in self.active_auto.drain(..) {
            audio.note_off(n.midi_transposed);
        }
    }

    pub fn seek(&mut self, ms: f64, song: Option<&SongData>, audio: &AudioRouter) {
        let clamped = ms.clamp(0.0, self.total_duration_ms.max(0.0));
        for n in self.active_auto.drain(..) {
            audio.note_off(n.midi_transposed);
        }
        self.current_ms = clamped;
        if let Some(s) = song {
            let mut idx = 0;
            while idx < s.notes.len() && s.notes[idx].t_on < clamped {
                idx += 1;
            }
            self.next_idx = idx;
            self.last_measure = s
                .notes
                .get(idx)
                .or_else(|| s.notes.last())
                .map(|n| n.measure)
                .unwrap_or(1);
        } else {
            self.next_idx = 0;
        }
    }

    pub fn advance(
        &mut self,
        dt_ms: f64,
        speed: f64,
        transpose: i32,
        auto_sustain: bool,
        space_sustain: bool,
        song: Option<&SongData>,
        audio: &AudioRouter,
    ) -> bool {
        if !self.is_playing {
            return false;
        }
        self.current_ms += dt_ms * speed;
        let cur_ms = self.current_ms;
        let mut changed = false;

        let mut expired = Vec::new();
        self.active_auto.retain(|n| {
            if cur_ms >= n.t_off {
                expired.push(n.midi_transposed);
                false
            } else {
                true
            }
        });
        for m in expired {
            audio.note_off(m);
            changed = true;
        }

        if let Some(s) = song {
            while self.next_idx < s.notes.len() {
                let note = &s.notes[self.next_idx];
                if note.t_on > cur_ms {
                    break;
                }
                let midi_t = clamp_midi(note.midi, transpose);
                let vel = velocity_for_hand(hand_role_from_u8(note.hand));
                if note.measure != self.last_measure {
                    self.last_measure = note.measure;
                    if auto_sustain {
                        audio.re_pedal();
                    }
                    changed = true;
                }
                self.next_idx += 1;
                if note.tied_from_previous
                    && (cur_ms >= note.t_off
                        || self.active_auto.iter().any(|active| {
                            active.midi_transposed == midi_t
                                && active.hand == note.hand
                                && active.t_off == note.t_off
                        }))
                {
                    continue;
                }
                audio.note_on(midi_t, vel);
                self.active_auto.push(ActiveAutoNote {
                    midi_transposed: midi_t,
                    hand: note.hand,
                    web_code: note.web_code.clone(),
                    t_off: note.t_off,
                });
                changed = true;
            }
        }

        if cur_ms >= self.total_duration_ms && self.total_duration_ms > 0.0 {
            self.stop_and_release(audio);
            self.current_ms = 0.0;
            self.next_idx = 0;
            if !auto_sustain && !space_sustain {
                audio.set_sustain(false);
            }
            changed = true;
        }

        changed
    }

    pub fn current_measure(&self, song: Option<&SongData>) -> u32 {
        song.and_then(|s| {
            let mut m = s.notes.first().map(|n| n.measure).unwrap_or(1);
            for n in &s.notes {
                if n.t_on <= self.current_ms + 40.0 {
                    m = n.measure;
                } else {
                    break;
                }
            }
            Some(m)
        })
        .unwrap_or(1)
    }

    pub fn auto_codes(&self) -> Vec<String> {
        self.active_auto
            .iter()
            .map(|n| n.web_code.clone())
            .collect()
    }

    pub fn auto_midis(&self) -> Vec<AutoMidiNote> {
        self.active_auto
            .iter()
            .map(|n| AutoMidiNote {
                midi: n.midi_transposed,
                hand: n.hand,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tie_continues_one_voice_and_can_start_at_a_seek_boundary() {
        let song: SongData = serde_json::from_value(serde_json::json!({
            "id": "tie", "title": "Tie", "bpm": 120, "timeSig": [4, 4],
            "layout": "tkl", "mode": "full", "measureChords": {}, "measureLyrics": {}, "keymap": {},
            "notes": [
                {"tOn": 0, "tOff": 1000, "midi": 60, "noteName": "C4", "hand": 0,
                 "vel": 60, "scancode": 30, "webCode": "KeyA", "keyLabel": "A", "measure": 1, "lyric": ""},
                {"tOn": 500, "tOff": 1000, "midi": 60, "noteName": "C4", "hand": 0,
                 "vel": 60, "scancode": 30, "webCode": "KeyA", "keyLabel": "A", "measure": 2, "lyric": "",
                 "tiedFromPrevious": true}
            ]
        })).unwrap();
        let audio = AudioRouter::new(None, 0.0);
        let mut playback = PlaybackController::default();
        playback.reset_for_song(Some(&song), &audio);
        playback.is_playing = true;
        playback.advance(0.0, 1.0, 0, false, false, Some(&song), &audio);
        playback.advance(500.0, 1.0, 0, false, false, Some(&song), &audio);
        assert_eq!(playback.active_auto.len(), 1);
        assert_eq!(playback.current_measure(Some(&song)), 2);

        playback.seek(500.0, Some(&song), &audio);
        playback.advance(0.0, 1.0, 0, false, false, Some(&song), &audio);
        assert_eq!(playback.active_auto.len(), 1);
        assert_eq!(playback.active_auto[0].t_off, 1000.0);
    }
}
