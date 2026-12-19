mod common;

use common::TestDir;
use osynic_serializer::error::ErrorKind;
use osynic_serializer::functions::storage::{marked_save_to_path, save_file_in_if_not_exists};
use std::io::ErrorKind as IoErrorKind;

#[test]
fn existing_file_is_rejected_and_original_content_is_preserved() {
    let temp = TestDir::new("storage-existing");
    let directory = temp.path().join("nested").join("output");

    save_file_in_if_not_exists(&directory, "existing.txt", "first").unwrap();
    let error = save_file_in_if_not_exists(&directory, "existing.txt", "second").unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::StdIoError(io_error) if io_error.kind() == IoErrorKind::AlreadyExists
    ));

    let content = std::fs::read_to_string(directory.join("existing.txt")).unwrap();
    assert_eq!(content, "first");
}

#[test]
fn marked_save_allocates_unique_paths_and_returns_them() {
    let temp = TestDir::new("storage-marked");
    let directory = temp.path().join("output");

    let first = marked_save_to_path(&directory, "songs_m.json", "first").unwrap();
    let second = marked_save_to_path(&directory, "songs_m.json", "second").unwrap();
    let third = marked_save_to_path(&directory, "songs_m.json", "third").unwrap();

    assert_eq!(first.parent(), Some(directory.as_path()));
    assert_eq!(second.parent(), Some(directory.as_path()));
    assert_eq!(third.parent(), Some(directory.as_path()));
    assert_ne!(first, second);
    assert_ne!(first, third);
    assert_ne!(second, third);
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "first");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "second");
    assert_eq!(std::fs::read_to_string(&third).unwrap(), "third");

    for path in [&first, &second, &third] {
        let name = path.file_name().unwrap().to_string_lossy();
        assert!(name.starts_with("songs_m_"));
        assert!(name.ends_with(".json"));
    }
}
