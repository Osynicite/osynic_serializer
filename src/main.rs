#![cfg(feature = "cli")]

use clap::Parser;
use osynic_serializer::commands::{
    diff_sets, diff_songs, serialize_by_folder, serialize_by_osu_db,
};
use osynic_serializer::functions::check::{check_sets_type, check_songs_type, default_osu_dir};
use osynic_serializer::functions::parse::parse_song_id_list_with_mapper;
use osynic_serializer::functions::storage::marked_save_to_path;
use osynic_serializer::types::{Beatmapsets, SongWithMapper, SongsWithMapper};
use std::fmt;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

struct CliError(String);

impl fmt::Debug for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

fn cli_error(message: impl Into<String>) -> Box<dyn std::error::Error> {
    Box::new(CliError(message.into()))
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum Algorithm {
    Osudb,
    Folder,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum JsonType {
    Songs,
    Sets,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct CliArgs {
    #[arg(short, long)]
    algorithm: Option<Algorithm>,

    #[arg(short = 't', long)]
    json_type: Option<JsonType>,

    #[arg(short, long)]
    path: Option<PathBuf>,

    #[arg(short, long)]
    diff: Option<PathBuf>,

    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = CliArgs::parse();
    let missing = missing_arguments(&args);

    if !missing.is_empty() {
        if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
            return Err(cli_error(format!(
                "missing required arguments: {}. Pass them explicitly, or run in an interactive terminal for prompts",
                missing.join(", ")
            )));
        }

        println!("OsynicSerializer - Interactive Mode\n");
        fill_interactive_arguments(&mut args)?;
    }

    let json_type = args.json_type.ok_or("missing --json-type")?;
    let algorithm = args.algorithm.ok_or("missing --algorithm")?;
    let osu_dir = args.path.ok_or("missing --path")?;
    let output_dir = args.output.ok_or("missing --output")?;

    validate_diff_file(&args.diff, &json_type)?;

    let songs = match algorithm {
        Algorithm::Osudb => serialize_by_osu_db(&osu_dir)?,
        Algorithm::Folder => serialize_by_folder(&osu_dir)?,
    };
    let is_diff = args.diff.is_some();

    match json_type {
        JsonType::Sets => {
            let sets = Beatmapsets {
                beatmapset_ids: parse_song_id_list_with_mapper(&songs.songs),
            };
            let result_data = process_diff_sets(sets, args.diff)?;
            println!(
                "\nTotal beatmapsets after diff: {}",
                result_data.beatmapset_ids.len()
            );
            save_sets_data(is_diff, &output_dir, &result_data, algorithm)?;
        }
        JsonType::Songs => {
            let result_data = process_diff_songs(songs, args.diff)?;
            println!("\nTotal songs after diff: {}", result_data.songs.len());
            save_songs_data(is_diff, &output_dir, &result_data, algorithm)?;
        }
    }

    Ok(())
}

fn missing_arguments(args: &CliArgs) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if args.json_type.is_none() {
        missing.push("--json-type");
    }
    if args.algorithm.is_none() {
        missing.push("--algorithm");
    }
    if args.path.is_none() {
        missing.push("--path");
    }
    if args.output.is_none() {
        missing.push("--output");
    }
    missing
}

fn fill_interactive_arguments(args: &mut CliArgs) -> Result<(), Box<dyn std::error::Error>> {
    if args.json_type.is_none() {
        args.json_type = Some(prompt_json_type()?);
    }
    if args.algorithm.is_none() {
        args.algorithm = Some(prompt_algorithm()?);
    }
    if args.path.is_none() {
        args.path = Some(prompt_path()?);
    }
    if args.output.is_none() {
        args.output = Some(prompt_output_path()?);
    }
    Ok(())
}

fn prompt_json_type() -> Result<JsonType, Box<dyn std::error::Error>> {
    use inquire::Select;

    let options = vec!["songs", "sets"];
    let ans = Select::new("Select output JSON type:", options).prompt()?;

    Ok(match ans {
        "sets" => JsonType::Sets,
        _ => JsonType::Songs,
    })
}

fn prompt_algorithm() -> Result<Algorithm, Box<dyn std::error::Error>> {
    use inquire::Select;

    let options = vec!["osudb (Database - Recommended)", "folder (Direct scan)"];
    let ans = Select::new("Select serialization algorithm:", options).prompt()?;

    Ok(match ans {
        "folder (Direct scan)" => Algorithm::Folder,
        _ => Algorithm::Osudb,
    })
}

fn prompt_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    use inquire::Confirm;

    if let Some(detected_path) = default_osu_dir().filter(|path| path.is_dir()) {
        println!(
            "\nDetected osu! installation at: {}",
            detected_path.display()
        );
        let use_detected = Confirm::new("Use this path?").with_default(true).prompt()?;

        if use_detected {
            return Ok(detected_path);
        }
    }

    use inquire::Text;
    let path = Text::new("Enter osu! installation path:").prompt()?;
    Ok(PathBuf::from(path))
}

