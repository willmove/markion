use std::collections::HashMap;

use roxmltree::{Document, Node, ParsingOptions};

use crate::archive::{
    attr_local, open_validated_archive, read_archive_entry_utf8, read_optional_archive_entry_utf8,
};
use crate::{DocImportError, DocImportLimits, ImportedDocument};

const MAX_STYLE_INHERITANCE_DEPTH: usize = 8;
const MAX_REPEAT_SPACES: usize = 256;
const MAX_REPEAT_COLUMNS: usize = 64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct InlineStyle {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
}

impl InlineStyle {
    fn merge(self, overlay: Self) -> Self {
        Self {
            bold: self.bold || overlay.bold,
            italic: self.italic || overlay.italic,
            strike: self.strike || overlay.strike,
            code: self.code || overlay.code,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct RawStyle {
    parent: Option<String>,
    inline: InlineStyle,
}

#[derive(Debug, Default)]
struct StyleTable {
    text_styles: HashMap<String, InlineStyle>,
    list_level_ordered: HashMap<(String, usize), bool>,
}

impl StyleTable {
    fn from_document(doc: &Document<'_>) -> Self {
        let mut raw_styles: HashMap<String, RawStyle> = HashMap::new();
        let mut list_level_ordered: HashMap<(String, usize), bool> = HashMap::new();

        for node in doc.descendants().filter(|node| node.is_element()) {
            match node.tag_name().name() {
                "style" => {
                    let Some(name) = attr_local(node, "name") else {
                        continue;
                    };
                    let parent = attr_local(node, "parent-style-name").map(str::to_owned);
                    let mut inline = InlineStyle::default();
                    if is_preformatted_style_name(name) {
                        inline.code = true;
                    }
                    for child in node.children().filter(|child| child.is_element()) {
                        if child.tag_name().name() == "text-properties" {
                            inline = inline.merge(parse_text_properties(child));
                        }
                    }
                    raw_styles.insert(name.to_owned(), RawStyle { parent, inline });
                }
                "list-style" => {
                    let Some(name) = attr_local(node, "name") else {
                        continue;
                    };
                    for child in node.children().filter(|child| child.is_element()) {
                        let ordered = match child.tag_name().name() {
                            "list-level-style-number" => true,
                            "list-level-style-bullet" | "list-level-style-image" => false,
                            _ => continue,
                        };
                        let level = attr_local(child, "level")
                            .and_then(|value| value.parse::<usize>().ok())
                            .unwrap_or(1);
                        list_level_ordered.insert((name.to_owned(), level), ordered);
                    }
                }
                _ => {}
            }
        }

        let mut text_styles = HashMap::with_capacity(raw_styles.len());
        for name in raw_styles.keys() {
            let mut resolved = InlineStyle::default();
            let mut cursor = Some(name.as_str());
            let mut depth = 0;
            while let Some(current) = cursor {
                if depth >= MAX_STYLE_INHERITANCE_DEPTH {
                    break;
                }
                let Some(raw) = raw_styles.get(current) else {
                    break;
                };
                resolved = raw.inline.merge(resolved);
                cursor = raw.parent.as_deref();
                depth += 1;
            }
            text_styles.insert(name.clone(), resolved);
        }

        Self {
            text_styles,
            list_level_ordered,
        }
    }

    fn style_for(&self, name: Option<&str>) -> InlineStyle {
        name.and_then(|key| self.text_styles.get(key))
            .copied()
            .unwrap_or_default()
    }

    fn is_list_ordered(&self, style_name: Option<&str>, level: usize) -> bool {
        let Some(name) = style_name else {
            return false;
        };
        self.list_level_ordered
            .get(&(name.to_owned(), level))
            .copied()
            .unwrap_or(false)
    }
}

pub(crate) fn import_odt(
    bytes: &[u8],
    limits: DocImportLimits,
) -> Result<ImportedDocument, DocImportError> {
    let mut archive = open_validated_archive(bytes)?;
    let mut budget = limits.max_total_text_bytes;

    let content_xml = read_archive_entry_utf8(&mut archive, "content.xml", &mut budget)?;
    let title = read_optional_archive_entry_utf8(&mut archive, "meta.xml", &mut budget)?
        .and_then(|meta_xml| extract_odt_title(&meta_xml));

    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(&content_xml, options)
        .map_err(|error| DocImportError::InvalidXml(error.to_string()))?;

    let styles = StyleTable::from_document(&doc);

    let text_root = doc
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "text")
        .ok_or_else(|| DocImportError::InvalidXml("missing office:text element".into()))?;

    let mut blocks = Vec::new();
    collect_blocks(text_root, &styles, &mut blocks);

    let markdown = blocks
        .into_iter()
        .filter(|block| !block.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");

    if markdown.trim().is_empty() {
        return Err(DocImportError::EmptyDocument);
    }
    if markdown.len() > limits.max_total_text_bytes {
        return Err(DocImportError::LimitExceeded("generated Markdown bytes"));
    }

    Ok(ImportedDocument { title, markdown })
}

fn extract_odt_title(meta_xml: &str) -> Option<String> {
    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(meta_xml, options).ok()?;
    let title_node = doc
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "title")?;
    let text = title_node.text()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn parse_text_properties(node: Node<'_, '_>) -> InlineStyle {
    let mut style = InlineStyle::default();
    for attr in node.attributes() {
        match attr.name() {
            "font-weight" | "font-weight-asian" | "font-weight-complex" => {
                let value = attr.value().trim();
                if value.eq_ignore_ascii_case("bold")
                    || value
                        .parse::<u16>()
                        .is_ok_and(|numeric| numeric >= 600)
                {
                    style.bold = true;
                }
            }
            "font-style" | "font-style-asian" | "font-style-complex" => {
                let value = attr.value().trim();
                if value.eq_ignore_ascii_case("italic") || value.eq_ignore_ascii_case("oblique") {
                    style.italic = true;
                }
            }
            "text-line-through-style" => {
                let value = attr.value().trim();
                if !value.is_empty() && !value.eq_ignore_ascii_case("none") {
                    style.strike = true;
                }
            }
            "font-pitch" => {
                if attr.value().trim().eq_ignore_ascii_case("fixed") {
                    style.code = true;
                }
            }
            "font-name" | "font-family" => {
                if is_monospace_font(attr.value()) {
                    style.code = true;
                }
            }
            _ => {}
        }
    }
    style
}

fn is_monospace_font(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("mono")
        || lower.contains("courier")
        || lower.contains("consolas")
        || lower.contains("menlo")
        || lower.contains("source code")
        || lower.contains("fira code")
        || lower.contains("jetbrains")
}

fn is_preformatted_style_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("preformatted") || lower.contains("source_20_text") || lower.contains("code")
}

fn collect_blocks(container: Node<'_, '_>, styles: &StyleTable, out: &mut Vec<String>) {
    for child in container.children().filter(|child| child.is_element()) {
        match child.tag_name().name() {
            "h" => {
                let level = attr_local(child, "outline-level")
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(1)
                    .clamp(1, 6);
                let text = render_inline_children(child, styles, InlineStyle::default(), false);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    out.push(format!("{} {}", "#".repeat(level), trimmed));
                }
            }
            "p" => {
                let para_style = styles.style_for(attr_local(child, "style-name"));
                let text = render_inline_children(child, styles, InlineStyle::default(), false);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    if para_style.code && !trimmed.contains("```") {
                        out.push(format!("```\n{trimmed}\n```"));
                    } else {
                        out.push(apply_inline_style(trimmed, para_style));
                    }
                }
            }
            "list" => {
                let mut lines = Vec::new();
                collect_list(child, styles, 1, None, &mut lines);
                if !lines.is_empty() {
                    out.push(lines.join("\n"));
                }
            }
            "table" => {
                if let Some(table_md) = render_table(child, styles) {
                    out.push(table_md);
                }
            }
            "section" | "note-body" | "index-body" => {
                collect_blocks(child, styles, out);
            }
            _ => {}
        }
    }
}

