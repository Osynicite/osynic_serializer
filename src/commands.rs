use crate::error::Result;
use crate::functions::check::{check_osu_db, check_songs_dir};
use crate::functions::diff::{diff_new_sets_by_sets, diff_new_songs_by_song_id_with_mapper};
use crate::functions::serialize::{
    open_osu_db, serialize_osu_db_with_mapper, serialize_song_folder_with_mapper,
};
use crate::types::{Beatmapsets, SongsWithMapper};
use std::path::Path;

/// Serializes songs found under `<osu_dir>/Songs`.
pub fn serialize_by_folder(osu_dir: impl AsRef<Path>) -> Result<SongsWithMapper> {
    let osu_dir = osu_dir.as_ref();
    if !check_songs_dir(osu_dir) {
        return Err(format!("No Songs directory found in {}", osu_dir.display()).into());
    }

    let songs = serialize_song_folder_with_mapper(osu_dir.join("Songs"))?;
    Ok(SongsWithMapper { songs })
}

/// Serializes songs from `<osu_dir>/osu!.db`.
pub fn serialize_by_osu_db(osu_dir: impl AsRef<Path>) -> Result<SongsWithMapper> {
    let osu_dir = osu_dir.as_ref();
    if !check_osu_db(osu_dir) {
        return Err(format!("No osu!.db file found in {}", osu_dir.display()).into());
    }

    let mut osu_db = open_osu_db(osu_dir.join("osu!.db"))?;
    let songs = serialize_osu_db_with_mapper(&mut osu_db)?;
    Ok(SongsWithMapper { songs })
}

/// Returns entries from `sets_new` whose beatmapset ID is absent from `sets_old`.
pub fn diff_sets(sets_old: &Beatmapsets, sets_new: &Beatmapsets) -> Beatmapsets {
    let diff_beatmapset_ids =
        diff_new_sets_by_sets(&sets_old.beatmapset_ids, &sets_new.beatmapset_ids);
    Beatmapsets {
        beatmapset_ids: diff_beatmapset_ids,
    }
}

/// Returns entries from `songs_new` whose song ID is absent from `songs_old`.
pub fn diff_songs(songs_old: &SongsWithMapper, songs_new: &SongsWithMapper) -> SongsWithMapper {
    let diff_songs = diff_new_songs_by_song_id_with_mapper(&songs_old.songs, &songs_new.songs);
    SongsWithMapper { songs: diff_songs }
}
