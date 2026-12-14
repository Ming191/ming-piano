use super::engine::{AppEngine, State};
use crate::{
    domain::{active_notes::Token, score::millis},
    types::*,
};
use std::collections::BTreeSet;

impl State {
    pub(super) fn snapshot(&mut self) -> EngineSnapshot {
        self.seq += 1;
        let mut user_midis = BTreeSet::new();
        let mut user_codes = BTreeSet::new();
        let mut auto_codes = Vec::new();
        let mut auto_midis = Vec::new();
        for (token, pitch) in self.notes.held() {
            match token {
                Token::Playback(index) => {
                    let note = &self
                        .playback
                        .song()
                        .expect("playback requires a score")
                        .notes[*index];
                    auto_codes.push(note.web_code.clone());
                    auto_midis.push(AutoMidiNote {
                        midi: pitch,
                        hand: note.hand,
                    });
                }
                Token::Key { code, .. } => {
                    user_codes.insert(code.clone());
                    user_midis.insert(pitch);
                }
                Token::Pointer(_) => {
                    user_midis.insert(pitch);
                }
            }
        }
        EngineSnapshot {
            seq: self.seq,
            key_trace: None,
            is_playing: self.playback.is_playing(),
            current_ms: self.playback.position(),
            total_duration_ms: millis(self.playback.length()),
            current_measure: self.playback.measure(),
            sustain: self.input.sustain(self.settings.always_sustain),
            audio_backend: self.audio_label.clone(),
            selected_midi_id: self.settings.selected_midi_id.clone(),
            soundfont_path: self.settings.soundfont_path.clone(),
            soundfont_name: self
                .settings
                .soundfont_path
                .as_ref()
                .and_then(|p| std::path::Path::new(p).file_name())
                .map(|n| n.to_string_lossy().into_owned()),
            pianissimo_available: self.has_bridge,
            auto_codes,
            auto_midis,
            user_codes: user_codes.into_iter().collect(),
            user_midis: user_midis.into_iter().collect(),
        }
    }
}

impl AppEngine {
    pub fn get_bootstrap(&self) -> BootstrapPayload {
        let midi_outputs = self.audio.outputs();
        let mut s = self.state.lock().unwrap();
        let settings = s.settings.clone();
        let catalog = s.catalog.clone();
        let song = s.playback.shared_song();
        let snapshot = s.snapshot();
        drop(s);
        BootstrapPayload {
            settings,
            catalog,
            song: song.as_deref().cloned(),
            midi_outputs,
            snapshot,
            audio_error: self.audio_error,
            migration_error: self.migration_error.clone(),
        }
    }
}
