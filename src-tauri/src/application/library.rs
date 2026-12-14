use super::engine::{AppEngine, State};
use crate::{domain::score::Score, types::*};
use std::path::Path;

#[derive(Debug)]
pub enum LibraryError {
    InvalidScore(String),
    Storage(String),
}

impl State {
    fn select(&mut self, settings: AppSettings, score: Option<Score>) {
        self.selection += 1;
        self.settings = settings;
        self.playback.select(score, &mut self.notes);
        self.last_tick = None;
    }
}

impl AppEngine {
    pub fn select_song(
        &self,
        slug: String,
        layout: LayoutMode,
        mode: PlayMode,
    ) -> Result<SongSelectionPayload, LibraryError> {
        let db = self.repository.lock().unwrap();
        let mut settings = {
            let s = self.state.lock().unwrap();
            if !s.catalog.iter().any(|item| item.slug == slug) {
                return Err(LibraryError::InvalidScore("Unknown song".into()));
            }
            s.settings.clone()
        };
        let song = db
            .load(&slug, layout, mode)
            .map_err(LibraryError::InvalidScore)?;
        let score = Score::new(song.clone());
        settings.selected_slug = slug;
        settings.layout = layout;
        settings.mode = mode;
        db.save(&settings).map_err(LibraryError::Storage)?;
        let mut s = self.state.lock().unwrap();
        let retired = s.playback.shared_song();
        s.select(settings, Some(score));
        let seq = self.publish(&mut s, None).seq;
        drop(s);
        drop(retired);
        Ok(SongSelectionPayload { song, seq })
    }

    pub fn selection_generation(&self) -> u64 {
        self.state.lock().unwrap().selection
    }

    pub fn import_song_path(
        &self,
        path: &Path,
        generation: u64,
    ) -> Result<ImportSongResponse, LibraryError> {
        let _import = self.imports.lock().unwrap();
        let reserved = self.state.lock().unwrap().catalog.clone();
        let (item, mut variants) =
            (self.parse)(path, &reserved).map_err(LibraryError::InvalidScore)?;
        // Selection, settings writes and library commits share a repository order.
        // Parsing, variant generation, SQLite and indexing never hold the realtime lock.
        let mut db = self.repository.lock().unwrap();
        let (selected, mut settings, mut catalog) = {
            let s = self.state.lock().unwrap();
            (
                s.selection == generation,
                s.settings.clone(),
                s.catalog.clone(),
            )
        };
        let index = variants
            .iter()
            .position(|v| v.layout == settings.layout && v.mode == settings.mode)
            .ok_or_else(|| LibraryError::InvalidScore("Missing score variant".into()))?;
        settings.selected_slug = item.slug.clone();
        db.insert(&item, &variants, selected.then_some(&settings))
            .map_err(LibraryError::Storage)?;
        let slug = selected.then(|| item.slug.clone());
        catalog.push(item);
        let song = selected.then(|| variants.swap_remove(index));
        let score = song.clone().map(Score::new);
        let mut s = self.state.lock().unwrap();
        let retired = s.playback.shared_song();
        s.catalog = catalog.clone();
        if selected {
            s.select(settings, score);
        }
        let seq = self.publish(&mut s, None).seq;
        drop(s);
        drop(retired);
        Ok(ImportSongResponse {
            seq,
            selected,
            catalog,
            song,
            slug,
        })
    }

    pub fn delete_song(&self, slug: String) -> Result<ImportSongResponse, LibraryError> {
        let mut db = self.repository.lock().unwrap();
        let (mut settings, mut catalog) = {
            let s = self.state.lock().unwrap();
            (s.settings.clone(), s.catalog.clone())
        };
        if !catalog
            .iter()
            .any(|item| item.is_custom && item.slug == slug)
        {
            return Err(LibraryError::Storage("Not a custom song".into()));
        }
        catalog.retain(|item| item.slug != slug);
        let selected = settings.selected_slug == slug;
        // Removing the active song leaves an explicit empty selection.
        if selected {
            settings.selected_slug.clear();
        }
        db.delete(&slug, selected.then_some(&settings))
            .map_err(LibraryError::Storage)?;
        let mut s = self.state.lock().unwrap();
        let retired = s.playback.shared_song();
        s.catalog = catalog.clone();
        if selected {
            s.select(settings, None);
        }
        let seq = self.publish(&mut s, None).seq;
        drop(s);
        drop(retired);
        Ok(ImportSongResponse {
            seq,
            selected,
            catalog,
            song: None,
            slug: None,
        })
    }
}
