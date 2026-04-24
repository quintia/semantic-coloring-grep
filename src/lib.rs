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

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub mod lexical_coloring {
    use super::*;
    
    pub fn generate_lexical_color(segment: &str, is_dark: bool) -> Color {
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
                if segment == "." || segment == ".." {
                    colored_segments.push(segment.to_string());
                } else {
                    let color = generate_lexical_color(segment, config.dark_theme);
                    colored_segments.push(color.paint(segment).to_string());
                }
            }
        }
        
        colored_segments.join("/")
    }
}

pub mod pattern_matcher {
    use super::*;

    pub fn build_walk_iterator(
        paths: &[String],
        config: &Config,
    ) -> Result<impl Iterator<Item = PathBuf>> {
        // If no paths specified, use current directory
        let paths_to_walk: Vec<&str> = if paths.is_empty() {
            vec!["."]
        } else {
            paths.iter().map(|s| s.as_str()).collect()
        };

        // ripgrep approach: create WalkBuilder with first path, then add others
        let mut builder = WalkBuilder::new(paths_to_walk[0]);
        for path in paths_to_walk.iter().skip(1) {
            builder.add(path);
        }

        // Configure builder with options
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

        // Build glob set from -g patterns
        let glob_set = if !config.glob_patterns.is_empty() {
            let mut glob_builder = GlobSetBuilder::new();
            for pattern in &config.glob_patterns {
                glob_builder.add(Glob::new(pattern)?);
            }
            Some(glob_builder.build()?)
        } else {
            None
        };

        // Collect files
        let mut result_paths = Vec::new();
        for entry in builder.build() {
            if let Ok(entry) = entry {
                if entry.file_type().map_or(false, |ft| ft.is_file()) {
                    let path = entry.path();

                    // Apply glob filter if specified
                    if let Some(ref gs) = glob_set {
                        if !gs.is_match(path) {
                            continue;
                        }
                    }

                    // Check file size if max_filesize is set
                    if let Some(max_size) = config.max_filesize {
                        if let Ok(metadata) = entry.metadata() {
                            if metadata.len() > max_size as u64 {
                                continue;
                            }
                        }
                    }

                    result_paths.push(path.to_path_buf());
                }
            }
        }

        if config.sort_files {
            result_paths.sort();
        }

        Ok(result_paths.into_iter())
    }
}

pub mod unicode_utils {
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
        
        lexical_coloring::colorize_path(&display_path, config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_tree() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("cgr-test-{unique}"));

        fs::create_dir_all(root.join("src/nested")).unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn lib() {}\n").unwrap();
        fs::write(root.join("src/nested/mod.rs"), "pub fn nested() {}\n").unwrap();
        fs::write(root.join("README.md"), "# test\n").unwrap();

        root
    }
    
    #[test]
    fn test_lexical_color_consistency() {
        let color1 = lexical_coloring::generate_lexical_color("test", false);
        let color2 = lexical_coloring::generate_lexical_color("test", false);
        assert_eq!(format!("{:?}", color1), format!("{:?}", color2));
    }
    
    #[test]
    fn test_build_walk_iterator_collects_files_from_given_path() {
        let root = make_temp_tree();
        let config = Config::default();
        let paths = vec![root.to_string_lossy().to_string()];

        let collected: Vec<PathBuf> = pattern_matcher::build_walk_iterator(&paths, &config)
            .unwrap()
            .collect();

        assert!(collected.iter().any(|path| path.ends_with("src/lib.rs")));
        assert!(collected.iter().any(|path| path.ends_with("src/nested/mod.rs")));
        assert!(collected.iter().any(|path| path.ends_with("README.md")));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn test_build_walk_iterator_applies_glob_filters() {
        let root = make_temp_tree();
        let config = Config {
            glob_patterns: vec!["**/*.rs".to_string()],
            ..Config::default()
        };
        let paths = vec![root.to_string_lossy().to_string()];

        let collected: Vec<PathBuf> = pattern_matcher::build_walk_iterator(&paths, &config)
            .unwrap()
            .collect();

        assert!(collected.iter().all(|path| path.extension().is_some_and(|ext| ext == "rs")));
        assert!(collected.iter().any(|path| path.ends_with("src/lib.rs")));
        assert!(collected.iter().any(|path| path.ends_with("src/nested/mod.rs")));
        assert!(!collected.iter().any(|path| path.ends_with("README.md")));

        fs::remove_dir_all(root).unwrap();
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

    #[test]
    fn test_dot_segments_are_not_colored() {
        let config = Config::default();
        let path = Path::new("./src/..");
        let colored = lexical_coloring::colorize_path(path, &config);

        assert!(colored.starts_with("./"));
        assert!(colored.ends_with("/.."));
    }
}
