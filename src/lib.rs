use ansi_term::Color;
use globset::{Glob, GlobSetBuilder};
use ignore::WalkBuilder;
use std::path::{Path, PathBuf};
pub use regex;

#[derive(Debug, Clone)]
pub struct Config {
    pub base_dir: PathBuf,
    pub max_depth: Option<usize>,
    pub absolute_paths: bool,
    pub dark_theme: bool,
    pub no_color: bool,
    pub no_ignore: bool,
    pub sort_files: bool,
    pub hidden: bool,
    pub follow_links: bool,
    pub one_file_system: bool,
    pub max_filesize: Option<usize>,
    pub glob_patterns: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            max_depth: None,
            absolute_paths: false,
            dark_theme: false,
            no_color: false,
            no_ignore: false,
            sort_files: false,
            hidden: false,
            follow_links: false,
            one_file_system: false,
            max_filesize: None,
            glob_patterns: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum PatternType {
    FilePattern(String),
    DirectoryPattern(String),
    GlobPattern(String),
    ExistingPath(PathBuf),
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub mod semantic_color {
    use super::*;
    
    pub fn generate_semantic_color(segment: &str, is_dark: bool) -> Color {
        let mut hash = 0i32;
        for ch in segment.chars() {
            hash = hash.wrapping_mul(31).wrapping_add(ch as i32);
        }
        
        let hue = hash.unsigned_abs() % 360;
        let saturation = 60 + (hash.unsigned_abs() % 20);
        
        let lightness = if is_dark {
            60 + (hash.unsigned_abs() % 20)
        } else {
            30 + (hash.unsigned_abs() % 20)
        };
        
        hsl_to_ansi_color(hue, saturation, lightness)
    }
    
    fn hsl_to_ansi_color(h: u32, s: u32, l: u32) -> Color {
        let h = h as f64 / 360.0;
        let s = s as f64 / 100.0;
        let l = l as f64 / 100.0;
        
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;
        
        let (r, g, b) = match (h * 6.0) as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        
        Color::RGB(
            ((r + m) * 255.0) as u8,
            ((g + m) * 255.0) as u8,
            ((b + m) * 255.0) as u8,
        )
    }
    
    pub fn colorize_path(path: &Path, config: &Config) -> String {
        if config.no_color {
            return path.to_string_lossy().to_string();
        }
        
        let path_str = path.to_string_lossy();
        let segments: Vec<&str> = path_str.split('/').collect();
        
        let mut colored_segments = Vec::new();
        for segment in segments {
            if !segment.is_empty() {
                let color = generate_semantic_color(segment, config.dark_theme);
                colored_segments.push(color.paint(segment).to_string());
            }
        }
        
        colored_segments.join("/")
    }
}

pub mod pattern_matcher {
    use super::*;
    
    pub fn classify_pattern(pattern: &str, base_dir: &Path) -> PatternType {
        if pattern == "." {
            return PatternType::DirectoryPattern("./".to_string());
        }
        
        if pattern == ".." {
            return PatternType::DirectoryPattern("../".to_string());
        }
        
        if pattern.ends_with("/.") {
            let cleaned = pattern.trim_end_matches("/.").to_string() + "/";
            return PatternType::DirectoryPattern(cleaned);
        }
        
        if pattern.ends_with("/..") {
            let cleaned = pattern.to_string() + "/";
            return PatternType::DirectoryPattern(cleaned);
        }
        
        if pattern.ends_with('/') {
            return PatternType::DirectoryPattern(pattern.to_string());
        }
        
        if pattern.contains('/') {
            return PatternType::GlobPattern(pattern.to_string());
        }
        
        if !pattern.contains('/') && !pattern.contains('*') {
            let path = base_dir.join(pattern);
            if path.exists() {
                return PatternType::ExistingPath(path);
            }
        }
        
        PatternType::FilePattern(pattern.to_string())
    }
    
    pub fn parse_arguments(args: &[String], base_dir: &Path) -> Result<(Vec<PatternType>, Vec<PatternType>)> {
        parse_arguments_with_explain(args, base_dir, false)
    }
    
    pub fn parse_arguments_for_explain(args: &[String], base_dir: &Path) -> Result<(Vec<PatternType>, Vec<PatternType>)> {
        parse_arguments_with_explain(args, base_dir, true)
    }
    
    fn parse_arguments_with_explain(args: &[String], base_dir: &Path, is_explain: bool) -> Result<(Vec<PatternType>, Vec<PatternType>)> {
        let mut file_patterns = Vec::new();
        let mut search_paths = Vec::new();
        let mut found_search_path = false;
        let mut has_file_patterns = false;
        
        for arg in args {
            let pattern_type = classify_pattern(arg, base_dir);
            
            // Once we find a search path, all subsequent args are search paths
            if found_search_path {
                // Validate that file patterns don't come after directory patterns
                if matches!(pattern_type, PatternType::FilePattern(_)) {
                    let hint = if is_explain { "" } else { " Use --explain-args to check argument interpretation." };
                    return Err(format!("File pattern '{}' cannot appear after directory patterns. File patterns must come before directory patterns.{}", arg, hint).into());
                }
                search_paths.push(pattern_type);
                continue;
            }
            
            match pattern_type {
                PatternType::FilePattern(_) => {
                    has_file_patterns = true;
                    file_patterns.push(pattern_type);
                }
                PatternType::ExistingPath(ref path) if path.is_dir() => {
                    // exact-dir must come after file-pattern
                    if !has_file_patterns {
                        let hint = if is_explain { "" } else { " Use --explain-args to check argument interpretation." };
                        return Err(format!("Directory '{}' cannot appear before file patterns. Directories must come after file patterns.{}", arg, hint).into());
                    }
                    found_search_path = true;
                    search_paths.push(pattern_type);
                }
                PatternType::ExistingPath(_) | PatternType::GlobPattern(_) => {
                    // exact-file and glob-pattern can appear anywhere
                    if has_file_patterns || found_search_path {
                        search_paths.push(pattern_type);
                    } else {
                        file_patterns.push(pattern_type);
                    }
                }
                PatternType::DirectoryPattern(_) => {
                    // Directory patterns start search paths
                    found_search_path = true;
                    search_paths.push(pattern_type);
                }
            }
        }
        
        // If no search paths found, add current directory
        if search_paths.is_empty() {
            search_paths.push(PatternType::DirectoryPattern("./".to_string()));
        }
        
        Ok((file_patterns, search_paths))
    }
    
    pub fn explain_patterns(file_patterns: &[PatternType], search_paths: &[PatternType]) {
        for pattern in file_patterns {
            match pattern {
                PatternType::FilePattern(p) => println!("[file-pattern] \"{}\"", p),
                PatternType::GlobPattern(p) => println!("[glob-pattern] \"{}\"", p),
                PatternType::DirectoryPattern(p) => println!("[search-path] \"{}\"", p),
                PatternType::ExistingPath(p) => {
                    if p.is_file() {
                        println!("[exact-file] \"{}\"", p.display());
                    } else {
                        println!("[exact-dir] \"{}\"", p.display());
                    }
                }
            }
        }
        
        for pattern in search_paths {
            match pattern {
                PatternType::FilePattern(p) => println!("[file-pattern] \"{}\"", p),
                PatternType::GlobPattern(p) => println!("[glob-pattern] \"{}\"", p),
                PatternType::DirectoryPattern(p) => println!("[search-path] \"{}\"", p),
                PatternType::ExistingPath(p) => {
                    if p.is_file() {
                        println!("[exact-file] \"{}\"", p.display());
                    } else {
                        println!("[exact-dir] \"{}\"", p.display());
                    }
                }
            }
        }
    }
    
    pub fn build_walk_iterator(
        file_patterns: &[PatternType],
        search_paths: &[PatternType],
        config: &Config,
    ) -> Result<impl Iterator<Item = PathBuf>> {
        let mut builder = WalkBuilder::new(&config.base_dir);
        
        if let Some(depth) = config.max_depth {
            builder.max_depth(Some(depth));
        }
        
        if config.no_ignore {
            builder.ignore(false);
        }
        
        if config.hidden {
            builder.hidden(false);
        }
        
        if config.follow_links {
            builder.follow_links(true);
        }
        
        if config.one_file_system {
            builder.same_file_system(true);
        }
        
        let mut file_pattern_strs = Vec::new();
        let mut directory_patterns = Vec::new();
        let mut glob_patterns = Vec::new();
        let mut existing_paths = Vec::new();
        
        // Process file patterns
        for pattern in file_patterns {
            match pattern {
                PatternType::FilePattern(p) => file_pattern_strs.push(p),
                PatternType::GlobPattern(p) => glob_patterns.push(p),
                _ => {} // File patterns shouldn't contain other types
            }
        }
        
        // Process search paths
        for pattern in search_paths {
            match pattern {
                PatternType::DirectoryPattern(p) => directory_patterns.push(p),
                PatternType::GlobPattern(p) => glob_patterns.push(p),
                PatternType::ExistingPath(p) => existing_paths.push(p),
                _ => {} // Search paths shouldn't contain FilePattern
            }
        }
        
        let mut paths = Vec::new();
        
        for existing_path in existing_paths {
            if existing_path.is_file() {
                paths.push(existing_path.clone());
            } else if existing_path.is_dir() {
                let mut sub_builder = WalkBuilder::new(existing_path);
                if let Some(depth) = config.max_depth {
                    sub_builder.max_depth(Some(depth));
                }
                if config.no_ignore {
                    sub_builder.ignore(false);
                }
                if config.hidden {
                    sub_builder.hidden(false);
                }
                if config.follow_links {
                    sub_builder.follow_links(true);
                }
                if config.one_file_system {
                    sub_builder.same_file_system(true);
                }
                
                for entry in sub_builder.build() {
                    if let Ok(entry) = entry {
                        if entry.file_type().map_or(false, |ft| ft.is_file()) {
                            paths.push(entry.path().to_path_buf());
                        }
                    }
                }
            }
        }
        
        // This section is now handled below in the pattern matching logic
        
        // Apply file patterns and glob patterns to search paths
        if !file_pattern_strs.is_empty() || !glob_patterns.is_empty() || !config.glob_patterns.is_empty() {
            let mut glob_builder = GlobSetBuilder::new();
            
            for file_pattern in file_pattern_strs {
                glob_builder.add(Glob::new(file_pattern)?);
            }
            
            for glob_pattern in glob_patterns {
                glob_builder.add(Glob::new(glob_pattern)?);
            }
            
            for glob_pattern in &config.glob_patterns {
                glob_builder.add(Glob::new(glob_pattern)?);
            }
            
            let glob_set = glob_builder.build()?;
            
            // Apply patterns to each search path
            for dir_pattern in directory_patterns {
                let walk_path = if dir_pattern.starts_with('/') {
                    PathBuf::from(dir_pattern)
                } else {
                    config.base_dir.join(dir_pattern)
                };
                
                if walk_path.exists() && walk_path.is_dir() {
                    let mut sub_builder = WalkBuilder::new(&walk_path);
                    if let Some(depth) = config.max_depth {
                        sub_builder.max_depth(Some(depth));
                    }
                    if config.no_ignore {
                        sub_builder.ignore(false);
                    }
                    if config.hidden {
                        sub_builder.hidden(false);
                    }
                    if config.follow_links {
                        sub_builder.follow_links(true);
                    }
                    if config.one_file_system {
                        sub_builder.same_file_system(true);
                    }
                    
                    for entry in sub_builder.build() {
                        if let Ok(entry) = entry {
                            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                                let path = entry.path();
                                if glob_set.is_match(path) {
                                    // Check file size if max_filesize is set
                                    if let Some(max_size) = config.max_filesize {
                                        if let Ok(metadata) = entry.metadata() {
                                            if metadata.len() > max_size as u64 {
                                                continue;
                                            }
                                        }
                                    }
                                    paths.push(path.to_path_buf());
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // No file patterns, just return all files from search paths
            for dir_pattern in directory_patterns {
                let walk_path = if dir_pattern.starts_with('/') {
                    PathBuf::from(dir_pattern)
                } else {
                    config.base_dir.join(dir_pattern)
                };
                
                if walk_path.exists() && walk_path.is_dir() {
                    let mut sub_builder = WalkBuilder::new(&walk_path);
                    if let Some(depth) = config.max_depth {
                        sub_builder.max_depth(Some(depth));
                    }
                    if config.no_ignore {
                        sub_builder.ignore(false);
                    }
                    if config.hidden {
                        sub_builder.hidden(false);
                    }
                    if config.follow_links {
                        sub_builder.follow_links(true);
                    }
                    if config.one_file_system {
                        sub_builder.same_file_system(true);
                    }
                    
                    for entry in sub_builder.build() {
                        if let Ok(entry) = entry {
                            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                                // Check file size if max_filesize is set
                                if let Some(max_size) = config.max_filesize {
                                    if let Ok(metadata) = entry.metadata() {
                                        if metadata.len() > max_size as u64 {
                                            continue;
                                        }
                                    }
                                }
                                paths.push(entry.path().to_path_buf());
                            }
                        }
                    }
                }
            }
        }
        
        if config.sort_files {
            paths.sort();
        }
        
        Ok(paths.into_iter())
    }
}

pub mod unicode_utils {
    use super::*;
    
    pub fn display_width(s: &str) -> usize {
        s.chars().map(|ch| {
            match unicode_width::UnicodeWidthChar::width(ch) {
                Some(0) => 0,
                Some(1) => 1,
                Some(2) => 2,
                Some(_) => 1,
                None => 0,
            }
        }).sum()
    }
    
    pub fn truncate_to_width(s: &str, max_width: usize) -> String {
        let mut result = String::new();
        let mut current_width = 0;
        
        for ch in s.chars() {
            let char_width = match unicode_width::UnicodeWidthChar::width(ch) {
                Some(0) => 0,
                Some(1) => 1,
                Some(2) => 2,
                Some(_) => 1,
                None => 0,
            };
            
            if current_width + char_width > max_width {
                break;
            }
            
            result.push(ch);
            current_width += char_width;
        }
        
        result
    }
}

pub mod path_utils {
    use super::*;
    
    pub fn format_path(path: &Path, config: &Config) -> String {
        let display_path = if config.absolute_paths {
            path.to_path_buf()
        } else {
            if let Ok(relative) = path.strip_prefix(&config.base_dir) {
                relative.to_path_buf()
            } else {
                path.to_path_buf()
            }
        };
        
        semantic_color::colorize_path(&display_path, config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    
    #[test]
    fn test_semantic_color_consistency() {
        let color1 = semantic_color::generate_semantic_color("test", false);
        let color2 = semantic_color::generate_semantic_color("test", false);
        assert_eq!(format!("{:?}", color1), format!("{:?}", color2));
    }
    
    #[test]
    fn test_pattern_classification() {
        let base_dir = Path::new(".");
        
        assert!(matches!(
            pattern_matcher::classify_pattern("*.rs", base_dir),
            PatternType::FilePattern(_)
        ));
        
        assert!(matches!(
            pattern_matcher::classify_pattern("src/", base_dir),
            PatternType::DirectoryPattern(_)
        ));
        
        assert!(matches!(
            pattern_matcher::classify_pattern("src/*.rs", base_dir),
            PatternType::GlobPattern(_)
        ));
        
        assert!(matches!(
            pattern_matcher::classify_pattern(".", base_dir),
            PatternType::DirectoryPattern(_)
        ));
    }
    
    #[test]
    fn test_unicode_width() {
        assert_eq!(unicode_utils::display_width("hello"), 5);
        assert_eq!(unicode_utils::display_width("こんにちは"), 10);
        assert_eq!(unicode_utils::display_width("hello世界"), 9);
    }
    
    #[test]
    fn test_truncate_to_width() {
        assert_eq!(unicode_utils::truncate_to_width("hello", 3), "hel");
        assert_eq!(unicode_utils::truncate_to_width("こんにちは", 6), "こんに");
        assert_eq!(unicode_utils::truncate_to_width("hello世界", 7), "hello世");
    }
}