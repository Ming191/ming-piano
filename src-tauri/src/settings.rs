use crate::types::{AppSettings, SettingsPatch};
use std::fs;
use std::path::PathBuf;

fn settings_file_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("ming-piano").join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_file_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    let mut parsed: AppSettings = serde_json::from_str(&raw).unwrap_or_default();
    if parsed.selected_midi_id == "web" {
        parsed.selected_midi_id = "native".to_string();
    }
    parsed.volume = parsed.volume.clamp(0.0, 1.0);
    parsed.speed = parsed.speed.clamp(0.25, 2.0);
    parsed.transpose = parsed.transpose.clamp(-12, 12);
    parsed
}

pub fn save_settings(settings: &AppSettings) {
    let path = settings_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}

pub fn apply_patch(settings: &mut AppSettings, patch: SettingsPatch) {
    if let Some(v) = patch.dark {
        settings.dark = v;
    }
    if let Some(v) = patch.selected_slug {
        settings.selected_slug = v;
    }
    if let Some(v) = patch.layout {
        settings.layout = v;
    }
    if let Some(v) = patch.mode {
        settings.mode = v;
    }
    if let Some(v) = patch.show_note_names {
        settings.show_note_names = v;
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
    if let Some(v) = patch.selected_midi_id {
        settings.selected_midi_id = v;
    }
    if let Some(v) = patch.soundfont_path {
        settings.soundfont_path = v;
    }
    save_settings(settings);
}
