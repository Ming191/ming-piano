use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::ffi::{c_char, c_void, CStr, OsStr};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW, SetDllDirectoryW};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, PostThreadMessageW, TranslateMessage, MSG, WM_QUIT,
};

const VST_MAGIC: i32 = 0x56737450; // 'VstP'
const EFF_OPEN: i32 = 0;
const EFF_CLOSE: i32 = 1;
const EFF_SET_SAMPLE_RATE: i32 = 10;
const EFF_SET_BLOCK_SIZE: i32 = 11;
const EFF_MAINS_CHANGED: i32 = 12;
const EFF_PROCESS_EVENTS: i32 = 25;
const EFF_START_PROCESS: i32 = 71;
const EFF_STOP_PROCESS: i32 = 72;

const AM_VERSION: i32 = 1;
const AM_CURRENT_ID: i32 = 2;
const AM_IDLE: i32 = 3;
const AM_GET_SAMPLE_RATE: i32 = 16;
const AM_GET_BLOCK_SIZE: i32 = 17;
const AM_GET_CURRENT_PROCESS_LEVEL: i32 = 23;
const AM_CAN_DO: i32 = 37;

const K_VST_MIDI_TYPE: i32 = 1;

#[repr(C)]
struct AEffect {
    magic: i32,
    dispatcher: unsafe extern "C" fn(*mut AEffect, i32, i32, isize, *mut c_void, f32) -> isize,
    process: unsafe extern "C" fn(*mut AEffect, *mut *const f32, *mut *mut f32, i32),
    set_parameter: unsafe extern "C" fn(*mut AEffect, i32, f32),
    get_parameter: unsafe extern "C" fn(*mut AEffect, i32) -> f32,
    num_programs: i32,
    num_params: i32,
    num_inputs: i32,
    num_outputs: i32,
    flags: i32,
    resvd1: isize,
    resvd2: isize,
    initial_delay: i32,
    real_qualities: i32,
    off_qualities: i32,
    io_ratio: f32,
    object: *mut c_void,
    user: *mut c_void,
    unique_id: i32,
    version: i32,
    process_replacing: unsafe extern "C" fn(*mut AEffect, *mut *const f32, *mut *mut f32, i32),
    process_double_replacing: *const c_void,
    future: [u8; 56],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VstMidiEvent {
    type_: i32,
    byte_size: i32,
    delta_frames: i32,
    flags: i32,
    note_length: i32,
    note_offset: i32,
    midi_data: [u8; 4],
    detune: i8,
    note_off_velocity: i8,
    reserved1: u8,
    reserved2: u8,
}

#[repr(C)]
struct VstEvents {
    num_events: i32,
    reserved: isize,
    events: [*mut VstMidiEvent; 64],
}

static mut HOST_SAMPLE_RATE: f32 = 44100.0;
static mut HOST_BLOCK_SIZE: isize = 512;

unsafe extern "C" fn audio_master_callback(
    _effect: *mut AEffect,
    opcode: i32,
    _index: i32,
    _value: isize,
    ptr: *mut c_void,
    _opt: f32,
) -> isize {
    match opcode {
        AM_VERSION => 2400,
        AM_CURRENT_ID => 0,
        AM_IDLE => 0,
        AM_GET_SAMPLE_RATE => HOST_SAMPLE_RATE as isize,
        AM_GET_BLOCK_SIZE => HOST_BLOCK_SIZE,
        AM_GET_CURRENT_PROCESS_LEVEL => 2,
        AM_CAN_DO => {
            if !ptr.is_null() {
                let s = CStr::from_ptr(ptr as *const c_char).to_string_lossy();
                if s.contains("VstEvents") || s.contains("VstMidiEvent") || s.contains("sizeWindow") {
                    return 1;
                }
            }
            0
        }
        _ => 0,
    }
}

type VstPluginMain = unsafe extern "C" fn(
    unsafe extern "C" fn(*mut AEffect, i32, i32, isize, *mut c_void, f32) -> isize,
) -> *mut AEffect;

fn to_wide_null(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

struct VstHost {
    effect: *mut AEffect,
    in_left: Vec<f32>,
    in_right: Vec<f32>,
    out_left: Vec<f32>,
    out_right: Vec<f32>,
    midi_batch: Vec<[u8; 4]>,
    gain: f32,
}

unsafe impl Send for VstHost {}

impl VstHost {
    unsafe fn load(dll_path: &PathBuf, sample_rate: f32, block_size: usize) -> Result<Self, String> {
        HOST_SAMPLE_RATE = sample_rate;
        HOST_BLOCK_SIZE = block_size as isize;

        // Add Pianissimo host directory (sibling or parent) so sndengine.dll / acuutils.dll resolve
        let host_dir = PathBuf::from(r"C:\Program Files (x86)\Pianissimo");
        if host_dir.is_dir() {
            let w_host = to_wide_null(host_dir.as_os_str());
            SetDllDirectoryW(w_host.as_ptr());
        } else if let Some(parent) = dll_path.parent() {
            let w_parent = to_wide_null(parent.as_os_str());
            SetDllDirectoryW(w_parent.as_ptr());
        }

        let w_dll = to_wide_null(dll_path.as_os_str());
        let module = LoadLibraryW(w_dll.as_ptr());
        if module.is_null() {
            return Err(format!("LoadLibraryW failed for {}", dll_path.display()));
        }

        let entry_ptr = GetProcAddress(module, b"VSTPluginMain\0".as_ptr())
            .or_else(|| GetProcAddress(module, b"main\0".as_ptr()))
            .ok_or_else(|| "VSTPluginMain/main not found".to_string())?;

        let main_fn: VstPluginMain = std::mem::transmute(entry_ptr);
        let effect = main_fn(audio_master_callback);
        if effect.is_null() || (*effect).magic != VST_MAGIC {
            return Err("Invalid VST2 AEffect".to_string());
        }

        let disp = (*effect).dispatcher;
        disp(effect, EFF_OPEN, 0, 0, std::ptr::null_mut(), 0.0);
        disp(effect, EFF_SET_SAMPLE_RATE, 0, 0, std::ptr::null_mut(), sample_rate);
        disp(effect, EFF_SET_BLOCK_SIZE, 0, block_size as isize, std::ptr::null_mut(), 0.0);
        disp(effect, EFF_MAINS_CHANGED, 0, 1, std::ptr::null_mut(), 0.0);
        disp(effect, EFF_START_PROCESS, 0, 0, std::ptr::null_mut(), 0.0);

        Ok(Self {
            effect,
            in_left: vec![0.0; block_size.max(2048)],
            in_right: vec![0.0; block_size.max(2048)],
            out_left: vec![0.0; block_size.max(2048)],
            out_right: vec![0.0; block_size.max(2048)],
            midi_batch: Vec::with_capacity(64),
            gain: 0.85,
        })
    }

    unsafe fn send_midi_batch(&mut self, msgs: &[[u8; 4]]) {
        if msgs.is_empty() {
            return;
        }
        for chunk in msgs.chunks(64) {
            let mut ev_storage: [VstMidiEvent; 64] = [VstMidiEvent {
                type_: K_VST_MIDI_TYPE,
                byte_size: std::mem::size_of::<VstMidiEvent>() as i32,
                delta_frames: 0,
                flags: 0,
                note_length: 0,
                note_offset: 0,
                midi_data: [0; 4],
                detune: 0,
                note_off_velocity: 0,
                reserved1: 0,
                reserved2: 0,
            }; 64];
            let mut vst_events = VstEvents {
                num_events: chunk.len() as i32,
                reserved: 0,
                events: [std::ptr::null_mut(); 64],
            };
            for (i, m) in chunk.iter().enumerate() {
                if (m[0] & 0xF0) == 0xB0 && m[1] == 7 {
                    self.gain = (m[2] as f32 / 127.0).clamp(0.0, 1.0);
                }
                ev_storage[i].midi_data = *m;
                vst_events.events[i] = &mut ev_storage[i] as *mut VstMidiEvent;
            }
            let disp = (*self.effect).dispatcher;
            disp(
                self.effect,
                EFF_PROCESS_EVENTS,
                0,
                0,
                &mut vst_events as *mut VstEvents as *mut c_void,
                0.0,
            );
        }
    }

    unsafe fn render(&mut self, output: &mut [f32], channels: usize, rx: &Receiver<[u8; 4]>) {
        self.midi_batch.clear();
        while let Ok(msg) = rx.try_recv() {
            self.midi_batch.push(msg);
        }
        if !self.midi_batch.is_empty() {
            let msgs = std::mem::take(&mut self.midi_batch);
            self.send_midi_batch(&msgs);
            self.midi_batch = msgs;
        }

        let frames = output.len() / channels.max(1);
        if frames == 0 {
            return;
        }
        if self.out_left.len() < frames {
            self.in_left.resize(frames, 0.0);
            self.in_right.resize(frames, 0.0);
            self.out_left.resize(frames, 0.0);
            self.out_right.resize(frames, 0.0);
        }
        self.out_left[..frames].fill(0.0);
        self.out_right[..frames].fill(0.0);

        let mut in_ptrs = [self.in_left.as_ptr(), self.in_right.as_ptr()];
        let mut out_ptrs = [self.out_left.as_mut_ptr(), self.out_right.as_mut_ptr()];
        let proc_rep = (*self.effect).process_replacing;

        // Process in chunks <= 512 frames to match effSetBlockSize
        let mut offset = 0;
        while offset < frames {
            let chunk = (frames - offset).min(512);
            in_ptrs[0] = self.in_left[offset..].as_ptr();
            in_ptrs[1] = self.in_right[offset..].as_ptr();
            out_ptrs[0] = self.out_left[offset..].as_mut_ptr();
            out_ptrs[1] = self.out_right[offset..].as_mut_ptr();
            proc_rep(self.effect, in_ptrs.as_mut_ptr(), out_ptrs.as_mut_ptr(), chunk as i32);
            offset += chunk;
        }

        let g = self.gain;
        for i in 0..frames {
            let l = (self.out_left[i] * g).tanh();
            let r = (self.out_right[i] * g).tanh();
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

impl Drop for VstHost {
    fn drop(&mut self) {
        unsafe {
            let disp = (*self.effect).dispatcher;
            disp(self.effect, EFF_STOP_PROCESS, 0, 0, std::ptr::null_mut(), 0.0);
            disp(self.effect, EFF_MAINS_CHANGED, 0, 0, std::ptr::null_mut(), 0.0);
            disp(self.effect, EFF_CLOSE, 0, 0, std::ptr::null_mut(), 0.0);
        }
    }
}

fn main() {
    let dll_path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)\VST\Pianissimo\Pianissimo.dll"));

    let host = cpal::default_host();
    let device = match host.default_output_device() {
        Some(d) => d,
        None => {
            eprintln!("No audio output device");
            std::process::exit(1);
        }
    };
    let supported = match device.default_output_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Audio config error: {}", e);
            std::process::exit(1);
        }
    };
    let sample_rate = supported.sample_rate().0 as f32;
    let channels = supported.channels() as usize;
    let config: cpal::StreamConfig = supported.into();

    let mut vst = match unsafe { VstHost::load(&dll_path, sample_rate, 512) } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("VST load error: {}", e);
            std::process::exit(2);
        }
    };

