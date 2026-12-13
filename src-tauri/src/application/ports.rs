use crate::{domain::active_notes::Effect, types::*};
use std::path::{Path, PathBuf};

pub type PreparedSong = (SongCatalogItem, Vec<SongData>);
pub type ParseScore = fn(&Path, &[SongCatalogItem]) -> Result<PreparedSong, String>;

pub trait Repository: Send {
    fn catalog(&self) -> Result<Vec<SongCatalogItem>, String>;
    fn load(&self, slug: &str, layout: LayoutMode, mode: PlayMode) -> Result<SongData, String>;
    fn save(&self, settings: &AppSettings) -> Result<(), String>;
    fn patch(&self, settings: &mut AppSettings, patch: SettingsPatch) -> Result<(), String>;
    fn insert(
        &mut self,
        item: &SongCatalogItem,
        variants: &[SongData],
        settings: Option<&AppSettings>,
    ) -> Result<(), String>;
    fn delete(&mut self, slug: &str, settings: Option<&AppSettings>) -> Result<(), String>;
}

pub trait Events: Send + Sync {
    fn snapshot(&self, snapshot: EngineSnapshot);
    fn log(&self, log: LogEventPayload);
}

pub trait Audio: Send + Sync {
    fn apply(&self, effect: Effect);
    fn outputs(&self) -> Vec<MidiOutputInfo>;
    fn select(&self, id: &str) -> Result<(), String>;
    fn load(&self, path: Option<PathBuf>) -> Result<(), String>;
    fn label(&self) -> String;
    fn available(&self) -> bool;
    fn failed(&self) -> bool;
    fn reset(&self);
}