fn collect_list(
    list_node: Node<'_, '_>,
    styles: &StyleTable,
    level: usize,
    inherited_style: Option<&str>,
    out: &mut Vec<String>,
) {
    let style_name = attr_local(list_node, "style-name").or(inherited_style);
    let ordered = styles.is_list_ordered(style_name, level);
    let indent = "  ".repeat(level.saturating_sub(1));
    let mut item_number = 1usize;

    for child in list_node.children().filter(|child| child.is_element()) {
        let tag = child.tag_name().name();
        if tag != "list-item" && tag != "list-header" {
            continue;
        }
        let marker = if ordered && tag == "list-item" {
            let current = format!("{item_number}. ");
            item_number += 1;
            current
        } else {
            "- ".to_owned()
        };

        let mut first_line_emitted = false;
        for item_child in child.children().filter(|item_child| item_child.is_element()) {
            match item_child.tag_name().name() {
                "p" | "h" => {
                    let para_style = styles.style_for(attr_local(item_child, "style-name"));
                    let rendered =
                        render_inline_children(item_child, styles, InlineStyle::default(), false);
                    let trimmed = rendered.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let formatted = apply_inline_style(trimmed, para_style);
                    if !first_line_emitted {
                        out.push(format!("{indent}{marker}{formatted}"));
                        first_line_emitted = true;
                    } else {
                        out.push(format!("{indent}  {formatted}"));
                    }
                }
                "list" => {
                    collect_list(item_child, styles, level + 1, style_name, out);
                }
                _ => {}
            }
        }
    }
}

