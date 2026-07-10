//! Resolved run configuration: set from CLI flags.

use crate::cli::Args;
use anyhow::{Result, anyhow};
use std::path::PathBuf;

/// Effective settings for one run.
pub struct Config {
    pub path: PathBuf,

    pub include_ext: Vec<String>,

    pub exclude_ext: Vec<String>,

    pub exclude_dirs: Vec<String>,

    pub exclude_files: Vec<String>,

    pub format: String,
}

fn default_path() -> PathBuf {
    PathBuf::from(".")
}

fn default_format() -> String {
    "text".to_string()
}

fn default_exclude_ext() -> Vec<String> {
    vec![]
}

/// Strip a leading dot from each extension so `".rs"` and `"rs"` are
/// equivalent.
fn strip_leading_dots(extensions: &[String]) -> Vec<String> {
    extensions
        .iter()
        .map(|e| e.trim_start_matches('.').to_string())
        .collect()
}

fn default_exclude_dirs() -> Vec<String> {
    vec![
        ".git".to_string(),
        ".svn".to_string(),
        ".hg".to_string(),
        "target".to_string(),
        "node_modules".to_string(),
        "dist".to_string(),
        "build".to_string(),
        ".idea".to_string(),
        ".vscode".to_string(),
        "__pycache__".to_string(),
        ".pytest_cache".to_string(),
        "vendor".to_string(),
    ]
}

impl Config {
    pub fn load(args: &Args) -> Result<Self> {
        let mut config = Self::default();

        if let Some(ref path) = args.path {
            path.clone_into(&mut config.path);
        }

        if !config.path.exists() {
            return Err(anyhow!("Path not found: {}", config.path.display()));
        }

        if let Some(ref ext) = args.include_ext {
            config.include_ext = strip_leading_dots(ext);
        }

        if let Some(ref ext) = args.exclude_ext {
            config.exclude_ext.extend(strip_leading_dots(ext));
        }

        if let Some(ref dirs) = args.exclude_dirs {
            config.exclude_dirs.extend(dirs.clone());
        }

        if let Some(ref files) = args.exclude_files {
            config.exclude_files.extend(files.clone());
        }

        if let Some(ref format) = args.format {
            format.clone_into(&mut config.format);
        }

        Ok(config)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            path: default_path(),
            include_ext: vec![],
            exclude_ext: default_exclude_ext(),
            exclude_dirs: default_exclude_dirs(),
            exclude_files: vec![],
            format: default_format(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn base_args() -> Args {
        Args {
            path: None,
            include_ext: None,
            exclude_ext: None,
            exclude_dirs: None,
            exclude_files: None,
            format: None,
        }
    }

    #[test]
    fn default_config_matches_documented_defaults() {
        let config = Config::default();
        assert_eq!(config.format, "text");
        assert!(config.exclude_dirs.contains(&"node_modules".to_string()));
    }

    #[test]
    fn missing_path_is_an_error() {
        let mut args = base_args();
        args.path = Some(PathBuf::from("/this/path/does/not/exist/hopefully"));
        assert!(Config::load(&args).is_err());
    }

    #[test]
    fn cli_path_overrides_default() {
        let mut args = base_args();
        args.path = Some(PathBuf::from("src"));
        let config = Config::load(&args).unwrap();
        assert_eq!(config.path, PathBuf::from("src"));
    }

    #[test]
    fn include_ext_strips_leading_dot() {
        let mut args = base_args();
        args.include_ext = Some(vec![".rs".to_string(), "py".to_string()]);
        let config = Config::load(&args).unwrap();
        assert_eq!(config.include_ext, vec!["rs".to_string(), "py".to_string()]);
    }

    #[test]
    fn cli_excludes_are_additive_not_replacing() {
        let mut args = base_args();
        args.exclude_dirs = Some(vec!["custom_dir".to_string()]);
        let config = Config::load(&args).unwrap();
        // Built-in default excludes are still present alongside the CLI addition.
        assert!(config.exclude_dirs.contains(&"target".to_string()));
        assert!(config.exclude_dirs.contains(&"custom_dir".to_string()));
    }

    #[test]
    fn cli_format_overrides_default() {
        let mut args = base_args();
        args.format = Some("json".to_string());
        let config = Config::load(&args).unwrap();
        assert_eq!(config.format, "json");
    }

    #[test]
    fn format_defaults_to_text_without_cli_override() {
        let args = base_args();
        let config = Config::load(&args).unwrap();
        assert_eq!(config.format, "text");
    }
}
