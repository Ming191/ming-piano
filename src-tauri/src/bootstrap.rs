use crate::{
    adapters::{
        audio::AudioRouter,
        importer::prepare_score,
        persistence::{db, settings, SqliteLibrary},
        tauri::{commands::*, events::DesktopEvents},
    },
    application::{engine::AppEngine, ports::Audio},
    domain::active_notes::Effect,
};
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let profile = std::env::var_os("MING_PIANO_PROFILE").map(std::path::PathBuf::from);
            let (conn, migration_error) = db::open_profile(profile.as_deref())?;
            let migration_error = migration_error.map(|e| {
                eprintln!("Migration: {e}");
                "Could not migrate saved data".to_string()
            });
            let mut settings = settings::load_settings(&conn)?;
            let resource_dir = app.path().resource_dir()?;
            let data_dir = if cfg!(debug_assertions) {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../public/data")
            } else {
                resource_dir.join("data")
            };
            let repo = Box::new(SqliteLibrary {
                db: conn,
                data_dir: Some(data_dir),
            });
            let audio = Arc::new(AudioRouter::new(Some(resource_dir)));
            let mut font_failed = false;
            if let Some(path) = settings.soundfont_path.as_ref() {
                if let Err(e) = audio.load(Some(path.into())) {
                    eprintln!("Saved SoundFont unavailable: {e}");
                    settings.soundfont_path = None;
                    font_failed = true;
                }
            }
            if font_failed && settings.selected_midi_id == "native" {
                settings.selected_midi_id.clear();
            } else if let Err(e) = audio.select(&settings.selected_midi_id) {
                eprintln!("Output unavailable: {e}");
                settings.selected_midi_id.clear();
            }
            audio.apply(Effect::Volume(settings.volume));
            audio.apply(Effect::Sustain(settings.always_sustain));
            let audio_error = font_failed || settings.selected_midi_id.is_empty();
            let engine = AppEngine::new(
                repo,
                prepare_score,
                audio,
                Arc::new(DesktopEvents(app.handle().clone())),
                settings,
                migration_error,
                audio_error,
            )?;
            app.manage(engine.clone());
            #[cfg(windows)]
            {
                let window = app
                    .get_webview_window("main")
                    .ok_or("Main window missing")?;
                crate::adapters::input::start(window.hwnd()?.0.cast(), engine)?;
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
            set_keyboard_suspended,
            pc_key_down,
            pc_key_up,
            key_ui_trace,
            piano_note_on,
            piano_note_off,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(move |handle, event| {
        if let tauri::RunEvent::Exit = event {
            handle.state::<Arc<AppEngine>>().shutdown();
        }
    });
}
