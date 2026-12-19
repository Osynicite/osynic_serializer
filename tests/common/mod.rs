#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

pub struct TestDir {
    path: PathBuf,
}

impl TestDir {
    pub fn new(label: &str) -> Self {
        let sequence = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let name = format!(
            "osynic_serializer_test_{}_{}_{}_{}",
            std::process::id(),
            label,
            sequence,
            nanos
        );
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).expect("test directory should be creatable");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub fn write_song_folder(root: &Path, folder_name: &str, osu_files: &[&str]) -> PathBuf {
    let folder = root.join("Songs").join(folder_name);
    std::fs::create_dir_all(&folder).expect("song folder should be creatable");
    for file_name in osu_files {
        std::fs::write(folder.join(file_name), "synthetic osu file")
            .expect("synthetic .osu file should be writable");
    }
    folder
}
