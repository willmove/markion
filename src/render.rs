//! Markdown → target-format rendering helpers (HTML / LaTeX / plain text).
//!
//! The driver methods (`render_html_document`, `render_latex_document`, …) live
//! on `MarkdownDocument`; this module holds the format-specific free functions
//! and the shared stylesheet string they emit into.

use crate::escape::decode_basic_html_entities;
use crate::model::{PreviewBlock, RichText, TableAlignment};
use pulldown_cmark::{CodeBlockKind, CowStr, Event, Tag, TagEnd};
use std::ops::Range;
use typune_markdown::{MathStyle, serialize_math_html};

/// Default stylesheet embedded in the styled HTML export.
pub(crate) const DEFAULT_CSS: &str = r#"
:root {
  color-scheme: light;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  line-height: 1.58;
  color: #202124;
  background: #fbfbfa;
}
body {
  max-width: 860px;
  margin: 48px auto;
  padding: 0 32px 72px;
}
pre, code {
  font-family: "JetBrains Mono", "SFMono-Regular", Consolas, monospace;
}
pre {
  overflow: auto;
  padding: 16px;
  border-radius: 8px;
  background: #f1f3f4;
}
blockquote {
  margin-left: 0;
  padding-left: 18px;
  border-left: 4px solid #d0d7de;
  color: #57606a;
}
table {
  border-collapse: collapse;
}
.markion-diagram {
  overflow: auto;
  margin: 1em 0;
}
.markion-diagram svg {
  display: block;
  max-width: 100%;
  height: auto;
}
.markion-math {
  color: inherit;
}
.markion-math-inline svg {
  display: inline-block;
}
.markion-math-display {
  margin: 1em 0;
  overflow-x: auto;
  text-align: center;
}
.markion-math-display svg {
  display: inline-block;
}
.math-source-fallback {
  font-family: "JetBrains Mono", "SFMono-Regular", Consolas, monospace;
  white-space: pre-wrap;
}
th, td {
  border: 1px solid #d0d7de;
  padding: 6px 10px;
}
"#;

/// Wraps inline/block math containers emitted by `pulldown-cmark`'s HTML
/// backend with rendered-math metadata so the export carries validity state
/// and a readable fallback.
pub(crate) fn annotate_math_html(html: &str) -> String {
    let mut output = String::new();
    let mut index = 0usize;

    while index < html.len() {
        let Some(tag_start) = html[index..].find('<').map(|relative| index + relative) else {
            output.push_str(&html[index..]);
            break;
        };
        output.push_str(&html[index..tag_start]);

        let Some(tag_end) = html[tag_start..]
            .find('>')
            .map(|relative| tag_start + relative + 1)
        else {
            output.push_str(&html[tag_start..]);
            break;
        };
        let tag = &html[tag_start..tag_end];
        let Some((display, close)) = math_tag_kind(tag) else {
            output.push_str(tag);
            index = tag_end;
            continue;
        };
        let Some(content_end) = html[tag_end..]
            .find(close)
            .map(|relative| tag_end + relative)
        else {
            output.push_str(&html[tag_start..]);
            break;
        };

        let escaped_latex = &html[tag_end..content_end];
        let latex = decode_basic_html_entities(escaped_latex);
        let style = if display {
            MathStyle::Display
        } else {
            MathStyle::Inline
        };
        let authored = if display {
            format!("$${latex}$$")
        } else {
            format!("${latex}$")
        };
        output.push_str(&serialize_math_html(&latex, &authored, style));
        index = content_end + close.len();
    }

    output
}

pub(crate) struct HtmlMathReplacement {
    marker: String,
    html: String,
}

impl HtmlMathReplacement {
    pub(crate) fn apply(self, html: &mut String) {
        *html = html.replace(&self.marker, &self.html);
    }
}

struct PendingFencedMath {
    latex: String,
    authored_start: usize,
}

