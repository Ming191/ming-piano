use super::db::{load_settings_from_db, save_settings_to_db};
use crate::types::{AppSettings, SettingsPatch};
use rusqlite::Connection;

pub fn load_settings(conn: &Connection) -> Result<AppSettings, String> {
    let mut parsed = load_settings_from_db(conn)?.unwrap_or_default();
    if parsed.locale != "en" && parsed.locale != "vi" {
        parsed.locale = "vi".to_string();
    }
    parsed.volume = parsed.volume.clamp(0.0, 1.0);
    parsed.speed = parsed.speed.clamp(0.25, 2.0);
    parsed.transpose = parsed.transpose.clamp(-12, 12);
    Ok(parsed)
}

pub fn apply_patch(
    conn: &Connection,
    current: &mut AppSettings,
    patch: SettingsPatch,
) -> Result<(), String> {
    let mut settings = current.clone();
    if let Some(v) = patch.dark {
        settings.dark = v;
    }
    if let Some(v) = patch.locale {
        if v == "en" || v == "vi" {
            settings.locale = v;
        }
    }
    if let Some(v) = patch.label_mode {
        settings.label_mode = v;
    }
    if let Some(v) = patch.always_sustain {
        settings.always_sustain = v;
    }
    if let Some(v) = patch.show_waterfall {
        settings.show_waterfall = v;
    }
    if let Some(v) = patch.show_lyrics {
        settings.show_lyrics = v;
    }
    if let Some(v) = patch.show_guide {
        settings.show_guide = v;
    }
    if let Some(v) = patch.volume {
        settings.volume = v.clamp(0.0, 1.0);
    }
    if let Some(v) = patch.speed {
        settings.speed = v.clamp(0.25, 2.0);
    }
    if let Some(v) = patch.transpose {
        settings.transpose = v.clamp(-12, 12);
    }
    save_settings_to_db(conn, &settings)?;
    *current = settings;
    Ok(())
}
