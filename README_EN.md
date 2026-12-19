# Osynic Serializer

[![CI](https://github.com/Osynicite/osynic_serializer/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_serializer/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_serializer)](https://crates.io/crates/osynic_serializer)
[![docs.rs](https://img.shields.io/docsrs/osynic_serializer)](https://docs.rs/osynic_serializer)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](https://github.com/Osynicite/osynic_serializer/blob/master/LICENSE)

English · [中文](README.md)

`osynic_serializer` is a Rust library and command-line tool for reading local osu! beatmap metadata,
exporting songs/sets JSON, and computing differences between collections. It uses
[osynic_osudb](https://github.com/Osynicite/osynic_osudb) to parse `osu!.db`. This is not an official osu!
product; it neither modifies the database in an osu! installation nor downloads beatmaps.

## Supported scope

| Capability | Rust | CLI | WebAssembly | Notes |
| --- | --- | --- | --- | --- |
| Read `osu!.db` | Supported | `--algorithm osudb` | Not provided | Parsed by `osynic_osudb`; the first beatmap of each beatmapset is kept |
| Scan `Songs/` | Supported | `--algorithm folder` | Not provided | Relies on folder and `.osu` file naming; `.osu` contents are not read |
| Export songs JSON | Supported | `-t songs` | Not provided | Array; each item has `song_id`, `artist_name`, `mapper_name`, `song_name`, and `no_video` |
| Export sets JSON | Supported | `-t sets` | Not provided | Written as `{"beatmapset_ids":[...]}` |
| JSON differences | `diff_songs`, `diff_sets` | `--diff` | Not provided | Returns items present in the new collection but absent from the old collection |
| Write `osu!.db` | Not supported | Not supported | Not provided | This crate only reads, converts, and diffs |

`osu!.db` format support is determined by upstream `osynic_osudb 0.1.7`. Upstream explicitly handles the
`20140609`, `20191106`, and `20250107` format changes, but client versions or private extensions not covered by
test fixtures are not guaranteed to parse. `FOLDER` mode is a naming heuristic: folder names should follow
`<beatmapset_id> <artist> - <title> [no video]`, and the first ` - ` separates artist from title, so an artist
containing ` - ` may be parsed incorrectly. Prefer OsuDB mode when accurate metadata matters. Missing text fields
become empty strings.

## Installation

The latest crates.io release is `0.1.3`; fixes on `master` have not yet been published as a new version. To use the
current source, clone the repository and run:

```bash
cargo install --path . --locked
```

After a new release, `cargo install osynic_serializer --locked` will also work. Rust 1.85.0 or later is required
(edition 2024). Library-only users can disable the default CLI dependencies:

```toml
[dependencies]
osynic_serializer = { version = "0.1.3", default-features = false }
```

## Rust quick start

The example below reads a directory containing `osu!.db` and prints the first three beatmapsets. It does not
modify the database file.

```rust,no_run
use osynic_serializer::commands::serialize_by_osu_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let songs = serialize_by_osu_db("C:/osu!")?;
    println!("{} beatmap sets", songs.songs.len());
    for song in songs.songs.iter().take(3) {
        println!(
            "{} - {} ({})",
            song.artist_name, song.song_name, song.mapper_name
        );
    }
    Ok(())
}
```

Replace the example path with the actual osu! installation directory; call `serialize_by_folder` when using a
`Songs/` directory. Real databases may contain player names, local paths, and scores, so never submit them as
Issue attachments or test fixtures.

## Command-line tool

The binary is named `osynic-sl`. When all required arguments are supplied it never prompts, which makes it suitable
for scripts and agents. Omitting arguments in a real terminal starts interactive prompts; when stdin or stdout is
not a terminal, missing arguments fail immediately with a non-zero exit.

```bash
# Export songs from osu!.db
cargo run --release -- -t songs -a osudb -p "C:/osu!" -o "./output"

# Export sets from Songs/ and compute a difference against a remote list
osynic-sl -t sets -a folder -p "./osu" -d "./remote-sets.json" -o "./missing"

# Interactive mode: only available in a real terminal
osynic-sl
```

| Argument | Short | Non-interactive use | Description |
| --- | --- | --- | --- |
| `--algorithm` | `-a` | Required | `osudb` reads `osu!.db`; `folder` scans `Songs/` |
| `--json-type` | `-t` | Required | `songs` (detailed metadata array) or `sets` (beatmapset ID wrapper) |
| `--path` | `-p` | Required | osu! installation root containing `osu!.db` or `Songs/` |
| `--diff` | `-d` | Optional | New-collection JSON in the same format as `--json-type`; missing local items are output |
| `--output` | `-o` | Required | Output directory; interactive mode suggests `./output` by default |
| `--help` | `-h` | Optional | Show help; `--version` / `-V` shows the version |

Output names follow `<diff_?><songs|sets>_<dm|m>_<time>_<os>_<hostname>.json`, reflecting whether this is a diff,
the JSON type, and the algorithm. Collisions within the same second get `_1`, `_2`, and so on; existing files are
never overwritten. The program prints the actual saved path. Interactive mode attempts to detect the current
user's osu! installation on Windows; pass the path explicitly on other systems.

## Usage conventions

- Difference direction is “old collection” versus “new collection”: `diff_sets(&local, &remote)` returns IDs in
  `remote` that are absent from `local`. The CLI `--diff` file is the new collection. Output keeps the new order and
  preserves duplicate input items.
- Diff input must exactly match the songs array or sets wrapper structure; an empty array and
  `{"beatmapset_ids":[]}` are valid inputs.
- `FOLDER` scans process directories and `.osu` files in lexical order. Malformed folders, folders without an `.osu`
  file, and files without an extractable mapper are skipped. Only the first valid folder for a beatmapset ID is
  kept; the mapper comes from the last `(<mapper>)` group in the lexically first `.osu` file name.
- `OsuDB` mode keeps only the first beatmap for each beatmapset. `beatmapset_id` maps to `song_id`; missing
  `artist_unicode`/`title_unicode` become empty strings; `creator` maps to `mapper_name`; `disable_video` maps to
  `no_video`.
- Public path APIs accept `impl AsRef<Path>`; non-UTF-8 file or directory names return errors instead of panicking.
- Output writes use atomic `create_new`; `save_file_in_if_not_exists` returns `AlreadyExists` for an existing file.

## Development

CI runs the following checks on Ubuntu, Windows, macOS, and the minimum supported Rust 1.85.0:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo doc --no-deps --all-features --locked
cargo +1.85.0 test --all-features --locked
```

- Contribution guide: [CONTRIBUTING.md](CONTRIBUTING.md)
- Coding-agent guide: [AGENTS.md](AGENTS.md)
- Changelog: [CHANGELOG.md](CHANGELOG.md)
- Rust API: [docs.rs/osynic_serializer](https://docs.rs/osynic_serializer)

## Credits and license

Thanks to [osynic_osudb](https://github.com/Osynicite/osynic_osudb) for the osu! database parsing and writing
implementation. This project is not affiliated with osu!; comply with the osu! terms of service and community rules
when using related resources.

This project is licensed under the [MIT License](https://github.com/Osynicite/osynic_serializer/blob/master/LICENSE).