/// HTML export of GFM alerts: every alert quote opens with the alert classes
/// and a `markdown-alert-title` paragraph. A plain quote whose first
/// paragraph line is a titled marker (`[!NOTE] Title`, which pulldown-cmark
/// does not type) becomes an alert with that title, and the marker line's
/// events are dropped.
pub(crate) fn rewrite_html_alerts<'a>(
    events: Vec<(Event<'a>, Range<usize>)>,
    source: &str,
) -> Vec<(Event<'a>, Range<usize>)> {
    let mut out = Vec::with_capacity(events.len());
    let mut index = 0;
    while index < events.len() {
        let (event, range) = &events[index];
        let Event::Start(Tag::BlockQuote(kind)) = event else {
            out.push(events[index].clone());
            index += 1;
            continue;
        };
        let range = range.clone();
        if let Some(kind) = kind {
            let kind = crate::parse::gfm_alert_kind(*kind);
            out.push((alert_open_html(kind, kind.label()), range));
            index += 1;
            continue;
        }
        // Untyped quote: look for `[!KIND] Title` as the first paragraph line.
        let titled = match events.get(index + 1) {
            Some((Event::Start(Tag::Paragraph), paragraph_range)) => {
                let line = source
                    .get(paragraph_range.clone())
                    .and_then(|text| text.split('\n').next())
                    .map(|line| line.trim_end_matches('\r'))
                    .unwrap_or("");
                crate::parse::titled_alert_marker(line)
            }
            _ => None,
        };
        let Some(kind) = titled else {
            out.push(events[index].clone());
            index += 1;
            continue;
        };
        // Collect the marker line's text up to its break or the paragraph end.
        let mut cursor = index + 2;
        let mut line_text = String::new();
        let mut paragraph_ended = false;
        while let Some((event, _)) = events.get(cursor) {
            match event {
                Event::SoftBreak | Event::HardBreak => {
                    cursor += 1;
                    break;
                }
                Event::End(TagEnd::Paragraph) => {
                    paragraph_ended = true;
                    cursor += 1;
                    break;
                }
                Event::Text(text) | Event::Code(text) => line_text.push_str(text),
                _ => {}
            }
            cursor += 1;
        }
        let title = line_text
            .find(']')
            .map(|close| line_text[close + 1..].trim().to_string())
            .unwrap_or_default();
        out.push((alert_open_html(kind, &title), range));
        if !paragraph_ended {
            // The body keeps the rest of the first paragraph.
            out.push(events[index + 1].clone());
        }
        index = cursor;
    }
    out
}

fn alert_open_html<'a>(kind: crate::AlertKind, title: &str) -> Event<'a> {
    Event::Html(CowStr::from(format!(
        "<blockquote class=\"markdown-alert markdown-alert-{}\">\n<p class=\"markdown-alert-title\">{}</p>\n",
        kind.class_name(),
        crate::escape::escape_html_text(title)
    )))
}

/// Isolate formulas as opaque markers before extended-inline HTML rewriting,
/// retaining the exact authored range for accessible labels and error
/// fallback. Static SVG is inserted only after all text-node transforms.
pub(crate) fn collect_html_math<'a>(
    events: impl IntoIterator<Item = (Event<'a>, Range<usize>)>,
    source: &'a str,
) -> (Vec<Event<'a>>, Vec<HtmlMathReplacement>) {
    let mut output = Vec::new();
    let mut replacements = Vec::new();
    let mut fenced: Option<PendingFencedMath> = None;

    for (event, source_range) in events {
        if let Some(active) = fenced.as_mut() {
            match event {
                Event::Text(text) | Event::Code(text) => active.latex.push_str(&text),
                Event::SoftBreak | Event::HardBreak => active.latex.push('\n'),
                Event::End(TagEnd::CodeBlock) => {
                    let active = fenced.take().expect("fenced math state is present");
                    let authored_range = active.authored_start..source_range.end.min(source.len());
                    let authored = source.get(authored_range).unwrap_or(active.latex.as_str());
                    let latex = active.latex.trim_end_matches(['\r', '\n']);
                    push_html_math_replacement(
                        &mut output,
                        &mut replacements,
                        latex,
                        authored,
                        MathStyle::Display,
                    );
                }
                _ => {}
            }
            continue;
        }

        match event {
            Event::InlineMath(latex) => {
                let authored = source.get(source_range).unwrap_or(latex.as_ref());
                push_html_math_replacement(
                    &mut output,
                    &mut replacements,
                    latex.as_ref(),
                    authored,
                    MathStyle::Inline,
                );
            }
            Event::DisplayMath(latex) => {
                let authored = source.get(source_range).unwrap_or(latex.as_ref());
                push_html_math_replacement(
                    &mut output,
                    &mut replacements,
                    latex.as_ref(),
                    authored,
                    MathStyle::Display,
                );
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info
                    .split_whitespace()
                    .next()
                    .is_some_and(|token| token.eq_ignore_ascii_case("math")) =>
            {
                fenced = Some(PendingFencedMath {
                    latex: String::new(),
                    authored_start: source_range.start,
                });
            }
            event => output.push(event),
        }
    }

    (output, replacements)
}

fn push_html_math_replacement<'a>(
    output: &mut Vec<Event<'a>>,
    replacements: &mut Vec<HtmlMathReplacement>,
    latex: &str,
    authored: &str,
    style: MathStyle,
) {
    let marker = format!("<!--markion-math-placeholder:{}-->", replacements.len());
    let html = serialize_math_html(latex, authored, style);
    output.push(Event::Html(CowStr::Boxed(marker.clone().into_boxed_str())));
    replacements.push(HtmlMathReplacement { marker, html });
}

