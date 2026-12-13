use super::SoundBackend;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub fn find_pianissimo_dll() -> Option<PathBuf> {
    [
        PathBuf::from(r"C:\Program Files (x86)\VST\Pianissimo\Pianissimo.dll"),
        PathBuf::from(r"C:\Program Files (x86)\VstPlugins\Pianissimo\Pianissimo.dll"),
        PathBuf::from(r"C:\Program Files (x86)\Steinberg\VstPlugins\Pianissimo\Pianissimo.dll"),
    ]
    .into_iter()
    .find(|p| p.is_file())
}

pub fn find_bridge_exe(resource_dir: Option<&Path>) -> Option<PathBuf> {
    resource_dir
        .map(|dir| dir.join("vst32-bridge.exe"))
        .filter(|p| p.is_file())
}

struct BridgeProcess {
    child: Child,
    send: crossbeam_channel::Sender<[u8; 4]>,
}

impl Drop for BridgeProcess {
    fn drop(&mut self) {
        let _ = self.send.try_send([0xFF, 0, 0, 0]);
        let end = Instant::now() + Duration::from_millis(250);
        while Instant::now() < end {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct PianissimoBackend {
    proc: Mutex<BridgeProcess>,
    failed: std::sync::Arc<AtomicBool>,
}

impl PianissimoBackend {
    pub fn spawn(resource_dir: Option<&Path>) -> Result<Self, String> {
        let dll_path =
            find_pianissimo_dll().ok_or_else(|| "Không tìm thấy Pianissimo.dll".to_string())?;
        let bridge_exe = find_bridge_exe(resource_dir)
            .ok_or_else(|| "Không tìm thấy vst32-bridge.exe".to_string())?;

        let mut cmd = Command::new(bridge_exe);
        cmd.arg(dll_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        cmd.creation_flags(0x08000000);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start vst32-bridge: {}", e))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Missing stdout".to_string())?;
        let (tx, rx) = crossbeam_channel::bounded(1);
        let reader = std::thread::spawn(move || {
            let mut line = String::new();
            let ready =
                BufReader::new(stdout).read_line(&mut line).is_ok() && line.trim() == "READY";
            let _ = tx.send(ready);
        });
        if !matches!(rx.recv_timeout(Duration::from_secs(5)), Ok(true)) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Bridge failed or READY deadline expired".into());
        }
        let _ = reader.join();
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Missing stdin".to_string())?;
        let (send, queue) = crossbeam_channel::bounded::<[u8; 4]>(1024);
        let failed = std::sync::Arc::new(AtomicBool::new(false));
        let disconnected = failed.clone();
        std::thread::spawn(move || {
            for msg in queue {
                if stdin.write_all(&msg).is_err() {
                    disconnected.store(true, Ordering::Release);
                    break;
                }
                if msg[0] == 0xff {
                    break;
                }
            }
        });
        Ok(Self {
            proc: Mutex::new(BridgeProcess { child, send }),
            failed,
        })
    }

    fn send_midi(&self, msg: [u8; 4]) {
        if !self.proc.lock().is_ok_and(|p| p.send.try_send(msg).is_ok()) {
            self.failed.store(true, Ordering::Release);
        }
    }
}

impl SoundBackend for PianissimoBackend {
    fn healthy(&self) -> bool {
        if self.failed.load(Ordering::Acquire) {
            return false;
        }
        match self.proc.try_lock() {
            Ok(mut p) => matches!(p.child.try_wait(), Ok(None)),
            Err(_) => true,
        }
    }
    fn kind(&self) -> &'static str {
        "pianissimo"
    }

    fn note_on(&self, midi: u8, vel: u8) {
        self.send_midi([0x90, midi & 0x7F, vel.clamp(1, 127), 0]);
    }

    fn note_off(&self, midi: u8) {
        self.send_midi([0x80, midi & 0x7F, 0, 0]);
    }

    fn set_sustain(&self, on: bool) {
        self.send_midi([0xB0, 64, if on { 127 } else { 0 }, 0]);
    }

    fn re_pedal(&self) {
        self.send_midi([0xB0, 64, 0, 0]);
        self.send_midi([0xB0, 64, 127, 0]);
    }

    fn set_volume(&self, volume: f32) {
        let cc = ((volume.clamp(0.0, 1.0) * 127.0).round() as u8).min(127);
        self.send_midi([0xB0, 7, cc, 0]);
    }

    fn panic(&self) {
        self.send_midi([0xB0, 64, 0, 0]);
        self.send_midi([0xB0, 123, 0, 0]);
    }
}
