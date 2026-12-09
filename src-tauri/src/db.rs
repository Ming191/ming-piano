use crate::types::{AppSettings, LayoutMode, PlayMode, SongCatalogItem, SongData, SongVariant};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn db_file_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("ming-piano").join("ming-piano.db")
}

pub fn open_db_at(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS app_settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS user_songs (
            slug TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            created_at INTEGER NOT NULL DEFAULT (unixepoch())
        );
        CREATE TABLE IF NOT EXISTS user_song_variants (
            slug TEXT NOT NULL,
            layout TEXT NOT NULL,
            mode TEXT NOT NULL,
            note_count INTEGER NOT NULL,
            payload_json TEXT NOT NULL,
            PRIMARY KEY (slug, layout, mode),
            FOREIGN KEY (slug) REFERENCES user_songs(slug) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS custom_lyrics (
            song_slug TEXT NOT NULL,
            measure_num INTEGER NOT NULL,
            lyric TEXT NOT NULL,
            PRIMARY KEY (song_slug, measure_num)
        );
        ",
    )
    .map_err(|e| e.to_string())?;
    Ok(conn)
}

pub fn open_default_db() -> Result<Connection, String> {
    open_db_at(&db_file_path())
}

pub fn load_settings_from_db(conn: &Connection) -> Option<AppSettings> {
    let raw: Option<String> = conn
        .query_row("SELECT json FROM app_settings WHERE id = 1", [], |r| r.get(0))
        .optional()
        .ok()
        .flatten();
    raw.and_then(|s| serde_json::from_str(&s).ok())
}

pub fn save_settings_to_db(conn: &Connection, settings: &AppSettings) -> Result<(), String> {
    let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO app_settings (id, json) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET json = excluded.json",
        params![json],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_user_song_to_db(
    conn: &mut Connection,
    item: &SongCatalogItem,
    variants: &[SongData],
) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO user_songs (slug, title) VALUES (?1, ?2)
         ON CONFLICT(slug) DO UPDATE SET title = excluded.title",
        params![item.slug, item.title],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "DELETE FROM user_song_variants WHERE slug = ?1",
        params![item.slug],
    )
    .map_err(|e| e.to_string())?;

    for song in variants {
        let layout_str = match song.layout {
            LayoutMode::Tkl => "tkl",
            LayoutMode::Full => "full",
        };
        let mode_str = match song.mode {
            PlayMode::Full => "full",
            PlayMode::Accomp => "accomp",
        };
        let json = serde_json::to_string(song).map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO user_song_variants (slug, layout, mode, note_count, payload_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                item.slug,
                layout_str,
                mode_str,
                song.notes.len() as i64,
                json
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())
}

pub fn list_user_songs_from_db(conn: &Connection) -> Vec<SongCatalogItem> {
    let Ok(mut stmt) = conn.prepare("SELECT slug, title FROM user_songs ORDER BY created_at ASC")
    else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    }) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for row in rows.flatten() {
        let (slug, title) = row;
        let mut variants = Vec::new();
        if let Ok(mut vstmt) = conn.prepare(
            "SELECT layout, mode, note_count FROM user_song_variants WHERE slug = ?1",
        ) {
            if let Ok(vrows) = vstmt.query_map(params![slug], |vr| {
                Ok((
                    vr.get::<_, String>(0)?,
                    vr.get::<_, String>(1)?,
                    vr.get::<_, i64>(2)?,
                ))
            }) {
                for vr in vrows.flatten() {
                    let layout = if vr.0 == "full" {
                        LayoutMode::Full
                    } else {
                        LayoutMode::Tkl
                    };
                    let mode = if vr.1 == "accomp" {
                        PlayMode::Accomp
                    } else {
                        PlayMode::Full
                    };
                    variants.push(SongVariant {
                        layout,
                        mode,
                        file: format!("sqlite://{}_{}_{}", slug, vr.0, vr.1),
                        note_count: vr.2.max(0) as usize,
                    });
                }
            }
        }
        out.push(SongCatalogItem {
            slug,
            title,
            is_custom: true,
            variants,
        });
    }
    out
}