fn math_tag_kind(tag: &str) -> Option<(bool, &'static str)> {
    let lower = tag.to_ascii_lowercase();
    let is_span = lower.starts_with("<span");
    let is_div = lower.starts_with("<div");
    if !is_span && !is_div {
        return None;
    }
    if !(lower.contains("math")
        && (lower.contains("math-inline") || lower.contains("math-display")))
    {
        return None;
    }
    if lower.starts_with("</") {
        return None;
    }

    if lower.contains("math-display") {
        Some((true, if is_div { "</div>" } else { "</span>" }))
    } else {
        Some((false, "</span>"))
    }
}

/// Escapes text for LaTeX output.
pub(crate) fn escape_latex(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '\\' => "\\textbackslash{}".to_string(),
            '{' => "\\{".to_string(),
            '}' => "\\}".to_string(),
            '$' => "\\$".to_string(),
            '&' => "\\&".to_string(),
            '%' => "\\%".to_string(),
            '#' => "\\#".to_string(),
            '_' => "\\_".to_string(),
            '^' => "\\textasciicircum{}".to_string(),
            '~' => "\\textasciitilde{}".to_string(),
            _ => ch.to_string(),
        })
        .collect()
}

/// Normalizes path separators and escapes spaces for LaTeX `\\includegraphics`.
pub(crate) fn escape_latex_path(path: &str) -> String {
    path.replace('\\', "/").replace(' ', "\\ ")
}

/// Renders resolved rich text (preview inline spans) to LaTeX, mapping the
/// style flags to their LaTeX commands. Math comes only from explicit span
/// metadata; every other non-code span is escaped as literal prose.
pub(crate) fn render_latex_rich_text(rich: &RichText) -> String {
    if rich.spans.is_empty() {
        return escape_latex(&rich.text);
    }
    let mut output = String::new();
    for span in &rich.spans {
        if let Some(image) = &span.image {
            output.push_str(&format!(
                "\\includegraphics{{{}}}",
                escape_latex_path(&image.url)
            ));
            continue;
        }
        let mut piece = if span.style.code {
            format!("\\texttt{{{}}}", escape_latex(&span.text))
        } else if let Some(math) = &span.math {
            math.authored.clone()
        } else {
            escape_latex(&span.text)
        };
        if span.style.bold {
            piece = format!("\\textbf{{{piece}}}");
        }
        if span.style.italic {
            piece = format!("\\textit{{{piece}}}");
        }
        if span.style.strikethrough {
            piece = format!("\\sout{{{piece}}}");
        }
        if span.style.highlight {
            piece = format!("\\hl{{{piece}}}");
        }
        if span.style.superscript {
            piece = format!("\\textsuperscript{{{piece}}}");
        }
        if span.style.subscript {
            piece = format!("\\textsubscript{{{piece}}}");
        }
        if let Some(url) = &span.link {
            piece = format!("\\href{{{}}}{{{piece}}}", escape_latex_href_url(url));
        }
        output.push_str(&piece);
    }
    output
}

/// Escapes a URL for use as the first argument of `\href`.
fn escape_latex_href_url(url: &str) -> String {
    url.chars()
        .map(|ch| match ch {
            '\\' => "\\textbackslash{}".to_string(),
            '%' => "\\%".to_string(),
            '#' => "\\#".to_string(),
            '&' => "\\&".to_string(),
            '{' => "\\{".to_string(),
            '}' => "\\}".to_string(),
            _ => ch.to_string(),
        })
        .collect()
}

