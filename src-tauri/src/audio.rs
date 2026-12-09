use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use midir::{MidiOutput, MidiOutputConnection};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::types::MidiOutputInfo;

pub enum AudioCmd {
    NoteOn { midi: u8, vel: u8 },
    NoteOff { midi: u8 },
    Sustain(bool),
    RePedal,
    SetVolume(f32),
    Panic,
    LoadSoundFont(Option<PathBuf>),
}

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

struct BuiltinPianoSynth {
    sample_rate: f32,
    voices: Vec<SynthVoice>,
    sustain: bool,
    volume: f32,
}

impl BuiltinPianoSynth {
    fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            voices: Vec::with_capacity(64),
            sustain: false,
            volume: 0.85,
        }
    }

    fn note_on(&mut self, midi: u8, vel: u8) {
        // Re-trigger same note cleanly
        for v in &mut self.voices {
            if v.midi == midi && !v.released {
                v.released = true;
                v.sustained = false;
            }
        }
        if self.voices.len() >= 64 {
            // Drop oldest released voice, or oldest voice
            if let Some(pos) = self.voices.iter().position(|v| v.released) {
                self.voices.remove(pos);
            } else {
                self.voices.remove(0);
            }
        }
        let freq = 440.0 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0);
        let vel_norm = (vel as f32 / 127.0).clamp(0.08, 1.0);
        // Higher notes decay faster like a real piano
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

    fn note_off(&mut self, midi: u8) {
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

    fn set_sustain(&mut self, on: bool) {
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

    fn panic(&mut self) {
        self.voices.clear();
        self.sustain = false;
    }

    fn render_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        left.fill(0.0);
        right.fill(0.0);
        let sr = self.sample_rate;
        let attack_samples = (0.003 * sr).max(1.0);
        let release_mul = (-1.0 / (0.09 * sr)).exp();

        for v in &mut self.voices {
            let phase_inc = std::f32::consts::TAU * v.freq / sr;
            // Subtle stereo pan across piano keyboard (A0 left -> C8 right)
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

                // Piano-like harmonic blend with brightness roll-off over time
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

        // Soft limiter to prevent clipping on big chords
        for i in 0..left.len() {
            left[i] = left[i].tanh();
            right[i] = right[i].tanh();
        }
    }
}

struct SynthEngine {
    sample_rate: u32,
    rustysynth: Option<Synthesizer>,
    builtin: BuiltinPianoSynth,
    volume: f32,
    sustain: bool,
    active_notes: HashSet<u8>,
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
            active_notes: HashSet::new(),
            left_buf: vec![0.0; 2048],
            right_buf: vec![0.0; 2048],
        };
        engine.builtin.volume = volume;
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

    fn handle_cmd(&mut self, cmd: AudioCmd) {
        match cmd {
            AudioCmd::NoteOn { midi, vel } => {
                self.active_notes.insert(midi);
                if let Some(synth) = &mut self.rustysynth {
                    synth.note_on(0, midi as i32, vel as i32);
                } else {
                    self.builtin.note_on(midi, vel);
                }
            }
            AudioCmd::NoteOff { midi } => {
                self.active_notes.remove(&midi);
                if let Some(synth) = &mut self.rustysynth {
                    synth.note_off(0, midi as i32);
                } else {
                    self.builtin.note_off(midi);
                }
            }
            AudioCmd::Sustain(on) => {
                self.sustain = on;
                if let Some(synth) = &mut self.rustysynth {
                    synth.process_midi_message(0, 0xB0, 64, if on { 127 } else { 0 });
                } else {
                    self.builtin.set_sustain(on);
                }
            }
            AudioCmd::RePedal => {
                if let Some(synth) = &mut self.rustysynth {
                    synth.process_midi_message(0, 0xB0, 64, 0);
                    synth.process_midi_message(0, 0xB0, 64, 127);
                } else {
                    self.builtin.set_sustain(false);
                    self.builtin.set_sustain(true);
                }
                self.sustain = true;
            }
            AudioCmd::SetVolume(v) => {
                self.volume = v.clamp(0.0, 1.0);
                self.builtin.volume = self.volume;
                if let Some(synth) = &mut self.rustysynth {
                    synth.set_master_volume(self.volume);
                }
            }
            AudioCmd::Panic => {
                self.active_notes.clear();
                self.sustain = false;
                if let Some(synth) = &mut self.rustysynth {
                    synth.note_off_all(false);
                    synth.process_midi_message(0, 0xB0, 64, 0);
                }
                self.builtin.panic();
            }
            AudioCmd::LoadSoundFont(maybe_path) => {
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

    fn render(&mut self, output: &mut [f32], channels: usize, rx: &Receiver<AudioCmd>) {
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

struct PianissimoBridge {
    child: Child,
    stdin: ChildStdin,
}

impl PianissimoBridge {
    fn spawn(bridge_exe: &Path, dll_path: &Path) -> Result<Self, String> {
        let mut cmd = Command::new(bridge_exe);
        cmd.arg(dll_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

        let mut child = cmd.spawn().map_err(|e| format!("Failed to start vst32-bridge: {}", e))?;
        let stdout = child.stdout.take().ok_or_else(|| "Missing stdout".to_string())?;
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| format!("Bridge handshake failed: {}", e))?;
        if !line.trim().starts_with("READY") {
            let _ = child.kill();
            return Err(format!("Unexpected bridge response: {}", line.trim()));
        }
        let stdin = child.stdin.take().ok_or_else(|| "Missing stdin".to_string())?;
        Ok(Self { child, stdin })
    }

    fn send_midi(&mut self, msg: [u8; 4]) -> bool {
        self.stdin.write_all(&msg).is_ok() && self.stdin.flush().is_ok()
    }
}

impl Drop for PianissimoBridge {
    fn drop(&mut self) {
        let _ = self.stdin.write_all(&[0xFF, 0, 0, 0]);
        let _ = self.stdin.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn find_pianissimo_dll() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files (x86)\VST\Pianissimo\Pianissimo.dll"),
        PathBuf::from(r"C:\Program Files (x86)\VstPlugins\Pianissimo\Pianissimo.dll"),
        PathBuf::from(r"C:\Program Files (x86)\Steinberg\VstPlugins\Pianissimo\Pianissimo.dll"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

pub fn find_bridge_exe(resource_dir: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(res) = resource_dir {
        candidates.push(res.join("vst32-bridge.exe"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("vst32-bridge.exe"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("vst32-bridge").join("target").join("i686-pc-windows-gnu").join("release").join("vst32-bridge.exe"));
        candidates.push(cwd.join("..").join("vst32-bridge").join("target").join("i686-pc-windows-gnu").join("release").join("vst32-bridge.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub struct AudioRouter {
    cmd_tx: Option<Sender<AudioCmd>>,
    midi_conn: Mutex<Option<MidiOutputConnection>>,
    pianissimo: Mutex<Option<PianissimoBridge>>,
    resource_dir: Mutex<Option<PathBuf>>,
    selected_midi_id: Mutex<String>,
    soundfont_path: Mutex<Option<PathBuf>>,
    sustain: Mutex<bool>,
}

impl AudioRouter {
    pub fn new(initial_sf2: Option<PathBuf>, initial_volume: f32) -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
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
                let stream = match device.build_output_stream(
                    &config,
                    move |data: &mut [f32], _| {
                        synth.render(data, channels, &rx);
                    },
                    err_fn,
                    None,
                ) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("Failed to build audio stream: {}", e);
                        return;
                    }
                };
                if let Err(e) = stream.play() {
                    eprintln!("Failed to start audio stream: {}", e);
                    return;
                }
                // Keep stream alive on this thread
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(3600));
                }
            })
            .ok();

        Self {
            cmd_tx: Some(tx),
            midi_conn: Mutex::new(None),
            pianissimo: Mutex::new(None),
            resource_dir: Mutex::new(None),
            selected_midi_id: Mutex::new("native".to_string()),
            soundfont_path: Mutex::new(initial_sf2),
            sustain: Mutex::new(false),
        }
    }

    pub fn set_resource_dir(&self, dir: Option<PathBuf>) {
        *self.resource_dir.lock().unwrap() = dir;
    }

    pub fn pianissimo_available(&self) -> bool {
        let res = self.resource_dir.lock().unwrap().clone();
        find_pianissimo_dll().is_some() && find_bridge_exe(res.as_deref()).is_some()
    }

    pub fn list_midi_outputs() -> Vec<MidiOutputInfo> {
        let Ok(midi_out) = MidiOutput::new("ming-piano-list") else {
            return Vec::new();
        };
        midi_out
            .ports()
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let name = midi_out
                    .port_name(p)
                    .unwrap_or_else(|_| format!("MIDI Port {}", i));
                MidiOutputInfo {
                    id: format!("tauri-midi-{}", i),
                    name,
                }
            })
            .collect()
    }

    pub fn select_midi_output(&self, id: &str) -> Result<(), String> {
        self.panic();
        *self.midi_conn.lock().unwrap() = None;
        *self.pianissimo.lock().unwrap() = None;

        if id == "native" || id.is_empty() {
            *self.selected_midi_id.lock().unwrap() = "native".to_string();
            return Ok(());
        }

        if id == "pianissimo" {
            let dll = find_pianissimo_dll()
                .ok_or_else(|| "Không tìm thấy Pianissimo.dll".to_string())?;
            let res = self.resource_dir.lock().unwrap().clone();
            let bridge_exe = find_bridge_exe(res.as_deref())
                .ok_or_else(|| "Không tìm thấy vst32-bridge.exe".to_string())?;
            let bridge = PianissimoBridge::spawn(&bridge_exe, &dll)?;
            *self.pianissimo.lock().unwrap() = Some(bridge);
            *self.selected_midi_id.lock().unwrap() = "pianissimo".to_string();
            return Ok(());
        }

        let idx: usize = id
            .strip_prefix("tauri-midi-")
            .ok_or_else(|| "Invalid MIDI port id".to_string())?
            .parse()
            .map_err(|_| "Invalid MIDI port index".to_string())?;

        let midi_out = MidiOutput::new("ming-piano-out").map_err(|e| e.to_string())?;
        let ports = midi_out.ports();
        let port = ports.get(idx).ok_or_else(|| "MIDI port not found".to_string())?;
        let conn = midi_out
            .connect(port, "ming-piano-conn")
            .map_err(|e| e.to_string())?;

        *self.midi_conn.lock().unwrap() = Some(conn);
        *self.selected_midi_id.lock().unwrap() = id.to_string();
        Ok(())
    }

    pub fn backend_label(&self) -> String {
        let midi_id = self.selected_midi_id.lock().unwrap().clone();
        if midi_id == "pianissimo" && self.pianissimo.lock().unwrap().is_some() {
            return "pianissimo".to_string();
        }
        if midi_id != "native" && self.midi_conn.lock().unwrap().is_some() {
            return "midi".to_string();
        }
        if self.soundfont_path.lock().unwrap().is_some() {
            return "rustysynth".to_string();
        }
        "builtin".to_string()
    }

    pub fn soundfont_name(&self) -> Option<String> {
        self.soundfont_path
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
    }

    pub fn load_soundfont(&self, path: Option<PathBuf>) -> Result<(), String> {
        if let Some(ref p) = path {
            if !p.is_file() {
                return Err(format!("SoundFont not found: {}", p.display()));
            }
            // Validate SF2 before sending to audio thread
            let mut f = File::open(p).map_err(|e| e.to_string())?;
            SoundFont::new(&mut f).map_err(|e| format!("Invalid SF2: {:?}", e))?;
        }
        *self.soundfont_path.lock().unwrap() = path.clone();
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(AudioCmd::LoadSoundFont(path));
        }
        Ok(())
    }

    fn send_synth(&self, cmd: AudioCmd) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(cmd);
        }
    }

    pub fn note_on(&self, midi: u8, vel: u8) {
        if let Some(bridge) = self.pianissimo.lock().unwrap().as_mut() {
            let _ = bridge.send_midi([0x90, midi & 0x7F, vel.clamp(1, 127), 0]);
            return;
        }
        let mut conn_guard = self.midi_conn.lock().unwrap();
        if let Some(conn) = conn_guard.as_mut() {
            let _ = conn.send(&[0x90, midi & 0x7F, vel.clamp(1, 127)]);
            return;
        }
        drop(conn_guard);
        self.send_synth(AudioCmd::NoteOn { midi, vel });
    }

    pub fn note_off(&self, midi: u8) {
        if let Some(bridge) = self.pianissimo.lock().unwrap().as_mut() {
            let _ = bridge.send_midi([0x80, midi & 0x7F, 0, 0]);
            return;
        }
        let mut conn_guard = self.midi_conn.lock().unwrap();
        if let Some(conn) = conn_guard.as_mut() {
            let _ = conn.send(&[0x80, midi & 0x7F, 0]);
            return;
        }
        drop(conn_guard);
        self.send_synth(AudioCmd::NoteOff { midi });
    }

    pub fn set_sustain(&self, on: bool) {
        *self.sustain.lock().unwrap() = on;
        let val = if on { 127 } else { 0 };
        if let Some(bridge) = self.pianissimo.lock().unwrap().as_mut() {
            let _ = bridge.send_midi([0xB0, 64, val, 0]);
        }
        let mut conn_guard = self.midi_conn.lock().unwrap();
        if let Some(conn) = conn_guard.as_mut() {
            let _ = conn.send(&[0xB0, 64, val]);
        }
        drop(conn_guard);
        self.send_synth(AudioCmd::Sustain(on));
    }

    pub fn re_pedal(&self) {
        if let Some(bridge) = self.pianissimo.lock().unwrap().as_mut() {
            let _ = bridge.send_midi([0xB0, 64, 0, 0]);
            let _ = bridge.send_midi([0xB0, 64, 127, 0]);
        }
        let mut conn_guard = self.midi_conn.lock().unwrap();
        if let Some(conn) = conn_guard.as_mut() {
            let _ = conn.send(&[0xB0, 64, 0]);
            let _ = conn.send(&[0xB0, 64, 127]);
        }
        drop(conn_guard);
        self.send_synth(AudioCmd::RePedal);
        *self.sustain.lock().unwrap() = true;
    }

    pub fn set_volume(&self, volume: f32) {
        let v = volume.clamp(0.0, 1.0);
        let cc = ((v * 127.0).round() as u8).min(127);
        if let Some(bridge) = self.pianissimo.lock().unwrap().as_mut() {
            let _ = bridge.send_midi([0xB0, 7, cc, 0]);
        }
        let mut conn_guard = self.midi_conn.lock().unwrap();
        if let Some(conn) = conn_guard.as_mut() {
            let _ = conn.send(&[0xB0, 7, cc]);
        }
        drop(conn_guard);
        self.send_synth(AudioCmd::SetVolume(v));
    }

    pub fn panic(&self) {
        *self.sustain.lock().unwrap() = false;
        if let Some(bridge) = self.pianissimo.lock().unwrap().as_mut() {
            let _ = bridge.send_midi([0xB0, 64, 0, 0]);
            let _ = bridge.send_midi([0xB0, 123, 0, 0]);
        }
        let mut conn_guard = self.midi_conn.lock().unwrap();
        if let Some(conn) = conn_guard.as_mut() {
            let _ = conn.send(&[0xB0, 64, 0]);
            let _ = conn.send(&[0xB0, 123, 0]);
        }
        drop(conn_guard);
        self.send_synth(AudioCmd::Panic);
    }
}

#[cfg(test)]
mod tests {
    use super::BuiltinPianoSynth;

    #[test]
    fn builtin_synth_renders_audio_and_respects_sustain() {
        let mut synth = BuiltinPianoSynth::new(44100.0);
        synth.set_sustain(true);
        synth.note_on(60, 100);
        synth.note_off(60);
        assert_eq!(synth.voices.len(), 1);
        assert!(synth.voices[0].sustained);

        let mut left = vec![0.0_f32; 256];
        let mut right = vec![0.0_f32; 256];
        synth.render_stereo(&mut left, &mut right);
        assert!(left.iter().any(|&s| s.abs() > 0.001));

        synth.set_sustain(false);
        assert!(synth.voices[0].released);
    }
}
