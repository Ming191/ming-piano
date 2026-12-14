#[cfg(windows)]
use crate::application::engine::AppEngine;
#[cfg(windows)]
use std::sync::Arc;

#[cfg(any(windows, test))]
fn decode_key(scan: u16, flags: u16, vk: u16) -> Option<(&'static str, bool)> {
    const BREAK: u16 = 1;
    const E0: u16 = 2;
    const E1: u16 = 4;
    let code = match vk {
        0xff => return None, // Fake prefix packets emitted by some keyboards.
        0x2c | 0x7c => "PrintScreen",
        0x91 | 0x7d => "ScrollLock",
        0x13 | 0x7e => "Pause",
        0x90 => "NumLock",
        _ if scan == 0 || scan >= 0x80 || flags & E1 != 0 => return None,
        _ => crate::domain::keymap::scancode_to_web_code(
            u32::from(scan) | if flags & E0 != 0 { 0x80 } else { 0 },
        )?,
    };
    Some((code, flags & BREAK == 0))
}

#[cfg(windows)]
mod windows {
    use super::{decode_key, AppEngine, Arc};
    use crate::application::engine::KeyTrace;
    use std::{cell::Cell, io, mem, sync::mpsc, time::Instant};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::{
        GetRawInputData, RegisterRawInputDevices, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
        RAWKEYBOARD, RIDEV_NOLEGACY, RID_INPUT, RIM_TYPEKEYBOARD,
    };
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetMessageTime, WM_ACTIVATE, WM_INPUT, WM_NCDESTROY,
    };

    enum Event {
        Key(&'static str, bool, Option<KeyTrace>),
        Trace(&'static str, u32),
        Release,
    }

    struct ReceiverWindow {
        tx: mpsc::Sender<Event>,
        trace_keys: Vec<String>,
        next_id: Cell<u64>,
    }

    unsafe extern "system" fn window_message(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        id: usize,
        data: usize,
    ) -> LRESULT {
        let state = &*(data as *const ReceiverWindow);
        match message {
            WM_INPUT if wparam == 0 && GetForegroundWindow() == hwnd => {
                let received_at = (!state.trace_keys.is_empty()).then(Instant::now);
                let mut input = mem::MaybeUninit::<RAWINPUT>::zeroed();
                let header_size = mem::size_of::<RAWINPUTHEADER>() as u32;
                let mut size = mem::size_of::<RAWINPUT>() as u32;
                let read = GetRawInputData(
                    lparam as _,
                    RID_INPUT,
                    input.as_mut_ptr().cast(),
                    &mut size,
                    header_size,
                );
                if read != u32::MAX && read >= header_size + mem::size_of::<RAWKEYBOARD>() as u32 {
                    let input = input.assume_init();
                    if input.header.dwType == RIM_TYPEKEYBOARD {
                        let key = input.data.keyboard;
                        if let Some((code, down)) = decode_key(key.MakeCode, key.Flags, key.VKey) {
                            let trace = received_at
                                .filter(|_| state.trace_keys.iter().any(|key| key == code))
                                .map(|received_at| {
                                    let id = state.next_id.get() + 1;
                                    state.next_id.set(id);
                                    KeyTrace {
                                        id,
                                        message_age_ms: GetTickCount()
                                            .wrapping_sub(GetMessageTime() as u32),
                                        received_at,
                                        vk: key.VKey,
                                        scan: key.MakeCode,
                                        flags: key.Flags,
                                    }
                                });
                            let _ = state.tx.send(Event::Key(code, down, trace));
                        }
                    }
                } else if received_at.is_some() {
                    let _ = state.tx.send(Event::Trace("raw-read-failed", read));
                }
            }
            WM_INPUT if !state.trace_keys.is_empty() => {
                let _ = state
                    .tx
                    .send(Event::Trace("raw-skipped-focus", wparam as u32));
            }
            WM_ACTIVATE if wparam & 0xffff == 0 => {
                if !state.trace_keys.is_empty() {
                    let _ = state.tx.send(Event::Trace("focus-lost", 0));
                }
                let _ = state.tx.send(Event::Release);
            }
            WM_NCDESTROY => {
                let _ = state.tx.send(Event::Release);
                RemoveWindowSubclass(hwnd, Some(window_message), id);
                drop(Box::from_raw(data as *mut ReceiverWindow));
            }
            _ => {}
        }
        DefSubclassProc(hwnd, message, wparam, lparam)
    }

    pub fn start(hwnd: HWND, engine: Arc<AppEngine>) -> io::Result<()> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("ming-piano-input".into())
            .spawn(move || {
                for event in rx {
                    match event {
                        Event::Key(code, down, trace) => {
                            engine.pc_key(code, down, "raw_input", trace)
                        }
                        Event::Trace(event, value) => {
                            let unix_ms = std::time::UNIX_EPOCH
                                .elapsed()
                                .unwrap_or_default()
                                .as_millis();
                            eprintln!("[key-trace] unix_ms={unix_ms} {event} value={value}");
                        }
                        Event::Release => engine.release_keyboard(),
                    }
                }
            })?;
        let trace_keys = if cfg!(debug_assertions) {
            std::env::var("MING_PIANO_TRACE_KEYS").unwrap_or_default()
        } else {
            String::new()
        };
        let trace_keys: Vec<String> = trace_keys
            .split(',')
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
            .collect();
        if !trace_keys.is_empty() {
            eprintln!("[key-trace] enabled for {}", trace_keys.join(","));
        }
        let data = Box::into_raw(Box::new(ReceiverWindow {
            tx,
            trace_keys,
            next_id: Cell::new(0),
        }));
        let no_legacy = cfg!(debug_assertions)
            && std::env::var_os("MING_PIANO_RAW_NOLEGACY").as_deref()
                == Some(std::ffi::OsStr::new("1"));
        // Called on the window thread during Tauri setup.
        unsafe {
            if SetWindowSubclass(hwnd, Some(window_message), 1, data as usize) == 0 {
                drop(Box::from_raw(data));
                return Err(io::Error::other("Could not attach Raw Input to window"));
            }
            let device = RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: 6,
                dwFlags: if no_legacy { RIDEV_NOLEGACY } else { 0 },
                hwndTarget: hwnd,
            };
            if RegisterRawInputDevices(&device, 1, mem::size_of::<RAWINPUTDEVICE>() as u32) == 0 {
                let error = io::Error::last_os_error();
                RemoveWindowSubclass(hwnd, Some(window_message), 1);
                drop(Box::from_raw(data));
                return Err(error);
            }
        }
        if no_legacy {
            eprintln!("[key-trace] RIDEV_NOLEGACY registered");
        }
        Ok(())
    }
}

#[cfg(windows)]
pub use windows::start;

#[cfg(test)]
mod tests {
    use super::decode_key;

    #[test]
    fn raw_keyboard_distinguishes_extended_keys_and_releases() {
        assert_eq!(decode_key(0x37, 0, 0x6a), Some(("NumpadMultiply", true)));
        assert_eq!(decode_key(0x37, 2, 0x2c), Some(("PrintScreen", true)));
        assert_eq!(decode_key(0x37, 3, 0x2c), Some(("PrintScreen", false)));
        assert_eq!(decode_key(0x48, 2, 0x26), Some(("ArrowUp", true)));
        assert_eq!(decode_key(0x48, 0, 0x68), Some(("Numpad8", true)));
        assert_eq!(decode_key(0x45, 4, 0x13), Some(("Pause", true)));
        assert_eq!(decode_key(0x45, 5, 0x13), Some(("Pause", false)));
        assert_eq!(decode_key(0x45, 2, 0x90), Some(("NumLock", true)));
        assert_eq!(decode_key(0x64, 0, 0x7c), Some(("PrintScreen", true)));
        assert_eq!(decode_key(0x2a, 2, 0xff), None);
    }
}