fn prompt_output_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    use inquire::Text;

    let path = Text::new("Enter output directory path:")
        .with_default("./output")
        .prompt()?;

    Ok(PathBuf::from(path))
}

fn validate_diff_file(
    diff_path: &Option<PathBuf>,
    json_type: &JsonType,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(path) = diff_path else {
        return Ok(());
    };

    let content = std::fs::read_to_string(path).map_err(|error| {
        cli_error(format!(
            "failed to read diff file {}: {error}",
            path.display()
        ))
    })?;
    let valid = match json_type {
        JsonType::Songs => check_songs_type(&content),
        JsonType::Sets => check_sets_type(&content),
    };

    if valid {
        Ok(())
    } else {
        let detail = match json_type {
            JsonType::Songs => serde_json::from_str::<Vec<SongWithMapper>>(&content)
                .err()
                .map(|error| error.to_string()),
            JsonType::Sets => serde_json::from_str::<Beatmapsets>(&content)
                .err()
                .map(|error| error.to_string()),
        }
        .unwrap_or_else(|| "unknown validation error".to_string());
        Err(cli_error(format!(
            "invalid {} diff file {}: {detail}",
            match json_type {
                JsonType::Songs => "songs",
                JsonType::Sets => "sets",
            },
            path.display()
        )))
    }
}

fn read_diff_file(path: &Path, json_type: &JsonType) -> Result<String, Box<dyn std::error::Error>> {
    std::fs::read_to_string(path).map_err(|error| {
        cli_error(format!(
            "failed to read {} diff file {}: {error}",
            match json_type {
                JsonType::Songs => "songs",
                JsonType::Sets => "sets",
            },
            path.display()
        ))
    })
}

fn process_diff_sets(
    base_data: Beatmapsets,
    diff_path: Option<PathBuf>,
) -> Result<Beatmapsets, Box<dyn std::error::Error>> {
    match diff_path {
        Some(path) => {
            let diff_content = read_diff_file(&path, &JsonType::Sets)?;
            let diff_data: Beatmapsets = serde_json::from_str(&diff_content).map_err(|error| {
                cli_error(format!(
                    "invalid sets diff file {}: {error}",
                    path.display()
                ))
            })?;
            Ok(diff_sets(&base_data, &diff_data))
        }
        None => Ok(base_data),
    }
}

fn process_diff_songs(
    base_data: SongsWithMapper,
    diff_path: Option<PathBuf>,
) -> Result<SongsWithMapper, Box<dyn std::error::Error>> {
    match diff_path {
        Some(path) => {
            let diff_content = read_diff_file(&path, &JsonType::Songs)?;
            let diff_data: Vec<SongWithMapper> =
                serde_json::from_str(&diff_content).map_err(|error| {
                    cli_error(format!(
                        "invalid songs diff file {}: {error}",
                        path.display()
                    ))
                })?;
            Ok(diff_songs(
                &base_data,
                &SongsWithMapper { songs: diff_data },
            ))
        }
        None => Ok(base_data),
    }
}

fn save_sets_data(
    is_diff: bool,
    output_dir: &Path,
    data: &Beatmapsets,
    algorithm: Algorithm,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let filename = output_filename(is_diff, algorithm, "sets");
    let json = serde_json::to_string_pretty(data)?;
    let path = marked_save_to_path(output_dir, &filename, &json)?;
    println!("Output file: {}", path.display());
    Ok(path)
}

fn save_songs_data(
    is_diff: bool,
    output_dir: &Path,
    data: &SongsWithMapper,
    algorithm: Algorithm,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let filename = output_filename(is_diff, algorithm, "songs");
    let json = serde_json::to_string_pretty(&data.songs)?;
    let path = marked_save_to_path(output_dir, &filename, &json)?;
    println!("Output file: {}", path.display());
    Ok(path)
}

fn output_filename(is_diff: bool, algorithm: Algorithm, kind: &str) -> String {
    let diff_mark = if is_diff { "diff_" } else { "" };
    let algorithm_mark = match algorithm {
        Algorithm::Osudb => "dm",
        Algorithm::Folder => "m",
    };
    format!("{diff_mark}{kind}_{algorithm_mark}.json")
}
