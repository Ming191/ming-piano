use crate::importer::{delete_user_song, import_score_file_to_db};
use crate::score::{load_catalog, load_song, resolve_data_dir};
use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

pub struct SongLibrary {
    data_dir: Option<PathBuf>,
    pub catalog: Vec<SongCatalogItem>,
    pub active_song: Option<SongData>,
}

impl SongLibrary {
    pub fn new() -> Self {
        Self {
            data_dir: None,
            catalog: Vec::new(),
            active_song: None,
        }
    }

    pub fn init(
        &mut self,
        app: &AppHandle,
        conn: &Connection,
        slug: &str,
        layout: LayoutMode,
        mode: PlayMode,
    ) {
        self.data_dir = resolve_data_dir(app);
        self.refresh_catalog(conn);
        if let Ok(song) = self.load_variant(conn, slug, layout, mode) {
            self.active_song = Some(song);
        }
    }

    pub fn refresh_catalog(&mut self, conn: &Connection) {
        self.catalog = load_catalog(self.data_dir.as_deref(), conn);
    }

    pub fn load_variant(
        &self,
        conn: &Connection,
        slug: &str,
        layout: LayoutMode,
        mode: PlayMode,
    ) -> Result<SongData, String> {
        load_song(self.data_dir.as_deref(), conn, slug, layout, mode)
    }

    pub fn import_file(
        &mut self,
        conn: &mut Connection,
        source_path: &Path,
        layout: LayoutMode,
        mode: PlayMode,
    ) -> Result<(SongCatalogItem, SongData), String> {
        let (item, _) = import_score_file_to_db(source_path, conn, &self.catalog)?;
        self.refresh_catalog(conn);
        let song = self.load_variant(conn, &item.slug, layout, mode)?;
        self.active_song = Some(song.clone());
        Ok((item, song))
    }

    pub fn delete_custom(&mut self, conn: &Connection, slug: &str) -> Result<(), String> {
        delete_user_song(slug, conn)?;
        self.refresh_catalog(conn);
        Ok(())
    }
}
