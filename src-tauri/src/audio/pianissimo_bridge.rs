use super::SoundBackend;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;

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
        candidates.push(
            cwd.join("vst32-bridge")
                .join("target")
                .join("i686-pc-windows-gnu")
                .join("release")
                .join("vst32-bridge.exe"),
        );
        candidates.push(
            cwd.join("..")
                .join("vst32-bridge")
                .join("target")
                .join("i686-pc-windows-gnu")
                .join("release")
                .join("vst32-bridge.exe"),
        );
    }
    candidates.into_iter().find(|p| p.is_file())
}

struct BridgeProcess {
    child: Child,
    stdin: ChildStdin,
}

impl Drop for BridgeProcess {
    fn drop(&mut self) {
        let _ = self.stdin.write_all(&[0xFF, 0, 0, 0]);
        let _ = self.stdin.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct PianissimoBackend {
    proc: Mutex<BridgeProcess>,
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
        Ok(Self {
            proc: Mutex::new(BridgeProcess { child, stdin }),
        })
    }

    fn send_midi(&self, msg: [u8; 4]) {
        if let Ok(mut guard) = self.proc.lock() {
            let _ = guard.stdin.write_all(&msg);
            let _ = guard.stdin.flush();
        }
    }
}

impl SoundBackend for PianissimoBackend {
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
