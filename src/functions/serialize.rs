use super::parse::{parse_beatmap_to_song, parse_beatmap_to_song_with_mapper};
use super::storage::{marked_save_to, marked_save_to_path};
use super::walker::{walk_file_name_with_extension, walk_folder_name};
use crate::error::Result;
use crate::types::{Song, SongWithMapper};
use osynic_osudb::entity::osu::osudb::OsuDB;
use std::collections::HashSet;
use std::path::Path;

/// Parses an osu! song folder name into its metadata.
///
/// The format is `"<beatmapset_id> <artist> - <title> [no video]"`. The first
/// `" - "` separates artist and title, so a title may itself contain `" - "`.
pub fn serialize_song_folder_raw(folder_name: &str) -> Result<(u32, String, String, bool)> {
    let (song_id_str, rest) = folder_name
        .split_once(' ')
        .ok_or("Invalid folder name format: expected '<id> <artist> - <title>'")?;

    if song_id_str.is_empty() || !song_id_str.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("Invalid song_id".into());
    }
    let song_id: u32 = song_id_str.parse()?;

    let (artist_name, title) = rest
        .split_once(" - ")
        .ok_or("Invalid folder name format: expected '<artist> - <title>'")?;
    let artist_name = artist_name.trim();
    if artist_name.is_empty() {
        return Err("Invalid folder name format: empty artist".into());
    }

    let (song_name, no_video) = match title.strip_suffix(" [no video]") {
        Some(song_name) => (song_name, true),
        None => (title, false),
    };
    let song_name = song_name.trim();
    if song_name.is_empty() {
        return Err("Invalid folder name format: empty title".into());
    }

    Ok((
        song_id,
        artist_name.to_string(),
        song_name.to_string(),
        no_video,
    ))
}

/// Parses an osu! song folder name into a [`Song`].
pub fn serialize_song_folder(folder_name: &str) -> Result<Song> {
    let (song_id, artist_name, song_name, no_video) = serialize_song_folder_raw(folder_name)?;
    Ok(Song {
        song_id,
        artist_name,
        song_name,
        no_video,
    })
}

fn strip_trailing_bracket(value: &str) -> Option<&str> {
    if !value.ends_with(']') {
        return None;
    }

    let mut depth = 0usize;
    for (index, character) in value.char_indices().rev() {
        match character {
            ']' => depth += 1,
            '[' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(value[..index].trim_end());
                }
            }
            _ => {}
        }
    }
    None
}

/// Extracts the mapper name from an `.osu` file name.
///
/// Expects the usual `"<artist> - <title> (<mapper>) [<difficulty>].osu"`
/// form. A missing or empty mapper section is an error rather than a guess.
pub fn serialize_mapper_raw(folder_name: &str) -> Result<String> {
    let file_name = Path::new(folder_name)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid mapper file name")?;
    let stem = file_name
        .strip_suffix(".osu")
        .unwrap_or(file_name)
        .trim_end();

    let before_difficulty = if stem.ends_with(']') {
        strip_trailing_bracket(stem)
            .ok_or("Invalid mapper format: unbalanced difficulty bracket")?
    } else {
        stem
    };

    if !before_difficulty.ends_with(')') {
        return Err("Invalid mapper format: missing '(mapper)' suffix".into());
    }
    let open = before_difficulty
        .rfind('(')
        .ok_or("Invalid mapper format: missing '('")?;
    let mapper_name = before_difficulty[open + 1..before_difficulty.len() - 1].trim();
    if mapper_name.is_empty() {
        return Err("Invalid mapper format: empty mapper name".into());
    }

    Ok(mapper_name.to_string())
}

fn unique_songs(songs: impl IntoIterator<Item = Song>) -> Vec<Song> {
    let mut seen = HashSet::new();
    songs
        .into_iter()
        .filter(|song| seen.insert(song.song_id))
        .collect()
}

/// Converts an osu! database into songs without mapper names.
///
/// Multiple difficulties belonging to the same beatmapset are represented by
/// the first beatmap encountered for that set.
pub fn serialize_osu_db(osu_db: &mut OsuDB) -> Result<Vec<Song>> {
    Ok(unique_songs(
        osu_db.beatmaps.iter().map(parse_beatmap_to_song),
    ))
}

/// Converts an osu! database into songs with mapper names.
///
/// Multiple difficulties belonging to the same beatmapset are represented by
/// the first beatmap encountered for that set.
pub fn serialize_osu_db_with_mapper(osu_db: &mut OsuDB) -> Result<Vec<SongWithMapper>> {
    let mut seen = HashSet::new();
    Ok(osu_db
        .beatmaps
        .iter()
        .filter(|beatmap| seen.insert(beatmap.beatmapset_id))
        .map(parse_beatmap_to_song_with_mapper)
        .collect())
}

fn collect_songs_from_folders(songs_dir: &Path, with_mapper: bool) -> Result<Vec<SongWithMapper>> {
    let mut songs = Vec::new();
    let mut seen = HashSet::new();

    for folder_name in walk_folder_name(songs_dir)? {
        let Ok((song_id, artist_name, song_name, no_video)) =
            serialize_song_folder_raw(&folder_name)
        else {
            continue;
        };

        let mapper_name = if with_mapper {
            let subfolder = songs_dir.join(&folder_name);
            let osu_files = walk_file_name_with_extension(&subfolder, ".osu")?;
            let Some(inner_name) = osu_files.first() else {
                continue;
            };
            let Ok(mapper_name) = serialize_mapper_raw(inner_name) else {
                continue;
            };
            mapper_name
        } else {
            String::new()
        };

        if !seen.insert(song_id) {
            continue;
        }

        songs.push(SongWithMapper {
            song_id,
            artist_name,
            song_name,
            no_video,
            mapper_name,
        });
    }

    Ok(songs)
}

