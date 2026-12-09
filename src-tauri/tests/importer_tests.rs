use ming_piano_lib::importer::{delete_user_song, import_score_file};
use std::path::Path;

#[test]
fn imports_and_deletes_musicxml_midi_and_eop_if_present() {
    let tmp = std::env::temp_dir().join("ming_piano_import_integration_test");
    let _ = std::fs::remove_dir_all(&tmp);

    let xml_path = Path::new(r"e:\eop\congidephon.musicxml");
    if xml_path.is_file() {
        let (cat, songs) = import_score_file(xml_path, &tmp).expect("MusicXML import failed");
        assert_eq!(songs.len(), 4);
        assert!(!songs[0].notes.is_empty());
        assert!(cat.is_custom);
        assert_eq!(cat.variants.len(), 4);

        delete_user_song(&cat.slug, &tmp).expect("Delete imported song failed");
        assert!(delete_user_song(&cat.slug, &tmp).is_err());
    }

    let mid_path = Path::new(r"e:\eop\D B_o Thi Tit H_m Nay M_a - Grey D  quynhon20.mid");
    if mid_path.is_file() {
        let (_, songs) = import_score_file(mid_path, &tmp).expect("MIDI import failed");
        assert_eq!(songs.len(), 4);
        assert!(!songs[0].notes.is_empty());
    }

    let eop_path = Path::new(r"e:\eop\OpenPiano\Dont-Panic-Cun-Kou-Wu-Lao-Er.eop");
    if eop_path.is_file() {
        let (_, songs) = import_score_file(eop_path, &tmp).expect("EOP import failed");
        assert_eq!(songs.len(), 4);
        assert!(!songs[0].notes.is_empty());
    }

    let _ = std::fs::remove_dir_all(&tmp);
}
