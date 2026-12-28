<div align="center">

# codeln

**A command line tool that counts code, comment and blank lines per file and language.**

[![CI](https://img.shields.io/github/actions/workflow/status/DevBytAmir/codeln/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/DevBytAmir/codeln/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/DevBytAmir/codeln?style=flat-square)](https://github.com/DevBytAmir/codeln/releases/latest)
[![License](https://img.shields.io/github/license/DevBytAmir/codeln?style=flat-square)](LICENSE)

<img src="docs/demo.gif" alt="codeln counting its own repository: a language breakdown and totals, a per-file list of the Rust sources, and CSV output for the Rust and TOML files" width="900">

</div>

codeln walks a directory and sorts every line into code, comment or blank, using the comment syntax of each file's language. It skips `.git`, `target`, `node_modules` and other build and dependency folders without any setup, and prints a colored summary, JSON or CSV.

## Screenshots

| Summary | Per file | JSON |
| --- | --- | --- |
| <img src="docs/screens/summary.png" alt="The language breakdown and totals for the whole repository" width="300"> | <img src="docs/screens/details.png" alt="A line per Rust source file with its code, blank and comment counts" width="300"> | <img src="docs/screens/json.png" alt="JSON output with blank, comment and code counts for Rust" width="160"> |

## Features

- **Comments by language.** `#include` in C, `#[derive]` in Rust and `# headings` in Markdown are code, not comments. Block comments count wherever they start on a line, comment markers inside strings are ignored, and Python docstrings count as comments.
- **Per file and per language.** `--show-details` lists every file, and the JSON output has blank, comment and code totals for each language.
- **Three output formats.** A colored summary, `json` or `csv`.
- **Filters.** Leave out extensions, folders or exact file names, or count only the extensions you list.
- **A config file if you want one.** `codeln --init` writes a documented `codeln.toml`, and command line flags override it.
- **Prebuilt binaries.** Linux, macOS and Windows, on x86_64 and ARM64.

## Install

Download the binary for your system from the [latest release](https://github.com/DevBytAmir/codeln/releases/latest), or build it with Cargo:

```sh
git clone https://github.com/DevBytAmir/codeln.git
cargo install --path codeln
```

## Usage

```sh
codeln                                   # count the current folder
codeln ./src --show-details              # add a line per file
codeln -x lock,md                        # leave out some extensions
codeln -i rs,py                          # count only these extensions
codeln -d docs,examples --max-depth 3    # skip folders, limit the depth
codeln --format json                     # or csv
```

`codeln --help` lists every option.

## Options

| Flag | Description |
|---|---|
| `PATH` | Folder or file to count (default: `.`) |
| `-c, --config <FILE>` | TOML config file. Command line flags override it |
| `-i, --include-ext <EXT,...>` | Count only these extensions |
| `-x, --exclude-ext <EXT,...>` | Leave out these extensions |
| `-d, --exclude-dirs <DIR,...>` | Leave out these folders |
| `-f, --exclude-files <FILE,...>` | Leave out these exact file names |
| `--no-count-blank` | Count blank lines as code |
| `--no-count-comments` | Count comment lines as code |
| `--follow-links` | Follow symbolic links |
| `--max-depth <N>` | Limit how deep it goes into folders |
| `--show-details` | Show the counts for each file |
| `--show-excluded` | Show the files and folders the filters left out |
| `--format <text\|json\|csv>` | Output format (default: `text`) |
| `--init` | Write a documented `codeln.toml` in the current folder |

## Configuration

`codeln --init` writes a `codeln.toml` with every setting and its default, and `codeln -c codeln.toml` reads it. Command line flags override the file. Extensions, folders and file names you leave out on the command line are added to the ones in the file, and `--include-ext` replaces the file's list.

Without a config file codeln already skips version control, build and dependency folders: `.git`, `.svn`, `.hg`, `target`, `node_modules`, `dist`, `build`, `vendor`, `__pycache__`, `.pytest_cache`, `.idea` and `.vscode`. It does not leave out any extension unless you ask it to.

## How lines are counted

A line is a comment when it holds only comments: a line comment, a whole block comment, or the inside of a block that is still open. A line with any code on it is code, even if it also has a comment. Files in languages without a comment syntax, such as JSON, and files with an extension codeln does not know are counted as code and blank lines only.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings -D clippy::pedantic
cargo fmt --check
```

See [CHANGELOG.md](CHANGELOG.md) for the release history.

## License

[MIT](LICENSE)
