mod catalog;
pub mod db;
pub mod settings;

use crate::{application::ports::Repository, types::*};
use rusqlite::Connection;
use std::path::PathBuf;

pub(crate) struct SqliteLibrary {
    pub db: Connection,
    pub data_dir: Option<PathBuf>,
}

impl SqliteLibrary {
    fn transaction(
        &mut self,
        settings: Option<&AppSettings>,
        change: impl FnOnce(&Connection) -> Result<(), String>,
    ) -> Result<(), String> {
        let tx = self.db.transaction().map_err(|e| e.to_string())?;
        change(&tx)?;
        if let Some(s) = settings {
            db::save_settings_to_db(&tx, s)?;
        }
        tx.commit().map_err(|e| e.to_string())
    }
}

impl Repository for SqliteLibrary {
    fn catalog(&self) -> Result<Vec<SongCatalogItem>, String> {
        catalog::load_catalog(self.data_dir.as_deref(), &self.db)
    }
    fn load(&self, slug: &str, layout: LayoutMode, mode: PlayMode) -> Result<SongData, String> {
        catalog::load_song(self.data_dir.as_deref(), &self.db, slug, layout, mode)
    }
    fn save(&self, settings: &AppSettings) -> Result<(), String> {
        db::save_settings_to_db(&self.db, settings)
    }
    fn patch(&self, settings: &mut AppSettings, patch: SettingsPatch) -> Result<(), String> {
        settings::apply_patch(&self.db, settings, patch)
    }
    fn insert(
        &mut self,
        item: &SongCatalogItem,
        variants: &[SongData],
        settings: Option<&AppSettings>,
    ) -> Result<(), String> {
        self.transaction(settings, |tx| db::insert_song(tx, item, variants))
    }
    fn delete(&mut self, slug: &str, settings: Option<&AppSettings>) -> Result<(), String> {
        self.transaction(settings, |tx| db::delete_user_song_from_db(tx, slug))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_save_rolls_back_song_and_lyrics_deletion() {
        let db = db::open_db_at(std::path::Path::new(":memory:")).unwrap();
        db.execute(
            "INSERT INTO user_songs(slug,title) VALUES ('test','test')",
            [],
        )
        .unwrap();
        db::save_custom_lyric_to_db(&db, "test", 1, "test").unwrap();
        db.execute_batch("CREATE TRIGGER fail BEFORE INSERT ON app_settings BEGIN SELECT RAISE(ABORT,'blocked'); END").unwrap();
        let mut repo = SqliteLibrary { db, data_dir: None };
        assert!(repo.delete("test", Some(&AppSettings::default())).is_err());
        assert_eq!(
            repo.db
                .query_row("SELECT COUNT(*) FROM user_songs", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(db::get_custom_lyrics_from_db(&repo.db, "test").len(), 1);
    }
}
