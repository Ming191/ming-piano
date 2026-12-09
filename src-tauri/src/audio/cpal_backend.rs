use super::builtin_synth::BuiltinPianoSynth;
use super::SoundBackend;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

enum SynthCmd {
    NoteOn { midi: u8, vel: u8 },
    NoteOff { midi: u8 },
    Sustain(bool),
    RePedal,
    SetVolume(f32),
    Panic,
    LoadSoundFont(Option<PathBuf>),
}

struct SynthEngine {
    sample_rate: u32,
    rustysynth: Option<Synthesizer>,
    builtin: BuiltinPianoSynth,
    volume: f32,
    sustain: bool,
    left_buf: Vec<f32>,
    right_buf: Vec<f32>,
}

impl SynthEngine {
    fn new(sample_rate: u32, initial_sf2: Option<PathBuf>, volume: f32) -> Self {
        let mut engine = Self {
            sample_rate,
            rustysynth: None,
            builtin: BuiltinPianoSynth::new(sample_rate as f32),
            volume,
            sustain: false,
            left_buf: vec![0.0; 2048],
            right_buf: vec![0.0; 2048],
        };
        engine.builtin.set_volume(volume);
        if let Some(path) = initial_sf2 {
            let _ = engine.load_soundfont(&path);
        }
        engine
    }

    fn load_soundfont(&mut self, path: &Path) -> Result<(), String> {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        let sf2 = Arc::new(SoundFont::new(&mut file).map_err(|e| format!("{:?}", e))?);
        let settings = SynthesizerSettings::new(self.sample_rate as i32);
        let mut synth = Synthesizer::new(&sf2, &settings).map_err(|e| format!("{:?}", e))?;
        synth.set_master_volume(self.volume);
        if self.sustain {
            synth.process_midi_message(0, 0xB0, 64, 127);
        }
        self.rustysynth = Some(synth);
        Ok(())
    }

    fn handle_cmd(&mut self, cmd: SynthCmd) {
        match cmd {
            SynthCmd::NoteOn { midi, vel } => {
                if let Some(synth) = &mut self.rustysynth {
                    synth.note_on(0, midi as i32, vel as i32);
                } else {
                    self.builtin.note_on(midi, vel);
                }
            }
            SynthCmd::NoteOff { midi } => {
                if let Some(synth) = &mut self.rustysynth {
                    synth.note_off(0, midi as i32);
                } else {
                    self.builtin.note_off(midi);
                }
            }
            SynthCmd::Sustain(on) => {
                self.sustain = on;
                if let Some(synth) = &mut self.rustysynth {
                    synth.process_midi_message(0, 0xB0, 64, if on { 127 } else { 0 });
                } else {
                    self.builtin.set_sustain(on);
                }
            }
            SynthCmd::RePedal => {
                if let Some(synth) = &mut self.rustysynth {
                    synth.process_midi_message(0, 0xB0, 64, 0);
                    synth.process_midi_message(0, 0xB0, 64, 127);
                } else {
                    self.builtin.set_sustain(false);
                    self.builtin.set_sustain(true);
                }
                self.sustain = true;
            }
            SynthCmd::SetVolume(v) => {
                self.volume = v.clamp(0.0, 1.0);
                self.builtin.set_volume(self.volume);
                if let Some(synth) = &mut self.rustysynth {
                    synth.set_master_volume(self.volume);
                }
            }
            SynthCmd::Panic => {
                self.sustain = false;
                if let Some(synth) = &mut self.rustysynth {
                    synth.note_off_all(false);
                    synth.process_midi_message(0, 0xB0, 64, 0);
                }
                self.builtin.panic();
            }
            SynthCmd::LoadSoundFont(maybe_path) => {
                if let Some(p) = maybe_path {
                    if self.load_soundfont(&p).is_err() {
                        self.rustysynth = None;
                    }
                } else {
                    self.rustysynth = None;
                }
            }
        }
    }

