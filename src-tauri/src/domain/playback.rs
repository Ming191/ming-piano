use super::{
    active_notes::{ActiveNotes, Effect, Token},
    keymap::transpose_pitch,
    score::{duration, millis, Score},
};
use crate::types::SongData;
use std::time::Duration;

#[derive(Default)]
pub struct PlaybackSession {
    score: Option<Score>,
    playing: bool,
    position: Duration,
    next: usize,
    last_measure: u32,
}

impl PlaybackSession {
    pub fn song(&self) -> Option<&SongData> {
        self.score.as_ref().map(|s| s.song.as_ref())
    }
    pub fn shared_song(&self) -> Option<std::sync::Arc<SongData>> {
        self.score.as_ref().map(|s| s.song.clone())
    }
    pub fn is_playing(&self) -> bool {
        self.playing
    }
    pub fn position(&self) -> f64 {
        millis(self.position)
    }
    pub fn length(&self) -> Duration {
        self.score.as_ref().map_or(Duration::ZERO, Score::length)
    }
    pub fn measure(&self) -> u32 {
        self.score
            .as_ref()
            .map_or(1, |s| s.measure_at(self.position() + 40.0))
    }
    pub fn select(&mut self, score: Option<Score>, notes: &mut ActiveNotes) {
        self.score = score;
        self.stop(notes);
    }

