mod eop;
pub(crate) mod keymap;
mod midi;
mod musicxml;

use crate::db::{delete_user_song_from_db, save_user_song_to_db};
use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData, SongVariant};
use eop::EopParser;
use keymap::build_song_variant;
use midi::MidiParser;
use musicxml::MusicXmlParser;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct RawNote {
    pub t_on: f64,
    pub t_off: f64,
    pub tied_from_previous: bool,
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

pub fn import_score_file_to_db(
    source_path: &Path,
    conn: &mut Connection,
    reserved: &[SongCatalogItem],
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

    let base_slug = slugify(&raw.title);
    let mut occupied: HashSet<String> = reserved.iter().map(|item| item.slug.clone()).collect();
    {
        let mut stmt = conn
            .prepare("SELECT slug FROM user_songs")
            .map_err(|e| e.to_string())?;
        for row in stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| e.to_string())?
        {
            occupied.insert(row.map_err(|e| e.to_string())?);
        }
    }
    let mut slug = base_slug.clone();
    let mut suffix = 2;
    while occupied.contains(&slug) {
        slug = format!("{base_slug}_{suffix}");
        suffix += 1;
    }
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
            variants.push(SongVariant {
                layout,
                mode,
                file: format!("sqlite://{}_{}_{}", slug, layout_str, mode_str),
                note_count: song.notes.len(),
            });
            songs.push(song);
        }
    }

    let catalog_item = SongCatalogItem {
        slug,
        title: raw.title,
        is_custom: true,
        variants,
    };

    save_user_song_to_db(conn, &catalog_item, &songs)?;
    Ok((catalog_item, songs))
}

pub fn delete_user_song(slug: &str, conn: &Connection) -> Result<(), String> {
    delete_user_song_from_db(conn, slug)
}