    fn render(&mut self, output: &mut [f32], channels: usize, rx: &Receiver<SynthCmd>) {
        while let Ok(cmd) = rx.try_recv() {
            self.handle_cmd(cmd);
        }

        let frames = output.len() / channels.max(1);
        if frames == 0 {
            return;
        }
        if self.left_buf.len() < frames {
            self.left_buf.resize(frames, 0.0);
            self.right_buf.resize(frames, 0.0);
        }
        let l_slice = &mut self.left_buf[..frames];
        let r_slice = &mut self.right_buf[..frames];

        if let Some(synth) = &mut self.rustysynth {
            synth.render(l_slice, r_slice);
        } else {
            self.builtin.render_stereo(l_slice, r_slice);
        }

        for i in 0..frames {
            let l = l_slice[i];
            let r = r_slice[i];
            let base = i * channels;
            if channels == 1 {
                output[base] = (l + r) * 0.5;
            } else {
                output[base] = l;
                output[base + 1] = r;
                for c in 2..channels {
                    output[base + c] = 0.0;
                }
            }
        }
    }
}

pub struct CpalSynthBackend {
    cmd_tx: Sender<SynthCmd>,
    soundfont_path: Mutex<Option<PathBuf>>,
}

impl CpalSynthBackend {
    pub fn new(initial_sf2: Option<PathBuf>, initial_volume: f32) -> Self {
        let (tx, rx) = mpsc::channel::<SynthCmd>();
        let sf2_clone = initial_sf2.clone();

        std::thread::Builder::new()
            .name("ming-piano-audio".to_string())
            .spawn(move || {
                let host = cpal::default_host();
                let Some(device) = host.default_output_device() else {
                    return;
                };
                let Ok(supported) = device.default_output_config() else {
                    return;
                };
                let sample_rate = supported.sample_rate().0;
                let channels = supported.channels() as usize;
                let config: cpal::StreamConfig = supported.into();

                let mut synth = SynthEngine::new(sample_rate, sf2_clone, initial_volume);
                let err_fn = |err| eprintln!("Audio stream error: {}", err);
                let Ok(stream) = device.build_output_stream(
                    &config,
                    move |data: &mut [f32], _| synth.render(data, channels, &rx),
                    err_fn,
                    None,
                ) else {
                    return;
                };
                if stream.play().is_err() {
                    return;
                }
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(3600));
                }
            })
            .ok();

        Self {
            cmd_tx: tx,
            soundfont_path: Mutex::new(initial_sf2),
        }
    }

    pub fn load_soundfont(&self, path: Option<PathBuf>) -> Result<(), String> {
        if let Some(ref p) = path {
            if !p.is_file() {
                return Err(format!("SoundFont not found: {}", p.display()));
            }
            let mut f = File::open(p).map_err(|e| e.to_string())?;
            SoundFont::new(&mut f).map_err(|e| format!("Invalid SF2: {:?}", e))?;
        }
        *self.soundfont_path.lock().unwrap() = path.clone();
        let _ = self.cmd_tx.send(SynthCmd::LoadSoundFont(path));
        Ok(())
    }

    pub fn soundfont_name(&self) -> Option<String> {
        self.soundfont_path
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
    }
}

impl SoundBackend for CpalSynthBackend {
    fn kind(&self) -> &'static str {
        if self.soundfont_path.lock().unwrap().is_some() {
            "rustysynth"
        } else {
            "builtin"
        }
    }

    fn note_on(&self, midi: u8, vel: u8) {
        let _ = self.cmd_tx.send(SynthCmd::NoteOn { midi, vel });
    }

    fn note_off(&self, midi: u8) {
        let _ = self.cmd_tx.send(SynthCmd::NoteOff { midi });
    }

    fn set_sustain(&self, on: bool) {
        let _ = self.cmd_tx.send(SynthCmd::Sustain(on));
    }

    fn re_pedal(&self) {
        let _ = self.cmd_tx.send(SynthCmd::RePedal);
    }

    fn set_volume(&self, volume: f32) {
        let _ = self.cmd_tx.send(SynthCmd::SetVolume(volume.clamp(0.0, 1.0)));
    }

    fn panic(&self) {
        let _ = self.cmd_tx.send(SynthCmd::Panic);
    }
}
