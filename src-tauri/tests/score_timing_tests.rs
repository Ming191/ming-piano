use ming_piano_lib::{adapters::importer::prepare_score, types::SongData};

fn import_fixture(name: &str, data: &[u8]) -> SongData {
    import_variants(name, data).remove(0)
}

fn import_variants(name: &str, data: &[u8]) -> Vec<SongData> {
    let path =
        std::env::temp_dir().join(format!("ming-piano-timing-{}-{name}", std::process::id()));
    std::fs::write(&path, data).unwrap();
    let result = prepare_score(&path, &[]);
    std::fs::remove_file(path).unwrap();
    result.unwrap().1
}

#[test]
fn imports_musescore_musicxml_with_public_doctype() {
    let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE score-partwise PUBLIC "-//Recordare//DTD MusicXML 4.0 Partwise//EN" "http://www.musicxml.org/dtds/partwise.dtd">
<score-partwise version="4.0">
    <part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
    <part id="P1"><measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note></measure></part>
</score-partwise>"#;
    assert_eq!(import_fixture("musescore.musicxml", xml).notes.len(), 1);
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

#[test]
fn accompaniment_keeps_the_full_score_pitch_class() {
    let xml = format!(
        "<score-partwise><part id='P1'><measure number='1'>{}</measure></part><part id='P2'><measure number='1'>{}</measure></part></score-partwise>",
        "<note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>".repeat(24),
        "<note><pitch><step>F</step><alter>1</alter><octave>3</octave></pitch><duration>1</duration></note>".repeat(8),
    );
    let songs = import_variants("accomp.musicxml", xml.as_bytes());
    for song in songs {
        assert!(
            song.notes
                .iter()
                .filter(|n| n.hand == 1)
                .all(|n| n.midi % 12 == 6),
            "{:?}/{:?} changed the accompaniment pitch class",
            song.layout,
            song.mode
        );
    }
}

#[test]
fn midi_measure_numbers_follow_time_signature_changes() {
    // One 4/4 bar, then one 3/4 bar. The first note starts at bar 3 (tick 3360 at 480 PPQ).
    let midi = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x01\xe0MTrk\x00\x00\x00\x1c\x00\xff\x58\x04\x04\x02\x18\x08\x8f\x00\xff\x58\x04\x03\x02\x18\x08\x8b\x20\x90\x3c\x40\x78\x80\x3c\x00\x00\xff\x2f\x00";
    let song = import_fixture("meter-change.mid", midi);
    assert_eq!(song.notes[0].measure, 3);
}

#[test]
fn musicxml_tie_across_measures_sustains_without_retriggering() {
    let xml = br#"<score-partwise><part id="P1">
        <measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><tie type="start"/></note></measure>
        <measure number="2"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><tie type="stop"/><tie type="start"/></note></measure>
        <measure number="3"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><tie type="stop"/></note></measure>
        <measure number="4"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note></measure>
    </part></score-partwise>"#;
    let song = import_fixture("tied.musicxml", xml);
    let times: Vec<_> = song
        .notes
        .iter()
        .map(|n| (n.measure, n.t_on, n.t_off, n.tied_from_previous))
        .collect();
    assert_eq!(
        times,
        [
            (1, 2000.0, 3500.0, false),
            (2, 2500.0, 3500.0, true),
            (3, 3000.0, 3500.0, true),
            (4, 3500.0, 4000.0, false),
        ]
    );
}

#[test]
fn grace_does_not_delay_first_beat() {
    let xml = br#"<score-partwise><part id="P1"><measure number="1">
        <note><grace slash="yes"/><pitch><step>B</step><octave>3</octave></pitch></note>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
    </measure></part></score-partwise>"#;
    let song = import_fixture("grace.musicxml", xml);
    assert_eq!(song.notes.len(), 1);
    assert_eq!(song.notes[0].t_on, 2000.0);
    assert_eq!(song.notes[0].t_off, 2500.0);
}
