mod common;

use common::{TestDir, write_song_folder};
use osynic_osudb::entity::osu::beatmap::Beatmap;
use osynic_osudb::entity::osu::osudb::OsuDB;
use osynic_serializer::commands::{serialize_by_folder, serialize_by_osu_db};

fn beatmap(set_id: i32, title: &str, creator: &str, disable_video: bool) -> Beatmap {
    Beatmap {
        beatmap_id: set_id * 10,
        beatmapset_id: set_id,
        artist_unicode: Some("Unicode Artist".to_string()),
        title_unicode: Some(title.to_string()),
        creator: Some(creator.to_string()),
        disable_video,
        ..Default::default()
    }
}

#[test]
fn folder_serialization_is_cross_platform_ordered_and_deduplicated() {
    let temp = TestDir::new("folder");
    let root = temp.path();

    write_song_folder(
        root,
        "200 Unicode Artist - Title - Remix [no video]",
        &[
            "Unicode Artist - Title (First Mapper) [Normal].osu",
            "Unicode Artist - Title (Second Mapper) [Hard].osu",
        ],
    );
    write_song_folder(
        root,
        "200 Unicode Artist - Zzz Duplicate",
        &["Unicode Artist - Zzz (Other Mapper) [Easy].osu"],
    );
    write_song_folder(root, "300 Empty Folder", &[]);
    write_song_folder(
        root,
        "not-an-id Artist - Ignored",
        &["x (Mapper) [Easy].osu"],
    );
    write_song_folder(
        root,
        "400 Second Artist - Plain Title",
        &["Second Artist - Plain Title (Mapper B) [Hard].osu"],
    );
    write_song_folder(root, "500 Missing Mapper", &["Missing separator.osu"]);

    let songs = serialize_by_folder(root).expect("folder serialization should succeed");
    assert_eq!(songs.songs.len(), 2);

    let first = &songs.songs[0];
    assert_eq!(first.song_id, 200);
    assert_eq!(first.artist_name, "Unicode Artist");
    assert_eq!(first.song_name, "Title - Remix");
    assert_eq!(first.mapper_name, "First Mapper");
    assert!(first.no_video);

    let second = &songs.songs[1];
    assert_eq!(second.song_id, 400);
    assert_eq!(second.artist_name, "Second Artist");
    assert_eq!(second.song_name, "Plain Title");
    assert_eq!(second.mapper_name, "Mapper B");
    assert!(!second.no_video);
}

#[test]
fn folder_serialization_reports_missing_songs_directory() {
    let temp = TestDir::new("missing-songs");
    let error = serialize_by_folder(temp.path()).expect_err("missing Songs should be an error");
    assert!(error.to_string().contains("No Songs directory found"));
}

#[test]
fn osu_db_serialization_uses_synthetic_file_and_deduplicates_sets() {
    let temp = TestDir::new("osudb");
    let root = temp.path();
    let osu_db = OsuDB {
        version: 20250107,
        folder_count: 2,
        unban_date: None,
        player_name: None,
        beatmaps: vec![
            beatmap(10, "First title", "Mapper A", true),
            beatmap(10, "Duplicate title", "Mapper B", false),
            beatmap(20, "Second title", "Mapper C", false),
        ],
        user_permissions: 0,
    };
    osu_db
        .save(root.join("osu!.db"))
        .expect("synthetic osu!.db should be writable");

    let songs = serialize_by_osu_db(root).expect("osu!.db serialization should succeed");
    assert_eq!(songs.songs.len(), 2);
    assert_eq!(songs.songs[0].song_id, 10);
    assert_eq!(songs.songs[0].song_name, "First title");
    assert_eq!(songs.songs[0].mapper_name, "Mapper A");
    assert!(songs.songs[0].no_video);
    assert_eq!(songs.songs[1].song_id, 20);
    assert_eq!(songs.songs[1].song_name, "Second title");
    assert_eq!(songs.songs[1].mapper_name, "Mapper C");
}

#[test]
fn osu_db_serialization_reports_missing_database() {
    let temp = TestDir::new("missing-osudb");
    let error = serialize_by_osu_db(temp.path()).expect_err("missing osu!.db should be an error");
    assert!(error.to_string().contains("No osu!.db file found"));
}

#[cfg(unix)]
#[test]
fn non_utf8_directory_name_returns_an_error_instead_of_panicking() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let temp = TestDir::new("non-utf8");
    let bad_name = OsString::from_vec(vec![b'f', 0xff]);
    if std::fs::create_dir_all(temp.path().join("Songs").join(bad_name)).is_err() {
        // Some filesystems (notably APFS) reject non-UTF-8 names before our code sees them.
        return;
    }

    let error = serialize_by_folder(temp.path()).expect_err("non-UTF-8 names should be reported");
    assert!(error.to_string().contains("Non-UTF-8"));
}
