use crate::db::{list_user_songs_from_db, load_user_song_variant_from_db};
use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData};
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub fn resolve_data_dir(app: &AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        candidates.push(res_dir.join("data"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("data"));
            candidates.push(exe_dir.join("resources").join("data"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("public").join("data"));
        candidates.push(cwd.join("..").join("public").join("data"));
        candidates.push(cwd.join("dist").join("data"));
    }

    candidates.into_iter().find(|p| p.join("songs.json").is_file())
}

pub fn load_catalog(data_dir: Option<&Path>, conn: &Connection) -> Vec<SongCatalogItem> {
    let mut list: Vec<SongCatalogItem> = data_dir
        .and_then(|d| fs::read_to_string(d.join("songs.json")).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();

    for item in list_user_songs_from_db(conn) {
        list.retain(|x| x.slug != item.slug);
        list.push(item);
    }
    list
}

pub fn load_song(
    data_dir: Option<&Path>,
    conn: &Connection,
    slug: &str,
    layout: LayoutMode,
    mode: PlayMode,
) -> Result<SongData, String> {
    if let Some(song) = load_user_song_variant_from_db(conn, slug, layout, mode)? {
        return Ok(song);
    }

    let layout_str = match layout {
        LayoutMode::Tkl => "tkl",
        LayoutMode::Full => "full",
    };
    let mode_str = match mode {
        PlayMode::Full => "full",
        PlayMode::Accomp => "accomp",
    };
    let filename = format!("{}_{}_{}.json", slug, layout_str, mode_str);

    let Some(d) = data_dir else {
        return Err(format!("Song file not found: {}", filename));
    };
    let path = d.join(&filename);
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
    let mut song: SongData = serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON {}: {}", filename, e))?;
    song.notes.sort_by(|a, b| a.t_on.partial_cmp(&b.t_on).unwrap_or(std::cmp::Ordering::Equal));
    Ok(song)
}
