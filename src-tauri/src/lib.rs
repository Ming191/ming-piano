pub mod audio;
pub mod db;
mod engine;
pub mod importer;
#[cfg(any(windows, test))]
mod raw_keyboard;
mod score;
mod settings;
pub mod types;

use engine::AppEngine;
use std::sync::Arc;
#[cfg(windows)]
use tauri::Manager;
use tauri::State;
use types::{
    AppSettings, BootstrapPayload, EngineSnapshot, ImportSongResponse, LayoutMode, MidiOutputInfo,
    PlayMode, SettingsPatch, SongSelectionPayload,
};

#[tauri::command]
fn get_bootstrap(engine: State<'_, Arc<AppEngine>>) -> BootstrapPayload {
    engine.get_bootstrap()
}

#[tauri::command]
async fn select_song(
    engine: State<'_, Arc<AppEngine>>,
    slug: String,
    layout: LayoutMode,
    mode: PlayMode,
) -> Result<SongSelectionPayload, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.select_song(slug, layout, mode))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn import_song_dialog(
    engine: State<'_, Arc<AppEngine>>,
) -> Result<Option<ImportSongResponse>, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.import_song_dialog())
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn delete_song(
    engine: State<'_, Arc<AppEngine>>,
    slug: String,
) -> Result<ImportSongResponse, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.delete_song(slug))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn update_settings(engine: State<'_, Arc<AppEngine>>, patch: SettingsPatch) -> Result<AppSettings, String> {
    engine.update_settings(patch)
}

#[tauri::command]
fn list_midi_outputs(engine: State<'_, Arc<AppEngine>>) -> Vec<MidiOutputInfo> {
    engine.list_midi_outputs()
}

#[tauri::command]
async fn select_midi_output(
    engine: State<'_, Arc<AppEngine>>,
    id: String,
) -> Result<EngineSnapshot, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.select_midi_output(id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn load_soundfont(
    engine: State<'_, Arc<AppEngine>>,
    choose_file: bool,
) -> Result<Option<(EngineSnapshot, Option<String>)>, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || {
        let path = if choose_file {
            let Some(file) = rfd::FileDialog::new().add_filter("SoundFont", &["sf2"]).pick_file() else {
                return Ok(None);
            };
            Some(file.into_os_string().into_string().map_err(|_| "Invalid SoundFont path")?)
        } else {
            None
        };
        let snapshot = eng.load_soundfont(path.clone())?;
        Ok(Some((snapshot, path)))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn play_toggle(engine: State<'_, Arc<AppEngine>>) -> EngineSnapshot {
    engine.play_toggle()
}

#[tauri::command]
fn stop_playback(engine: State<'_, Arc<AppEngine>>) -> EngineSnapshot {
    engine.stop_playback()
}

#[tauri::command]
fn seek_ms(engine: State<'_, Arc<AppEngine>>, ms: f64) -> EngineSnapshot {
    engine.seek_ms(ms)
}

#[tauri::command]
fn pc_key_down(engine: State<'_, Arc<AppEngine>>, code: String) {
    engine.pc_key(&code, true, "ui", None);
}

#[tauri::command]
fn pc_key_up(engine: State<'_, Arc<AppEngine>>, code: String) {
    engine.pc_key(&code, false, "ui", None);
}

#[tauri::command]
fn key_ui_trace(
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
fn piano_note_on(engine: State<'_, Arc<AppEngine>>, midi: u8) {
    engine.piano_note_on(midi);
}

#[tauri::command]
fn piano_note_off(engine: State<'_, Arc<AppEngine>>, midi: u8) {
    engine.piano_note_off(midi);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = AppEngine::new();
    let engine_for_setup = Arc::clone(&engine);
    let engine_for_exit = Arc::clone(&engine);

    let app = tauri::Builder::default()
        .manage(engine)
        .setup(move |app| {
            engine_for_setup.attach_app(app.handle().clone());
            #[cfg(windows)]
            {
                let window = app.get_webview_window("main").ok_or("Main window missing")?;
                raw_keyboard::start(window.hwnd()?.0.cast(), Arc::clone(&engine_for_setup))?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap,
            select_song,
            import_song_dialog,
            delete_song,
            update_settings,
            list_midi_outputs,
            select_midi_output,
            load_soundfont,
            play_toggle,
            stop_playback,
            seek_ms,
            pc_key_down,
            pc_key_up,
            key_ui_trace,
            piano_note_on,
            piano_note_off,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(move |_app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            engine_for_exit.shutdown();
        }
    });
}
