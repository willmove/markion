//! Syntax highlighter for code blocks.
//!
//! Two layers behind one interface: languages covered by the bundled syntect
//! grammar registry (absorbed from Typune, `crates/markdown`) are highlighted
//! by scope parsing, with scopes classified back into Markion's `HighlightKind`
//! token classes so every application theme keeps controlling the colors.
//! Languages the registry does not cover — and any syntect parse failure —
//! fall back to the hand-written token-class lexer below, so no advertised
//! language regresses to plain text.

use std::{path::Path, sync::OnceLock};

use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference};
use typune_markdown::highlight::LanguageRegistry;

use crate::model::{HighlightKind, HighlightedSpan};

/// Maximum whole-file byte size for synchronous source highlighting. Larger
/// files (minified bundles, lockfiles, multi-megabyte logs) degrade cleanly to
/// plain text in the code font so the UI thread never stalls.
pub const MAX_WHOLE_FILE_HIGHLIGHT_BYTES: usize = 512 * 1024;

/// Maximum single-line byte length for synchronous source highlighting.
/// Catches single-line minified JS/CSS/JSON payloads even below the total size
/// cap, where regex grammars can exhibit pathological line-scan latency.
pub const MAX_WHOLE_FILE_HIGHLIGHT_LINE_BYTES: usize = 16 * 1024;

/// Shared grammar registry. Loading the bundled grammars costs ~100ms, so it
/// is created once, lazily; `warm_highlighter` lets startup pay that cost on a
/// background thread instead of the first highlighted code block.
static REGISTRY: OnceLock<LanguageRegistry> = OnceLock::new();

fn registry() -> &'static LanguageRegistry {
    // two-face's extended set (bat's curated grammars) instead of syntect's
    // bundled defaults: adds TypeScript, TOML, Kotlin, Swift, Dockerfile,
    // PowerShell and other modern languages the defaults are missing.
    REGISTRY.get_or_init(|| LanguageRegistry::with_syntax_set(two_face::syntax::extra_newlines()))
}

/// Eagerly initializes the grammar registry. Called from a background thread
/// at app startup so the first code block never blocks the typing path.
pub fn warm_highlighter() {
    let start = std::time::Instant::now();
    let _ = registry();
    tracing::debug!(
        elapsed_ms = start.elapsed().as_millis() as u64,
        "highlight grammar registry ready"
    );
}

/// Classifies a syntect scope stack into Markion's token classes. The stack is
/// scanned innermost-first and the first scope with a mapping wins;
/// punctuation (e.g. string quotes) is transparent so a quoted literal stays
/// one `String` span, and `keyword.operator` deliberately stays `Plain` to
/// match the legacy lexer's look.
fn classify_scopes(scopes: &[Scope]) -> HighlightKind {
    for scope in scopes.iter().rev() {
        let name = scope.build_string();
        if name.ends_with(".shell") {
            if name.starts_with("variable.function.")
                || name.starts_with("support.function.")
                || name == "storage.modifier.shell"
            {
                return HighlightKind::Command;
            }
            if name.starts_with("variable.parameter.option.") {
                return HighlightKind::Keyword;
            }
            if name.starts_with("variable.other.") {
                return HighlightKind::Type;
            }
        }
        if name.starts_with("comment") {
            return HighlightKind::Comment;
        }
        if name.starts_with("string")
            || name.starts_with("markup.inserted")
            || name.starts_with("markup.raw")
            || name.starts_with("markup.inline.raw")
            || name.starts_with("markup.underline.link")
        {
            return HighlightKind::String;
        }
        if name.starts_with("constant.numeric") {
            return HighlightKind::Number;
        }
        if name.starts_with("constant.language")
            || name.starts_with("entity.name.tag")
            || name.starts_with("markup.deleted")
            || name.starts_with("markup.heading")
            || name.starts_with("support.directive")
        {
            return HighlightKind::Keyword;
        }
        if name.starts_with("keyword") && !name.starts_with("keyword.operator") {
            return HighlightKind::Keyword;
        }
        if name.starts_with("storage") {
            return HighlightKind::Keyword;
        }
        if name.starts_with("entity.name.type")
            || name.starts_with("entity.name.class")
            || name.starts_with("entity.name.struct")
            || name.starts_with("entity.name.enum")
            || name.starts_with("entity.name.trait")
            || name.starts_with("entity.name.interface")
            || name.starts_with("entity.name.function")
            || name.starts_with("entity.name.section")
            || name.starts_with("entity.other.inherited-class")
            || name.starts_with("entity.other.attribute-name")
            || name.starts_with("support.type")
            || name.starts_with("support.class")
            || name.starts_with("meta.diff.range")
            || name.starts_with("markup.bold")
            || name.starts_with("markup.italic")
        {
            return HighlightKind::Type;
        }
    }
    HighlightKind::Plain
}

/// Highlights `code` via syntect scope parsing. Returns `None` when the
/// language is not covered by the grammar registry or parsing fails, so the
/// caller falls back to the legacy lexer. `ParseState` and `ScopeStack`
/// persist across lines, so multi-line strings and block comments highlight
/// correctly (the legacy lexer is line-local).
fn syntect_highlight(code: &str, language: &str) -> Option<Vec<Vec<HighlightedSpan>>> {
    let syntax = registry().find(language)?;
    syntect_highlight_with_syntax(code, syntax)
}

