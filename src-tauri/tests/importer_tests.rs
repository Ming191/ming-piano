use ming_piano_lib::db::{
    get_custom_lyrics_from_db, open_db_at, save_custom_lyric_to_db,
};
use ming_piano_lib::importer::{delete_user_song, import_score_file_to_db};
use std::path::Path;

#[test]
fn imports_saves_lyrics_and_deletes_in_sqlite() {
    let tmp_db = std::env::temp_dir().join("ming_piano_sqlite_test.db");
    let _ = std::fs::remove_file(&tmp_db);
    let mut conn = open_db_at(&tmp_db).expect("open sqlite");

    let xml_path = Path::new(r"e:\eop\congidephon.musicxml");
    if xml_path.is_file() {
        let (cat, songs) =
            import_score_file_to_db(xml_path, &mut conn, &[]).expect("MusicXML import failed");
        assert_eq!(songs.len(), 4);
        assert!(!songs[0].notes.is_empty());
        assert!(cat.is_custom);

        save_custom_lyric_to_db(&conn, &cat.slug, 1, "Test lyric").expect("save lyric");
        let lyrics = get_custom_lyrics_from_db(&conn, &cat.slug);
        assert_eq!(lyrics.get("1").map(String::as_str), Some("Test lyric"));

        delete_user_song(&cat.slug, &conn).expect("Delete imported song failed");
        assert!(delete_user_song(&cat.slug, &conn).is_err());
    }

    let mid_path = Path::new(r"e:\eop\D B_o Thi Tit H_m Nay M_a - Grey D  quynhon20.mid");
    if mid_path.is_file() {
        let (_, songs) = import_score_file_to_db(mid_path, &mut conn, &[]).expect("MIDI import failed");
        assert_eq!(songs.len(), 4);
        assert!(!songs[0].notes.is_empty());
    }

    let eop_path = Path::new(r"e:\eop\OpenPiano\Dont-Panic-Cun-Kou-Wu-Lao-Er.eop");
    if eop_path.is_file() {
        let (_, songs) = import_score_file_to_db(eop_path, &mut conn, &[]).expect("EOP import failed");
        assert_eq!(songs.len(), 4);
        assert!(!songs[0].notes.is_empty());
    }

    let db_major_mid = Path::new(
        r"C:\Users\nguye\.gemini\antigravity\brain\c532f6d3-1097-4838-9d6b-dcbd80c17f0c\.user_uploaded\media_1796847350361_714c4563.mid",
    );
    if db_major_mid.is_file() {
        let (_, songs) =
            import_score_file_to_db(db_major_mid, &mut conn, &[]).expect("Db major MIDI import failed");
        let tkl_full = &songs[0];
        assert!(tkl_full.notes.iter().all(|n| n.scancode != 0));
    }

    drop(conn);
    let _ = std::fs::remove_file(&tmp_db);
}
