mod keyhook;
mod midi_out;

use midi_out::MidiOutState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(MidiOutState::default())
        .setup(|app| {
            keyhook::start_key_hook(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            midi_out::list_midi_outputs,
            midi_out::select_midi_output,
            midi_out::midi_note_on,
            midi_out::midi_note_off,
            midi_out::midi_sustain,
            midi_out::midi_volume,
            midi_out::midi_panic,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ming Piano");
}
