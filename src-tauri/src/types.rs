use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    Tkl,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayMode {
    Full,
    Accomp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HandRole {
    Rh,
    Lh,
    Both,
    Unused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongVariant {
    pub layout: LayoutMode,
    pub mode: PlayMode,
    pub file: String,
    pub note_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongCatalogItem {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub is_custom: bool,
    pub variants: Vec<SongVariant>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeymapEntry {
    pub scancode: u32,
    pub midi: u8,
    pub note_name: String,
    pub hand: HandRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreNote {
    pub t_on: f64,
    pub t_off: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tied_from_previous: bool,
    pub midi: u8,
    pub note_name: String,
    pub hand: u8,
    pub vel: u8,
    pub scancode: u32,
    pub web_code: String,
    pub measure: u32,
    pub lyric: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongData {
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub time_sig: [u32; 2],
    pub layout: LayoutMode,
    pub mode: PlayMode,
    pub measure_chords: HashMap<String, Vec<String>>,
    pub measure_lyrics: HashMap<String, String>,
    pub keymap: HashMap<String, KeymapEntry>,
    pub notes: Vec<ScoreNote>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LabelMode {
    Keys,
    Notes,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub dark: bool,
    #[serde(default = "default_locale")]
    pub locale: String,
    pub selected_slug: String,
    pub layout: LayoutMode,
    pub mode: PlayMode,
    pub label_mode: LabelMode,
    pub always_sustain: bool,
    pub show_waterfall: bool,
    pub show_lyrics: bool,
    pub show_guide: bool,
    pub volume: f32,
    pub speed: f64,
    pub transpose: i32,
    pub selected_midi_id: String,
    pub soundfont_path: Option<String>,
}

fn default_locale() -> String {
    "vi".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            dark: false,
            locale: "vi".to_string(),
            selected_slug: "camonnguoidathuccungtoi".to_string(),
            layout: LayoutMode::Tkl,
            mode: PlayMode::Full,
            label_mode: LabelMode::Keys,
            always_sustain: false,
            show_waterfall: true,
            show_lyrics: true,
            show_guide: true,
            volume: 0.85,
            speed: 1.0,
            transpose: 0,
            selected_midi_id: "native".to_string(),
            soundfont_path: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub dark: Option<bool>,
    pub locale: Option<String>,
    pub label_mode: Option<LabelMode>,
    pub always_sustain: Option<bool>,
    pub show_waterfall: Option<bool>,
    pub show_lyrics: Option<bool>,
    pub show_guide: Option<bool>,
    pub volume: Option<f32>,
    pub speed: Option<f64>,
    pub transpose: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MidiOutputInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoMidiNote {
    pub midi: u8,
    pub hand: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyUiTrace {
    pub id: u64,
    pub code: String,
    pub down: bool,
    pub sent_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineSnapshot {
    pub selected_midi_id: String,
    pub soundfont_path: Option<String>,
    pub seq: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_trace: Option<KeyUiTrace>,
    pub is_playing: bool,
    pub current_ms: f64,
    pub total_duration_ms: f64,
    pub current_measure: u32,
    pub sustain: bool,
    pub audio_backend: String,
    pub soundfont_name: Option<String>,
    pub pianissimo_available: bool,
    pub auto_codes: Vec<String>,
    pub auto_midis: Vec<AutoMidiNote>,
    pub user_codes: Vec<String>,
    pub user_midis: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSongResponse {
    pub seq: u64,
    pub selected: bool,
    pub catalog: Vec<SongCatalogItem>,
    pub song: Option<SongData>,
    pub slug: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSelectionPayload {
    pub seq: u64,
    pub song: SongData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEventPayload {
    pub level: String,
    pub event: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapPayload {
    pub audio_error: bool,
    pub settings: AppSettings,
    pub catalog: Vec<SongCatalogItem>,
    pub song: Option<SongData>,
    pub midi_outputs: Vec<MidiOutputInfo>,
    pub snapshot: EngineSnapshot,
    pub migration_error: Option<String>,
}
