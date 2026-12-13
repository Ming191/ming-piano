use crate::{
    application::{devices::DeviceError, engine::AppEngine, library::LibraryError},
    types::*,
};
use std::sync::Arc;
use tauri::State;

#[derive(serde::Serialize)]
pub(crate) struct CommandError {
    code: &'static str,
    message: &'static str,
}

fn internal(e: impl std::fmt::Display) -> CommandError {
    eprintln!("Command failed: {e}");
    CommandError {
        code: "Internal",
        message: "Command failed",
    }
}
fn storage(e: String) -> CommandError {
    eprintln!("Storage failed: {e}");
    CommandError {
        code: "Storage",
        message: "Unable to save changes",
    }
}
fn library(e: LibraryError) -> CommandError {
    let e = match e {
        LibraryError::Storage(e) => return storage(e),
        LibraryError::InvalidScore(e) => e,
    };
    eprintln!("Score unavailable: {e}");
    CommandError {
        code: "InvalidScore",
        message: "Unable to open score",
    }
}
fn device(error: DeviceError, font: bool) -> CommandError {
    match error {
        DeviceError::Superseded => CommandError {
            code: "Superseded",
            message: "A newer device selection was made",
        },
        DeviceError::Unavailable(detail) => {
            eprintln!("Device unavailable: {detail}");
            if font {
                CommandError {
                    code: "AudioUnavailable",
                    message: "Unable to activate SoundFont",
                }
            } else {
                CommandError {
                    code: "DeviceUnavailable",
                    message: "Unable to open output device",
                }
            }
        }
    }
}

#[tauri::command]
pub(crate) fn get_bootstrap(engine: State<'_, Arc<AppEngine>>) -> BootstrapPayload {
    engine.get_bootstrap()
}

#[tauri::command]
pub(crate) async fn select_song(
    engine: State<'_, Arc<AppEngine>>,
    slug: String,
    layout: LayoutMode,
    mode: PlayMode,
) -> Result<SongSelectionPayload, CommandError> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || {
        eng.select_song(slug, layout, mode).map_err(library)
    })
    .await
    .map_err(internal)?
}

#[tauri::command]
pub(crate) async fn import_song_dialog(
    engine: State<'_, Arc<AppEngine>>,
) -> Result<Option<ImportSongResponse>, CommandError> {
    let eng = Arc::clone(&engine);
    let generation = eng.selection_generation();
    tauri::async_runtime::spawn_blocking(move || {
        let picked = rfd::FileDialog::new()
            .add_filter(
                "Score (MusicXML, MIDI, EOP)",
                &["musicxml", "xml", "mid", "midi", "eop"],
            )
            .pick_file();
        picked
            .map(|path| eng.import_song_path(&path, generation).map_err(library))
            .transpose()
    })
    .await
    .map_err(internal)?
}

#[tauri::command]
pub(crate) async fn delete_song(
    engine: State<'_, Arc<AppEngine>>,
    slug: String,
) -> Result<ImportSongResponse, CommandError> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.delete_song(slug).map_err(library))
        .await
        .map_err(internal)?
}

#[tauri::command]
pub(crate) async fn update_settings(
    engine: State<'_, Arc<AppEngine>>,
    patch: SettingsPatch,
) -> Result<AppSettings, CommandError> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.update_settings(patch).map_err(storage))
        .await
        .map_err(internal)?
}

#[tauri::command]
pub(crate) fn list_midi_outputs(engine: State<'_, Arc<AppEngine>>) -> Vec<MidiOutputInfo> {
    engine.list_midi_outputs()
}

#[tauri::command]
pub(crate) async fn select_midi_output(
    engine: State<'_, Arc<AppEngine>>,
    id: String,
) -> Result<EngineSnapshot, CommandError> {
    let eng = Arc::clone(&engine);
    let ticket = eng.output_ticket();
    tauri::async_runtime::spawn_blocking(move || {
        eng.select_midi_output(id, ticket)
            .map_err(|e| device(e, false))
    })
    .await
    .map_err(internal)?
}

#[tauri::command]
pub(crate) async fn load_soundfont(
    engine: State<'_, Arc<AppEngine>>,
    choose_file: bool,
) -> Result<Option<(EngineSnapshot, Option<String>)>, CommandError> {
    let eng = Arc::clone(&engine);
    let ticket = eng.font_ticket();
    tauri::async_runtime::spawn_blocking(move || {
        let path = if choose_file {
            let Some(file) = rfd::FileDialog::new()
                .add_filter("SoundFont", &["sf2"])
                .pick_file()
            else {
                return Ok(None);
            };
            Some(
                file.into_os_string()
                    .into_string()
                    .map_err(|_| CommandError {
                        code: "AudioUnavailable",
                        message: "Invalid SoundFont path",
                    })?,
            )
        } else {
            None
        };
        let snapshot = eng
            .load_soundfont(path.clone(), ticket)
            .map_err(|e| device(e, true))?;
        Ok(Some((snapshot, path)))
    })
    .await
    .map_err(internal)?
}

#[tauri::command]
pub(crate) fn play_toggle(
    engine: State<'_, Arc<AppEngine>>,
) -> Result<EngineSnapshot, CommandError> {
    engine.play_toggle().map_err(|_| CommandError {
        code: "NoSong",
        message: "Select a playable score first",
    })
}

#[tauri::command]
pub(crate) fn stop_playback(engine: State<'_, Arc<AppEngine>>) -> EngineSnapshot {
    engine.stop_playback()
}

#[tauri::command]
pub(crate) fn seek_ms(engine: State<'_, Arc<AppEngine>>, ms: f64) -> EngineSnapshot {
    engine.seek_ms(ms)
}

#[tauri::command]
pub(crate) fn set_keyboard_suspended(engine: State<'_, Arc<AppEngine>>, suspended: bool) {
    engine.set_keyboard_suspended(suspended);
}

#[tauri::command]
pub(crate) fn pc_key_down(engine: State<'_, Arc<AppEngine>>, code: String) {
    engine.pc_key(&code, true, "ui", None);
}

#[tauri::command]
pub(crate) fn pc_key_up(engine: State<'_, Arc<AppEngine>>, code: String) {
    engine.pc_key(&code, false, "ui", None);
}

#[tauri::command]
pub(crate) fn key_ui_trace(
    id: u64,
    seq: u64,
    ipc_ms: i64,
    commit_ms: Option<f64>,
    next_frame_ms: Option<f64>,
    active: Option<bool>,
    status: &str,
) {
    if cfg!(debug_assertions) && std::env::var_os("MING_PIANO_TRACE_KEYS").is_some() {
        eprintln!("[key-ui-trace] id={id} seq={seq} status={status} ipc_ms={ipc_ms} commit_ms={commit_ms:?} next_frame_ms={next_frame_ms:?} active={active:?}");
    }
}

#[tauri::command]
pub(crate) fn piano_note_on(engine: State<'_, Arc<AppEngine>>, midi: u8, pointer_id: i32) {
    engine.piano_note(pointer_id, midi, true);
}

#[tauri::command]
pub(crate) fn piano_note_off(engine: State<'_, Arc<AppEngine>>, midi: u8, pointer_id: i32) {
    engine.piano_note(pointer_id, midi, false);
}