fn syntect_highlight_with_syntax(
    code: &str,
    syntax: &SyntaxReference,
) -> Option<Vec<Vec<HighlightedSpan>>> {
    let syntax_set = registry().syntax_set();

    let mut parse_state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut lines = Vec::new();

    for line in code.lines() {
        // The registry's grammars are the newlines variant, which requires
        // the terminator to be present while parsing.
        let line_with_newline = format!("{line}\n");
        let ops = parse_state
            .parse_line(&line_with_newline, syntax_set)
            .ok()?;

        let mut spans: Vec<HighlightedSpan> = Vec::new();
        let mut cursor = 0usize;
        for (offset, op) in ops {
            let end = offset.min(line.len());
            if end > cursor {
                push_highlight_span(
                    &mut spans,
                    &line[cursor..end],
                    classify_scopes(stack.as_slice()),
                );
                cursor = end;
            }
            stack.apply(&op).ok()?;
        }
        if cursor < line.len() {
            push_highlight_span(
                &mut spans,
                &line[cursor..],
                classify_scopes(stack.as_slice()),
            );
        }

        if spans.is_empty() {
            spans.push(HighlightedSpan {
                text: String::new(),
                kind: HighlightKind::Plain,
            });
        }
        lines.push(spans);
    }

    if lines.is_empty() {
        lines.push(vec![HighlightedSpan {
            text: String::new(),
            kind: HighlightKind::Plain,
        }]);
    }
    Some(lines)
}

const SUPPORTED_HIGHLIGHT_LANGUAGES: &[&str] = &[
    "bash",
    "c",
    "clojure",
    "cpp",
    "csharp",
    "css",
    "dart",
    "diff",
    "dockerfile",
    "elixir",
    "elm",
    "erlang",
    "go",
    "graphql",
    "haskell",
    "html",
    "java",
    "javascript",
    "json",
    "jsx",
    "julia",
    "kotlin",
    "lua",
    "makefile",
    "markdown",
    "mermaid-source",
    "mmd",
    "nix",
    "objective-c",
    "perl",
    "php",
    "powershell",
    "protobuf",
    "python",
    "r",
    "ruby",
    "rust",
    "scala",
    "scss",
    "shell",
    "sql",
    "swift",
    "toml",
    "tsx",
    "typescript",
    "vim",
    "vue",
    "xml",
    "yaml",
    "zig",
    "solidity",
    "wasm",
    "terraform",
    "ocaml",
    "fsharp",
];

#[test]
fn shell_command_colors() {
    let s = "export LANG=en_US.UTF-8\nLC_ALL=C.UTF-8 xdg-user-dirs-update --force\necho \"$HOME\" # done\nnano ~/.config";
    let lines = highlight_code(s, Some("bash"));
    assert_eq!(
        lines
            .iter()
            .flatten()
            .map(|span| span.text.as_str())
            .collect::<String>(),
        s.replace('\n', "")
    );
    for (text, kind) in [
        ("LC_ALL", HighlightKind::Type),
        ("C.UTF-8", HighlightKind::String),
        ("xdg-user-dirs-update", HighlightKind::Command),
        ("--force", HighlightKind::Keyword),
        ("echo", HighlightKind::Command),
        ("# done", HighlightKind::Comment),
    ] {
        assert!(
            lines
                .iter()
                .flatten()
                .any(|span| span.kind == kind && span.text.contains(text)),
            "{text} in {lines:?}"
        );
    }
}
pub fn highlight_code(code: &str, language: Option<&str>) -> Vec<Vec<HighlightedSpan>> {
    // Same first-token extraction as the legacy path (fence info strings can
    // carry extras, e.g. ```rust,ignore); the registry handles aliasing.
    let raw_language = language
        .unwrap_or_default()
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .trim_start_matches('.');

    // Diagram dispatch happens before highlighting. A "mermaid" block reaches
    // here only when its editable source or fallback is visible.
    if ["mmd", "mermaid-source", "mermaid"]
        .iter()
        .any(|name| raw_language.eq_ignore_ascii_case(name))
    {
        return highlight_mermaid_lines(code);
    }

    // Only named languages consult the registry or the fallback lexer.
    if !raw_language.is_empty()
        && let Some(lines) = syntect_highlight(code, raw_language)
    {
        return lines;
    }

    let normalized_language = normalized_highlight_language(language.unwrap_or_default());
    let lines = code.lines().collect::<Vec<_>>();
    if lines.is_empty() {
        return vec![vec![HighlightedSpan {
            text: String::new(),
            kind: HighlightKind::Plain,
        }]];
    }

    lines
        .into_iter()
        .map(|line| {
            if raw_language.is_empty() {
                vec![HighlightedSpan {
                    text: line.to_owned(),
                    kind: HighlightKind::Plain,
                }]
            } else {
                highlight_code_line(line, &normalized_language)
            }
        })
        .collect()
}

/// The advertised language list: the union of the legacy lexer identifiers
/// and every grammar name in the active registry (lowercased), sorted and
/// deduplicated — so the advertisement reflects real coverage. Built lazily
/// once; the strings are leaked deliberately (bounded, one-time).
pub fn supported_highlight_languages() -> &'static [&'static str] {
    static UNION: OnceLock<Vec<&'static str>> = OnceLock::new();
    UNION
        .get_or_init(|| {
            let mut names: Vec<String> = SUPPORTED_HIGHLIGHT_LANGUAGES
                .iter()
                .map(|name| name.to_string())
                .collect();
            names.extend(
                registry()
                    .language_names()
                    .into_iter()
                    .map(|name| name.to_lowercase()),
            );
            names.sort();
            names.dedup();
            names
                .into_iter()
                .map(|name| &*Box::leak(name.into_boxed_str()))
                .collect()
        })
        .as_slice()
}

