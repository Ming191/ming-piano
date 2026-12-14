use super::db::{list_user_songs_from_db, load_user_song_variant_from_db};
use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData};
use rusqlite::Connection;
use std::fs;
use std::path::Path;
pub fn load_catalog(
    data_dir: Option<&Path>,
    conn: &Connection,
) -> Result<Vec<SongCatalogItem>, String> {
    let mut list: Vec<SongCatalogItem> = match data_dir {
        Some(dir) => serde_json::from_str(
            &fs::read_to_string(dir.join("songs.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?,
        None => Vec::new(),
    };
    for item in list_user_songs_from_db(conn).map_err(|e| e.to_string())? {
        list.retain(|x| x.slug != item.slug);
        list.push(item);
    }
    Ok(list)
}

pub fn load_song(
    data_dir: Option<&Path>,
    conn: &Connection,
    slug: &str,
    layout: LayoutMode,
    mode: PlayMode,
) -> Result<SongData, String> {
    if slug.contains(['/', '\\', ':']) {
        return Err("Invalid song slug".into());
    }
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
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
    let mut song: SongData =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON {}: {}", filename, e))?;
    song.notes.sort_by(|a, b| {
        a.t_on
            .partial_cmp(&b.t_on)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(song)
}
