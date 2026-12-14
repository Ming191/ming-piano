use ming_piano_lib::{
    adapters::{importer::prepare_score, persistence::db},
    types::{SongCatalogItem, SongData},
};
use std::path::Path;
pub fn import_score_file_to_db(
    path: &Path,
    conn: &mut rusqlite::Connection,
    reserved: &[SongCatalogItem],
) -> Result<(SongCatalogItem, Vec<SongData>), String> {
    let mut occupied = db::list_user_songs_from_db(conn).map_err(|e| e.to_string())?;
    occupied.extend_from_slice(reserved);
    let (item, songs) = prepare_score(path, &occupied)?;
    db::save_user_song_to_db(conn, &item, &songs)?;
    Ok((item, songs))
}
