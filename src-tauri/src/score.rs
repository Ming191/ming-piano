use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub fn user_songs_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ming-piano")
        .join("songs")
}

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

pub fn load_catalog(data_dir: Option<&Path>, user_dir: &Path) -> Vec<SongCatalogItem> {
    let mut list: Vec<SongCatalogItem> = data_dir
        .and_then(|d| fs::read_to_string(d.join("songs.json")).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();

    let user_cat: Vec<SongCatalogItem> = fs::read_to_string(user_dir.join("user_catalog.json"))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();

    for mut item in user_cat {
        item.is_custom = true;
        list.retain(|x| x.slug != item.slug);
        list.push(item);
    }
    list
}

pub fn load_song(
    data_dir: Option<&Path>,
    user_dir: &Path,
    slug: &str,
    layout: LayoutMode,
    mode: PlayMode,
) -> Result<SongData, String> {
    let layout_str = match layout {
        LayoutMode::Tkl => "tkl",
        LayoutMode::Full => "full",
    };
    let mode_str = match mode {
        PlayMode::Full => "full",
        PlayMode::Accomp => "accomp",
    };
    let filename = format!("{}_{}_{}.json", slug, layout_str, mode_str);

    let user_path = user_dir.join(&filename);
    let path = if user_path.is_file() {
        user_path
    } else if let Some(d) = data_dir {
        d.join(&filename)
    } else {
        return Err(format!("Song file not found: {}", filename));
    };

    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
    let mut song: SongData = serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON {}: {}", filename, e))?;
    song.notes.sort_by(|a, b| a.t_on.partial_cmp(&b.t_on).unwrap_or(std::cmp::Ordering::Equal));
    Ok(song)
}
