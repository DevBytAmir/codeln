//! Renders a colorized report from `CountResults`.

use crate::counter::CountResults;
use anyhow::{Ok, Result};
use colored::Colorize;

/// Human-readable, colorized report: summary totals.
pub fn print_text(results: &CountResults) -> Result<()> {
    println!(
        "\n{}",
        "╔════════════════════════════════════════════════╗".cyan()
    );
    println!(
        "{}",
        "║        CodeLn - Line Counter Results           ║"
            .cyan()
            .bold()
    );
    println!(
        "{}",
        "╚════════════════════════════════════════════════╝".cyan()
    );

    println!("{}", "Summary Statistics:".bold().underline());
    println!("{}", "─".repeat(70).dimmed());
    println!(
        "  {} {}",
        "Total Files:      ".bold(),
        format!("{:>10}", results.total_files).cyan()
    );
    println!(
        "  {} {}",
        "Total Lines:      ".bold(),
        format!("{:>10}", results.total_lines).green().bold()
    );

    {
        println!(
            "  {} {}",
            "  ├─ Blank Lines: ".dimmed(),
            format!("{:>10}", results.blank_lines).blue()
        );
    }

    {
        println!(
            "  {} {}",
            "  ├─ Comments:    ".dimmed(),
            format!("{:>10}", results.comment_lines).magenta()
        );
    }

    println!(
        "  {} {}",
        "  └─ Code Lines:  ".dimmed(),
        format!("{:>10}", results.code_lines).green().bold()
    );

    {
        // Line counts are nowhere near f64's 2^52 exact-integer limit, so
        // the precision loss clippy warns about here is not a real concern.
        #[allow(clippy::cast_precision_loss)]
        let code_percentage = if results.total_lines > 0 {
            (results.code_lines as f64 / results.total_lines as f64) * 100.0
        } else {
            0.0
        };
        println!(
            "\n  {} {}",
            "Code Percentage:  ".bold(),
            format!("{code_percentage:>9.1}%").yellow()
        );
    }

    println!();
    Ok(())
}
