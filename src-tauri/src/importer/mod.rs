mod eop;
mod keymap;
mod midi;
mod musicxml;

use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData, SongVariant};
use eop::EopParser;
use keymap::build_song_variant;
use midi::MidiParser;
use musicxml::MusicXmlParser;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct RawNote {
    pub t_on: f64,
    pub t_off: f64,
    pub midi: u8,
    pub hand: u8,
    pub vel: u8,
    pub measure: u32,
    pub lyric: String,
}

#[derive(Clone, Debug)]
pub struct RawScore {
    pub title: String,
    pub bpm: f64,
    pub time_sig: [u32; 2],
    pub measure_chords: HashMap<String, Vec<String>>,
    pub measure_lyrics: HashMap<String, String>,
    pub notes: Vec<RawNote>,
}

pub trait ScoreParser {
    fn parse(&self, path: &Path) -> Result<RawScore, String>;
}

fn parser_for_ext(ext: &str) -> Result<Box<dyn ScoreParser>, String> {
    match ext {
        "eop" => Ok(Box::new(EopParser)),
        "mid" | "midi" => Ok(Box::new(MidiParser)),
        "musicxml" | "xml" => Ok(Box::new(MusicXmlParser)),
        _ => Err(format!("Unsupported format: .{}", ext)),
    }
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if (ch == ' ' || ch == '-' || ch == '_') && !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() {
        "imported_song".to_string()
    } else {
        out
    }
}

pub fn import_score_file(
    source_path: &Path,
    user_songs_dir: &Path,
) -> Result<(SongCatalogItem, Vec<SongData>), String> {
    let ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let parser = parser_for_ext(&ext)?;
    let raw = parser.parse(source_path)?;

    if raw.notes.is_empty() {
        return Err("No playable notes found in file".to_string());
    }

    fs::create_dir_all(user_songs_dir).map_err(|e| e.to_string())?;
    let slug = slugify(&raw.title);
    let mut variants = Vec::new();
    let mut songs = Vec::new();

    for layout in [LayoutMode::Tkl, LayoutMode::Full] {
        for mode in [PlayMode::Full, PlayMode::Accomp] {
            let song = build_song_variant(&raw, &slug, layout, mode);
            let layout_str = match layout {
                LayoutMode::Tkl => "tkl",
                LayoutMode::Full => "full",
            };
            let mode_str = match mode {
                PlayMode::Full => "full",
                PlayMode::Accomp => "accomp",
            };
            let fname = format!("{}_{}_{}.json", slug, layout_str, mode_str);
            let out_path = user_songs_dir.join(&fname);
            let json = serde_json::to_string(&song).map_err(|e| e.to_string())?;
            fs::write(out_path, json).map_err(|e| e.to_string())?;
            variants.push(SongVariant {
                layout,
                mode,
                file: format!("user/{}", fname),
                note_count: song.notes.len(),
            });
            songs.push(song);
        }
    }

    let catalog_item = SongCatalogItem {
        slug: slug.clone(),
        title: raw.title,
        is_custom: true,
        variants,
    };

    let cat_path = user_songs_dir.join("user_catalog.json");
    let mut user_cat: Vec<SongCatalogItem> = fs::read_to_string(&cat_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    user_cat.retain(|c| c.slug != slug);
    user_cat.push(catalog_item.clone());
    if let Ok(cat_json) = serde_json::to_string_pretty(&user_cat) {
        let _ = fs::write(cat_path, cat_json);
    }

    Ok((catalog_item, songs))
}

pub fn delete_user_song(slug: &str, user_songs_dir: &Path) -> Result<(), String> {
    let cat_path = user_songs_dir.join("user_catalog.json");
    let mut user_cat: Vec<SongCatalogItem> = fs::read_to_string(&cat_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let prev_len = user_cat.len();
    user_cat.retain(|c| c.slug != slug);
    if user_cat.len() == prev_len {
        return Err("Bài hát mặc định không thể xóa".to_string());
    }

    for layout in ["tkl", "full"] {
        for mode in ["full", "accomp"] {
            let p = user_songs_dir.join(format!("{}_{}_{}.json", slug, layout, mode));
            let _ = fs::remove_file(p);
        }
    }

    let cat_json = serde_json::to_string_pretty(&user_cat).map_err(|e| e.to_string())?;
    fs::write(cat_path, cat_json).map_err(|e| e.to_string())?;
    Ok(())
}
