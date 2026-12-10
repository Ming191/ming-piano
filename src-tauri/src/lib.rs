pub mod audio;
pub mod db;
mod engine;
pub mod importer;
mod keyhook;
mod score;
mod settings;
pub mod types;

use engine::AppEngine;
use std::collections::HashMap;
use std::sync::Arc;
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
async fn save_custom_lyric(
    engine: State<'_, Arc<AppEngine>>,
    slug: String,
    measure_num: u32,
    lyric: String,
) -> Result<HashMap<String, String>, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.save_custom_lyric(slug, measure_num, lyric))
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
    path: Option<String>,
) -> Result<EngineSnapshot, String> {
    let eng = Arc::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || eng.load_soundfont(path))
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
    engine.pc_key_down(&code, "ui");
}

#[tauri::command]
fn pc_key_up(engine: State<'_, Arc<AppEngine>>, code: String) {
    engine.pc_key_up(&code, "ui");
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
            let handle = app.handle().clone();
            engine_for_setup.attach_app(handle.clone());
            keyhook::start_key_hook(handle, Arc::clone(&engine_for_setup));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap,
            select_song,
            save_custom_lyric,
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