fn normalized_highlight_language(language: &str) -> String {
    let language = language
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    match language.as_str() {
        "sh" | "zsh" | "fish" => "shell".to_string(),
        "ps1" | "pwsh" => "powershell".to_string(),
        "js" | "mjs" | "cjs" => "javascript".to_string(),
        "ts" => "typescript".to_string(),
        "py" | "py3" => "python".to_string(),
        "rb" => "ruby".to_string(),
        "rs" => "rust".to_string(),
        "cs" => "csharp".to_string(),
        "c++" | "cc" | "cxx" | "hpp" => "cpp".to_string(),
        "objc" | "objectivec" => "objective-c".to_string(),
        "kt" | "kts" => "kotlin".to_string(),
        "ex" | "exs" => "elixir".to_string(),
        "erl" => "erlang".to_string(),
        "hs" => "haskell".to_string(),
        "md" | "mdx" => "markdown".to_string(),
        "yml" => "yaml".to_string(),
        "tf" | "hcl" => "terraform".to_string(),
        "docker" => "dockerfile".to_string(),
        other => other.to_string(),
    }
}

fn highlight_code_line(line: &str, language: &str) -> Vec<HighlightedSpan> {
    let mut spans = Vec::new();
    let mut index = 0usize;

    while index < line.len() {
        let rest = &line[index..];
        if is_line_comment_start(rest, language) {
            push_highlight_span(&mut spans, rest, HighlightKind::Comment);
            break;
        }

        let Some(ch) = rest.chars().next() else {
            break;
        };

        if ch.is_whitespace() {
            let end = consume_while(line, index, char::is_whitespace);
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Plain);
            index = end;
        } else if is_string_delimiter(ch, language) {
            let end = consume_string(line, index, ch);
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::String);
            index = end;
        } else if ch.is_ascii_digit() {
            let end = consume_while(line, index, |ch| {
                ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.')
            });
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Number);
            index = end;
        } else if is_identifier_start(ch) {
            let end = consume_while(line, index, is_identifier_continue);
            let word = &line[index..end];
            let kind = if is_keyword(word, language) {
                HighlightKind::Keyword
            } else if is_type_word(word, language) {
                HighlightKind::Type
            } else {
                HighlightKind::Plain
            };
            push_highlight_span(&mut spans, word, kind);
            index = end;
        } else {
            let end = index + ch.len_utf8();
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Plain);
            index = end;
        }
    }

    if spans.is_empty() {
        spans.push(HighlightedSpan {
            text: String::new(),
            kind: HighlightKind::Plain,
        });
    }

    spans
}

fn push_highlight_span(spans: &mut Vec<HighlightedSpan>, text: &str, kind: HighlightKind) {
    if text.is_empty() {
        return;
    }

    if let Some(last) = spans.last_mut()
        && last.kind == kind
    {
        last.text.push_str(text);
        return;
    }

    spans.push(HighlightedSpan {
        text: text.to_string(),
        kind,
    });
}

fn is_line_comment_start(rest: &str, language: &str) -> bool {
    match language {
        "python" | "shell" | "bash" | "powershell" | "toml" | "yaml" | "ruby" | "perl" | "r"
        | "makefile" | "dockerfile" | "nix" => rest.starts_with('#'),
        "html" | "xml" | "markdown" | "vue" => rest.starts_with("<!--"),
        "sql" => rest.starts_with("--"),
        "lua" => rest.starts_with("--"),
        "vim" => rest.starts_with('"'),
        _ => rest.starts_with("//"),
    }
}

fn is_string_delimiter(ch: char, language: &str) -> bool {
    matches!(ch, '"' | '\'')
        || (matches!(language, "javascript" | "typescript" | "jsx" | "tsx") && ch == '`')
}

fn consume_string(line: &str, start: usize, delimiter: char) -> usize {
    let mut escaped = false;
    let mut seen_open = false;
    for (relative, ch) in line[start..].char_indices() {
        if !seen_open {
            seen_open = true;
            continue;
        }
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == delimiter {
            return start + relative + ch.len_utf8();
        }
    }
    line.len()
}