pub fn load_user_song_variant_from_db(
    conn: &Connection,
    slug: &str,
    layout: LayoutMode,
    mode: PlayMode,
) -> Result<Option<SongData>, String> {
    let layout_str = match layout {
        LayoutMode::Tkl => "tkl",
        LayoutMode::Full => "full",
    };
    let mode_str = match mode {
        PlayMode::Full => "full",
        PlayMode::Accomp => "accomp",
    };
    let json: Option<String> = conn
        .query_row(
            "SELECT payload_json FROM user_song_variants WHERE slug = ?1 AND layout = ?2 AND mode = ?3",
            params![slug, layout_str, mode_str],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;

    match json {
        Some(raw) => {
            let mut song: SongData = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            song.notes.sort_by(|a, b| {
                a.t_on
                    .partial_cmp(&b.t_on)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            Ok(Some(song))
        }
        None => Ok(None),
    }
}

pub fn delete_user_song_from_db(conn: &Connection, slug: &str) -> Result<(), String> {
    let affected = conn
        .execute("DELETE FROM user_songs WHERE slug = ?1", params![slug])
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err("Bài hát mặc định không thể xóa".to_string());
    }
    let _ = conn.execute("DELETE FROM custom_lyrics WHERE song_slug = ?1", params![slug]);
    Ok(())
}

pub fn get_custom_lyrics_from_db(
    conn: &Connection,
    song_slug: &str,
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(mut stmt) =
        conn.prepare("SELECT measure_num, lyric FROM custom_lyrics WHERE song_slug = ?1")
    else {
        return map;
    };
    if let Ok(rows) = stmt.query_map(params![song_slug], |r| {
        Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?))
    }) {
        for row in rows.flatten() {
            map.insert(row.0.to_string(), row.1);
        }
    }
    map
}

pub fn save_custom_lyric_to_db(
    conn: &Connection,
    song_slug: &str,
    measure_num: u32,
    lyric: &str,
) -> Result<(), String> {
    let trimmed = lyric.trim();
    if trimmed.is_empty() {
        conn.execute(
            "DELETE FROM custom_lyrics WHERE song_slug = ?1 AND measure_num = ?2",
            params![song_slug, measure_num],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "INSERT INTO custom_lyrics (song_slug, measure_num, lyric) VALUES (?1, ?2, ?3)
             ON CONFLICT(song_slug, measure_num) DO UPDATE SET lyric = excluded.lyric",
            params![song_slug, measure_num, trimmed],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// One-time migration from legacy JSON files (settings.json + user_catalog.json) into SQLite.
pub fn migrate_legacy_json(conn: &mut Connection) {
    if load_settings_from_db(conn).is_none() {
        let legacy_settings = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ming-piano")
            .join("settings.json");
        if let Ok(raw) = fs::read_to_string(&legacy_settings) {
            if let Ok(s) = serde_json::from_str::<AppSettings>(&raw) {
                let _ = save_settings_to_db(conn, &s);
            }
        }
    }

    let legacy_songs_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ming-piano")
        .join("songs");
    let legacy_cat = legacy_songs_dir.join("user_catalog.json");
    if let Ok(raw_cat) = fs::read_to_string(&legacy_cat) {
        if let Ok(items) = serde_json::from_str::<Vec<SongCatalogItem>>(&raw_cat) {
            for item in items {
                let mut variants = Vec::new();
                for layout in ["tkl", "full"] {
                    for mode in ["full", "accomp"] {
                        let p = legacy_songs_dir.join(format!("{}_{}_{}.json", item.slug, layout, mode));
                        if let Ok(raw_song) = fs::read_to_string(&p) {
                            if let Ok(song) = serde_json::from_str::<SongData>(&raw_song) {
                                variants.push(song);
                            }
                        }
                    }
                }
                if !variants.is_empty() && save_user_song_to_db(conn, &item, &variants).is_ok() {
                    for layout in ["tkl", "full"] {
                        for mode in ["full", "accomp"] {
                            let _ = fs::remove_file(
                                legacy_songs_dir.join(format!("{}_{}_{}.json", item.slug, layout, mode)),
                            );
                        }
                    }
                }
            }
            let _ = fs::remove_file(&legacy_cat);
        }
    }
}
