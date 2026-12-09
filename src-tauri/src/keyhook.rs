use crate::engine::AppEngine;
use std::sync::Arc;

#[cfg(target_os = "windows")]
mod win_impl {
    use super::AppEngine;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, OnceLock};
    use tauri::AppHandle;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW,
        GetWindowThreadProcessId, SetWindowsHookExW, TranslateMessage, KBDLLHOOKSTRUCT, MSG,
        WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    static ENGINE_REF: OnceLock<Arc<AppEngine>> = OnceLock::new();
    static PRTSC_DOWN: AtomicBool = AtomicBool::new(false);
    static SCRLK_DOWN: AtomicBool = AtomicBool::new(false);
    static PAUSE_DOWN: AtomicBool = AtomicBool::new(false);

    fn is_our_window_foreground() -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_null() {
                return false;
            }
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(fg, &mut pid);
            pid == std::process::id()
        }
    }

    unsafe extern "system" fn ll_keyboard_proc(
        n_code: i32,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        if n_code >= 0 && l_param != 0 && is_our_window_foreground() {
            let kb = &*(l_param as *const KBDLLHOOKSTRUCT);
            let msg = w_param as u32;
            let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

            let mapped: Option<(&'static str, &'static AtomicBool)> = match kb.vkCode {
                0x2C => Some(("PrintScreen", &PRTSC_DOWN)),
                0x91 => Some(("ScrollLock", &SCRLK_DOWN)),
                0x13 => Some(("Pause", &PAUSE_DOWN)),
                _ => None,
            };

            if let Some((code, state)) = mapped {
                if let Some(engine) = ENGINE_REF.get() {
                    if is_down {
                        if !state.swap(true, Ordering::SeqCst) {
                            engine.pc_key_down(code, "win32_hook");
                        }
                        return 1;
                    } else if is_up {
                        if state.swap(false, Ordering::SeqCst) {
                            engine.pc_key_up(code, "win32_hook");
                        }
                        return 1;
                    }
                }
            }
        }
        CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
    }

    pub fn start(_app: AppHandle, engine: Arc<AppEngine>) {
        let _ = ENGINE_REF.set(engine);
        std::thread::Builder::new()
            .name("ming-piano-keyhook".to_string())
            .spawn(|| unsafe {
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), std::ptr::null_mut(), 0);
                if hook.is_null() {
                    eprintln!("Failed to install WH_KEYBOARD_LL hook");
                    return;
                }
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            })
            .ok();
    }
}

pub fn start_key_hook(app: tauri::AppHandle, engine: Arc<AppEngine>) {
    #[cfg(target_os = "windows")]
    win_impl::start(app, engine);

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, engine);
    }
}
