use ming_piano_lib::{
    adapters::persistence::{db, settings},
    types,
};
mod common;
use common::import_score_file_to_db;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use types::{LayoutMode, PlayMode, SettingsPatch};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("ming-piano-storage-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn score(&self, name: &str, title: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, format!(r#"<score-partwise version="4.0"><work><work-title>{title}</work-title></work><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note></measure></part></score-partwise>"#)).unwrap();
        path
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn importing_colliding_titles_keeps_both_songs() {
    let tmp = Scratch::new();
    let mut conn = db::open_db_at(&tmp.0.join("test.db")).unwrap();
    let (first, _) =
        import_score_file_to_db(&tmp.score("one.musicxml", "山"), &mut conn, &[]).unwrap();
    let (second, _) =
        import_score_file_to_db(&tmp.score("two.musicxml", "海"), &mut conn, &[]).unwrap();
    let titles: Vec<_> = db::list_user_songs_from_db(&conn)
        .unwrap()
        .into_iter()
        .map(|item| item.title)
        .collect();
    assert_eq!(titles.len(), 2, "stored titles: {titles:?}");
    assert_ne!(first.slug, second.slug);
}

#[test]
fn legacy_migration_preserves_sources_and_can_retry() {
    let tmp = Scratch::new();
    let mut conn = db::open_db_at(&tmp.0.join("test.db")).unwrap();
    let mut fixture_db = db::open_db_at(&tmp.0.join("fixture.db")).unwrap();
    let (item, variants) = import_score_file_to_db(
        &tmp.score("legacy.musicxml", "Legacy"),
        &mut fixture_db,
        &[],
    )
    .unwrap();
    let slug = item.slug.clone();
    let legacy = tmp.0.join("ming-piano").join("songs");
    fs::create_dir_all(&legacy).unwrap();
    let catalog = legacy.join("user_catalog.json");
    let corrupt = legacy.join(format!("{slug}_tkl_accomp.json"));
    fs::write(&catalog, serde_json::to_vec(&[item]).unwrap()).unwrap();
    for ((layout, mode), variant) in [
        ("tkl", "full"),
        ("tkl", "accomp"),
        ("full", "full"),
        ("full", "accomp"),
    ]
    .into_iter()
    .zip(&variants)
    {
        fs::write(
            legacy.join(format!("{slug}_{layout}_{mode}.json")),
            serde_json::to_vec(variant).unwrap(),
        )
        .unwrap();
    }
    fs::write(&corrupt, "incomplete JSON").unwrap();
    assert!(db::migrate_legacy_songs(&mut conn, &legacy).is_err());
    assert!(
        catalog.exists() && corrupt.exists(),
        "migration removed unrecovered source"
    );
    assert!(
        db::list_user_songs_from_db(&conn).unwrap().is_empty(),
        "partial song should not be visible"
    );
    fs::write(&corrupt, serde_json::to_vec(&variants[1]).unwrap()).unwrap();
    fs::remove_file(legacy.join(format!("{slug}_full_accomp.json"))).unwrap();
    db::migrate_legacy_songs(&mut conn, &legacy).unwrap();
    assert!(
        db::load_user_song_variant_from_db(&conn, &slug, LayoutMode::Tkl, PlayMode::Accomp)
            .unwrap()
            .is_some()
    );
    assert!(
        catalog.exists() && corrupt.exists(),
        "source should remain as backup"
    );
    db::delete_user_song_from_db(&conn, &slug).unwrap();
    db::migrate_legacy_songs(&mut conn, &legacy).unwrap();
    assert!(
        db::list_user_songs_from_db(&conn).unwrap().is_empty(),
        "completed migration resurrected a deleted song"
    );
}

#[test]
fn label_mode_preserves_legacy_preferences_and_round_trips() {
    let tmp = Scratch::new();
    let conn = db::open_db_at(&tmp.0.join("test.db")).unwrap();
    for (legacy, explicit, expected) in [
        (None, None, "keys"),
        (Some(false), None, "keys"),
        (Some(true), Some("notes"), "notes"),
        (Some(true), None, "both"),
    ] {
        let mut old = serde_json::to_value(types::AppSettings::default()).unwrap();
        old.as_object_mut().unwrap().remove("labelMode");
        old.as_object_mut().unwrap().remove("showNoteNames");
        if let Some(value) = legacy {
            old["showNoteNames"] = value.into();
        }
        if let Some(value) = explicit {
            old["labelMode"] = value.into();
        }
        old["dark"] = true.into();
        conn.execute(
            "INSERT OR REPLACE INTO app_settings (id, json) VALUES (1, ?1)",
            [old.to_string()],
        )
        .unwrap();
        db::migrate_label_mode(&conn).unwrap();
        let loaded = settings::load_settings(&conn).unwrap();
        assert!(loaded.dark);
        assert_eq!(serde_json::to_value(loaded).unwrap()["labelMode"], expected);
    }
    let mut loaded = settings::load_settings(&conn).unwrap();
    let patch = serde_json::from_str(r#"{"labelMode":"notes"}"#).unwrap();
    settings::apply_patch(&conn, &mut loaded, patch).unwrap();
    let stored = serde_json::to_value(settings::load_settings(&conn).unwrap()).unwrap();
    assert_eq!(stored["labelMode"], "notes");
    assert_eq!(stored["dark"], true);
}

#[test]
fn blocked_settings_write_reports_failure() {
    let tmp = Scratch::new();
    let conn = db::open_db_at(&tmp.0.join("test.db")).unwrap();
    let mut prefs = settings::load_settings(&conn).unwrap();
    db::save_settings_to_db(&conn, &prefs).unwrap();
    conn.pragma_update(None, "query_only", true).unwrap();
    let result = settings::apply_patch(
        &conn,
        &mut prefs,
        SettingsPatch {
            speed: Some(1.5),
            ..Default::default()
        },
    );
    assert!(
        result.is_err(),
        "SQLite rejected the write but no error was returned"
    );
    assert_eq!(prefs.speed, 1.0);
    assert_eq!(settings::load_settings(&conn).unwrap().speed, 1.0);
}

#[test]
fn isolated_profile_rejects_relative_paths_and_skips_migration() {
    assert!(db::open_profile(Some(std::path::Path::new("relative"))).is_err());
    let dir = Scratch::new();
    let (db, error) = db::open_profile(Some(&dir.0)).unwrap();
    assert!(error.is_none());
    assert!(dir.0.join("ming-piano.db").is_file());
    let version: i64 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, 0);
    assert!(db::load_settings_from_db(&db).unwrap().is_none());
}
