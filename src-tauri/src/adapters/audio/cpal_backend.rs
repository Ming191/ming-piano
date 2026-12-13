use super::{builtin_synth::BuiltinPianoSynth, SoundBackend};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_channel::{bounded, Receiver, Sender, TryRecvError};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use std::{
    fs::File,
    io::BufReader,
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicU8, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

const CAPACITY: usize = 1024;
const FRAMES: usize = 2048;
const PENDING: u8 = 0;
const APPLIED: u8 = 1;
const CANCELLED: u8 = 2;

enum SynthCmd {
    NoteOn { midi: u8, vel: u8 },
    NoteOff { midi: u8 },
    Sustain(bool),
    RePedal,
    SetVolume(f32),
    Panic,
}

type Font = Option<Box<Synthesizer>>;

fn prepare(path: Option<&Path>, rate: u32) -> Result<Font, String> {
    let Some(path) = path else { return Ok(None) };
    let mut reader = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
    let font = Arc::new(SoundFont::new(&mut reader).map_err(|e| format!("Invalid SF2: {e}"))?);
    let synth = Synthesizer::new(&font, &SynthesizerSettings::new(rate as i32))
        .map_err(|e| e.to_string())?;
    Ok(Some(Box::new(synth)))
}

// The same allocation travels back with the retired synth. The callback never
// destroys a font, even on timeout, a full return queue or worker disconnect.
struct Swap {
    font: Font,
    status: Arc<AtomicU8>,
}

struct Driver {
    notes: Sender<SynthCmd>,
    swaps: Sender<Swap>,
    retired: Receiver<Swap>,
    reset: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
}

struct Render {
    notes: Receiver<SynthCmd>,
    swaps: Receiver<Swap>,
    retired: Sender<Swap>,
    pending: Option<Swap>,
    reset: Arc<AtomicBool>,
    synth: SynthEngine,
}

fn channels(rate: u32, volume: f32) -> (Driver, Render) {
    let (tx, notes) = bounded(CAPACITY);
    let (stx, swaps) = bounded(1);
    let (retired, rrx) = bounded(1);
    let reset = Arc::new(AtomicBool::new(false));
    (
        Driver {
            notes: tx,
            swaps: stx,
            retired: rrx,
            reset: reset.clone(),
            failed: Arc::new(AtomicBool::new(false)),
        },
        Render {
            notes,
            swaps,
            retired,
            pending: None,
            reset,
            synth: SynthEngine::new(rate, volume),
        },
    )
}

impl Driver {
    fn send(&self, cmd: SynthCmd) {
        if self.notes.try_send(cmd).is_err() {
            // Never silently lose a NoteOff. Retire this output and flush all
            // notes at the next block; the application exposes disconnection.
            self.reset.store(true, Ordering::Release);
            self.failed.store(true, Ordering::Release);
        }
    }

    fn replace(&self, font: Font, timeout: Duration) -> Result<(), String> {
        if self.failed.load(Ordering::Acquire) {
            return Err("Audio stream unavailable".into());
        }
        let status = Arc::new(AtomicU8::new(PENDING));
        let start = Instant::now();
        self.swaps
            .try_send(Swap {
                font,
                status: status.clone(),
            })
            .map_err(|_| "Audio control queue unavailable")?;
        loop {
            match self.retired.try_recv() {
                Ok(old) if Arc::ptr_eq(&old.status, &status) => return Ok(()),
                Ok(_) => continue, // late retirement of an earlier cancelled request
                Err(TryRecvError::Disconnected) => return Err("Audio callback disconnected".into()),
                Err(TryRecvError::Empty) => {}
            }
            if start.elapsed() >= timeout {
                if status
                    .compare_exchange(PENDING, CANCELLED, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    return Err("SoundFont activation timed out".into());
                }
                // The audio thread has already claimed this swap. Wait only for
                // acknowledgement, never falsely report cancellation after commit.
                if start.elapsed() >= timeout + Duration::from_millis(250) {
                    self.failed.store(true, Ordering::Release);
                    return Err("SoundFont acknowledgement lost".into());
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

impl Render {
    fn process(&mut self, output: &mut [f32], channels: usize) {
        if self.pending.is_none() {
            if let Ok(mut swap) = self.swaps.try_recv() {
                if swap
                    .status
                    .compare_exchange(PENDING, APPLIED, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    self.synth.builtin.panic();
                    std::mem::swap(&mut self.synth.rustysynth, &mut swap.font);
                    self.synth
                        .handle_cmd(SynthCmd::SetVolume(self.synth.volume));
                    self.synth.handle_cmd(SynthCmd::Sustain(self.synth.sustain));
                }
                self.pending = Some(swap);
            }
        }
        if let Some(old) = self.pending.take() {
            if let Err(err) = self.retired.try_send(old) {
                self.pending = Some(err.into_inner());
            }
        }
        for _ in 0..CAPACITY {
            let Ok(cmd) = self.notes.try_recv() else {
                break;
            };
            self.synth.handle_cmd(cmd);
        }
        if self.reset.swap(false, Ordering::AcqRel) {
            self.synth.handle_cmd(SynthCmd::Panic);
        }
        for chunk in output.chunks_mut(FRAMES * channels) {
            self.synth.render(chunk, channels);
        }
    }
}

struct SynthEngine {
    rustysynth: Font,
    builtin: BuiltinPianoSynth,
    volume: f32,
    sustain: bool,
    left_buf: Vec<f32>,
    right_buf: Vec<f32>,
}

impl SynthEngine {
    fn new(rate: u32, volume: f32) -> Self {
        let mut builtin = BuiltinPianoSynth::new(rate as f32);
        builtin.set_volume(volume);
        Self {
            rustysynth: None,
            builtin,
            volume,
            sustain: false,
            left_buf: vec![0.0; FRAMES],
            right_buf: vec![0.0; FRAMES],
        }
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
        }
    }
    fn render(&mut self, output: &mut [f32], channels: usize) {
        let frames = output.len() / channels;
        if frames == 0 {
            return;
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
    driver: Driver,
    sample_rate: u32,
    has_font: Mutex<bool>,
    stop: Sender<()>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl CpalSynthBackend {
    pub fn new(volume: f32) -> Result<Self, String> {
        let (ready, started) = bounded(1);
        let (stop, shutdown) = bounded(1);
        let worker = std::thread::Builder::new()
            .name("piano-audio".into())
            .spawn(move || {
                let open = || -> Result<_, String> {
                    let device = cpal::default_host()
                        .default_output_device()
                        .ok_or("No default audio device")?;
                    let config: cpal::StreamConfig = device
                        .default_output_config()
                        .map_err(|e| e.to_string())?
                        .into();
                    let rate = config.sample_rate.0;
                    let channels_count = usize::from(config.channels);
                    let (driver, mut render) = channels(rate, volume);
                    let failed = driver.failed.clone();
                    let stream = device
                        .build_output_stream(
                            &config,
                            move |out: &mut [f32], _| render.process(out, channels_count),
                            move |_| failed.store(true, Ordering::Release),
                            None,
                        )
                        .map_err(|e| e.to_string())?;
                    stream.play().map_err(|e| e.to_string())?;
                    Ok((stream, driver, rate))
                };
                match open() {
                    Ok((_stream, driver, rate)) => {
                        if ready.send(Ok((driver, rate))).is_ok() {
                            let _ = shutdown.recv();
                        }
                    }
                    Err(error) => {
                        let _ = ready.send(Err(error));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let (driver, sample_rate) = started
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| "Audio startup timeout")??;
        Ok(Self {
            driver,
            sample_rate,
            has_font: Mutex::new(false),
            stop,
            worker: Some(worker),
        })
    }

    pub fn load_soundfont(&self, path: Option<&Path>) -> Result<(), String> {
        let prepared = prepare(path, self.sample_rate)?;
        let mut active = self.has_font.lock().unwrap();
        self.driver.replace(prepared, Duration::from_secs(2))?;
        *active = path.is_some();
        Ok(())
    }
}

impl Drop for CpalSynthBackend {
    fn drop(&mut self) {
        let _ = self.stop.try_send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl SoundBackend for CpalSynthBackend {
    fn kind(&self) -> &'static str {
        if *self.has_font.lock().unwrap() {
            "rustysynth"
        } else {
            "builtin"
        }
    }
    fn healthy(&self) -> bool {
        !self.driver.failed.load(Ordering::Acquire)
    }
    fn note_on(&self, midi: u8, vel: u8) {
        self.driver.send(SynthCmd::NoteOn { midi, vel });
    }
    fn note_off(&self, midi: u8) {
        self.driver.send(SynthCmd::NoteOff { midi });
    }
    fn set_sustain(&self, on: bool) {
        self.driver.send(SynthCmd::Sustain(on));
    }
    fn re_pedal(&self) {
        self.driver.send(SynthCmd::RePedal);
    }
    fn set_volume(&self, volume: f32) {
        self.driver.send(SynthCmd::SetVolume(volume));
    }
    fn panic(&self) {
        self.driver.send(SynthCmd::Panic);
    }
}

#[cfg(test)]
mod tests;