/// Serializes the Songs directory into songs with mapper names.
///
/// Unparseable or incomplete folders are skipped. Files are chosen in lexical
/// order and duplicate beatmapset IDs keep their first valid occurrence.
pub fn serialize_song_folder_with_mapper(
    songs_dir: impl AsRef<Path>,
) -> Result<Vec<SongWithMapper>> {
    collect_songs_from_folders(songs_dir.as_ref(), true)
}

/// Serializes the Songs directory into songs without mapper names.
pub fn serialize_by_folder_name(songs_dir: impl AsRef<Path>) -> Result<()> {
    let songs: Vec<Song> = collect_songs_from_folders(songs_dir.as_ref(), false)?
        .into_iter()
        .map(|song| Song {
            song_id: song.song_id,
            artist_name: song.artist_name,
            song_name: song.song_name,
            no_video: song.no_video,
        })
        .collect();

    let json = serde_json::to_string_pretty(&songs)?;
    marked_save_to("songs", "songs.json", &json)
}

/// Serializes the Songs directory into songs with mapper names and saves it.
pub fn serialize_by_folder_name_with_mapper(
    songs_dir: impl AsRef<Path>,
    save_path: impl AsRef<Path>,
) -> Result<()> {
    let songs = serialize_song_folder_with_mapper(songs_dir)?;
    let json = serde_json::to_string_pretty(&songs)?;
    marked_save_to_path(save_path, "songs_m.json", &json).map(|_| ())
}

/// Serializes an osu! database into songs without mapper names and saves it.
pub fn serialize_by_osu_db(osu_db: &mut OsuDB) -> Result<()> {
    let songs = serialize_osu_db(osu_db)?;
    let json = serde_json::to_string_pretty(&songs)?;
    marked_save_to("songs", "songs_d.json", &json)
}

/// Serializes an osu! database into songs with mapper names and saves it.
pub fn serialize_by_osu_db_with_mapper(
    osu_db: &mut OsuDB,
    save_path: impl AsRef<Path>,
) -> Result<()> {
    let songs = serialize_osu_db_with_mapper(osu_db)?;
    let json = serde_json::to_string_pretty(&songs)?;
    marked_save_to_path(save_path, "songs_dm.json", &json).map(|_| ())
}

/// Opens and parses an `osu!.db` file.
pub fn open_osu_db(osu_db: impl AsRef<Path>) -> Result<OsuDB> {
    Ok(OsuDB::from_file(osu_db.as_ref())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use osynic_osudb::entity::osu::beatmap::Beatmap;
    use osynic_osudb::entity::osu::osudb::OsuDB;

    #[test]
    fn parses_song_folder_fields_and_no_video_suffix() {
        let (id, artist, title, no_video) =
            serialize_song_folder_raw("1985060 初音ミク - タイトル - 副題 [no video]").unwrap();
        assert_eq!(id, 1_985_060);
        assert_eq!(artist, "初音ミク");
        assert_eq!(title, "タイトル - 副題");
        assert!(no_video);
    }

    #[test]
    fn rejects_malformed_or_overflowing_song_folders() {
        assert!(serialize_song_folder_raw("not-a-number Artist - Title").is_err());
        assert!(serialize_song_folder_raw("123 Artist without separator").is_err());
        assert!(serialize_song_folder_raw("123  - Title").is_err());
        assert!(serialize_song_folder_raw("4294967296 Artist - Title").is_err());
        assert!(serialize_song_folder_raw("123 Artist - ").is_err());
    }

    #[test]
    fn parses_mapper_with_nested_difficulty_brackets() {
        let file_name = "artist - title (mapper) [Difficulty [Extra]].osu";
        assert_eq!(serialize_mapper_raw(file_name).unwrap(), "mapper");
    }

    #[test]
    fn rejects_missing_or_empty_mapper() {
        assert!(serialize_mapper_raw("artist - title [Normal].osu").is_err());
        assert!(serialize_mapper_raw("artist - title () [Normal].osu").is_err());
        assert!(serialize_mapper_raw("artist - title (mapper) [Normal.osu").is_err());
    }

    #[test]
    fn osu_db_serialization_keeps_first_beatmap_per_set() {
        let mut osu_db = OsuDB {
            version: 20250107,
            folder_count: 2,
            unban_date: None,
            player_name: None,
            beatmaps: vec![
                Beatmap {
                    beatmapset_id: 10,
                    artist_unicode: Some("Artist".into()),
                    title_unicode: Some("First".into()),
                    creator: Some("Mapper".into()),
                    disable_video: true,
                    ..Default::default()
                },
                Beatmap {
                    beatmapset_id: 10,
                    artist_unicode: Some("Ignored".into()),
                    title_unicode: Some("Second".into()),
                    ..Default::default()
                },
                Beatmap {
                    beatmapset_id: 20,
                    artist_unicode: None,
                    title_unicode: None,
                    ..Default::default()
                },
            ],
            user_permissions: 0,
        };

        let songs = serialize_osu_db_with_mapper(&mut osu_db).unwrap();
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0].song_id, 10);
        assert_eq!(songs[0].song_name, "First");
        assert_eq!(songs[0].mapper_name, "Mapper");
        assert!(songs[0].no_video);
        assert_eq!(songs[1].song_id, 20);
        assert_eq!(songs[1].artist_name, "");
        assert_eq!(songs[1].song_name, "");
    }
}