fn consume_while(line: &str, start: usize, predicate: impl Fn(char) -> bool) -> usize {
    let mut end = start;
    for ch in line[start..].chars() {
        if !predicate(ch) {
            break;
        }
        end += ch.len_utf8();
    }
    end
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

fn is_keyword(word: &str, language: &str) -> bool {
    let common = matches!(
        word,
        "if" | "else"
            | "for"
            | "while"
            | "loop"
            | "match"
            | "switch"
            | "case"
            | "break"
            | "continue"
            | "return"
            | "true"
            | "false"
            | "null"
            | "None"
            | "nil"
            | "class"
            | "struct"
            | "enum"
            | "trait"
            | "impl"
            | "interface"
            | "function"
            | "fn"
            | "def"
            | "let"
            | "const"
            | "var"
            | "mut"
            | "pub"
            | "use"
            | "import"
            | "from"
            | "async"
            | "await"
            | "try"
            | "catch"
            | "throw"
            | "new"
    );
    if common {
        return true;
    }

    match language {
        "rust" => matches!(
            word,
            "crate" | "mod" | "where" | "Self" | "self" | "super" | "unsafe" | "move"
        ),
        "javascript" | "typescript" | "jsx" | "tsx" => matches!(
            word,
            "export"
                | "default"
                | "extends"
                | "typeof"
                | "instanceof"
                | "yield"
                | "this"
                | "super"
                | "implements"
                | "readonly"
                | "namespace"
                | "declare"
        ),
        "python" => matches!(
            word,
            "elif"
                | "lambda"
                | "with"
                | "as"
                | "pass"
                | "raise"
                | "yield"
                | "in"
                | "is"
                | "and"
                | "or"
                | "not"
                | "global"
                | "nonlocal"
        ),
        "go" => matches!(
            word,
            "package" | "defer" | "go" | "chan" | "select" | "range"
        ),
        "java" | "kotlin" | "scala" => matches!(
            word,
            "package"
                | "private"
                | "protected"
                | "public"
                | "static"
                | "final"
                | "override"
                | "extends"
                | "implements"
                | "throws"
        ),
        "c" | "cpp" | "csharp" | "objective-c" => matches!(
            word,
            "include"
                | "define"
                | "namespace"
                | "using"
                | "private"
                | "protected"
                | "public"
                | "virtual"
                | "override"
                | "static"
        ),
        "php" => matches!(
            word,
            "namespace" | "use" | "echo" | "require" | "include" | "extends" | "implements"
        ),
        "ruby" => matches!(
            word,
            "module" | "begin" | "rescue" | "ensure" | "elsif" | "unless" | "do" | "end"
        ),
        "swift" => matches!(
            word,
            "func" | "actor" | "extension" | "protocol" | "guard" | "defer" | "where"
        ),
        "sql" => matches!(
            word.to_ascii_uppercase().as_str(),
            "SELECT"
                | "FROM"
                | "WHERE"
                | "JOIN"
                | "LEFT"
                | "RIGHT"
                | "INNER"
                | "OUTER"
                | "GROUP"
                | "ORDER"
                | "INSERT"
                | "UPDATE"
                | "DELETE"
                | "CREATE"
                | "ALTER"
                | "DROP"
        ),
        "html" | "xml" | "css" | "scss" | "vue" => matches!(
            word,
            "style" | "script" | "template" | "media" | "import" | "keyframes" | "font-face"
        ),
        "elixir" | "erlang" | "haskell" | "ocaml" | "fsharp" => matches!(
            word,
            "module" | "where" | "type" | "data" | "case" | "of" | "with" | "do" | "end"
        ),
        "lua" => matches!(
            word,
            "local" | "then" | "elseif" | "repeat" | "until" | "end"
        ),
        "dart" => matches!(
            word,
            "library" | "part" | "mixin" | "extends" | "implements" | "with" | "factory"
        ),
        _ => false,
    }
}

fn is_type_word(word: &str, language: &str) -> bool {
    match language {
        "rust" => matches!(
            word,
            "String"
                | "str"
                | "usize"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "bool"
                | "Option"
                | "Result"
                | "Vec"
        ),
        "typescript" | "tsx" => {
            matches!(
                word,
                "string" | "number" | "boolean" | "unknown" | "void" | "never"
            )
        }
        "python" => matches!(
            word,
            "str" | "int" | "float" | "bool" | "list" | "dict" | "tuple"
        ),
        "go" => matches!(
            word,
            "string" | "int" | "int64" | "float64" | "bool" | "error" | "byte" | "rune"
        ),
        "java" | "kotlin" | "scala" | "c" | "cpp" | "csharp" | "swift" | "dart" => matches!(
            word,
            "String"
                | "Int"
                | "Integer"
                | "Float"
                | "Double"
                | "Boolean"
                | "Bool"
                | "void"
                | "Void"
                | "char"
                | "long"
                | "short"
                | "byte"
        ),
        _ => word.chars().next().is_some_and(char::is_uppercase),
    }
}

fn exceeds_whole_file_highlight_limits(text: &str) -> bool {
    text.len() > MAX_WHOLE_FILE_HIGHLIGHT_BYTES
        || text
            .lines()
            .any(|line| line.len() > MAX_WHOLE_FILE_HIGHLIGHT_LINE_BYTES)
}

fn flatten_highlighted_lines(text: &str, lines: Vec<Vec<HighlightedSpan>>) -> Vec<HighlightedSpan> {
    let mut spans: Vec<HighlightedSpan> = Vec::new();
    let mut cursor = 0usize;
    for line_spans in lines {
        // `syntect_highlight` walks `text.lines()`, which strips each line's
        // terminator (`\n` and a preceding `\r`). Slice the separator straight
        // out of the source instead of assuming `\n`, so CRLF (and bare CR)
        // documents keep the concatenated spans byte-identical to `text` —
        // run boundaries derived from span ends must stay on char boundaries.
        let line_len = text[cursor..].lines().next().map_or(0, str::len);
        let mut line_end = cursor + line_len;
        if text[line_end..].starts_with("\r\n") {
            line_end += 2;
        } else if text[line_end..].starts_with('\r') || text[line_end..].starts_with('\n') {
            line_end += 1;
        }
        for span in line_spans {
            push_highlight_span(&mut spans, &span.text, span.kind);
        }
        push_highlight_span(
            &mut spans,
            &text[cursor + line_len..line_end],
            HighlightKind::Plain,
        );
        cursor = line_end;
    }
    spans
}

fn find_first_syntax(candidates: &[&str]) -> Option<&'static SyntaxReference> {
    let reg = registry();
    for candidate in candidates {
        if let Some(syntax) = reg.find(candidate)
            && !syntax.name.eq_ignore_ascii_case("Plain Text")
        {
            return Some(syntax);
        }
    }
    None
}

