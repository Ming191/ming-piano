use midir::{MidiOutput, MidiOutputConnection};
use serde::Serialize;
use std::sync::Mutex;
use tauri::State;

#[derive(Clone, Serialize)]
pub struct MidiPortInfo {
    pub id: String,
    pub name: String,
}

pub struct MidiOutState {
    pub conn: Mutex<Option<MidiOutputConnection>>,
}

impl Default for MidiOutState {
    fn default() -> Self {
        Self {
            conn: Mutex::new(None),
        }
    }
}

#[tauri::command]
pub fn list_midi_outputs() -> Vec<MidiPortInfo> {
    let Ok(midi_out) = MidiOutput::new("Ming Piano") else {
        return Vec::new();
    };
    midi_out
        .ports()
        .into_iter()
        .filter_map(|p| {
            let name = midi_out.port_name(&p).ok()?;
            Some(MidiPortInfo {
                id: name.clone(),
                name,
            })
        })
        .collect()
}

#[tauri::command]
pub fn select_midi_output(state: State<'_, MidiOutState>, port_id: Option<String>) -> Result<(), String> {
    let mut guard = state.conn.lock().map_err(|e| e.to_string())?;
    if let Some(mut old) = guard.take() {
        let _ = old.send(&[0xB0, 64, 0]);
        let _ = old.send(&[0xB0, 123, 0]);
    }
    let Some(target_name) = port_id else {
        return Ok(());
    };

    let midi_out = MidiOutput::new("Ming Piano").map_err(|e| e.to_string())?;
    let port = midi_out
        .ports()
        .into_iter()
        .find(|p| midi_out.port_name(p).ok().as_deref() == Some(target_name.as_str()))
        .ok_or_else(|| format!("MIDI port not found: {target_name}"))?;

    let conn = midi_out
        .connect(&port, "ming-piano-out")
        .map_err(|e| e.to_string())?;
    *guard = Some(conn);
    Ok(())
}

fn send_bytes(state: &State<'_, MidiOutState>, msg: &[u8]) {
    if let Ok(mut guard) = state.conn.lock() {
        if let Some(conn) = guard.as_mut() {
            let _ = conn.send(msg);
        }
    }
}

#[tauri::command]
pub fn midi_note_on(state: State<'_, MidiOutState>, midi: u8, velocity: u8) {
    send_bytes(&state, &[0x90, midi.min(127), velocity.clamp(1, 127)]);
}

#[tauri::command]
pub fn midi_note_off(state: State<'_, MidiOutState>, midi: u8) {
    send_bytes(&state, &[0x80, midi.min(127), 0]);
}

#[tauri::command]
pub fn midi_sustain(state: State<'_, MidiOutState>, active: bool) {
    send_bytes(&state, &[0xB0, 64, if active { 127 } else { 0 }]);
}

#[tauri::command]
pub fn midi_volume(state: State<'_, MidiOutState>, volume: u8) {
    send_bytes(&state, &[0xB0, 7, volume.min(127)]);
}

#[tauri::command]
pub fn midi_panic(state: State<'_, MidiOutState>) {
    send_bytes(&state, &[0xB0, 64, 0]);
    send_bytes(&state, &[0xB0, 123, 0]);
}
