use clap::{Arg, Command};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process;
use regex::Regex;
use ansi_term::Color;
use terminal_size::{Width, terminal_size};

use cgr::{Config, Result, pattern_matcher, path_utils, unicode_utils};

#[derive(Debug, Clone)]
struct CgrConfig {
    base_config: Config,
    pattern: String,
    is_regex: bool,
    ignore_case: bool,
    invert_match: bool,
    show_line_numbers: bool,
    context_lines: usize,
    group_context: Option<usize>,
    max_count: Option<usize>,
    max_file_size: Option<usize>,
    word_regexp: bool,
    max_columns: Option<usize>,
    skip_long_lines: Option<usize>,
    output_limit: Option<usize>,
    no_file_color: bool,
    quiet_errors: bool,
    show_searched: bool,
    fit_terminal_width: bool,
    terminal_width: Option<usize>,
}

impl Default for CgrConfig {
    fn default() -> Self {
        Self {
            base_config: Config::default(),
            pattern: String::new(),
            is_regex: true,
            ignore_case: false,
            invert_match: false,
            show_line_numbers: true,
            context_lines: 0,
            group_context: None,
            max_count: None,
            max_file_size: Some(10 * 1024 * 1024), // 10MB default
            word_regexp: false,
            max_columns: None,
            skip_long_lines: None,
            output_limit: None,
            no_file_color: false,
            quiet_errors: false,
            show_searched: false,
            fit_terminal_width: false,
            terminal_width: None,
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let matches = Command::new("cgr")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Grep command with semantic color support")
        .arg(
            Arg::new("pattern")
                .help("Pattern to search for")
                .required(true)
                .value_name("pattern"),
        )
        .arg(
            Arg::new("files")
                .help("File patterns to search in (use '.' for current directory)")
                .num_args(0..)
                .required(false)
                .value_name("files"),
        )
        .arg(
            Arg::new("regex")
                .short('E')
                .help("Treat pattern as regex (default)")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("literal")
                .short('e')
                .help("Treat pattern as literal string")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("ignore-case")
                .short('i')
                .long("ignore-case")
                .help("Ignore case")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("invert-match")
                .short('v')
                .long("invert-match")
                .help("Invert match")
                .action(clap::ArgAction::SetTrue),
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
            Arg::new("line-number")
                .short('n')
                .long("line-number")
                .help("Show line numbers (default)")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-line-number")
                .short('N')
                .long("no-line-number")
                .help("Don't show line numbers")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("context")
                .short('C')
                .long("context")
                .help("Show context lines")
                .value_name("NUM")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("group-context")
                .short('G')
                .long("group-context")
                .help("Show context lines with rg-style grouping")
                .value_name("NUM")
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
            Arg::new("max-count")
                .short('m')
                .long("max-count")
                .help("Limit the number of matching lines")
                .value_name("NUM")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("word-regexp")
                .short('w')
                .long("word-regexp")
                .help("Match only whole words (bounded by word boundaries)")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-color")
                .long("no-color")
                .help("Disable colored output for machine processing or non-terminal usage")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("max-columns")
                .short('M')
                .long("max-columns")
                .help("Limit line output to NUM characters")
                .value_name("NUM")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("skip-long-lines")
                .long("skip-long-lines")
                .help("Skip lines longer than NUM characters (useful for minified JS/JSON)")
                .value_name("NUM")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("output-limit")
                .long("output-limit")
                .help("Stop after outputting NUM matching lines across all files")
                .value_name("NUM")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("dark-theme")
                .long("dark-theme")
                .help("Use dark theme colors for file paths")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-file-color")
                .long("no-file-color")
                .help("Disable semantic coloring for file paths")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("quiet-errors")
                .long("quiet-errors")
                .help("Don't show error messages for binary files")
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
        .arg(
            Arg::new("show-searched")
                .long("show-searched")
                .help("Show all searched files including those with no matches")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("fit-terminal-width")
                .long("fit-terminal-width")
                .help("Fit each output line to current terminal width to avoid wrapping")
                .action(clap::ArgAction::SetTrue),
        )
        .get_matches();

    let pattern = matches.get_one::<String>("pattern").unwrap().clone();
    let paths: Vec<String> = matches
        .get_many::<String>("files")
        .map(|values| values.map(|s| s.clone()).collect())
        .unwrap_or_else(Vec::new);

    // Check if no paths provided
    if paths.is_empty() {
        return Err("引数が必要です。現在のディレクトリを指定するには明示的に '.' を書いてください".into());
    }

    let mut config = CgrConfig::default();
    config.pattern = pattern;
    
    // Pattern handling: -e overrides -E, default is regex
    if matches.get_flag("literal") {
        config.is_regex = false;
    } else {
        config.is_regex = true; // Default or explicit -E
    }
    
    config.ignore_case = matches.get_flag("ignore-case");
    config.invert_match = matches.get_flag("invert-match");
    config.word_regexp = matches.get_flag("word-regexp");
    
    // Line number handling
    if matches.get_flag("no-line-number") {
        config.show_line_numbers = false;
    } else {
        config.show_line_numbers = true; // Default
    }
    
    if let Some(context) = matches.get_one::<usize>("context") {
        config.context_lines = *context;
    }
    
    if let Some(group_context) = matches.get_one::<usize>("group-context") {
        config.group_context = Some(*group_context);
    }
    
    // -C and -G are mutually exclusive
    if matches.get_one::<usize>("context").is_some() && matches.get_one::<usize>("group-context").is_some() {
        return Err("Options -C and -G are mutually exclusive".into());
    }

    // --show-searched and -G are mutually exclusive
    if matches.get_flag("show-searched") && matches.get_one::<usize>("group-context").is_some() {
        return Err("Options --show-searched and -G are mutually exclusive".into());
    }
    
    if let Some(max_count) = matches.get_one::<usize>("max-count") {
        config.max_count = Some(*max_count);
    }
    
    if let Some(max_filesize) = matches.get_one::<usize>("max-filesize") {
        config.max_file_size = Some(*max_filesize);
    }
    
    if let Some(max_columns) = matches.get_one::<usize>("max-columns") {
        config.max_columns = Some(*max_columns);
    }
    
    if let Some(skip_long_lines) = matches.get_one::<usize>("skip-long-lines") {
        config.skip_long_lines = Some(*skip_long_lines);
    }
    
    if let Some(output_limit) = matches.get_one::<usize>("output-limit") {
        config.output_limit = Some(*output_limit);
    }
    
    // Base config
    if let Some(max_depth) = matches.get_one::<usize>("max-depth") {
        config.base_config.max_depth = Some(*max_depth);
    }
    
    if let Some(base_dir) = matches.get_one::<PathBuf>("base-dir") {
        config.base_config.base_dir = base_dir.clone();
    }
    
    config.base_config.absolute_paths = matches.get_flag("absolute-paths");
    config.base_config.dark_theme = matches.get_flag("dark-theme");
    config.base_config.no_ignore = matches.get_flag("no-ignore");
    config.base_config.sort_files = matches.get_one::<String>("sort").is_some();
    config.base_config.hidden = matches.get_flag("hidden");
    config.base_config.follow_links = matches.get_flag("follow");
    config.base_config.one_file_system = matches.get_flag("one-file-system");
    
    if let Some(max_filesize) = matches.get_one::<usize>("max-filesize") {
        config.base_config.max_filesize = Some(*max_filesize);
    }
    
    if let Some(globs) = matches.get_many::<String>("glob") {
        config.base_config.glob_patterns = globs.map(|s| s.clone()).collect();
    }
    
    // Color handling
    config.base_config.no_color = matches.get_flag("no-color");
    config.no_file_color = matches.get_flag("no-file-color") || matches.get_flag("no-color");
    config.quiet_errors = matches.get_flag("quiet-errors");
    config.show_searched = matches.get_flag("show-searched");
    config.fit_terminal_width = matches.get_flag("fit-terminal-width");
    config.terminal_width = if config.fit_terminal_width {
        detect_terminal_width()
    } else {
        None
    };


    let result_paths = pattern_matcher::build_walk_iterator(&paths, &config.base_config)?;

    search_files(result_paths, &config)?;

    Ok(())
}

fn search_files(paths: impl Iterator<Item = PathBuf>, config: &CgrConfig) -> Result<()> {
    let regex = if config.is_regex {
        let mut pattern = config.pattern.clone();
        
        if config.word_regexp {
            pattern = format!(r"\b{}\b", regex::escape(&pattern));
        }
        
        let mut builder = regex::RegexBuilder::new(&pattern);
        builder.case_insensitive(config.ignore_case);
        Some(builder.build()?)
    } else {
        None
    };

    let mut total_output_count = 0;
    
    for path in paths {
        if let Some(limit) = config.output_limit {
            if total_output_count >= limit {
                break;
            }
        }
        
        // Check file size
        if let Some(max_size) = config.max_file_size {
            if let Ok(metadata) = path.metadata() {
                if metadata.len() > max_size as u64 {
                    continue;
                }
            }
        }
        
        let remaining_limit = config.output_limit.map(|limit| limit - total_output_count);
        let file_output_count = search_file(&path, config, &regex, remaining_limit)?;
        total_output_count += file_output_count;
    }
    
    Ok(())
}

fn search_file(path: &PathBuf, config: &CgrConfig, regex: &Option<Regex>, remaining_limit: Option<usize>) -> Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    
    let mut line_number = 0;
    let mut match_count = 0;
    let mut output_count = 0;
    let mut lines: Vec<String> = Vec::new();
    let mut line_numbers: Vec<usize> = Vec::new();
    
    // Read all lines first for context processing
    for line_result in reader.lines() {
        let line = match line_result {
            Ok(line) => line,
            Err(e) => {
                let display_path = if let Ok(relative) = path.strip_prefix(&config.base_config.base_dir) {
                    relative.to_path_buf()
                } else {
                    path.to_path_buf()
                };
                if !config.quiet_errors {
                    let warning_color = if config.base_config.dark_theme {
                        Color::RGB(220, 220, 220) // Lighter than context gray for dark theme
                    } else {
                        Color::RGB(120, 120, 120) // Lighter than context gray for light theme
                    };
                    eprintln!("{}Warning: Skipping binary file: {} ({}){}", warning_color.prefix(), display_path.display(), e, warning_color.suffix());
                }
                return Ok(0);
            }
        };
        line_number += 1;
        lines.push(line);
        line_numbers.push(line_number);
    }
    
    // Find all matches first
    let mut matches = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        // Skip long lines if configured
        if let Some(skip_len) = config.skip_long_lines {
            if unicode_utils::display_width(&line) > skip_len {
                continue;
            }
        }
        
        let is_match = if let Some(ref regex) = regex {
            regex.is_match(&line)
        } else {
            // Literal search
            if config.ignore_case {
                line.to_lowercase().contains(&config.pattern.to_lowercase())
            } else {
                line.contains(&config.pattern)
            }
        };
        
        let is_match = if config.invert_match { !is_match } else { is_match };
        
        if is_match {
            matches.push(i);
            match_count += 1;
            
            if let Some(max) = config.max_count {
                if match_count >= max {
                    break;
                }
            }
        }
    }
    
    let formatted_path = if config.no_file_color {
        path_utils::format_path(path, &Config { no_color: true, ..config.base_config.clone() })
    } else {
        path_utils::format_path(path, &config.base_config)
    };

    if matches.is_empty() {
        if config.show_searched {
            emit_output_line(config, format!("{}-", formatted_path));
        }
        return Ok(0);
    }
    
    if let Some(group_context) = config.group_context {
        // Group context mode (rg-style)
        output_count += output_group_context(path, &lines, &line_numbers, &matches, &config, &regex, group_context, remaining_limit)?;
    } else if config.context_lines > 0 {
        // Process matches with context merging
        let mut ranges = Vec::new();
        
        for &match_idx in &matches {
            let start = if match_idx >= config.context_lines { match_idx - config.context_lines } else { 0 };
            let end = std::cmp::min(match_idx + config.context_lines + 1, lines.len());
            ranges.push((start, end, match_idx));
        }
        
        // Merge overlapping ranges
        let mut merged_ranges: Vec<(usize, usize, Vec<usize>)> = Vec::new();
        for (start, end, match_idx) in ranges {
            if let Some(last) = merged_ranges.last_mut() {
                if start <= last.1 {
                    // Overlapping or adjacent ranges, merge them
                    last.1 = std::cmp::max(last.1, end);
                    last.2.push(match_idx);
                } else {
                    // Non-overlapping range, add new one
                    merged_ranges.push((start, end, vec![match_idx]));
                }
            } else {
                // First range
                merged_ranges.push((start, end, vec![match_idx]));
            }
        }
        
        // Output merged ranges
        for (start, end, match_indices) in merged_ranges {
            for i in start..end {
                if let Some(limit) = remaining_limit {
                    if output_count >= limit {
                        return Ok(output_count);
                    }
                }
                
                let line = &lines[i];
                let line_num = line_numbers[i];
                let is_match = match_indices.contains(&i);
                
                let display_line = if let Some(max_cols) = config.max_columns {
                    unicode_utils::truncate_to_width(line, max_cols)
                } else {
                    line.to_string()
                };
                
                if is_match {
                    output_count += 1;
                    let highlighted_line = if config.base_config.no_color {
                        display_line
                    } else {
                        highlight_matches(&display_line, &config.pattern, regex, config.ignore_case)
                    };
                    
                    if config.show_line_numbers {
                        emit_output_line(config, format!("{}:{}: {}", formatted_path, line_num, highlighted_line));
                    } else {
                        emit_output_line(config, format!("{}: {}", formatted_path, highlighted_line));
                    }
                } else {
                    let colored_context = if config.base_config.no_color {
                        display_line
                    } else {
                        let gray_color = if config.base_config.dark_theme {
                            Color::RGB(200, 200, 200) // Light gray for dark theme
                        } else {
                            Color::RGB(100, 100, 100) // Dark gray for light theme
                        };
                        gray_color.paint(&display_line).to_string()
                    };
                    
                    if config.show_line_numbers {
                        emit_output_line(config, format!("{}:{}- {}", formatted_path, line_num, colored_context));
                    } else {
                        emit_output_line(config, format!("{}- {}", formatted_path, colored_context));
                    }
                }
            }
        }
    } else {
        // No context mode
        for &match_idx in &matches {
            if let Some(limit) = remaining_limit {
                if output_count >= limit {
                    break;
                }
            }
            
            output_count += 1;
            let line = &lines[match_idx];
            let line_num = line_numbers[match_idx];
            
            let display_line = if let Some(max_cols) = config.max_columns {
                unicode_utils::truncate_to_width(line, max_cols)
            } else {
                line.to_string()
            };
            
            let highlighted_line = if config.base_config.no_color {
                display_line
            } else {
                highlight_matches(&display_line, &config.pattern, regex, config.ignore_case)
            };
            
            if config.show_line_numbers {
                emit_output_line(config, format!("{}:{} {}", formatted_path, line_num, highlighted_line));
            } else {
                emit_output_line(config, format!("{}: {}", formatted_path, highlighted_line));
            }
        }
    }
    
    Ok(output_count)
}

fn output_group_context(
    path: &PathBuf,
    lines: &[String],
    line_numbers: &[usize],
    matches: &[usize],
    config: &CgrConfig,
    regex: &Option<Regex>,
    group_context: usize,
    remaining_limit: Option<usize>,
) -> Result<usize> {
    let mut output_count = 0;
    let mut ranges = Vec::new();
    
    // Build context ranges
    for &match_idx in matches {
        let start = if match_idx >= group_context { match_idx - group_context } else { 0 };
        let end = std::cmp::min(match_idx + group_context + 1, lines.len());
        ranges.push((start, end, match_idx));
    }
    
    // Merge overlapping ranges
    let mut merged_ranges: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for (start, end, match_idx) in ranges {
        if let Some(last) = merged_ranges.last_mut() {
            if start <= last.1 {
                last.1 = std::cmp::max(last.1, end);
                last.2.push(match_idx);
            } else {
                merged_ranges.push((start, end, vec![match_idx]));
            }
        } else {
            merged_ranges.push((start, end, vec![match_idx]));
        }
    }
    
    // Output file header
    let formatted_path = if config.no_file_color {
        path_utils::format_path(path, &Config { no_color: true, ..config.base_config.clone() })
    } else {
        path_utils::format_path(path, &config.base_config)
    };
    
    emit_output_line(config, formatted_path);
    
    // Process each chunk
    for (i, (start, end, match_indices)) in merged_ranges.iter().enumerate() {
        // Add separator between chunks
        if i > 0 {
            emit_output_line(config, "--".to_string());
        }
        
        for j in *start..*end {
            if let Some(limit) = remaining_limit {
                if output_count >= limit {
                    return Ok(output_count);
                }
            }
            
            let line = &lines[j];
            let line_num = line_numbers[j];
            let is_match = match_indices.contains(&j);
            
            let display_line = if let Some(max_cols) = config.max_columns {
                unicode_utils::truncate_to_width(line, max_cols)
            } else {
                line.to_string()
            };
            
            if is_match {
                output_count += 1;
                let highlighted_line = if config.base_config.no_color {
                    display_line
                } else {
                    highlight_matches(&display_line, &config.pattern, regex, config.ignore_case)
                };
                
                if config.show_line_numbers {
                    emit_output_line(config, format!("{}: {}", line_num, highlighted_line));
                } else {
                    emit_output_line(config, highlighted_line);
                }
            } else {
                let colored_context = if config.base_config.no_color {
                    display_line
                } else {
                    let gray_color = if config.base_config.dark_theme {
                        Color::RGB(200, 200, 200)
                    } else {
                        Color::RGB(100, 100, 100)
                    };
                    gray_color.paint(&display_line).to_string()
                };
                
                if config.show_line_numbers {
                    emit_output_line(config, format!("{}- {}", line_num, colored_context));
                } else {
                    emit_output_line(config, colored_context);
                }
            }
        }
    }
    
    // Add blank line after file
    println!();
    
    Ok(output_count)
}

fn highlight_matches(line: &str, pattern: &str, regex: &Option<Regex>, ignore_case: bool) -> String {
    if let Some(regex) = regex {
        let mut result = String::new();
        let mut last_end = 0;
        
        for mat in regex.find_iter(line) {
            result.push_str(&line[last_end..mat.start()]);
            result.push_str(&Color::Red.paint(mat.as_str()).to_string());
            last_end = mat.end();
        }
        result.push_str(&line[last_end..]);
        result
    } else {
        // Literal search highlighting
        let search_pattern = if ignore_case {
            pattern.to_lowercase()
        } else {
            pattern.to_string()
        };
        
        let search_line = if ignore_case {
            line.to_lowercase()
        } else {
            line.to_string()
        };
        
        if let Some(pos) = search_line.find(&search_pattern) {
            let before = &line[..pos];
            let matched = &line[pos..pos + pattern.len()];
            let after = &line[pos + pattern.len()..];
            
            format!("{}{}{}", before, Color::Red.paint(matched).to_string(), after)
        } else {
            line.to_string()
        }
    }
}

fn detect_terminal_width() -> Option<usize> {
    if let Ok(columns) = std::env::var("COLUMNS") {
        if let Ok(parsed) = columns.parse::<usize>() {
            if parsed > 0 {
                return Some(parsed);
            }
        }
    }

    terminal_size().map(|(Width(w), _)| w as usize).filter(|w| *w > 0)
}

fn emit_output_line(config: &CgrConfig, line: String) {
    if let Some(width) = config.terminal_width {
        if config.fit_terminal_width {
            println!("{}", truncate_ansi_to_width(&line, width));
            return;
        }
    }
    println!("{}", line);
}

fn truncate_ansi_to_width(input: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }

    let mut output = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut current_width = 0;
    let mut truncated = false;

    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let start = i;
            i += 2;
            while i < bytes.len() {
                let b = bytes[i];
                i += 1;
                if (0x40..=0x7e).contains(&b) {
                    break;
                }
            }
            output.push_str(&input[start..i]);
            continue;
        }

        let ch = match input[i..].chars().next() {
            Some(ch) => ch,
            None => break,
        };
        let char_width = unicode_utils::display_width(ch.encode_utf8(&mut [0; 4]));
        if current_width + char_width > max_width {
            truncated = true;
            break;
        }

        output.push(ch);
        current_width += char_width;
        i += ch.len_utf8();
    }

    if truncated && !output.ends_with("\x1b[0m") {
        output.push_str("\x1b[0m");
    }

    output
}
