use crate::importer::{delete_user_song, import_score_file};
use crate::score::{load_catalog, load_song, resolve_data_dir, user_songs_dir};
use crate::types::{LayoutMode, PlayMode, SongCatalogItem, SongData};
use std::path::{Path, PathBuf};
use tauri::AppHandle;

pub struct SongLibrary {
    data_dir: Option<PathBuf>,
    user_dir: PathBuf,
    pub catalog: Vec<SongCatalogItem>,
    pub active_song: Option<SongData>,
}

impl SongLibrary {
    pub fn new() -> Self {
        Self {
            data_dir: None,
            user_dir: user_songs_dir(),
            catalog: Vec::new(),
            active_song: None,
        }
    }

    pub fn init(&mut self, app: &AppHandle, slug: &str, layout: LayoutMode, mode: PlayMode) {
        self.data_dir = resolve_data_dir(app);
        self.refresh_catalog();
        if let Ok(song) = self.load_variant(slug, layout, mode) {
            self.active_song = Some(song);
        }
    }

    pub fn refresh_catalog(&mut self) {
        self.catalog = load_catalog(self.data_dir.as_deref(), &self.user_dir);
    }

    pub fn load_variant(
        &self,
        slug: &str,
        layout: LayoutMode,
        mode: PlayMode,
    ) -> Result<SongData, String> {
        load_song(self.data_dir.as_deref(), &self.user_dir, slug, layout, mode)
    }

    pub fn import_file(
        &mut self,
        source_path: &Path,
        layout: LayoutMode,
        mode: PlayMode,
    ) -> Result<(SongCatalogItem, SongData), String> {
        let (item, _) = import_score_file(source_path, &self.user_dir)?;
        self.refresh_catalog();
        let song = self.load_variant(&item.slug, layout, mode)?;
        self.active_song = Some(song.clone());
        Ok((item, song))
    }

    pub fn delete_custom(&mut self, slug: &str) -> Result<(), String> {
        delete_user_song(slug, &self.user_dir)?;
        self.refresh_catalog();
        Ok(())
    }
}