fn render_table(table_node: Node<'_, '_>, styles: &StyleTable) -> Option<String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    collect_table_rows(table_node, styles, &mut rows);
    if rows.is_empty() {
        return None;
    }

    let col_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    if col_count == 0 {
        return None;
    }

    for row in &mut rows {
        while row.len() < col_count {
            row.push(String::new());
        }
    }

    let mut lines = Vec::with_capacity(rows.len() + 1);
    let format_row = |cells: &[String]| -> String {
        let escaped: Vec<String> = cells
            .iter()
            .map(|cell| cell.replace('|', "\\|"))
            .collect();
        format!("| {} |", escaped.join(" | "))
    };

    lines.push(format_row(&rows[0]));
    lines.push(format!("| {} |", vec!["---"; col_count].join(" | ")));
    for row in &rows[1..] {
        lines.push(format_row(row));
    }

    Some(lines.join("\n"))
}

fn collect_table_rows(node: Node<'_, '_>, styles: &StyleTable, out: &mut Vec<Vec<String>>) {
    for child in node.children().filter(|child| child.is_element()) {
        match child.tag_name().name() {
            "table-header-rows" | "table-row-group" => {
                collect_table_rows(child, styles, out);
            }
            "table-row" => {
                let mut cells = Vec::new();
                for cell in child.children().filter(|cell| cell.is_element()) {
                    if cell.tag_name().name() != "table-cell" {
                        continue;
                    }
                    let repeated = attr_local(cell, "number-columns-repeated")
                        .and_then(|value| value.parse::<usize>().ok())
                        .unwrap_or(1)
                        .clamp(1, MAX_REPEAT_COLUMNS);
                    let cell_text = render_table_cell(cell, styles);
                    if cell_text.is_empty() && repeated > 8 {
                        // LibreOffice often pads trailing empty columns with huge repeat counts.
                        continue;
                    }
                    for _ in 0..repeated {
                        cells.push(cell_text.clone());
                    }
                }
                while cells.last().is_some_and(|cell| cell.is_empty()) {
                    cells.pop();
                }
                if !cells.is_empty() {
                    out.push(cells);
                }
            }
            _ => {}
        }
    }
}

