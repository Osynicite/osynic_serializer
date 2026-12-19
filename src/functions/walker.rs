use crate::error::Result;
use std::path::{Path, PathBuf};

fn entry_name(entry: &std::fs::DirEntry) -> Result<String> {
    entry
        .file_name()
        .into_string()
        .map_err(|_| format!("Non-UTF-8 file name: {}", entry.path().display()).into())
}

/// Returns `folder_path`, creating it first when it does not exist.
pub fn enter_folder(folder_path: impl AsRef<Path>) -> Result<PathBuf> {
    let folder_path = folder_path.as_ref();
    if !folder_path.exists() {
        std::fs::create_dir_all(folder_path)?;
    }
    Ok(folder_path.to_path_buf())
}

/// Returns `folder_path` when it exists, otherwise an error.
pub fn enter_folder_if_exists(folder_path: impl AsRef<Path>) -> Result<PathBuf> {
    let folder_path = folder_path.as_ref();
    if folder_path.exists() {
        Ok(folder_path.to_path_buf())
    } else {
        Err("Folder does not exist".into())
    }
}

/// Enters a subfolder, creating it when it does not exist.
pub fn enter_sub_folder(folder_path: impl AsRef<Path>, sub_folder_name: &str) -> Result<PathBuf> {
    let sub_folder_path = folder_path.as_ref().join(sub_folder_name);
    if !sub_folder_path.exists() {
        std::fs::create_dir_all(&sub_folder_path)?;
    }
    Ok(sub_folder_path)
}

/// Enters a subfolder only when it already exists.
pub fn enter_sub_folder_if_exists(
    folder_path: impl AsRef<Path>,
    sub_folder_name: &str,
) -> Result<PathBuf> {
    let sub_folder_path = folder_path.as_ref().join(sub_folder_name);
    if sub_folder_path.exists() {
        Ok(sub_folder_path)
    } else {
        Err("Folder does not exist".into())
    }
}

/// Opens a directory for iteration.
pub fn walk_folder(folder_path: impl AsRef<Path>) -> Result<std::fs::ReadDir> {
    Ok(std::fs::read_dir(folder_path.as_ref())?)
}

/// Lists immediate subdirectories in deterministic lexical order.
pub fn walk_folder_path(folder_path: impl AsRef<Path>) -> Result<Vec<PathBuf>> {
    let mut folder_paths = Vec::new();
    for entry in walk_folder(folder_path)? {
        let entry = entry?;
        let entry_path = entry.path();
        if entry_path.is_dir() {
            folder_paths.push(entry_path);
        }
    }
    folder_paths.sort();
    Ok(folder_paths)
}

/// Lists immediate subdirectory names in deterministic lexical order.
///
/// Non-UTF-8 names return an error instead of panicking.
pub fn walk_folder_name(folder_path: impl AsRef<Path>) -> Result<Vec<String>> {
    let mut folder_names = Vec::new();
    for entry in walk_folder(folder_path)? {
        let entry = entry?;
        if entry.path().is_dir() {
            folder_names.push(entry_name(&entry)?);
        }
    }
    folder_names.sort();
    Ok(folder_names)
}

/// Lists immediate files as full paths in deterministic lexical order.
pub fn walk_file_path(folder_path: impl AsRef<Path>) -> Result<Vec<PathBuf>> {
    let mut file_paths = Vec::new();
    for entry in walk_folder(folder_path)? {
        let entry = entry?;
        let entry_path = entry.path();
        if entry_path.is_file() {
            file_paths.push(entry_path);
        }
    }
    file_paths.sort();
    Ok(file_paths)
}

/// Lists immediate file names in deterministic lexical order.
pub fn walk_file_name(folder_path: impl AsRef<Path>) -> Result<Vec<String>> {
    let mut file_names = Vec::new();
    for entry in walk_folder(folder_path)? {
        let entry = entry?;
        if entry.path().is_file() {
            file_names.push(entry_name(&entry)?);
        }
    }
    file_names.sort();
    Ok(file_names)
}

/// Lists immediate file names ending with `extension` in lexical order.
pub fn walk_file_name_with_extension(
    folder_path: impl AsRef<Path>,
    extension: &str,
) -> Result<Vec<String>> {
    let mut file_names = Vec::new();
    for entry in walk_folder(folder_path)? {
        let entry = entry?;
        if entry.path().is_file() {
            let file_name = entry_name(&entry)?;
            if file_name.ends_with(extension) {
                file_names.push(file_name);
            }
        }
    }
    file_names.sort();
    Ok(file_names)
}

/// Returns the lexically first file name ending with `extension`.
pub fn walk_file_name_with_extension_first(
    folder_path: impl AsRef<Path>,
    extension: &str,
) -> Result<String> {
    walk_file_name_with_extension(folder_path, extension)?
        .into_iter()
        .next()
        .ok_or_else(|| "No file with extension found".into())
}
