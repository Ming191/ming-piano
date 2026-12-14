#[derive(Clone, Debug)]
struct SynthVoice {
    midi: u8,
    phase: f32,
    freq: f32,
    amp: f32,
    env: f32,
    decay_rate: f32,
    released: bool,
    sustained: bool,
    age_samples: u32,
}

pub struct BuiltinPianoSynth {
    sample_rate: f32,
    voices: Vec<SynthVoice>,
    sustain: bool,
    volume: f32,
}

impl BuiltinPianoSynth {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            voices: Vec::with_capacity(64),
            sustain: false,
            volume: 0.85,
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn voice_count(&self) -> usize {
        self.voices.len()
    }

    pub fn first_voice_state(&self) -> Option<(bool, bool)> {
        self.voices.first().map(|v| (v.sustained, v.released))
    }

    pub fn note_on(&mut self, midi: u8, vel: u8) {
        for v in &mut self.voices {
            if v.midi == midi && !v.released {
                v.released = true;
                v.sustained = false;
            }
        }
        if self.voices.len() >= 64 {
            if let Some(pos) = self.voices.iter().position(|v| v.released) {
                self.voices.remove(pos);
            } else {
                self.voices.remove(0);
            }
        }
        let freq = 440.0 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0);
        let vel_norm = (vel as f32 / 127.0).clamp(0.08, 1.0);
        let decay_sec = (4.2 - (midi as f32 - 21.0) * 0.032).clamp(0.85, 4.5);
        let decay_rate = (-1.0 / (decay_sec * self.sample_rate)).exp();

        self.voices.push(SynthVoice {
            midi,
            phase: 0.0,
            freq,
            amp: vel_norm * 0.28,
            env: 1.0,
            decay_rate,
            released: false,
            sustained: false,
            age_samples: 0,
        });
    }

    pub fn note_off(&mut self, midi: u8) {
        for v in &mut self.voices {
            if v.midi == midi && !v.released {
                if self.sustain {
                    v.sustained = true;
                } else {
                    v.released = true;
                }
            }
        }
    }

    pub fn set_sustain(&mut self, on: bool) {
        self.sustain = on;
        if !on {
            for v in &mut self.voices {
                if v.sustained {
                    v.sustained = false;
                    v.released = true;
                }
            }
        }
    }

    pub fn panic(&mut self) {
        self.voices.clear();
        self.sustain = false;
    }

    pub fn render_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        left.fill(0.0);
        right.fill(0.0);
        let sr = self.sample_rate;
        let attack_samples = (0.003 * sr).max(1.0);
        let release_mul = (-1.0 / (0.09 * sr)).exp();

        for v in &mut self.voices {
            let phase_inc = std::f32::consts::TAU * v.freq / sr;
            let pan = ((v.midi as f32 - 21.0) / 87.0).clamp(0.15, 0.85);
            let l_gain = (1.0 - pan * 0.4) * self.volume;
            let r_gain = (0.6 + pan * 0.4) * self.volume;

            for i in 0..left.len() {
                v.age_samples = v.age_samples.saturating_add(1);
                let attack = if (v.age_samples as f32) < attack_samples {
                    v.age_samples as f32 / attack_samples
                } else {
                    1.0
                };
                if v.released {
                    v.env *= release_mul;
                } else {
                    v.env *= v.decay_rate;
                }

                let bright = v.env * v.env;
                let p = v.phase;
                let s = p.sin()
                    + 0.42 * (2.0 * p).sin() * (0.4 + 0.6 * bright)
                    + 0.16 * (3.0 * p).sin() * bright
                    + 0.06 * (4.0 * p).sin() * bright;

                let sample = s * v.amp * v.env * attack * 0.65;
                left[i] += sample * l_gain;
                right[i] += sample * r_gain;

                v.phase += phase_inc;
                if v.phase > std::f32::consts::TAU {
                    v.phase -= std::f32::consts::TAU;
                }
            }
        }

        self.voices.retain(|v| v.env > 0.0008);

        for i in 0..left.len() {
            left[i] = left[i].tanh();
            right[i] = right[i].tanh();
        }
    }
}