    let (tx, rx) = mpsc::channel::<[u8; 4]>();
    let running = Arc::new(AtomicBool::new(true));
    let running_audio = Arc::clone(&running);

    let stream = match device.build_output_stream(
        &config,
        move |data: &mut [f32], _| {
            if running_audio.load(Ordering::Relaxed) {
                unsafe { vst.render(data, channels, &rx) };
            } else {
                data.fill(0.0);
            }
        },
        |err| eprintln!("Stream error: {}", err),
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Stream build error: {}", e);
            std::process::exit(3);
        }
    };

    if let Err(e) = stream.play() {
        eprintln!("Stream play error: {}", e);
        std::process::exit(4);
    }

    println!("READY");
    let _ = std::io::stdout().flush();

    let main_tid = unsafe { GetCurrentThreadId() };
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        let mut buf = [0u8; 4];
        while stdin.read_exact(&mut buf).is_ok() {
            if buf[0] == 0xFF {
                break;
            }
            let _ = tx.send(buf);
        }
        unsafe {
            PostThreadMessageW(main_tid, WM_QUIT, 0, 0);
        }
    });

    // Pump Win32 messages on the thread that loaded Pianissimo.dll so its
    // "Pianissimo Loading.." window & internal timers/events never freeze.
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    running.store(false, Ordering::Relaxed);
}