/// Maps a fence language identifier to the name `listings` knows, if any.
/// Anything else renders as an untyped `lstlisting` block.
pub(crate) fn latex_listing_language(language: Option<&str>) -> Option<&'static str> {
    match language?.trim().to_ascii_lowercase().as_str() {
        "python" | "py" => Some("Python"),
        "java" => Some("Java"),
        "c" => Some("C"),
        "cpp" | "c++" => Some("C++"),
        "sql" => Some("SQL"),
        "bash" | "sh" | "shell" => Some("bash"),
        "ruby" | "rb" => Some("Ruby"),
        "perl" => Some("Perl"),
        "php" => Some("PHP"),
        "haskell" | "hs" => Some("Haskell"),
        "html" => Some("HTML"),
        "xml" => Some("XML"),
        "r" => Some("R"),
        "matlab" => Some("Matlab"),
        "pascal" => Some("Pascal"),
        "fortran" => Some("Fortran"),
        "lisp" => Some("Lisp"),
        "prolog" => Some("Prolog"),
        "erlang" => Some("erlang"),
        "awk" => Some("Awk"),
        _ => None,
    }
}

/// Appends one `\item` line with its resolved ordered label, if any.
pub(crate) fn push_latex_list_item(
    output: &mut String,
    index: Option<u64>,
    checked: Option<bool>,
    text: &RichText,
) {
    let label = index.map(|value| format!("[{value}.]")).unwrap_or_default();
    let marker = match checked {
        Some(true) => "$\\boxtimes$ ",
        Some(false) => "$\\square$ ",
        None => "",
    };
    output.push_str(&format!(
        "\\item{label} {marker}{}\n",
        render_latex_rich_text(text)
    ));
}

/// Renders a contiguous list-item stream with its resolved nesting and kinds.
///
/// Open environments live in an explicit stack instead of recursive calls: one
/// call per nesting level exhausted the thread stack on documents that nest
/// lists thousands of levels deep (`STATUS_STACK_OVERFLOW`), while the emitted
/// LaTeX stays identical to the previous recursive walk.
pub(crate) fn render_latex_list(output: &mut String, items: &[PreviewBlock]) {
    // `(level, ordered)` of every open environment, outermost first. Levels
    // strictly increase down the stack because an environment only opens for
    // items deeper than the environment that owns them.
    let mut open: Vec<(usize, bool)> = Vec::new();
    let mut cursor = 0;
    while cursor < items.len() {
        let PreviewBlock::ListItem {
            level,
            ordered,
            index,
            checked,
            text,
            ..
        } = &items[cursor]
        else {
            unreachable!("LaTeX list slices contain only list items");
        };
        let (level, ordered) = (*level, *ordered);

        // An environment ends when it meets a shallower item or a same-level
        // item of the other kind; innermost environments close first.
        while let Some(&(open_level, open_ordered)) = open.last() {
            if open_level > level || (open_level == level && open_ordered != ordered) {
                push_latex_list_environment_end(output, open_ordered);
                open.pop();
            } else {
                break;
            }
        }

        // A sibling of the innermost open environment stays in it; anything
        // else starts a child environment of its own kind.
        let joins_open = open.last().is_some_and(|&(open_level, open_ordered)| {
            open_level == level && open_ordered == ordered
        });
        if !joins_open {
            push_latex_list_environment_start(output, ordered);
            open.push((level, ordered));
        }

        push_latex_list_item(output, if ordered { *index } else { None }, *checked, text);
        cursor += 1;
    }
    while let Some((_, ordered)) = open.pop() {
        push_latex_list_environment_end(output, ordered);
    }
}

fn latex_list_environment(ordered: bool) -> &'static str {
    if ordered { "enumerate" } else { "itemize" }
}

fn push_latex_list_environment_start(output: &mut String, ordered: bool) {
    let environment = latex_list_environment(ordered);
    output.push_str(&format!("\\begin{{{environment}}}\n"));
}

fn push_latex_list_environment_end(output: &mut String, ordered: bool) {
    let environment = latex_list_environment(ordered);
    output.push_str(&format!("\\end{{{environment}}}\n"));
}