fn resolve_source_syntax(text: &str, path: &Path) -> Option<&'static SyntaxReference> {
    if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
        let lower = name.to_ascii_lowercase();
        let filename_candidates: Option<&[&str]> = match lower.as_str() {
            ".gitignore" | ".dockerignore" | ".npmignore" | ".prettierignore" | ".eslintignore" => {
                Some(&["Git Ignore", "gitignore"])
            }
            ".gitattributes" => Some(&["Git Attributes", "gitattributes"]),
            ".gitmodules" | ".gitconfig" => Some(&["Git Config", "gitconfig", "INI"]),
            ".env" => Some(&["DotENV", "env", "INI", "Bash"]),
            ".editorconfig" | ".npmrc" | ".yarnrc" => Some(&["INI", "ini"]),
            ".prettierrc" | ".eslintrc" | ".babelrc" | "flake.lock" => Some(&["JSON", "json"]),
            ".htaccess" => Some(&["Apache Conf", "htaccess"]),
            ".bashrc" | ".zshrc" | ".profile" | ".bash_profile" | ".zprofile" => {
                Some(&["Bash", "sh"])
            }
            ".vimrc" => Some(&["VimL", "vim"]),
            "dockerfile" | "containerfile" => Some(&["Dockerfile", "dockerfile"]),
            "makefile" | "gnumakefile" | "bsdmakefile" | "justfile" => {
                Some(&["Makefile", "makefile"])
            }
            "cmakelists.txt" => Some(&["CMake", "cmake"]),
            "requirements.txt" => Some(&["Requirements.txt", "INI"]),
            "cargo.lock" | "pipfile" => Some(&["TOML", "toml"]),
            "gemfile" | "rakefile" | "brewfile" | "vagrantfile" | "podfile" | "fastfile"
            | "appfile" => Some(&["Ruby", "ruby"]),
            "jenkinsfile" => Some(&["Groovy", "groovy"]),
            "build" | "workspace" => Some(&["Python", "python"]),
            "nginx.conf" => Some(&["Nginx", "nginx"]),
            "caddyfile" => Some(&["Nginx", "INI"]),
            _ if lower.starts_with(".env.") => Some(&["DotENV", "env", "INI", "Bash"]),
            _ if lower.starts_with("dockerfile.") || lower.starts_with("containerfile.") => {
                Some(&["Dockerfile", "dockerfile"])
            }
            _ if lower.starts_with("makefile.") => Some(&["Makefile", "makefile"]),
            _ => None,
        };
        if let Some(candidates) = filename_candidates
            && let Some(syntax) = find_first_syntax(candidates)
        {
            return Some(syntax);
        }
    }

    if let Some(ext) = path.extension().and_then(|ext| ext.to_str()) {
        let lower = ext.to_ascii_lowercase();
        let ext_candidates: Option<&[&str]> = match lower.as_str() {
            "json" | "jsonl" | "ndjson" | "avsc" => Some(&["JSON", "json"]),
            "jsonc" | "json5" => Some(&["JavaScript", "JSON"]),
            "yaml" | "yml" => Some(&["YAML", "yaml"]),
            "toml" => Some(&["TOML", "toml"]),
            "xml" | "xsd" | "xsl" | "xslt" | "plist" | "csproj" | "fsproj" | "vbproj" | "props"
            | "targets" | "xhtml" => Some(&["XML", "xml"]),
            "ini" | "cfg" | "conf" | "config" | "editorconfig" | "service" | "socket" | "timer"
            | "desktop" | "reg" => Some(&["INI", "ini"]),
            "properties" => Some(&["Java Properties", "INI"]),
            "env" => Some(&["DotENV", "INI", "Bash"]),
            "tf" | "tfvars" | "hcl" => Some(&["Terraform", "hcl"]),
            "mk" | "mak" => Some(&["Makefile", "makefile"]),
            "dockerfile" => Some(&["Dockerfile", "dockerfile"]),
            "diff" | "patch" => Some(&["Diff", "diff"]),
            "mjs" | "cjs" => Some(&["JavaScript", "js"]),
            "jsx" => Some(&["JavaScript (Babel)", "JavaScript"]),
            "mts" | "cts" => Some(&["TypeScript", "ts"]),
            "tsx" => Some(&["TypeScriptReact", "TypeScript"]),
            "gql" | "graphql" => Some(&["GraphQL", "graphql"]),
            "jinja" | "jinja2" | "j2" => Some(&["Jinja2", "HTML"]),
            "hbs" | "handlebars" | "ejs" | "twig" | "erb" | "astro" => Some(&["HTML"]),
            "psql" => Some(&["SQL", "sql"]),
            "sh" | "bash" | "zsh" | "ksh" | "csh" | "tcsh" => Some(&["Bash", "sh"]),
            "ps1" | "psm1" | "psd1" => Some(&["PowerShell", "ps1"]),
            "bat" | "cmd" => Some(&["Batch File", "bat"]),
            "pyi" | "pyw" => Some(&["Python", "py"]),
            "h" | "hpp" | "hh" | "hxx" | "h++" | "inl" | "cc" | "cxx" | "c++" => {
                Some(&["C++", "cpp"])
            }
            "m" => Some(&["Objective-C", "objc"]),
            "mm" => Some(&["Objective-C++", "C++"]),
            "csx" => Some(&["C#", "cs"]),
            "fsi" | "fsx" => Some(&["F#", "fs"]),
            "gemspec" | "rake" => Some(&["Ruby", "rb"]),
            "phtml" => Some(&["PHP", "php"]),
            "gradle" => Some(&["Groovy", "groovy"]),
            "vert" | "frag" | "comp" => Some(&["GLSL", "glsl"]),
            "proto" => Some(&["Protocol Buffer", "Protobuf", "proto"]),
            "wat" | "wast" => Some(&["Lisp"]),
            // Phase 2: structured plain-text, academic writing, and graph source formats
            "csv" | "tsv" => Some(&["CSV", "csv"]),
            "org" => Some(&["Org Mode", "org"]),
            "rst" => Some(&["reStructuredText", "rst"]),
            "adoc" | "asciidoc" => Some(&["AsciiDoc", "asciidoc"]),
            "tex" | "latex" => Some(&["LaTeX", "TeX", "tex"]),
            "bib" => Some(&["BibTeX", "bib"]),
            "typ" => Some(&["Typst", "typ"]),
            "dot" | "gv" => Some(&["Graphviz (DOT)", "dot"]),
            _ => None,
        };
        if let Some(candidates) = ext_candidates
            && let Some(syntax) = find_first_syntax(candidates)
        {
            return Some(syntax);
        }
        if let Some(syntax) = registry().find(&lower)
            && !syntax.name.eq_ignore_ascii_case("Plain Text")
        {
            return Some(syntax);
        }
    }

    if let Some(first_line) = text.lines().next()
        && let Some(syntax) = registry()
            .syntax_set()
            .find_syntax_by_first_line(first_line)
        && !syntax.name.eq_ignore_ascii_case("Plain Text")
    {
        return Some(syntax);
    }

    None
}

