use crate::{
    application::ports::Events,
    types::{EngineSnapshot, LogEventPayload},
};
use tauri::{AppHandle, Emitter};

pub(crate) struct DesktopEvents(pub AppHandle);

impl Events for DesktopEvents {
    fn snapshot(&self, snapshot: EngineSnapshot) {
        if let Err(e) = self.0.emit("engine-state", snapshot) {
            eprintln!("Snapshot emit: {e}");
        }
    }
    fn log(&self, log: LogEventPayload) {
        if let Err(e) = self.0.emit("engine-log", log) {
            eprintln!("Log emit: {e}");
        }
    }
}