fn render_table_cell(cell: Node<'_, '_>, styles: &StyleTable) -> String {
    let mut parts = Vec::new();
    for child in cell.children().filter(|child| child.is_element()) {
        if matches!(child.tag_name().name(), "p" | "h") {
            let para_style = styles.style_for(attr_local(child, "style-name"));
            let rendered = render_inline_children(child, styles, InlineStyle::default(), true);
            let trimmed = rendered.trim();
            if !trimmed.is_empty() {
                parts.push(apply_inline_style(trimmed, para_style));
            }
        }
    }
    parts.join("<br>")
}

fn render_inline_children(
    node: Node<'_, '_>,
    styles: &StyleTable,
    inherited: InlineStyle,
    in_table_cell: bool,
) -> String {
    let mut out = String::new();
    for child in node.children() {
        if child.is_text() {
            if let Some(text) = child.text() {
                out.push_str(text);
            }
            continue;
        }
        if !child.is_element() {
            continue;
        }
        match child.tag_name().name() {
            "span" => {
                let own = styles.style_for(attr_local(child, "style-name"));
                let merged = inherited.merge(own);
                let inner = render_inline_children(child, styles, merged, in_table_cell);
                let delta = InlineStyle {
                    bold: own.bold && !inherited.bold,
                    italic: own.italic && !inherited.italic,
                    strike: own.strike && !inherited.strike,
                    code: own.code && !inherited.code,
                };
                out.push_str(&apply_inline_style(&inner, delta));
            }
            "a" => {
                let label = render_inline_children(child, styles, inherited, in_table_cell);
                let trimmed_label = label.trim();
                let href = attr_local(child, "href").map(str::trim).unwrap_or("");
                if !trimmed_label.is_empty() && is_safe_href(href) {
                    out.push('[');
                    out.push_str(trimmed_label);
                    out.push_str("](");
                    out.push_str(href);
                    out.push(')');
                } else {
                    out.push_str(&label);
                }
            }
            "s" => {
                let count = attr_local(child, "c")
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(1)
                    .min(MAX_REPEAT_SPACES);
                for _ in 0..count {
                    out.push(' ');
                }
            }
            "tab" => {
                out.push_str("    ");
            }
            "line-break" => {
                if in_table_cell {
                    out.push_str("<br>");
                } else {
                    out.push_str("  \n");
                }
            }
            "note" => {}
            _ => {
                out.push_str(&render_inline_children(
                    child,
                    styles,
                    inherited,
                    in_table_cell,
                ));
            }
        }
    }
    out
}

fn apply_inline_style(text: &str, style: InlineStyle) -> String {
    if text.is_empty() || style == InlineStyle::default() {
        return text.to_owned();
    }
    let trimmed_start = text.trim_start();
    let leading = &text[..text.len() - trimmed_start.len()];
    let core = trimmed_start.trim_end();
    let trailing = &trimmed_start[core.len()..];
    if core.is_empty() {
        return text.to_owned();
    }

    let mut formatted = if style.code {
        wrap_code_span(core)
    } else {
        core.to_owned()
    };
    if style.strike && !style.code {
        formatted = format!("~~{formatted}~~");
    }
    if style.bold && style.italic {
        formatted = format!("***{formatted}***");
    } else if style.bold {
        formatted = format!("**{formatted}**");
    } else if style.italic {
        formatted = format!("*{formatted}*");
    }
    format!("{leading}{formatted}{trailing}")
}

fn wrap_code_span(text: &str) -> String {
    let mut longest_run = 0usize;
    let mut current_run = 0usize;
    for ch in text.chars() {
        if ch == '`' {
            current_run += 1;
            longest_run = longest_run.max(current_run);
        } else {
            current_run = 0;
        }
    }
    let fence = "`".repeat(longest_run + 1);
    if text.starts_with('`') || text.ends_with('`') {
        format!("{fence} {text} {fence}")
    } else {
        format!("{fence}{text}{fence}")
    }
}

fn is_safe_href(href: &str) -> bool {
    if href.is_empty() {
        return false;
    }
    let lower = href.to_ascii_lowercase();
    !(lower.starts_with("javascript:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("data:"))
}