fn is_mermaid_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mmd") || ext.eq_ignore_ascii_case("mermaid"))
}

fn highlight_mermaid_line(line: &str) -> Vec<HighlightedSpan> {
    let mut spans = Vec::new();
    let mut index = 0usize;
    while index < line.len() {
        let rest = &line[index..];
        if rest.starts_with("%%") {
            push_highlight_span(&mut spans, rest, HighlightKind::Comment);
            break;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            let end = consume_while(line, index, char::is_whitespace);
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Plain);
            index = end;
        } else if ch == '"' || ch == '\'' {
            let end = consume_string(line, index, ch);
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::String);
            index = end;
        } else if matches!(ch, '-' | '<' | '=')
            && let Some(arrow) = ["<-->", "-->>", "-.->", "-->", "==>", "->>", "->", "---"]
                .into_iter()
                .find(|arrow| rest.starts_with(arrow))
        {
            push_highlight_span(&mut spans, arrow, HighlightKind::Keyword);
            index += arrow.len();
        } else if ch == '#'
            && let end = consume_while(line, index + 1, |c| c.is_ascii_hexdigit())
            && matches!(end - index - 1, 3 | 4 | 6 | 8)
        {
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Number);
            index = end;
        } else if ch.is_ascii_digit() {
            let end = consume_while(line, index, |c| {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '.')
            });
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Number);
            index = end;
        } else if ch == '_' || ch.is_ascii_alphabetic() {
            let end = consume_while(line, index, |c| {
                c == '_' || c == '-' || c.is_ascii_alphanumeric()
            });
            // Keep hyphenated names (stateDiagram-v2) but leave the edge in A-->B.
            let word = line[index..end].trim_end_matches('-');
            let kind = if matches!(
                word,
                "flowchart"
                    | "graph"
                    | "sequenceDiagram"
                    | "classDiagram"
                    | "stateDiagram"
                    | "stateDiagram-v2"
                    | "erDiagram"
                    | "gantt"
                    | "pie"
                    | "mindmap"
                    | "timeline"
                    | "gitGraph"
                    | "journey"
                    | "quadrantChart"
                    | "xychart-beta"
                    | "subgraph"
                    | "end"
                    | "participant"
                    | "actor"
                    | "loop"
                    | "alt"
                    | "else"
                    | "opt"
                    | "par"
                    | "and"
                    | "rect"
                    | "note"
                    | "Note"
                    | "over"
                    | "left"
                    | "right"
                    | "of"
                    | "class"
                    | "classDef"
                    | "style"
                    | "linkStyle"
                    | "click"
                    | "direction"
                    | "section"
                    | "title"
                    | "dateFormat"
                    | "axisFormat"
            ) {
                HighlightKind::Keyword
            } else if matches!(word, "TB" | "TD" | "BT" | "RL" | "LR") {
                HighlightKind::Type
            } else {
                HighlightKind::Plain
            };
            push_highlight_span(&mut spans, word, kind);
            index += word.len();
        } else {
            let end = index + ch.len_utf8();
            push_highlight_span(&mut spans, &line[index..end], HighlightKind::Plain);
            index = end;
        }
    }
    if spans.is_empty() {
        spans.push(HighlightedSpan {
            text: String::new(),
            kind: HighlightKind::Plain,
        });
    }
    spans
}

fn highlight_mermaid_lines(text: &str) -> Vec<Vec<HighlightedSpan>> {
    if text.is_empty() {
        vec![highlight_mermaid_line("")]
    } else {
        text.lines().map(highlight_mermaid_line).collect()
    }
}

/// Highlights a whole configuration, academic, diagram, or source-code
/// document by resolving its path (filename rules, extension aliases, bundled
/// `two-face` registry, lightweight Mermaid lexer, and first-line shebang
/// fallback). Returns a flat span list whose concatenated bytes reproduce
/// `text` exactly (newline separators included). Returns `None` when the file
/// exceeds size/line-length guardrails, has no matching grammar, or parsing
/// fails — callers render plain text in the code font.
pub fn highlight_source_document(text: &str, path: &Path) -> Option<Vec<HighlightedSpan>> {
    if exceeds_whole_file_highlight_limits(text) {
        return None;
    }
    if is_mermaid_path(path) {
        return Some(flatten_highlighted_lines(
            text,
            highlight_mermaid_lines(text),
        ));
    }
    let syntax = resolve_source_syntax(text, path)?;
    let lines = syntect_highlight_with_syntax(text, syntax)?;
    Some(flatten_highlighted_lines(text, lines))
}

/// Highlights a whole data/config document (`json` / `yaml` / `yml` / `toml`,
/// matched case-insensitively by file extension) as one unit through the same
/// grammar registry and scope classifier as fenced code blocks, so colors
/// come from the same theme-mapped `HighlightKind` token classes. Returns a
/// flat span list whose concatenated bytes reproduce `text` exactly
/// (newline separators included) — the editor element turns spans into text
/// runs by cumulative length. `None` when the extension has no data-language
/// mapping, no grammar covers it, size limits are exceeded, or parsing fails;
/// callers render plain text then.
pub fn highlight_data_document(text: &str, extension: &str) -> Option<Vec<HighlightedSpan>> {
    if exceeds_whole_file_highlight_limits(text) {
        return None;
    }
    let language = data_document_language(extension)?;
    let lines = syntect_highlight(text, language)?;
    Some(flatten_highlighted_lines(text, lines))
}

