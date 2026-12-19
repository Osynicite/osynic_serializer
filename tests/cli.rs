#![cfg(feature = "cli")]

mod common;

use common::{TestDir, write_song_folder};
use osynic_serializer::types::{Beatmapsets, SongWithMapper};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_osynic-sl"));
    command.stdin(Stdio::null());
    command
}

fn run_with_timeout(mut command: Command) -> Output {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI should start");
    let started = Instant::now();
    loop {
        if child
            .try_wait()
            .expect("CLI status should be readable")
            .is_some()
        {
            return child
                .wait_with_output()
                .expect("CLI output should be readable");
        }
        if started.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("CLI did not exit within 20 seconds");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn run_full_arguments(root: &Path, output: &Path, json_type: &str, diff: Option<&Path>) -> Output {
    let mut command = command();
    command
        .arg("-t")
        .arg(json_type)
        .arg("-a")
        .arg("folder")
        .arg("-p")
        .arg(root)
        .arg("-o")
        .arg(output);
    if let Some(diff) = diff {
        command.arg("-d").arg(diff);
    }
    run_with_timeout(command)
}

fn only_output_file(directory: &Path) -> PathBuf {
    let files: Vec<PathBuf> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1, "expected exactly one output file");
    files[0].clone()
}

fn prepare_song(root: &Path) {
    write_song_folder(
        root,
        "777 Artist - Title [no video]",
        &["Artist - Title (Mapper) [Normal].osu"],
    );
    write_song_folder(root, "888 Empty Folder", &[]);
}

#[test]
fn songs_export_is_non_interactive_and_reports_the_real_file() {
    let temp = TestDir::new("cli-songs");
    let root = temp.path().join("osu");
    let output = temp.path().join("out");
    prepare_song(&root);

    let result = run_full_arguments(&root, &output, "songs", None);
    assert!(
        result.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );

    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(!stdout.contains("Interactive Mode"));
    assert!(!stdout.contains("Select output JSON type"));
    let printed = stdout
        .lines()
        .find_map(|line| line.strip_prefix("Output file: "))
        .expect("CLI should print the saved path");

    let file = only_output_file(&output);
    assert_eq!(PathBuf::from(printed), file);
    assert!(file.is_file());
    assert!(
        file.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("songs_m_")
    );

    let songs: Vec<SongWithMapper> =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].song_id, 777);
    assert_eq!(songs[0].artist_name, "Artist");
    assert_eq!(songs[0].song_name, "Title");
    assert_eq!(songs[0].mapper_name, "Mapper");
    assert!(songs[0].no_video);
}

#[test]
fn sets_export_writes_the_documented_wrapper_shape() {
    let temp = TestDir::new("cli-sets");
    let root = temp.path().join("osu");
    let output = temp.path().join("out");
    prepare_song(&root);

    let result = run_full_arguments(&root, &output, "sets", None);
    assert!(
        result.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let file = only_output_file(&output);
    assert!(
        file.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("sets_m_")
    );
    let sets: Beatmapsets = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    assert_eq!(sets.beatmapset_ids, [777]);
}

#[test]
fn missing_arguments_in_non_tty_mode_fail_fast_without_prompting() {
    let result = run_with_timeout(command());
    assert!(!result.status.success());
    let stdout = String::from_utf8_lossy(&result.stdout);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!stdout.contains("Interactive Mode"));
    assert!(!stdout.contains("Select output JSON type"));
    for argument in ["--json-type", "--algorithm", "--path", "--output"] {
        assert!(
            stderr.contains(argument),
            "stderr should mention {argument}: {stderr}"
        );
    }
}

#[test]
fn invalid_diff_fails_before_creating_output() {
    let temp = TestDir::new("cli-invalid-diff");
    let root = temp.path().join("osu");
    let output = temp.path().join("out");
    let diff = temp.path().join("bad.json");
    prepare_song(&root);
    std::fs::write(&diff, r#"[{"song_id":"not-a-number"}]"#).unwrap();

    let result = run_full_arguments(&root, &output, "songs", Some(&diff));
    assert!(!result.status.success());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains("invalid songs diff file"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains(&diff.display().to_string()),
        "stderr: {stderr}"
    );
    assert!(!output.exists(), "output directory should not be created");
}

#[test]
fn empty_songs_diff_is_accepted() {
    let temp = TestDir::new("cli-empty-diff");
    let root = temp.path().join("osu");
    let output = temp.path().join("out");
    let diff = temp.path().join("empty.json");
    prepare_song(&root);
    std::fs::write(&diff, "[]").unwrap();

    let result = run_full_arguments(&root, &output, "songs", Some(&diff));
    assert!(
        result.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let file = only_output_file(&output);
    let songs: Vec<SongWithMapper> =
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    assert!(songs.is_empty());
}
