# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.0] - 2026-12-28

### Added

- JSON output has `blank_lines` and `comment_lines` for each language.

### Changed

- Plainer wording in `--help`, the `--init` template and the crate description, and the name is written codeln everywhere.
- README rewritten, with a demo recording, screenshots, how lines are counted and the folders skipped by default.

### Fixed

- Comment markers depend on the language. C `#include` and `#define`, Rust attributes, Markdown headings and C-style lines starting with `--` were counted as comments.
- A block comment that starts after code on a line is tracked, and multi-line HTML, XML and Lua block comments are counted in full.
- Comment markers inside strings no longer open or close a comment.
- Python docstrings count as comments, and `.mts`, `.cts`, `.fish`, PowerShell and `.svg` files are recognised.

## [1.0.0] - 2026-07-24

### Added

- MIT license and Git ignore rules.
- `codeln [PATH]` counts the total, blank, comment and code lines of every file in a directory tree.
- A per-language breakdown in the output.
- `--format json` and `--format csv`.
- `-i/--include-ext`, `-x/--exclude-ext`, `-d/--exclude-dirs` and `-f/--exclude-files`, and built-in excludes for common version control, build and dependency folders.
- `-c/--config` reads settings from a TOML file, and command line flags override it.
- `--init` writes a documented `codeln.toml`.
- `--show-details` for a line per file, and `--show-excluded` for what the filters left out.
- `--max-depth` and `--follow-links`.
- `--no-count-blank` and `--no-count-comments`, which count those lines as code.
- CI on Linux, macOS and Windows with clippy and rustfmt, and release binaries for six targets.
- README with install, usage and options.

[Unreleased]: https://github.com/DevBytAmir/codeln/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/DevBytAmir/codeln/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/DevBytAmir/codeln/releases/tag/v1.0.0