/// The recursive walk this module replaced, kept as the behavioral reference
/// the iterative output must reproduce.
#[cfg(test)]
fn reference_render_latex_list_environment(
    output: &mut String,
    items: &[PreviewBlock],
    cursor: &mut usize,
    level: usize,
) {
    let PreviewBlock::ListItem { ordered, .. } = &items[*cursor] else {
        unreachable!("LaTeX list environments start at a list item");
    };
    let environment = if *ordered { "enumerate" } else { "itemize" };
    output.push_str(&format!("\\begin{{{environment}}}\n"));

    while *cursor < items.len() {
        let PreviewBlock::ListItem {
            level: item_level,
            ordered,
            index,
            checked,
            text,
            ..
        } = &items[*cursor]
        else {
            unreachable!("LaTeX list slices contain only list items");
        };
        if *item_level != level || *ordered != (environment == "enumerate") {
            break;
        }
        push_latex_list_item(output, if *ordered { *index } else { None }, *checked, text);
        *cursor += 1;

        while *cursor < items.len() {
            let PreviewBlock::ListItem {
                level: child_level, ..
            } = &items[*cursor]
            else {
                unreachable!("LaTeX list slices contain only list items");
            };
            if *child_level <= level {
                break;
            }
            reference_render_latex_list_environment(output, items, cursor, *child_level);
        }
    }
    output.push_str(&format!("\\end{{{environment}}}\n"));
}

/// Renders a Markdown table as a LaTeX `longtable`, deriving the column spec
/// from the separator-row alignments (`Default` → `l`).
pub(crate) fn render_latex_table(rows: &[Vec<RichText>], alignments: &[TableAlignment]) -> String {
    if rows.is_empty() {
        return String::new();
    }

    let columns = rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let column_spec: String = (0..columns)
        .map(|column| match alignments.get(column) {
            Some(TableAlignment::Center) => 'c',
            Some(TableAlignment::Right) => 'r',
            _ => 'l',
        })
        .collect();
    let mut output = format!("\\begin{{longtable}}{{{column_spec}}}\n");
    for (index, row) in rows.iter().enumerate() {
        let mut cells = row.iter().map(render_latex_rich_text).collect::<Vec<_>>();
        cells.resize(columns, String::new());
        output.push_str(&cells.join(" & "));
        output.push_str(" \\\\\n");
        if index == 0 {
            output.push_str("\\hline\n");
        }
    }
    output.push_str("\\end{longtable}");
    output
}

#[cfg(test)]
mod latex_list_depth_tests {
    use super::{PreviewBlock, reference_render_latex_list_environment, render_latex_list};
    use crate::MarkdownDocument;

    fn reference_render_latex_list(output: &mut String, items: &[PreviewBlock]) {
        let mut cursor = 0;
        while cursor < items.len() {
            let PreviewBlock::ListItem { level, .. } = &items[cursor] else {
                unreachable!("LaTeX list slices contain only list items");
            };
            reference_render_latex_list_environment(output, items, &mut cursor, *level);
        }
    }

    fn list_items(source: &str) -> Vec<PreviewBlock> {
        MarkdownDocument::from_text(source).preview_blocks()
    }

    #[test]
    fn list_rendering_matches_the_recursive_reference() {
        for source in [
            "- a\n- b\n",
            "- a\n  - b\n- c\n",
            "- a\n  - b\n    - c\n  - d\n- e\n",
            "1. a\n   1. b\n2. c\n",
            "- a\n  1. b\n  2. c\n- d\n",
            "- [ ] task\n  - [x] sub\n",
            "3. start\n4. next\n",
            "- a\n\n- b\n",
            "- a\n  - b\n    1. c\n      - d\n- e\n",
        ] {
            let items = list_items(source);
            assert!(
                items
                    .iter()
                    .all(|block| matches!(block, PreviewBlock::ListItem { .. })),
                "fixture must derive only list items: {source:?}"
            );
            let mut expected = String::new();
            reference_render_latex_list(&mut expected, &items);
            let mut actual = String::new();
            render_latex_list(&mut actual, &items);
            assert_eq!(actual, expected, "output changed for {source:?}");
        }
    }

    #[test]
    fn deeply_nested_lists_export_without_exhausting_the_stack() {
        let depth = 20_000;
        let mut source = String::new();
        for _ in 0..depth {
            source.push_str("- ");
        }
        source.push_str("x\n");
        let latex = MarkdownDocument::from_text(&source).render_latex_document();
        assert_eq!(latex.matches("\\begin{itemize}").count(), depth);
        assert_eq!(latex.matches("\\end{itemize}").count(), depth);
    }
}
