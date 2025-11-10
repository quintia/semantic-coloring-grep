use clap::{Arg, Command};
use std::path::PathBuf;
use std::process;

use cgr::{Config, Result, pattern_matcher, path_utils};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let matches = Command::new("cfind")
        .version("0.2.0")
        .about("Find command with semantic color support")
        .arg(
            Arg::new("files")
                .help("File patterns to search for")
                .num_args(0..)
                .required(false)
                .value_name("files"),
        )
        .arg(
            Arg::new("max-depth")
                .short('d')
                .long("max-depth")
                .help("Maximum directory depth")
                .value_name("NUM")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("glob")
                .short('g')
                .long("glob")
                .help("Include or exclude files and directories for searching that match the given glob")
                .value_name("GLOB")
                .action(clap::ArgAction::Append),
        )
        .arg(
            Arg::new("hidden")
                .short('.')
                .long("hidden")
                .help("Search hidden files and directories")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("follow")
                .short('L')
                .long("follow")
                .help("Follow symbolic links")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("one-file-system")
                .long("one-file-system")
                .help("Don't cross filesystem boundaries")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("max-filesize")
                .long("max-filesize")
                .help("Skip files larger than SIZE bytes")
                .value_name("SIZE")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("base-dir")
                .long("base-dir")
                .help("Base directory for relative paths (default: current directory)")
                .value_name("DIR")
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("absolute-paths")
                .long("absolute-paths")
                .help("Always show absolute paths")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("dark-theme")
                .long("dark-theme")
                .help("Use dark theme colors for file paths")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-color")
                .long("no-color")
                .help("Disable colored output")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-ignore")
                .long("no-ignore")
                .help("Don't respect .gitignore and other ignore files")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("sort")
                .long("sort")
                .help("Sort results by path")
                .value_name("SORT")
                .value_parser(["path"])
                .default_missing_value("path")
                .num_args(0..=1),
        )
        .get_matches();

    let file_patterns: Vec<String> = matches
        .get_many::<String>("files")
        .map(|values| values.map(|s| s.clone()).collect())
        .unwrap_or_else(Vec::new);
    
    // Check if no file patterns provided
    if file_patterns.is_empty() {
        return Err("引数が必要です。現在のディレクトリを指定するには明示的に '.' を書いてください".into());
    }

    let mut config = Config::default();
    
    if let Some(max_depth) = matches.get_one::<usize>("max-depth") {
        config.max_depth = Some(*max_depth);
    }
    
    if let Some(base_dir) = matches.get_one::<PathBuf>("base-dir") {
        config.base_dir = base_dir.clone();
    }
    
    config.absolute_paths = matches.get_flag("absolute-paths");
    config.dark_theme = matches.get_flag("dark-theme");
    config.no_color = matches.get_flag("no-color");
    config.no_ignore = matches.get_flag("no-ignore");
    config.sort_files = matches.get_one::<String>("sort").is_some();
    config.hidden = matches.get_flag("hidden");
    config.follow_links = matches.get_flag("follow");
    config.one_file_system = matches.get_flag("one-file-system");
    
    if let Some(max_filesize) = matches.get_one::<usize>("max-filesize") {
        config.max_filesize = Some(*max_filesize);
    }
    
    if let Some(globs) = matches.get_many::<String>("glob") {
        config.glob_patterns = globs.map(|s| s.clone()).collect();
    }

    
    let (file_patterns, search_paths) = pattern_matcher::parse_arguments(&file_patterns, &config.base_dir)?;

    let paths = pattern_matcher::build_walk_iterator(&file_patterns, &search_paths, &config)?;

    for path in paths {
        println!("{}", path_utils::format_path(&path, &config));
    }

    Ok(())
}