//! Extension-to-language display name lookup, used by `counter` to group
//! files into the language breakdown.

/// Map a file extension to a display language name, falling back to the
/// extension itself when it isn't in the known table.
pub fn get_language_name(ext: &str) -> &str {
    known_language_name(ext).unwrap_or(ext)
}

fn known_language_name(ext: &str) -> Option<&'static str> {
    Some(match ext.to_lowercase().as_str() {
        // Web
        "html" | "htm" => "HTML",
        "css" => "CSS",
        "scss" | "sass" => "SCSS/Sass",
        "less" => "Less",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" | "mts" | "cts" => "TypeScript",
        "jsx" => "React JSX",
        "tsx" => "React TSX",
        "vue" => "Vue",
        "svelte" => "Svelte",

        // Systems
        "rs" => "Rust",
        "c" => "C",
        "h" => "C Header",
        "cpp" | "cc" | "cxx" => "C++",
        "hpp" | "hxx" | "hh" => "C++ Header",
        "go" => "Go",
        "zig" => "Zig",

        // Scripting
        "py" | "pyw" => "Python",
        "rb" => "Ruby",
        "php" => "PHP",
        "pl" | "pm" => "Perl",
        "lua" => "Lua",
        "sh" | "bash" | "zsh" | "fish" => "Shell",
        "ps1" | "psm1" | "psd1" => "PowerShell",

        // JVM
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "scala" => "Scala",
        "groovy" => "Groovy",

        // .NET
        "cs" => "C#",
        "fs" | "fsi" | "fsx" => "F#",
        "vb" => "Visual Basic",

        // Functional
        "hs" | "lhs" => "Haskell",
        "ml" | "mli" => "OCaml",
        "clj" | "cljs" | "cljc" => "Clojure",
        "lisp" | "lsp" => "Lisp",
        "scm" | "ss" => "Scheme",
        "erl" | "hrl" => "Erlang",
        "ex" | "exs" => "Elixir",

        // Mobile
        "swift" => "Swift",
        "m" => "Objective-C",
        "dart" => "Dart",

        // Data/Config
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "xml" => "XML",
        "svg" => "SVG",
        "sql" => "SQL",
        "proto" => "Protocol Buffers",

        // Markup/Docs
        "md" | "markdown" => "Markdown",
        "rst" => "reStructuredText",
        "tex" => "LaTeX",
        "adoc" | "asciidoc" => "AsciiDoc",

        // Other
        "r" => "R",
        "jl" => "Julia",
        "nim" => "Nim",
        "v" => "V",
        "d" => "D",
        "cr" => "Crystal",

        // Default
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyntaxStyle {
    Standard,
    Script,
    Templates,
    Rust,
    Python,
    Ruby,
}

pub(crate) struct CommentSyntax {
    pub line: &'static [&'static str],
    pub block: &'static [(&'static str, &'static str)],
    pub style: SyntaxStyle,
}

pub(crate) fn get_comment_syntax(ext: &str) -> CommentSyntax {
    use SyntaxStyle::{Python, Ruby, Rust, Script, Standard, Templates};

    const SLASH: &[&str] = &["//"];
    const HASH: &[&str] = &["#"];
    const DASH: &[&str] = &["--"];
    const C_BLOCK: &[(&str, &str)] = &[("/*", "*/")];
    const MARKUP: &[(&str, &str)] = &[("<!--", "-->")];

    let (line, block, style): (&[_], &[_], _) = match known_language_name(ext) {
        Some(
            "C" | "C Header" | "C++" | "C++ Header" | "Go" | "Zig" | "Java" | "Kotlin" | "C#"
            | "Swift" | "SCSS/Sass" | "Less",
        ) => (SLASH, C_BLOCK, Standard),
        Some("Rust") => (SLASH, C_BLOCK, Rust),
        Some("JavaScript" | "TypeScript" | "React JSX" | "React TSX") => {
            (SLASH, C_BLOCK, Templates)
        }
        Some("Vue" | "Svelte") => (SLASH, &[("<!--", "-->"), ("/*", "*/")], Templates),
        Some("CSS") => (&[], C_BLOCK, Standard),
        Some("PHP") => (&["//", "#"], C_BLOCK, Script),
        Some("Python") => (HASH, &[], Python),
        Some("Ruby") => (HASH, &[("=begin", "=end")], Ruby),
        Some("Shell" | "Perl" | "R") => (HASH, &[], Script),
        Some("YAML" | "TOML") => (HASH, &[], Standard),
        Some("PowerShell") => (HASH, &[("<#", "#>")], Script),
        Some("SQL") => (DASH, C_BLOCK, Standard),
        Some("Lua") => (DASH, &[("--[[", "]]")], Script),
        Some("Haskell") => (DASH, &[("{-", "-}")], Standard),
        Some("HTML" | "XML" | "SVG" | "Markdown") => (&[], MARKUP, Standard),
        _ => (&[], &[], Standard),
    };
    CommentSyntax { line, block, style }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_known_extensions_case_insensitively() {
        assert_eq!(get_language_name("rs"), "Rust");
        assert_eq!(get_language_name("RS"), "Rust");
        assert_eq!(get_language_name("py"), "Python");
        assert_eq!(get_language_name("tsx"), "React TSX");
    }

    #[test]
    fn falls_back_to_the_extension_itself_when_unknown() {
        assert_eq!(get_language_name("xyz"), "xyz");
    }
}
