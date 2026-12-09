use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Serialize)]
pub struct NativeKeyEvent {
    pub kind: &'static str,
    pub code: &'static str,
}

#[cfg(target_os = "windows")]
pub fn start_key_hook(app: AppHandle) {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowTextW,
        SetWindowsHookExW, TranslateMessage, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN,
        WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();
    static PRESSED_VKS: OnceLock<Mutex<HashSet<u32>>> = OnceLock::new();

    let _ = APP_HANDLE.set(app);
    let _ = PRESSED_VKS.set(Mutex::new(HashSet::new()));

    fn is_ming_piano_foreground() -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return false;
            }
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len <= 0 {
                return false;
            }
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            title.contains("Ming Piano")
        }
    }

    unsafe extern "system" fn ll_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 && is_ming_piano_foreground() {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            let mapped = match kb.vkCode {
                0x2C => Some("PrintScreen"),
                0x91 => Some("ScrollLock"),
                0x13 => Some("Pause"),
                _ => None,
            };

            if let Some(key_code) = mapped {
                let msg = wparam as u32;
                if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                    let should_emit = PRESSED_VKS
                        .get()
                        .and_then(|m| m.lock().ok())
                        .map(|mut set| set.insert(kb.vkCode))
                        .unwrap_or(false);
                    if should_emit {
                        if let Some(app) = APP_HANDLE.get() {
                            let _ = app.emit(
                                "native-key",
                                NativeKeyEvent {
                                    kind: "down",
                                    code: key_code,
                                },
                            );
                        }
                    }
                    return 1;
                } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
                    if let Some(mut set) = PRESSED_VKS.get().and_then(|m| m.lock().ok()) {
                        set.remove(&kb.vkCode);
                    }
                    if let Some(app) = APP_HANDLE.get() {
                        let _ = app.emit(
                            "native-key",
                            NativeKeyEvent {
                                kind: "up",
                                code: key_code,
                            },
                        );
                    }
                    return 1;
                }
            }
        }
        CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
    }

    std::thread::spawn(|| unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_proc), std::ptr::null_mut(), 0);
        if hook.is_null() {
            return;
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn start_key_hook(_app: AppHandle) {
    // Linux (X11/Wayland) and macOS deliver standard window key events directly to WebView.
    let _ = std::any::type_name::<NativeKeyEvent>();
    let _ = _app.emit("native-key-ready", true);
}
