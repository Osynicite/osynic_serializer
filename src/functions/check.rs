use crate::types::{Beatmapsets, SongWithMapper};
use std::path::{Path, PathBuf};

/// Returns whether `osu_dir/osu!.db` is an existing file.
pub fn check_osu_db(osu_dir: impl AsRef<Path>) -> bool {
    osu_dir.as_ref().join("osu!.db").is_file()
}

/// Returns whether `osu_dir/Songs` is an existing directory.
pub fn check_songs_dir(osu_dir: impl AsRef<Path>) -> bool {
    osu_dir.as_ref().join("Songs").is_dir()
}

/// Detects the default osu! stable installation path for the current user.
///
/// Automatic detection is implemented for Windows only. Other platforms return
/// `None`; callers should ask for an explicit path.
pub fn default_osu_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            return Some(PathBuf::from(local_app_data).join("osu!"));
        }

        let username = whoami::username().ok()?;
        if username.is_empty() {
            return None;
        }
        Some(
            PathBuf::from("C:/Users")
                .join(username)
                .join("AppData/Local/osu!"),
        )
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Returns whether the automatically detected osu! installation exists.
pub fn check_osu_dir() -> bool {
    default_osu_dir().is_some_and(|path| path.is_dir())
}

/// Returns the automatically detected osu! installation path as a string.
///
/// Prefer [`default_osu_dir`] for new code. An empty string means automatic
/// detection is unavailable on the current platform.
pub fn get_osu_dir() -> String {
    default_osu_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Checks that `json` deserializes as the `sets` input format.
pub fn check_sets_type(json: &str) -> bool {
    serde_json::from_str::<Beatmapsets>(json).is_ok()
}

/// Checks that `json` deserializes as the `songs` input format.
pub fn check_songs_type(json: &str) -> bool {
    serde_json::from_str::<Vec<SongWithMapper>>(json).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_checks_match_serde_for_empty_and_valid_values() {
        assert!(check_sets_type(r#"{"beatmapset_ids":[]}"#));
        assert!(check_songs_type("[]"));
        assert!(check_songs_type(
            r#"[{"song_id":1,"artist_name":"a","mapper_name":"m","song_name":"s","no_video":false}]"#
        ));
    }

    #[test]
    fn type_checks_reject_wrong_shapes_and_element_types() {
        assert!(!check_sets_type(r#"{"beatmapset_ids":["1"]}"#));
        assert!(!check_sets_type("{}"));
        assert!(!check_sets_type("not json"));
        assert!(!check_songs_type(r#"[{"song_id":1}]"#));
        assert!(!check_songs_type(r#"[{"song_id":"1"}]"#));
        assert!(!check_songs_type("{}"));
    }
}
