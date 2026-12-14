mod common;
use common::import_score_file_to_db;
use ming_piano_lib::adapters::persistence::db::{
    delete_user_song_from_db, get_custom_lyrics_from_db, open_db_at, save_custom_lyric_to_db,
};

#[test]
fn imports_saves_lyrics_and_deletes_in_sqlite() {
    let path = std::env::temp_dir().join(format!("ming-lyrics-{}.musicxml", std::process::id()));
    std::fs::write(&path, r#"<score-partwise><part id="P1"><measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note></measure></part></score-partwise>"#).unwrap();
    let mut conn = open_db_at(std::path::Path::new(":memory:")).unwrap();
    let (cat, songs) = import_score_file_to_db(&path, &mut conn, &[]).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(songs.len(), 4);
    assert!(!songs[0].notes.is_empty());
    assert!(cat.is_custom);
    save_custom_lyric_to_db(&conn, &cat.slug, 1, "Test lyric").unwrap();
    assert_eq!(
        get_custom_lyrics_from_db(&conn, &cat.slug)
            .get("1")
            .map(String::as_str),
        Some("Test lyric")
    );
    delete_user_song_from_db(&conn, &cat.slug).unwrap();
    assert!(delete_user_song_from_db(&conn, &cat.slug).is_err());
}