/// The grammar-language identifier for a data-document file extension, or
/// `None` when the extension is not a curated data format.
fn data_document_language(extension: &str) -> Option<&'static str> {
    match extension.to_ascii_lowercase().as_str() {
        "json" => Some("json"),
        "yaml" | "yml" => Some("yaml"),
        "toml" => Some("toml"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span_kinds(spans: &[HighlightedSpan]) -> Vec<HighlightKind> {
        spans.iter().map(|span| span.kind).collect()
    }

    fn joined_text(spans: &[HighlightedSpan]) -> String {
        spans.iter().map(|span| span.text.as_str()).collect()
    }

    #[test]
    fn mermaid_fences_and_diagram_source_share_standalone_colors() {
        let source = "flowchart TD\r\n  A[\"业务<br/>①\"]-->B\r\n\r\n  %% 注释\r\n  style B fill:#fff7e6,stroke-width:2px\r\n";
        let standalone = highlight_source_document(source, Path::new("flow.mmd")).unwrap();
        for language in [
            "mmd",
            "MMD extra",
            "Mermaid-Source",
            "mermaid",
            "MerMaid title",
        ] {
            let lines = highlight_code(source, Some(language));
            assert_eq!(lines.len(), source.lines().count());
            for (spans, line) in lines.iter().zip(source.lines()) {
                assert_eq!(joined_text(spans), line);
            }
            assert_eq!(
                flatten_highlighted_lines(source, lines),
                standalone,
                "{language}"
            );
        }
        for (token, kind) in [
            ("flowchart", HighlightKind::Keyword),
            ("TD", HighlightKind::Type),
            ("\"业务<br/>①\"", HighlightKind::String),
            ("-->", HighlightKind::Keyword),
            ("%% 注释", HighlightKind::Comment),
            ("style", HighlightKind::Keyword),
            ("#fff7e6", HighlightKind::Number),
            ("2px", HighlightKind::Number),
        ] {
            assert!(
                standalone.iter().any(|s| s.text == token && s.kind == kind),
                "{token}"
            );
        }
        for alias in ["mmd", "mermaid-source"] {
            assert!(supported_highlight_languages().contains(&alias));
            assert_eq!(highlight_code("", Some(alias)), highlight_code("", None));
        }
        assert!(
            highlight_code(source, None)
                .iter()
                .flatten()
                .all(|s| s.kind == HighlightKind::Plain)
        );
    }

    #[test]
    fn json_document_produces_classified_spans() {
        let source = "{\n  \"name\": \"markion\",\n  \"count\": 3,\n  \"ok\": true\n}\n";
        let spans = highlight_data_document(source, "json").expect("json grammar covers it");
        assert_eq!(joined_text(&spans), source, "spans rebuild the document");
        let kinds = span_kinds(&spans);
        assert!(kinds.contains(&HighlightKind::String), "quoted values");
        assert!(kinds.contains(&HighlightKind::Number), "numeric value");
        assert!(
            kinds.contains(&HighlightKind::Keyword),
            "true maps through constant.language to Keyword"
        );
    }

    #[test]
    fn toml_document_classifies_comments_and_strings() {
        let source = "# title comment\nkey = \"value\"\n[table]\n";
        let spans = highlight_data_document(source, "toml").expect("toml grammar covers it");
        assert_eq!(joined_text(&spans), source, "spans rebuild the document");
        let kinds = span_kinds(&spans);
        assert!(kinds.contains(&HighlightKind::Comment), "# comment");
        assert!(kinds.contains(&HighlightKind::String), "quoted value");
    }

    #[test]
    fn yaml_extension_aliases_map_to_the_yaml_grammar() {
        for extension in ["yaml", "yml", "YAML", "Yml"] {
            let spans = highlight_data_document("name: markion\n", extension);
            assert!(spans.is_some(), "{extension} resolves to the grammar");
        }
        let spans = highlight_data_document("name: markion\n", "yml").expect("yml maps to yaml");
        assert_eq!(joined_text(&spans), "name: markion\n");
        assert!(span_kinds(&spans).contains(&HighlightKind::String));
    }

    #[test]
    fn unresolvable_extension_and_parse_trouble_yield_plain_none() {
        // Not a curated data extension at all.
        assert!(highlight_data_document("fn main() {}", "rs").is_none());
        assert!(highlight_data_document("hello", "txt").is_none());
        assert!(highlight_data_document("hello", "").is_none());
    }

    #[test]
    fn empty_and_newline_only_documents_round_trip() {
        for source in ["", "\n", "\n\n"] {
            let spans =
                highlight_data_document(source, "json").expect("grammar handles empty input");
            assert_eq!(joined_text(&spans), source, "round-trips {source:?}");
        }
    }

    /// CRLF (and bare-CR) documents: the per-line separator must be sliced
    /// from the source so the concatenated spans stay byte-identical to the
    /// text. A drifted reconstruction puts span ends inside multi-byte
    /// characters, which crashes GPUI's DirectWrite run shaping (the
    /// Windows-CRLF xray-config crash).
    #[test]
    fn crlf_and_multibyte_documents_round_trip_byte_for_byte() {
        // Real-world shape: CRLF terminators, Chinese comments, deep JSON.
        let source = "{\r\n  // \u{670d}\u{52a1}\u{5668}\u{5165}\u{7ad9}\u{914d}\u{7f6e}\r\n  \"listen\": \"127.0.0.1\"\r\n}\r\n";
        let json_spans = highlight_data_document(source, "json").expect("json grammar covers it");
        assert_eq!(
            joined_text(&json_spans),
            source,
            "CRLF + CJK round-trips exactly"
        );

        // Mixed terminators and a bare CR also stay byte-identical.
        let mixed = "a = 1\nb = \"\u{4e8c}\"\rc = 3\r\n";
        let mixed_spans = highlight_data_document(mixed, "toml").expect("toml grammar covers it");
        assert_eq!(
            joined_text(&mixed_spans),
            mixed,
            "mixed terminators round-trip"
        );

        // Every span boundary is a char boundary of its own document — the
        // invariant the editor's run splitting relies on.
        for (text, spans) in [(source, &json_spans), (mixed, &mixed_spans)] {
            let mut cumulative = 0usize;
            for span in spans {
                assert!(text.is_char_boundary(cumulative));
                cumulative += span.text.len();
            }
            assert_eq!(cumulative, text.len());
        }
    }

    #[test]
    fn source_document_highlights_p0_configs_dotfiles_and_extensionless_files() {
        let cases: &[(&str, &str)] = &[
            (
                "Dockerfile",
                "FROM rust:1.80\n# build stage\nRUN cargo build\n",
            ),
            ("Dockerfile.prod", "FROM alpine:3.20\nENV APP_ENV=prod\n"),
            ("Makefile", "build:\n\t# compile\n\tcargo build --release\n"),
            (".env", "# secret config\nAPI_KEY=\"abc123\"\nPORT=8080\n"),
            (".env.local", "DEBUG=true\nHOST=\"localhost\"\n"),
            (".gitignore", "# build output\ntarget/\n*.log\n"),
            (
                "config.xml",
                "<!-- comment -->\n<root attr=\"1\">hello</root>\n",
            ),
            ("settings.ini", "; comment\n[server]\nport = 8080\n"),
            ("changes.diff", "@@ -1,2 +1,2 @@\n-old line\n+new line\n"),
        ];
        for (path, source) in cases {
            let spans = highlight_source_document(source, Path::new(path))
                .unwrap_or_else(|| panic!("{path} should resolve a bundled grammar"));
            assert_eq!(joined_text(&spans), *source, "{path} spans rebuild source");
            assert!(
                span_kinds(&spans)
                    .iter()
                    .any(|kind| *kind != HighlightKind::Plain),
                "{path} should classify at least one non-plain token"
            );
        }
    }

    #[test]
    fn source_document_highlights_p1_code_and_shebang_fallback() {
        let cases: &[(&str, &str)] = &[
            (
                "src/main.rs",
                "fn main() {\n    let x: usize = 42;\n    println!(\"hi\");\n}\n",
            ),
            (
                "web/App.tsx",
                "export function App(): JSX.Element {\n  return <div className=\"ok\">1</div>;\n}\n",
            ),
            (
                "scripts/worker.py",
                "# worker\ndef run(n: int) -> bool:\n    return n > 0\n",
            ),
            (
                "index.html",
                "<!DOCTYPE html>\n<html><body><h1>Hi</h1></body></html>\n",
            ),
            (
                "styles.css",
                "/* theme */\nbody { color: #111; font-size: 14px; }\n",
            ),
            (
                "deploy.sh",
                "#!/usr/bin/env bash\nset -euo pipefail\necho \"done\"\n",
            ),
            (
                "query.sql",
                "-- select users\nSELECT id, name FROM users WHERE active = 1;\n",
            ),
            (
                "extensionless_script",
                "#!/usr/bin/env python3\ndef hi():\n    return \"ok\"\n",
            ),
        ];
        for (path, source) in cases {
            let spans = highlight_source_document(source, Path::new(path))
                .unwrap_or_else(|| panic!("{path} should resolve a bundled grammar"));
            assert_eq!(joined_text(&spans), *source, "{path} spans rebuild source");
            assert!(
                span_kinds(&spans)
                    .iter()
                    .any(|kind| *kind != HighlightKind::Plain),
                "{path} should classify at least one non-plain token"
            );
        }
    }

    #[test]
    fn source_document_skips_highlighting_above_size_or_line_limits() {
        let oversized = "let x = 1;\n".repeat((MAX_WHOLE_FILE_HIGHLIGHT_BYTES / 10) + 16);
        assert!(oversized.len() > MAX_WHOLE_FILE_HIGHLIGHT_BYTES);
        assert!(
            highlight_source_document(&oversized, Path::new("bundle.js")).is_none(),
            "files larger than MAX_WHOLE_FILE_HIGHLIGHT_BYTES must degrade to plain text"
        );

        let minified_line = format!(
            "const a = \"{}\";\n",
            "x".repeat(MAX_WHOLE_FILE_HIGHLIGHT_LINE_BYTES + 64)
        );
        assert!(
            highlight_source_document(&minified_line, Path::new("app.min.js")).is_none(),
            "files with minified single lines above MAX_WHOLE_FILE_HIGHLIGHT_LINE_BYTES must degrade to plain text"
        );
    }

    #[test]
    fn source_document_highlights_p2_academic_structured_text_and_mermaid() {
        let cases: &[(&str, &str)] = &[
            ("table.csv", "name,score\n\"Alice\",95\n"),
            ("notes.org", "* Heading\n#+TITLE: Notes\n"),
            ("guide.rst", "Title\n=====\n\n.. note:: Hello\n"),
            ("manual.adoc", "= Guide\n// comment\n*bold*\n"),
            ("paper.tex", "% comment\n\\section{Intro}\n\\textbf{Hi}\n"),
            (
                "refs.bib",
                "@article{key2026,\n  title = \"Markion\",\n  year = 2026\n}\n",
            ),
            ("report.typ", "// comment\n= Heading\n#let x = 42\n"),
            (
                "graph.dot",
                "digraph G {\n  // edge\n  a -> b [label=\"go\"];\n}\n",
            ),
            (
                "flow.mmd",
                "%% Architecture\nflowchart LR\n  A[\"Client\"] --> B[\"Server\"]\n",
            ),
            (
                "seq.mermaid",
                "sequenceDiagram\n  participant A\n  A->>B: \"ping\"\n",
            ),
        ];
        for (path, source) in cases {
            let spans = highlight_source_document(source, Path::new(path))
                .unwrap_or_else(|| panic!("{path} should resolve a grammar"));
            assert_eq!(joined_text(&spans), *source, "{path} spans rebuild source");
            assert!(
                span_kinds(&spans)
                    .iter()
                    .any(|kind| *kind != HighlightKind::Plain),
                "{path} should classify at least one non-plain token"
            );
        }
    }
}
