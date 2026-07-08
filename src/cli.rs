use clap::{Parser, ValueHint};
use std::path::PathBuf;

/// `CodeLn` - A professional source code line counter.
///
/// `CodeLn` analyzes your codebase and provides detailed statistics about lines of code,
/// including total lines, blank lines, comments, and pure code lines.
///
/// Examples:
///   codeln                                   # Analyze current directory
#[derive(Parser, Debug)]
#[command(name = "codeln")]
#[command(author = "DevBytAmir")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "Professional line counter for code projects")]
#[command(
    long_about = "CodeLn is a professional source code line counter that provides \
    detailed statistics about your codebase."
)]
#[command(arg_required_else_help = false)]
pub struct Args {
    /// Path to the directory or file to analyze.
    /// Defaults to the current working directory if unset.
    #[arg(value_name = "PATH", value_hint = ValueHint::DirPath, help_heading = "General")]
    pub path: Option<PathBuf>,

    /// Output format (text, json, csv).
    ///
    /// Defaults to "text" if unset.
    #[arg(long, value_name = "FORMAT", value_parser = ["text", "json", "csv"], help_heading = "Output")]
    pub format: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_path_or_format_override_by_default() {
        let args = Args::try_parse_from(["codeln"]).unwrap();
        assert_eq!(args.path, None);
        assert_eq!(args.format, None);
    }

    #[test]
    fn explicit_path_is_captured() {
        let args = Args::try_parse_from(["codeln", "src"]).unwrap();
        assert_eq!(args.path, Some(PathBuf::from("src")));
    }

    #[test]
    fn accepts_valid_format_values() {
        for fmt in ["text", "json", "csv"] {
            let args = Args::try_parse_from(["codeln", "--format", fmt]).unwrap();
            assert_eq!(args.format, Some(fmt.to_string()));
        }
    }

    #[test]
    fn rejects_invalid_format_value() {
        assert!(Args::try_parse_from(["codeln", "--format", "xml"]).is_err());
    }
}
