use super::mark::add_timestamp_and_os_and_hostname_to_filename;
use crate::error::{Error, ErrorKind, Result};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Creates `path` and its parents when it does not exist.
pub fn create_path_if_not_exists(path: impl AsRef<Path>) -> Result<()> {
    std::fs::create_dir_all(path.as_ref())?;
    Ok(())
}

fn save_new_file(directory: &Path, file_name: &str, content: &str) -> Result<PathBuf> {
    create_path_if_not_exists(directory)?;
    let path = directory.join(file_name);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(content.as_bytes())?;
    Ok(path)
}

/// Writes a file only when it does not already exist.
///
/// Returns an `AlreadyExists` I/O error instead of silently discarding
/// `content`. Use [`marked_save_to_path`] when a unique generated name is
/// preferred.
pub fn save_file_in_if_not_exists(
    file_path: impl AsRef<Path>,
    file_name: &str,
    content: &str,
) -> Result<()> {
    save_new_file(file_path.as_ref(), file_name, content).map(|_| ())
}

fn error_is_already_exists(error: &Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::StdIoError(io_error)
            if io_error.kind() == std::io::ErrorKind::AlreadyExists
    )
}

fn numbered_file_name(file_name: &str, attempt: usize) -> String {
    if attempt == 0 {
        return file_name.to_string();
    }

    let path = Path::new(file_name);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(file_name);
    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if !extension.is_empty() => format!("{stem}_{attempt}.{extension}"),
        _ => format!("{file_name}_{attempt}"),
    }
}

/// Saves content under a generated unique name and returns the actual path.
///
/// The generated name contains a UTC timestamp, OS information and hostname.
/// Existing files are never overwritten: a numeric suffix is appended until
/// `create_new` succeeds.
pub fn marked_save_to_path(
    save_path: impl AsRef<Path>,
    filename: &str,
    content: &str,
) -> Result<PathBuf> {
    let save_path = save_path.as_ref();
    create_path_if_not_exists(save_path)?;
    let marked_filename = add_timestamp_and_os_and_hostname_to_filename(filename);

    for attempt in 0..10_000 {
        let candidate = numbered_file_name(&marked_filename, attempt);
        match save_new_file(save_path, &candidate, content) {
            Ok(path) => return Ok(path),
            Err(error) if error_is_already_exists(&error) => continue,
            Err(error) => return Err(error),
        }
    }

    Err("Could not allocate a unique output file name".into())
}

/// Saves content under a generated unique name.
///
/// Use [`marked_save_to_path`] when the caller needs to report the actual path.
pub fn marked_save_to(save_path: impl AsRef<Path>, filename: &str, content: &str) -> Result<()> {
    marked_save_to_path(save_path, filename, content).map(|_| ())
}
