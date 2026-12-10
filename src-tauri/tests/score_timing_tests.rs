use ming_piano_lib::{db::open_db_at, importer::import_score_file_to_db, types::SongData};

fn import_fixture(name: &str, data: &[u8]) -> SongData {
    let path =
        std::env::temp_dir().join(format!("ming-piano-timing-{}-{name}", std::process::id()));
    std::fs::write(&path, data).unwrap();
    let mut db = open_db_at(std::path::Path::new(":memory:")).unwrap();
    let result = import_score_file_to_db(&path, &mut db, &[]);
    std::fs::remove_file(path).unwrap();
    result.unwrap().1.remove(0)
}

#[test]
fn multipart_musicxml_imports_simultaneous_hands() {
    let xml = br#"<score-partwise version="4.0">
        <part-list>
            <score-part id="P1"><part-name>Upper</part-name></score-part>
            <score-part id="P2"><part-name>Lower</part-name></score-part>
        </part-list>
        <part id="P1"><measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note></measure></part>
        <part id="P2"><measure number="1"><note><pitch><step>C</step><octave>3</octave></pitch><duration>1</duration></note></measure></part>
    </score-partwise>"#;
    let song = import_fixture("parts.musicxml", xml);
    let mut hands: Vec<_> = song
        .notes
        .iter()
        .map(|note| (note.hand, note.t_on))
        .collect();
    hands.sort_by_key(|&(hand, _)| hand);
    assert_eq!(hands, [(0, 2000.0), (1, 2000.0)]);
}

#[test]
fn musicxml_tempo_change_applies_at_same_beat_in_both_parts() {
    let xml = br#"<score-partwise version="4.0">
        <part-list>
            <score-part id="P1"><part-name>Upper</part-name></score-part>
            <score-part id="P2"><part-name>Lower</part-name></score-part>
        </part-list>
        <part id="P1"><measure number="1">
            <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
            <direction><sound tempo="60"/></direction>
            <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration></note>
        </measure></part>
        <part id="P2"><measure number="1">
            <note><pitch><step>C</step><octave>3</octave></pitch><duration>1</duration></note>
            <note><pitch><step>D</step><octave>3</octave></pitch><duration>1</duration></note>
        </measure></part>
    </score-partwise>"#;
    let song = import_fixture("tempo.musicxml", xml);
    let times: Vec<_> = song
        .notes
        .iter()
        .map(|note| (note.t_on, note.t_off))
        .collect();
    assert_eq!(
        times,
        [
            (2000.0, 2500.0),
            (2000.0, 2500.0),
            (2500.0, 3500.0),
            (2500.0, 3500.0)
        ]
    );
}

#[test]
fn smpte_ticks_are_physical_time_even_with_tempo_event() {
    // 25 frames/s, 40 ticks/frame, note duration 1,000 ticks, tempo 250,000 us/beat.
    let midi = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\xe7\x28MTrk\x00\x00\x00\x14\x00\xff\x51\x03\x03\xd0\x90\x00\x90\x3c\x40\x87\x68\x80\x3c\x00\x00\xff\x2f\x00";
    let song = import_fixture("smpte.mid", midi);
    assert_eq!(song.notes.len(), 1);
    assert_eq!((song.notes[0].t_on, song.notes[0].t_off), (2000.0, 3000.0));
}