    pub fn toggle(&mut self, notes: &mut ActiveNotes) -> Result<(), &'static str> {
        if self.length().is_zero() {
            return Err("NoSong");
        }
        if self.playing {
            self.playing = false;
            self.rewind_held(notes);
        } else {
            if self.position >= self.length() {
                self.stop(notes);
            }
            self.playing = true;
        }
        Ok(())
    }

    pub fn stop(&mut self, notes: &mut ActiveNotes) {
        self.playing = false;
        self.seek(0.0, notes);
    }

    pub fn seek(&mut self, ms: f64, notes: &mut ActiveNotes) {
        self.position = duration(ms).min(self.length());
        self.rewind_held(notes);
    }

    pub fn rewind_held(&mut self, notes: &mut ActiveNotes) {
        notes.clear_where(|t| matches!(t, Token::Playback(_)));
        let at = self.position();
        self.next = self.score.as_ref().map_or(0, |s| s.first_candidate(at));
        self.last_measure = self.score.as_ref().map_or(1, |s| s.measure_at(at));
    }

    /// Expirations precede starts at the same timestamp; simultaneous starts keep
    /// score order. Late ticks never synthesize notes which have already ended.
    pub fn advance(
        &mut self,
        elapsed: Duration,
        speed: f64,
        transpose: i32,
        auto_pedal: bool,
        notes: &mut ActiveNotes,
    ) -> bool {
        if !self.playing {
            return false;
        }
        let previous = self.position();
        self.position = self.position.saturating_add(elapsed.mul_f64(speed));
        if self.position >= self.length() {
            self.stop(notes);
            return true;
        }
        let now = self.position();
        let score = &self
            .score
            .as_ref()
            .expect("playing requires a score")
            .song
            .notes;
        let mut changed =
            notes.clear_where(|token| matches!(token,Token::Playback(i) if score[*i].t_off<=now));
        while let Some(n) = score.get(self.next) {
            if n.t_on > now {
                break;
            }
            let index = self.next;
            self.next += 1;
            if n.measure != self.last_measure && n.t_on >= previous {
                self.last_measure = n.measure;
                if auto_pedal {
                    notes.push(Effect::RePedal);
                }
                changed = true;
            }
            if n.t_off <= now {
                continue;
            }
            let pitch = transpose_pitch(n.midi, transpose);
            if n.tied_from_previous
                && notes.held().any(|(token, held_pitch)| {
                    let Token::Playback(i) = token else {
                        return false;
                    };
                    let active = &score[*i];
                    held_pitch == pitch
                        && active.midi == n.midi
                        && active.hand == n.hand
                        && active.t_off == n.t_off
                })
            {
                continue;
            }
            notes.press(
                Token::Playback(index),
                pitch,
                if n.hand == 1 { 40 } else { 60 },
            );
            changed = true;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_song_rejects_play() {
        let mut session = PlaybackSession::default();
        assert_eq!(session.toggle(&mut ActiveNotes::default()), Err("NoSong"));
        assert!(!session.is_playing());
    }

    #[test]
    fn bundled_e5_does_not_release_until_23250() {
        let song: SongData =
            serde_json::from_str(include_str!("../../../public/data/test_full_full.json")).unwrap();
        let mut session = PlaybackSession::default();
        let mut notes = ActiveNotes::default();
        session.select(Some(Score::new(song)), &mut notes);
        session.toggle(&mut notes).unwrap();
        session.advance(duration(22625.0), 1.0, 0, false, &mut notes);
        assert_eq!(
            notes
                .drain()
                .iter()
                .filter(|effect| matches!(effect, Effect::On(76, _)))
                .count(),
            2
        );
        session.advance(duration(208.3), 1.0, 0, false, &mut notes);
        assert!(!notes.drain().contains(&Effect::Off(76)));
        session.advance(duration(416.7), 1.0, 0, false, &mut notes);
        assert!(notes.drain().contains(&Effect::Off(76)));
    }

    #[test]
    fn late_tick_skips_expired_and_stop_preserves_user_note() {
        let mut song: SongData =
            serde_json::from_str(include_str!("../../../public/data/test_full_full.json")).unwrap();
        song.notes.truncate(2);
        song.notes[0].t_on = 0.0;
        song.notes[0].t_off = 50.0;
        song.notes[1].t_on = 50.0;
        song.notes[1].t_off = 200.0;
        song.notes[1].midi = 69;
        let mut session = PlaybackSession::default();
        let mut notes = ActiveNotes::default();
        session.select(Some(Score::new(song)), &mut notes);
        session.toggle(&mut notes).unwrap();
        notes.press(Token::Pointer(2), 69, 60);
        session.advance(duration(100.0), 1.0, 0, false, &mut notes);
        session.stop(&mut notes);
        assert_eq!(notes.drain().len(), 2);
        assert_eq!(notes.pitch(&Token::Pointer(2)), Some(69));
    }

    #[test]
    fn tie_continues_one_voice_and_can_start_at_a_seek_boundary() {
        let song: SongData = serde_json::from_value(serde_json::json!({
            "id": "tie", "title": "Tie", "bpm": 120, "timeSig": [4, 4],
            "layout": "tkl", "mode": "full", "measureChords": {}, "measureLyrics": {}, "keymap": {},
            "notes": [
                {"tOn": 0, "tOff": 1000, "midi": 60, "noteName": "C4", "hand": 0,
                 "vel": 60, "scancode": 30, "webCode": "KeyA", "measure": 1, "lyric": ""},
                {"tOn": 500, "tOff": 1000, "midi": 60, "noteName": "C4", "hand": 0,
                 "vel": 60, "scancode": 30, "webCode": "KeyA", "measure": 2, "lyric": "",
                 "tiedFromPrevious": true}
            ]
        }))
        .unwrap();
        let mut session = PlaybackSession::default();
        let mut notes = ActiveNotes::default();
        session.select(Some(Score::new(song)), &mut notes);
        session.toggle(&mut notes).unwrap();
        session.advance(Duration::ZERO, 1.0, 0, false, &mut notes);
        session.advance(duration(500.0), 1.0, 0, false, &mut notes);
        assert_eq!(notes.drain(), [Effect::On(60, 60)]);
        assert_eq!(session.measure(), 2);
        session.seek(500.0, &mut notes);
        session.advance(Duration::ZERO, 1.0, 0, false, &mut notes);
        assert_eq!(notes.drain(), [Effect::Off(60), Effect::On(60, 60)]);
    }
}
