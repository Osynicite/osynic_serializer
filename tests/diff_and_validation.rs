use osynic_serializer::commands::{diff_sets, diff_songs};
use osynic_serializer::functions::check::{check_sets_type, check_songs_type};
use osynic_serializer::types::{Beatmapsets, SongWithMapper, SongsWithMapper};

fn song(song_id: u32) -> SongWithMapper {
    SongWithMapper {
        song_id,
        artist_name: format!("artist-{song_id}"),
        mapper_name: format!("mapper-{song_id}"),
        song_name: format!("song-{song_id}"),
        no_video: false,
    }
}

fn songs(ids: &[u32]) -> SongsWithMapper {
    SongsWithMapper {
        songs: ids.iter().copied().map(song).collect(),
    }
}

fn sets(ids: &[u32]) -> Beatmapsets {
    Beatmapsets {
        beatmapset_ids: ids.to_vec(),
    }
}

#[test]
fn validation_matches_the_real_input_shapes() {
    assert!(check_sets_type(r#"{"beatmapset_ids":[]}"#));
    assert!(check_sets_type(r#"{"beatmapset_ids":[1,2,3]}"#));
    assert!(!check_sets_type(r#"{"beatmapset_ids":["1"]}"#));
    assert!(!check_sets_type("{}"));
    assert!(!check_sets_type("not json"));

    assert!(check_songs_type("[]"));
    assert!(check_songs_type(
        r#"[{"song_id":1,"artist_name":"a","mapper_name":"m","song_name":"s","no_video":false}]"#
    ));
    assert!(!check_songs_type(r#"[{"song_id":"1"}]"#));
    assert!(!check_songs_type("{}"));
}

#[test]
fn set_diffs_cover_empty_overlap_order_and_duplicates() {
    let new = sets(&[3, 1, 3, 2, 4]);
    assert_eq!(diff_sets(&sets(&[]), &new).beatmapset_ids, [3, 1, 3, 2, 4]);
    assert_eq!(
        diff_sets(&sets(&[1, 2, 3, 4]), &new).beatmapset_ids,
        Vec::<u32>::new()
    );
    assert_eq!(diff_sets(&sets(&[1, 4]), &new).beatmapset_ids, [3, 3, 2]);
    assert_eq!(
        diff_sets(&sets(&[9, 8]), &new).beatmapset_ids,
        [3, 1, 3, 2, 4]
    );
    assert_eq!(
        diff_sets(&new, &sets(&[])).beatmapset_ids,
        Vec::<u32>::new()
    );
}

#[test]
fn song_diffs_preserve_order_and_entire_new_records() {
    let new = songs(&[3, 1, 3, 2, 4]);
    let diff = diff_songs(&songs(&[1, 4]), &new);
    let ids: Vec<u32> = diff.songs.iter().map(|entry| entry.song_id).collect();
    assert_eq!(ids, [3, 3, 2]);
    assert_eq!(diff.songs[0].artist_name, "artist-3");
    assert_eq!(diff.songs[0].mapper_name, "mapper-3");
    assert_eq!(diff.songs[0].song_name, "song-3");
    assert!(!diff.songs[0].no_video);

    assert!(diff_songs(&new, &songs(&[])).songs.is_empty());
    assert!(diff_songs(&songs(&[]), &songs(&[])).songs.is_empty());
}
