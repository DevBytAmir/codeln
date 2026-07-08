//! Resolved run configuration: set from CLI flags.

use crate::cli::Args;
use anyhow::{Result, anyhow};
use std::path::PathBuf;

/// Effective settings for one run.
pub struct Config {
    pub path: PathBuf,

    pub format: String,
}

fn default_path() -> PathBuf {
    PathBuf::from(".")
}

fn default_format() -> String {
    "text".to_string()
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
            format: None,
        }
    }

    #[test]
    fn default_config_matches_documented_defaults() {
        let config = Config::default();
        assert_eq!(config.format, "text");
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
