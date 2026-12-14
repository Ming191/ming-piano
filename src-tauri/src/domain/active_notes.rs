use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Token {
    Playback(usize),
    Key { code: String, physical: bool },
    Pointer(i32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    On(u8, u8),
    Off(u8),
    Sustain(bool),
    RePedal,
    Volume(f32),
}

/// One token per occurrence/gesture. A second owner retriggers; only the last release
/// ends a pitch, independently of the synth's sustain pedal.
#[derive(Default)]
pub struct ActiveNotes {
    held: BTreeMap<Token, (u8, u8)>,
    effects: Vec<Effect>,
}

impl ActiveNotes {
    pub fn press(&mut self, token: Token, pitch: u8, velocity: u8) -> bool {
        if let std::collections::btree_map::Entry::Vacant(slot) = self.held.entry(token) {
            slot.insert((pitch, velocity));
            self.push(Effect::On(pitch, velocity));
            return true;
        }
        false
    }

    pub fn release(&mut self, token: &Token) -> bool {
        let Some((pitch, _)) = self.held.remove(token) else {
            return false;
        };
        if !self.held.values().any(|&(p, _)| p == pitch) {
            self.push(Effect::Off(pitch));
        }
        true
    }

    pub fn clear_where(&mut self, mut matches: impl FnMut(&Token) -> bool) -> bool {
        let tokens: Vec<_> = self.held.keys().filter(|t| matches(t)).cloned().collect();
        for token in &tokens {
            self.release(token);
        }
        !tokens.is_empty()
    }

    pub fn held(&self) -> impl Iterator<Item = (&Token, u8)> {
        self.held.iter().map(|(token, &(pitch, _))| (token, pitch))
    }

    pub fn pitch(&self, token: &Token) -> Option<u8> {
        self.held.get(token).map(|&(pitch, _)| pitch)
    }

    pub fn push(&mut self, effect: Effect) {
        self.effects.push(effect);
    }

    pub fn drain(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    pub fn replay(&self) -> Vec<Effect> {
        let mut by_pitch = BTreeMap::new();
        for &(pitch, velocity) in self.held.values() {
            by_pitch.insert(pitch, velocity);
        }
        by_pitch
            .into_iter()
            .map(|(p, v)| Effect::On(p, v))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_and_cross_source_release_are_idempotent() {
        let mut n = ActiveNotes::default();
        let key = Token::Key {
            code: "Digit5".into(),
            physical: true,
        };
        let pointer = Token::Pointer(3);
        let auto = Token::Playback(42);
        assert!(n.press(key.clone(), 79, 40));
        assert!(!n.press(key.clone(), 91, 60));
        assert!(n.press(pointer.clone(), 79, 60));
        assert!(n.press(auto.clone(), 79, 60));
        assert!(n.release(&key));
        assert!(!n.release(&key));
        n.clear_where(|token| matches!(token, Token::Playback(_)));
        assert_eq!(
            n.drain(),
            [Effect::On(79, 40), Effect::On(79, 60), Effect::On(79, 60)]
        );
        assert!(n.release(&pointer));
        assert_eq!(n.drain(), [Effect::Off(79)]);
    }
}
