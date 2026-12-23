//! Markdown → structured preview parsing helpers.
//!
//! These functions turn `pulldown-cmark` event streams into [`PreviewBlock`]s,
//! resolve inline styling, and handle extended inline syntax
//! (`==highlight==`, `^sup^`, `~sub~`, `:emoji:`, bare autolinks). The main
//! `compute_preview_blocks` driver lives on `MarkdownDocument` and calls into
//! this module; everything here is pure / stateless.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use pulldown_cmark::{BlockQuoteKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::ImagePresentation;
use crate::escape::{decode_basic_html_entities, escape_html_attribute};
use crate::model::{
    Heading, HtmlImageDescriptor, HtmlImgLength, ImageSourceIdentity, InlineImage, InlineSpan,
    InlineStyle, MathSource, PreviewBlock, RichText, VisualHtmlImage,
};
use crate::table::TableDraft;
use crate::work_counters::WorkCounter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HtmlAlign {
    #[default]
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HtmlListMarker {
    Disc,
    Decimal(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HtmlPreviewPart {
    Text {
        text: RichText,
        centered: bool,
        heading_level: Option<u8>,
        list_marker: Option<HtmlListMarker>,
        pre: bool,
        align: HtmlAlign,
    },
    Image {
        alt: String,
        url: String,
        link: Option<String>,
        title: Option<String>,
        centered: bool,
        width: Option<HtmlImgLength>,
        height: Option<HtmlImgLength>,
        align: HtmlAlign,
        /// The preceding image shares this image's HTML line and alignment.
        continues_image_line: bool,
    },
    /// A raw HTML `<table>` block resolved into a row/column grid, honoring
    /// `rowspan`/`colspan`. Produced instead of flattening the table to text.
    Table { grid: HtmlTableGrid },
}

/// A resolved HTML table ready for rendering. `rows` holds one entry per visual
/// row; each row is an ordered list of slots (cells + spacers) whose `colspan`
/// values sum to `columns`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HtmlTableGrid {
    /// Total number of logical columns in the table.
    pub columns: usize,
    /// True if any cell declares `rowspan > 1`. Exporters use it to pick a
    /// span-aware representation (DOCX `vMerge`); the GPUI renderer places
    /// spans with exclusive `row_start`/`row_end` grid lines.
    pub has_rowspan: bool,
    /// One `Vec` of slots per visual row, in top-to-bottom order.
    pub rows: Vec<Vec<HtmlTableCell>>,
}

/// One slot in a resolved HTML table row. A spacer slot (`is_spacer == true`)
/// marks columns covered by a `rowspan` started in an earlier row; it reserves
/// horizontal width (via `colspan`) but draws nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HtmlTableCell {
    /// Resolved inline content (bold/italic/code/links via the shared pipeline).
    pub content: RichText,
    /// Optional cell image extracted from `<img>` inside `<td>`/`<th>`.
    pub image: Option<HtmlTableCellImage>,
    /// Number of columns this slot occupies (>= 1).
    pub colspan: usize,
    /// Number of rows this cell spans (>= 1). 0 for spacer slots.
    pub rowspan: usize,
    /// True for `<th>` cells (rendered with header emphasis).
    pub is_header: bool,
    /// True only for rows in `<thead>` (repeated across DOCX/PDF pages).
    pub is_header_row: bool,
    /// True for spacer slots covering a rowspan from above.
    pub is_spacer: bool,
}

/// An `<img>` found inside an HTML table cell.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HtmlTableCellImage {
    pub alt: String,
    pub url: String,
    pub link: Option<String>,
    pub title: Option<String>,
    pub width: Option<HtmlImgLength>,
    pub height: Option<HtmlImgLength>,
    pub identity: crate::model::ImageSourceIdentity,
}

impl HtmlAlign {
    fn combine(self, other: Self) -> Self {
        if other == Self::Start { self } else { other }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListItemDestination {
    Document,
    BlockQuote,
}

/// Nominal content-width score for a cell image. Images have no text to
/// measure and their intrinsic size is resolved later at paint time, so they
/// contribute a fixed mid-width score to their column.
const HTML_TABLE_IMAGE_SCORE: f32 = 12.0;

/// Effective cap on a single cell's content score. Cells longer than this
/// wrap inside their span instead of demanding proportional width, so a long
/// paragraph cell must not inflate every column it touches.
const HTML_TABLE_CELL_SCORE_CAP: f32 = 24.0;

/// Approximates browser auto table layout: one fractional width weight per
/// logical column, proportional to the widest content covering that column.
///
/// Each cell contributes `min(content score, cap) / colspan` to every column
/// it covers, and a column keeps the maximum contribution it receives (a
/// column needs to fit its widest single cell, not the sum of stacked narrow
/// ones — mirroring how browsers distribute max-content widths). Cells
/// spanning the full table width are ignored: they can always wrap within the
/// whole table and therefore constrain no individual column (the Word-export
/// cover-sheet pattern puts a `colspan="columns"` copyright banner under an
/// otherwise-empty frame). Columns whose cells are all empty are floored to a
/// narrow sliver instead of collapsing, so adjacent cell borders stay
/// visually distinct. The result always holds exactly `columns.max(1)`
/// finite positive weights; a table with no scorable content yields equal
/// weights, matching the previous equal-track layout.
pub fn html_table_column_weights(grid: &HtmlTableGrid) -> Vec<f32> {
    let columns = grid.columns.max(1);
    let mut weights = vec![0f32; columns];
    for row in &grid.rows {
        let mut col = 0usize;
        for cell in row {
            let colspan = cell.colspan.max(1);
            if !cell.is_spacer && colspan < columns {
                let mut score = html_table_text_width_score(&cell.content.text);
                if cell.image.is_some() {
                    score += HTML_TABLE_IMAGE_SCORE;
                }
                let per_column = score.min(HTML_TABLE_CELL_SCORE_CAP) / colspan as f32;
                for weight in &mut weights[col..(col + colspan).min(columns)] {
                    *weight = (*weight).max(per_column);
                }
            }
            col = col.saturating_add(colspan);
        }
    }
    let max_weight = weights.iter().copied().fold(0f32, f32::max);
    if max_weight <= 0f32 {
        return vec![1f32; columns];
    }
    let floor = (max_weight * 0.1).clamp(0.75, 3.0);
    weights
        .into_iter()
        .map(|weight| weight.max(floor))
        .collect()
}

/// True when a table row contains at least one header cell with visible
/// content (non-whitespace text or an image). The renderer applies header
/// emphasis per row using this predicate, so an all-empty `<th>` frame —
/// common in Word-exported cover tables — renders as plain body cells, while
/// a genuine header row keeps its empty matrix corner shaded.
pub fn html_table_row_has_visible_header(row: &[HtmlTableCell]) -> bool {
    row.iter().any(|cell| {
        !cell.is_spacer
            && cell.is_header
            && (!cell.content.text.trim().is_empty() || cell.image.is_some())
    })
}

/// Exclusive CSS/GPUI grid line after `span` tracks that start at `start`
/// (1-based, matching `col_start` / `row_start`).
///
/// HTML table cells MUST be placed with `col_end` / `row_end` from this
/// helper. GPUI's `col_span` / `row_span` replace the entire placement with
/// `Span..Span`, which wipes `col_start` / `row_start` and falls back to
/// auto-placement — the cover-sheet failure mode where sibling cells stack
/// as one concatenated run.
pub fn html_table_grid_line_end(start: i16, span: u16) -> i16 {
    // `span as i16` wraps for spans above `i16::MAX`, which would place the end
    // line before the start line. Clamp first so placement stays positive and
    // ordered for any declared span.
    start.saturating_add(span.min(i16::MAX as u16) as i16)
}

/// Sums per-glyph width units for column weighting: East Asian wide and
/// fullwidth glyphs count 2, everything else counts 1.
fn html_table_text_width_score(text: &str) -> f32 {
    text.chars()
        .map(|ch| if is_east_asian_wide(ch) { 2.0 } else { 1.0 })
        .sum()
}

/// Dependency-free East Asian Wide/Fullwidth approximation (the ranges
/// terminal emulators use). Only feeds proportional column weights, so
/// precision beyond "roughly double width" is unnecessary.
fn is_east_asian_wide(ch: char) -> bool {
    matches!(u32::from(ch),
        0x1100..=0x115F        // Hangul Jamo
        | 0x2E80..=0xA4CF      // CJK radicals through Yi
        | 0xA960..=0xA97F      // Hangul Jamo Extended-A
        | 0xAC00..=0xD7A3      // Hangul syllables
        | 0xF900..=0xFAFF      // CJK compatibility ideographs
        | 0xFE10..=0xFE19      // Vertical forms
        | 0xFE30..=0xFE6F      // CJK compatibility forms
        | 0xFF00..=0xFF60      // Fullwidth forms
        | 0xFFE0..=0xFFE6      // Fullwidth signs
        | 0x20000..=0x3FFFD    // CJK extensions
    )
}

pub(crate) struct ListItemDraft {
    pub level: usize,
    pub ordered: bool,
    pub index: Option<u64>,
    pub checked: Option<bool>,
    pub spans: Vec<InlineSpan>,
    pub source_range: Range<usize>,
    pub destination: ListItemDestination,
    /// Earliest start of a nested block (code, table, HTML, or a blockquote
    /// that materialized as its own block) whose source is owned separately
    /// from this item.
    pub nested_block_start: Option<usize>,
    /// Start of the top-level blockquote currently open inside this item.
    /// Tentative until that quote closes: an emitted quote confirms the
    /// boundary, while a quote whose content folded back into this item
    /// never became a separate block and discards it.
    pub open_quote_start: Option<usize>,
}

impl ListItemDraft {
    pub fn record_nested_block_start(&mut self, start: usize) {
        self.nested_block_start = Some(
            self.nested_block_start
                .map_or(start, |current| current.min(start)),
        );
    }

    pub fn record_open_quote_start(&mut self, start: usize) {
        // Only the outermost quote bounds the item; quotes nested inside it
        // start later and share that ownership boundary.
        if self.open_quote_start.is_none() {
            self.open_quote_start = Some(start);
        }
    }

    pub fn close_open_quote(&mut self, emitted_quote_start: Option<usize>) {
        if let Some(start) = emitted_quote_start {
            self.record_nested_block_start(start);
        }
        self.open_quote_start = None;
    }

    fn truncate_at_nested_block(&mut self) {
        let boundary = match (self.nested_block_start, self.open_quote_start) {
            (Some(block), Some(quote)) => Some(block.min(quote)),
            (Some(block), None) => Some(block),
            (None, Some(quote)) => Some(quote),
            (None, None) => None,
        };
        if let Some(nested_start) = boundary
            && nested_start > self.source_range.start
            && nested_start < self.source_range.end
        {
            self.source_range.end = nested_start;
        }
    }
}

pub(crate) struct ImageDraft {
    pub alt: String,
    pub url: String,
    pub title: Option<String>,
    pub presentation: Option<ImagePresentation>,
    pub source_range: Range<usize>,
    pub identity: ImageSourceIdentity,
}

#[derive(Default)]
pub(crate) struct InlineStateDraft {
    pub bold: usize,
    pub italic: usize,
    pub strikethrough: usize,
    pub links: Vec<String>,
    pub html: HtmlInlineState,
}

impl InlineStateDraft {
    pub fn style(&self) -> InlineStyle {
        self.html.style(InlineStyle {
            bold: self.bold > 0,
            italic: self.italic > 0,
            strikethrough: self.strikethrough > 0,
            ..InlineStyle::default()
        })
    }

    pub fn link(&self) -> Option<&str> {
        self.links
            .last()
            .map(String::as_str)
            .or_else(|| self.html.link())
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ListLevelDraft {
    pub ordered: bool,
    pub next_index: u64,
    pub quote_depth: usize,
}

/// Tight list paragraphs lack Start/End(Paragraph). Their inline events
/// still carry original offsets, including the delimiters of styled runs.
pub(crate) fn is_inline_event(event: &Event<'_>) -> bool {
    let tag = match event {
        Event::Start(tag) => tag.to_end(),
        Event::End(tag) => *tag,
        Event::Rule | Event::Html(_) | Event::TaskListMarker(_) => return false,
        _ => return true,
    };
    matches!(
        tag,
        TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Subscript
            | TagEnd::Superscript
            | TagEnd::Link
            | TagEnd::Image
    )
}

pub(crate) fn flush_list_item(
    blocks: &mut Vec<PreviewBlock>,
    quote_children: &mut Vec<PreviewBlock>,
    item: Option<ListItemDraft>,
) {
    if let Some(mut item) = item {
        let subtree_end = item.source_range.end;
        item.truncate_at_nested_block();
        let text = finish_rich_text(item.spans);
        // Empty unordered/ordered items still own their marker line (`- `,
        // `1. `) so Visual Edit can keep them as list rows instead of
        // Unsupported source islands. Task items were already kept via the
        // checkbox even when the payload was empty.
        let block = PreviewBlock::ListItem {
            level: item.level,
            ordered: item.ordered,
            index: item.index,
            checked: item.checked,
            text,
            source_range: item.source_range,
            subtree_end,
        };
        match item.destination {
            ListItemDestination::Document => blocks.push(block),
            ListItemDestination::BlockQuote => quote_children.push(block),
        }
    }
}

/// Routes one run of inline text to whichever block draft is currently open,
/// mirroring the old plain-text routing priority. Styled targets receive
/// spans; image alts, code bodies, and table cells stay plain text.
#[allow(clippy::too_many_arguments)]
pub(crate) fn push_preview_rich(
    heading: &mut Option<(u8, Vec<InlineSpan>, Range<usize>)>,
    paragraph: &mut Option<(Vec<InlineSpan>, Range<usize>)>,
    quote: &mut Vec<InlineSpan>,
    quote_depth: usize,
    list_item: &mut Option<ListItemDraft>,
    image: &mut Option<ImageDraft>,
    code: &mut Option<(Option<String>, String, Range<usize>, bool)>,
    table: &mut Option<TableDraft>,
    text: &str,
    style: InlineStyle,
    link: Option<&str>,
    parse_extended: bool,
) {
    if let Some(image) = image.as_mut() {
        image.alt.push_str(text);
        return;
    }
    if let Some((_, code, _, _)) = code.as_mut() {
        code.push_str(text);
        return;
    }
    if let Some(table) = table.as_mut() {
        if parse_extended {
            append_emoji_and_autolinks(&mut table.current_cell, text, style, link);
        } else {
            append_leaf_span(&mut table.current_cell, text, style, link);
        }
        return;
    }

    let spans = if let Some((_, spans, _)) = heading.as_mut() {
        spans
    } else if let Some(item) = list_item.as_mut() {
        &mut item.spans
    } else if let Some((paragraph, _)) = paragraph.as_mut() {
        paragraph
    } else if quote_depth > 0 {
        quote
    } else {
        return;
    };

    if parse_extended {
        append_emoji_and_autolinks(spans, text, style, link);
    } else {
        append_leaf_span(spans, text, style, link);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_preview_footnote(
    heading: &mut Option<(u8, Vec<InlineSpan>, Range<usize>)>,
    paragraph: &mut Option<(Vec<InlineSpan>, Range<usize>)>,
    quote: &mut Vec<InlineSpan>,
    quote_depth: usize,
    list_item: &mut Option<ListItemDraft>,
    table: &mut Option<TableDraft>,
    label: &str,
    style: InlineStyle,
) {
    let spans = if let Some(table) = table.as_mut() {
        &mut table.current_cell
    } else if let Some((_, spans, _)) = heading.as_mut() {
        spans
    } else if let Some(item) = list_item.as_mut() {
        &mut item.spans
    } else if let Some((paragraph, _)) = paragraph.as_mut() {
        paragraph
    } else if quote_depth > 0 {
        quote
    } else {
        return;
    };
    append_footnote_span(spans, label, style);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_preview_math(
    heading: &mut Option<(u8, Vec<InlineSpan>, Range<usize>)>,
    paragraph: &mut Option<(Vec<InlineSpan>, Range<usize>)>,
    quote: &mut Vec<InlineSpan>,
    quote_depth: usize,
    list_item: &mut Option<ListItemDraft>,
    image: &mut Option<ImageDraft>,
    code: &mut Option<(Option<String>, String, Range<usize>, bool)>,
    table: &mut Option<TableDraft>,
    math: MathSource,
    style: InlineStyle,
    link: Option<&str>,
) {
    if let Some(image) = image.as_mut() {
        image.alt.push_str(&math.authored);
        return;
    }
    if let Some((_, code, _, _)) = code.as_mut() {
        code.push_str(&math.authored);
        return;
    }
    if let Some(table) = table.as_mut() {
        table.current_cell.push(InlineSpan {
            hard_break: false,
            text: math.authored.clone(),
            style,
            link: link.map(str::to_string),
            math: Some(math),
            image: None,
            footnote: None,
        });
        return;
    }

    let spans = if let Some((_, spans, _)) = heading.as_mut() {
        spans
    } else if let Some(item) = list_item.as_mut() {
        &mut item.spans
    } else if let Some((paragraph, _)) = paragraph.as_mut() {
        paragraph
    } else if quote_depth > 0 {
        quote
    } else {
        return;
    };

    spans.push(InlineSpan {
        hard_break: false,
        text: math.authored.clone(),
        style,
        link: link.map(str::to_string),
        math: Some(math),
        image: None,
        footnote: None,
    });
}

/// Appends text to the span list, merging with the previous span when the
/// style and link target match.
fn append_leaf_span(
    spans: &mut Vec<InlineSpan>,
    text: &str,
    style: InlineStyle,
    link: Option<&str>,
) {
    if text == "\n" {
        spans.push(InlineSpan {
            hard_break: true,
            text: text.into(),
            style,
            link: link.map(str::to_string),
            math: None,
            image: None,
            footnote: None,
        });
    } else {
        append_span(spans, text, style, link);
    }
}

pub(crate) fn append_span(
    spans: &mut Vec<InlineSpan>,
    text: &str,
    style: InlineStyle,
    link: Option<&str>,
) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = spans.last_mut()
        && last.style == style
        && last.link.as_deref() == link
        && !last.hard_break
        && last.math.is_none()
        && last.image.is_none()
        && last.footnote.is_none()
    {
        last.text.push_str(text);
        return;
    }
    spans.push(InlineSpan {
        hard_break: false,
        text: text.to_string(),
        style,
        link: link.map(str::to_string),
        math: None,
        image: None,
        footnote: None,
    });
}

/// Footnote references keep their label so hover tooltips do not confuse
/// ordinary superscript (`^1^`) with `[^1]`.
pub(crate) fn append_footnote_span(spans: &mut Vec<InlineSpan>, label: &str, style: InlineStyle) {
    if label.is_empty() {
        return;
    }
    spans.push(InlineSpan {
        hard_break: false,
        text: label.to_string(),
        style,
        link: None,
        math: None,
        image: None,
        footnote: Some(label.to_string()),
    });
}

pub(crate) fn append_preview_image(
    heading: &mut Option<(u8, Vec<InlineSpan>, Range<usize>)>,
    paragraph: &mut Option<(Vec<InlineSpan>, Range<usize>)>,
    quote: &mut Vec<InlineSpan>,
    quote_depth: usize,
    list_item: &mut Option<ListItemDraft>,
    table: &mut Option<TableDraft>,
    image: ImageDraft,
    style: InlineStyle,
    link: Option<&str>,
) -> Result<(), ImageDraft> {
    let table_alt = table.is_some().then(|| clean_preview_text(&image.alt));
    let spans = if let Some(table) = table.as_mut() {
        &mut table.current_cell
    } else if let Some((_, spans, _)) = heading.as_mut() {
        spans
    } else if let Some(item) = list_item.as_mut() {
        &mut item.spans
    } else if let Some((paragraph, _)) = paragraph.as_mut() {
        paragraph
    } else if quote_depth > 0 {
        quote
    } else {
        return Err(image);
    };
    spans.push(InlineSpan {
        hard_break: false,
        text: table_alt.unwrap_or_default(),
        style,
        link: link.map(str::to_string),
        math: None,
        image: Some(InlineImage {
            alt: clean_preview_text(&image.alt),
            url: image.url,
            title: image.title,
            presentation: image.presentation,
            source_range: image.source_range,
            identity: image.identity,
        }),
        footnote: None,
    });
    Ok(())
}

/// Images that are the only content of a paragraph, so the paragraph can
/// still flush as block-level [`PreviewBlock::Image`] rows.
pub(crate) fn standalone_inline_images(rich: &RichText) -> Option<Vec<InlineImage>> {
    let mut images = Vec::new();
    for span in &rich.spans {
        if span.link.is_some() {
            return None;
        }
        if let Some(image) = &span.image {
            images.push(image.clone());
        } else if !span.text.trim().is_empty() {
            return None;
        }
    }
    (!images.is_empty()).then_some(images)
}

pub(crate) fn collect_rich_image_urls(rich: &RichText, out: &mut Vec<String>) {
    for span in &rich.spans {
        if let Some(image) = &span.image {
            out.push(image.url.clone());
        }
    }
}

/// Expands `:emoji:` shortcodes and bare autolinks inside one text fragment
/// while leaving `==`, `^`, and `~` intact for the line-level left-to-right
/// extended-delimiter pass in [`finish_rich_text`].
fn append_emoji_and_autolinks(
    spans: &mut Vec<InlineSpan>,
    text: &str,
    style: InlineStyle,
    link: Option<&str>,
) {
    let mut index = 0usize;
    let mut plain_start = 0usize;
    while index < text.len() {
        let rest = &text[index..];
        if let Some(after_guard) = rest.strip_prefix(ESCAPED_EXT_GUARD) {
            index += ESCAPED_EXT_GUARD.len_utf8();
            if let Some(ch) = after_guard.chars().next() {
                index += ch.len_utf8();
            }
            continue;
        }
        if let Some(stripped) = rest.strip_prefix(':')
            && let Some(end) = stripped.find(':')
        {
            let shortcode = &stripped[..end];
            if let Some(emoji) = crate::emoji::emoji_for_shortcode(shortcode) {
                if plain_start < index {
                    append_span(spans, &text[plain_start..index], style, link);
                }
                append_span(spans, emoji, style, link);
                index += end + 2;
                plain_start = index;
                continue;
            }
        }
        if let Some((url, consumed)) = consume_autolink(rest) {
            if plain_start < index {
                append_span(spans, &text[plain_start..index], style, link);
            }
            let href = if url.starts_with("www.") {
                format!("https://{url}")
            } else {
                url.to_string()
            };
            append_span(spans, url, style, link.or(Some(&href)));
            index += consumed;
            plain_start = index;
            continue;
        }
        let ch = rest.chars().next().expect("non-empty rest");
        index += ch.len_utf8();
    }
    if plain_start < text.len() {
        append_span(spans, &text[plain_start..], style, link);
    }
}

/// Normalizes structural whitespace, resolves extended inline delimiters
/// (`==highlight==`, `^sup^`, `~sub~`) left-to-right across each line, and
/// merges equal-style spans while preserving every authored break.
pub(crate) fn finish_rich_text(spans: Vec<InlineSpan>) -> RichText {
    finish_rich_text_inner(spans, true)
}

/// Same normalization as [`finish_rich_text`] without Markdown extended-inline
/// delimiter parsing (for raw HTML blocks and HTML table cells).
fn finish_html_rich_text(spans: Vec<InlineSpan>) -> RichText {
    finish_rich_text_inner(spans, false)
}

fn finish_rich_text_inner(spans: Vec<InlineSpan>, parse_extended: bool) -> RichText {
    if !spans.iter().any(|span| span.hard_break) {
        return finish_soft_rich_text(spans, parse_extended);
    }
    let mut merged = Vec::new();
    let mut pending = Vec::new();
    for span in spans {
        if span.hard_break {
            merged.extend(
                finish_soft_rich_text(std::mem::take(&mut pending), parse_extended).into_spans(),
            );
            merged.push(span);
        } else {
            pending.push(span);
        }
    }
    merged.extend(finish_soft_rich_text(pending, parse_extended).into_spans());
    RichText::new(
        merged.iter().map(|span| span.text.as_str()).collect(),
        merged,
    )
}

fn finish_soft_rich_text(spans: Vec<InlineSpan>, parse_extended: bool) -> RichText {
    let mut lines: Vec<Vec<InlineSpan>> = vec![Vec::new()];
    for span in spans {
        if span.image.is_some() {
            lines.last_mut().expect("lines is non-empty").push(span);
            continue;
        }
        let mut first = true;
        for part in span.text.split('\n') {
            if !first {
                lines.push(Vec::new());
            }
            first = false;
            if !part.is_empty() {
                lines
                    .last_mut()
                    .expect("lines is non-empty")
                    .push(InlineSpan {
                        hard_break: false,
                        text: part.to_string(),
                        style: span.style,
                        link: span.link.clone(),
                        math: (!span.text.contains('\n') && part == span.text)
                            .then(|| span.math.clone())
                            .flatten(),
                        image: None,
                        footnote: span.footnote.clone(),
                    });
            }
        }
    }

    let mut merged: Vec<InlineSpan> = Vec::new();
    let mut emitted_line = false;
    for mut line in lines {
        while let Some(first) = line.first_mut() {
            let trimmed = first.text.trim_start_matches([' ', '\t', '\r']);
            if trimmed.is_empty() && first.image.is_none() {
                line.remove(0);
            } else {
                if trimmed.len() != first.text.len() && first.image.is_none() {
                    first.text = trimmed.to_string();
                }
                break;
            }
        }
        while let Some(last) = line.last_mut() {
            let trimmed = last.text.trim_end_matches([' ', '\t', '\r']);
            if trimmed.is_empty() && last.image.is_none() {
                line.pop();
            } else {
                if trimmed.len() != last.text.len() && last.image.is_none() {
                    last.text = trimmed.to_string();
                }
                break;
            }
        }
        if line.is_empty() {
            continue;
        }
        let mut line = if parse_extended {
            apply_extended_delimiters_line(line)
        } else {
            line
        };
        for span in &mut line {
            if span.text.contains(ESCAPED_EXT_GUARD) {
                span.text = span.text.replace(ESCAPED_EXT_GUARD, "");
            }
        }
        line.retain(|span| !span.text.is_empty() || span.image.is_some());
        if line.is_empty() {
            continue;
        }
        if emitted_line {
            append_span(&mut merged, "\n", InlineStyle::default(), None);
        }
        emitted_line = true;
        for span in line {
            if span.math.is_some() || span.image.is_some() || span.footnote.is_some() {
                merged.push(span);
            } else {
                append_span(&mut merged, &span.text, span.style, span.link.as_deref());
            }
        }
    }

    let text = merged.iter().map(|span| span.text.as_str()).collect();
    RichText::new(text, merged)
}

fn span_allows_extended_delimiter(span: &InlineSpan) -> bool {
    !span.style.code
        && !span.hard_break
        && span.math.is_none()
        && span.image.is_none()
        && span.footnote.is_none()
}

fn apply_extended_kind(style: &mut InlineStyle, kind: ExtendedInlineKind) {
    match kind {
        ExtendedInlineKind::Highlight => style.highlight = true,
        ExtendedInlineKind::Superscript => style.superscript = true,
        ExtendedInlineKind::Subscript => style.subscript = true,
    }
}

fn extended_delimiter_str(kind: ExtendedInlineKind) -> &'static str {
    match kind {
        ExtendedInlineKind::Highlight => "==",
        ExtendedInlineKind::Superscript => "^",
        ExtendedInlineKind::Subscript => "~",
    }
}

/// Internal marker protecting a backslash-escaped `=`, `^`, or `~` from
/// cross-span extended-inline pairing until `finish_soft_rich_text` strips it.
pub(crate) const ESCAPED_EXT_GUARD: char = '\u{0002}';

/// Scans `text` for candidate extended-inline delimiter positions (`==`, `^`,
/// or single `~` excluding `~~`), skipping characters preceded by
/// [`ESCAPED_EXT_GUARD`].
pub(crate) fn scan_extended_delimiter_candidates(
    text: &str,
) -> Vec<(usize, ExtendedInlineKind, &'static str)> {
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < text.len() {
        let rest = &text[index..];
        if let Some(after_guard) = rest.strip_prefix(ESCAPED_EXT_GUARD) {
            index += ESCAPED_EXT_GUARD.len_utf8();
            if let Some(escaped) = after_guard.chars().next() {
                index += escaped.len_utf8();
            }
            continue;
        }
        if rest.starts_with("~~") {
            index += 2;
            continue;
        }
        if rest.starts_with("==") {
            out.push((index, ExtendedInlineKind::Highlight, "=="));
            index += 2;
            continue;
        }
        if rest.starts_with('^') {
            out.push((index, ExtendedInlineKind::Superscript, "^"));
            index += 1;
            continue;
        }
        if rest.starts_with('~') {
            out.push((index, ExtendedInlineKind::Subscript, "~"));
            index += 1;
            continue;
        }
        let ch = rest.chars().next().expect("non-empty rest");
        index += ch.len_utf8();
    }
    out
}

/// Finds the first matching closing delimiter for `kind` in `text`, skipping
/// `~~` when searching for single `~` and skipping characters preceded by
/// [`ESCAPED_EXT_GUARD`].
pub(crate) fn find_extended_closing_delimiter(
    text: &str,
    kind: ExtendedInlineKind,
) -> Option<usize> {
    let delim = extended_delimiter_str(kind);
    let mut index = 0usize;
    while index < text.len() {
        let rest = &text[index..];
        if let Some(after_guard) = rest.strip_prefix(ESCAPED_EXT_GUARD) {
            index += ESCAPED_EXT_GUARD.len_utf8();
            if let Some(escaped) = after_guard.chars().next() {
                index += escaped.len_utf8();
            }
            continue;
        }
        if kind == ExtendedInlineKind::Subscript && rest.starts_with("~~") {
            index += 2;
            continue;
        }
        if rest.starts_with(delim) {
            return Some(index);
        }
        let ch = rest.chars().next().expect("non-empty rest");
        index += ch.len_utf8();
    }
    None
}

/// Resolves extended inline delimiters (`==highlight==`, `^sup^`, `~sub~`)
/// left-to-right across a single line's spans, handling both same-span pairs
/// (`==marked==`, `**==bold marked==**`, `==a ^2^==`) and cross-span pairs
/// wrapping standard Markdown syntax (`==**bold**==`, `==\`code\`==`, `H~**2**~O`).
fn apply_extended_delimiters_line(mut line: Vec<InlineSpan>) -> Vec<InlineSpan> {
    let mut i = 0usize;
    while i < line.len() {
        if !span_allows_extended_delimiter(&line[i]) {
            i += 1;
            continue;
        }
        let candidates = scan_extended_delimiter_candidates(&line[i].text);
        let mut matched = None;
        'cand: for (open_offset, kind, delim) in candidates {
            let after_open = open_offset + delim.len();
            // 1. Check for a closing delimiter later inside the same span.
            if let Some(rel_close) =
                find_extended_closing_delimiter(&line[i].text[after_open..], kind)
            {
                let close_offset = after_open + rel_close;
                let inner = &line[i].text[after_open..close_offset];
                let valid = match kind {
                    ExtendedInlineKind::Highlight => !inner.trim().is_empty(),
                    ExtendedInlineKind::Superscript | ExtendedInlineKind::Subscript => {
                        is_valid_short_inline_extent(inner)
                    }
                };
                if valid {
                    matched = Some((open_offset, i, close_offset, kind, delim.len()));
                    break 'cand;
                }
            }
            // 2. Otherwise search subsequent spans on the same line.
            for j in (i + 1)..line.len() {
                if !span_allows_extended_delimiter(&line[j]) {
                    continue;
                }
                let Some(close_offset) = find_extended_closing_delimiter(&line[j].text, kind)
                else {
                    continue;
                };
                let mut inner = String::new();
                inner.push_str(&line[i].text[after_open..]);
                for mid in &line[(i + 1)..j] {
                    inner.push_str(&mid.text);
                }
                inner.push_str(&line[j].text[..close_offset]);
                let valid = match kind {
                    ExtendedInlineKind::Highlight => !inner.trim().is_empty(),
                    ExtendedInlineKind::Superscript | ExtendedInlineKind::Subscript => {
                        is_valid_short_inline_extent(&inner)
                    }
                };
                if valid {
                    matched = Some((open_offset, j, close_offset, kind, delim.len()));
                    break 'cand;
                }
            }
        }
        let Some((open_offset, j, close_offset, kind, delim_len)) = matched else {
            i += 1;
            continue;
        };

        let mut next = Vec::with_capacity(line.len() + 2);
        next.extend(line[..i].iter().cloned());

        let resume_index;
        if j == i {
            let span = &line[i];
            let prefix = &span.text[..open_offset];
            let inner = &span.text[open_offset + delim_len..close_offset];
            let suffix = &span.text[close_offset + delim_len..];
            if !prefix.is_empty() {
                next.push(InlineSpan {
                    text: prefix.to_string(),
                    ..span.clone()
                });
            }
            resume_index = next.len();
            if !inner.is_empty() {
                let mut styled = span.clone();
                styled.text = inner.to_string();
                apply_extended_kind(&mut styled.style, kind);
                next.push(styled);
            }
            if !suffix.is_empty() {
                next.push(InlineSpan {
                    text: suffix.to_string(),
                    ..span.clone()
                });
            }
        } else {
            let open_span = &line[i];
            let open_prefix = &open_span.text[..open_offset];
            let open_inner = &open_span.text[open_offset + delim_len..];
            if !open_prefix.is_empty() {
                next.push(InlineSpan {
                    text: open_prefix.to_string(),
                    ..open_span.clone()
                });
            }
            resume_index = next.len();
            if !open_inner.is_empty() {
                let mut styled = open_span.clone();
                styled.text = open_inner.to_string();
                apply_extended_kind(&mut styled.style, kind);
                next.push(styled);
            }

            for mid in &line[(i + 1)..j] {
                let mut styled = mid.clone();
                apply_extended_kind(&mut styled.style, kind);
                next.push(styled);
            }

            let close_span = &line[j];
            let close_inner = &close_span.text[..close_offset];
            let close_suffix = &close_span.text[close_offset + delim_len..];
            if !close_inner.is_empty() {
                let mut styled = close_span.clone();
                styled.text = close_inner.to_string();
                apply_extended_kind(&mut styled.style, kind);
                next.push(styled);
            }
            if !close_suffix.is_empty() {
                next.push(InlineSpan {
                    text: close_suffix.to_string(),
                    ..close_span.clone()
                });
            }
        }

        next.extend(line[(j + 1)..].iter().cloned());
        line = next;
        i = resume_index;
    }
    line
}

/// Parses a titled alert marker line (`[!NOTE] Title`): one of the five GFM
/// kinds (ASCII case-insensitive), `]`, at least one space or tab, then
/// non-empty title text. Untitled markers are pulldown-cmark's to recognize.
pub(crate) fn titled_alert_marker(line: &str) -> Option<crate::AlertKind> {
    let rest = line.strip_prefix("[!")?;
    let close = rest.find(']')?;
    let kind = match rest[..close].to_ascii_lowercase().as_str() {
        "note" => crate::AlertKind::Note,
        "tip" => crate::AlertKind::Tip,
        "important" => crate::AlertKind::Important,
        "warning" => crate::AlertKind::Warning,
        "caution" => crate::AlertKind::Caution,
        _ => return None,
    };
    let after = &rest[close + 1..];
    let title = after.trim_start_matches([' ', '\t']);
    (title.len() < after.len() && !title.trim().is_empty()).then_some(kind)
}

/// Turns an untyped quote whose first paragraph starts with a titled alert
/// marker line into a titled alert: returns the kind and the title (the
/// rendered first line after the marker), and removes that line from the
/// first child, advancing its source range to the next line's content. A
/// paragraph holding only the marker line is dropped.
pub(crate) fn split_titled_alert(
    text: &str,
    children: &mut Vec<PreviewBlock>,
) -> Option<(crate::AlertKind, String)> {
    let Some(PreviewBlock::Paragraph {
        text: rich,
        source_range,
        list_depth,
    }) = children.first()
    else {
        return None;
    };
    let authored = text.get(source_range.clone())?;
    let authored_line = authored
        .split('\n')
        .next()
        .unwrap_or("")
        .trim_end_matches('\r');
    let kind = titled_alert_marker(authored_line)?;
    let rendered_line = rich.text.split('\n').next().unwrap_or("");
    let title = rendered_line
        .find(']')
        .map(|close| rendered_line[close + 1..].trim().to_string())
        .filter(|title| !title.is_empty())?;

    let Some(newline) = authored.find('\n') else {
        children.remove(0);
        return Some((kind, title));
    };
    // Drop every span up to and including the first rendered line break.
    let mut remaining = Vec::new();
    let mut cut = false;
    for span in &rich.spans {
        if cut {
            remaining.push(span.clone());
            continue;
        }
        if span.image.is_some() {
            continue;
        }
        if let Some(index) = span.text.find('\n') {
            cut = true;
            let rest = &span.text[index + 1..];
            if !rest.is_empty() {
                remaining.push(InlineSpan {
                    text: rest.to_string(),
                    ..span.clone()
                });
            }
        }
    }
    let body = finish_rich_text(remaining);
    // The body starts at the next line's content: skip its quote markers.
    let line_start = source_range.start + newline + 1;
    let bytes = text.as_bytes();
    let mut body_start = line_start;
    while body_start < source_range.end && matches!(bytes[body_start], b' ' | b'\t') {
        body_start += 1;
    }
    while body_start < source_range.end && bytes[body_start] == b'>' {
        body_start += 1;
        if body_start < source_range.end && matches!(bytes[body_start], b' ' | b'\t') {
            body_start += 1;
        }
    }
    let body_range = body_start..source_range.end;
    if body.is_empty() || body_range.is_empty() {
        children.remove(0);
    } else {
        children[0] = PreviewBlock::Paragraph {
            text: body,
            source_range: body_range,
            list_depth: *list_depth,
        };
    }
    Some((kind, title))
}

/// Appends one definition paragraph's spans to the definition's flattened
/// text, separating paragraphs with a line break.
pub(crate) fn append_definition_spans(target: &mut Vec<InlineSpan>, spans: Vec<InlineSpan>) {
    if spans.is_empty() {
        return;
    }
    if !target.is_empty() {
        append_span(target, "\n", InlineStyle::default(), None);
    }
    target.extend(spans);
}

pub(crate) fn push_nonempty_block(blocks: &mut Vec<PreviewBlock>, block: PreviewBlock) {
    match &block {
        PreviewBlock::Paragraph { text, .. } => {
            if !text.is_empty() || text.spans.iter().any(|span| span.image.is_some()) {
                blocks.push(block);
            }
        }
        PreviewBlock::Heading { .. } => {
            // Empty ATX headings (`##`, `###     `) are valid CommonMark and
            // must stay in the block stream so Visual Edit / Read can reserve
            // heading-row height instead of treating the marker as a gap.
            blocks.push(block);
        }
        PreviewBlock::BlockQuote {
            children, alert, ..
        } => {
            // An alert quote with no body still owns its marker line, so it
            // must survive into the block model for visual rendering.
            if !children.is_empty() || alert.is_some() {
                blocks.push(block);
            }
        }
        PreviewBlock::Image { url, .. } => {
            if !url.is_empty() {
                blocks.push(block);
            }
        }
        _ => blocks.push(block),
    }
}

pub(crate) fn clean_preview_text(text: &str) -> String {
    let text = text
        .lines()
        .map(|line| line.trim_matches([' ', '\t', '\r']))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    render_extended_inline_plain(&text)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ExtendedInlineSegment {
    Text(String),
    Highlight(Vec<ExtendedInlineSegment>),
    Superscript(Vec<ExtendedInlineSegment>),
    Subscript(Vec<ExtendedInlineSegment>),
    Emoji(&'static str),
    AutoLink(String),
}

/// Delimited extended syntax shared by Preview and the source-ranged Visual
/// Edit model. Ranges returned by [`extended_inline_matches`] are relative to
/// the input slice and always land on UTF-8 boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExtendedInlineKind {
    Highlight,
    Superscript,
    Subscript,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExtendedInlineMatch {
    pub kind: ExtendedInlineKind,
    pub source_range: Range<usize>,
    pub content_range: Range<usize>,
}

/// Finds every valid delimited extended-inline construct, including constructs
/// nested inside another construct. The grammar is intentionally the same one
/// used by Preview's recursive segment parser below.
pub(crate) fn extended_inline_matches(text: &str) -> Vec<ExtendedInlineMatch> {
    fn collect(text: &str, base: usize, matches: &mut Vec<ExtendedInlineMatch>) {
        let mut index = 0usize;
        while index < text.len() {
            let rest = &text[index..];
            if rest.starts_with("~~") {
                index += 2;
                continue;
            }
            if !is_backslash_escaped(text, index)
                && let Some(found) = consume_extended_inline_delimiter(rest)
            {
                let inner = &rest[found.content_range.clone()];
                let content_start = base + index + found.content_range.start;
                matches.push(ExtendedInlineMatch {
                    kind: found.kind,
                    source_range: base + index + found.source_range.start
                        ..base + index + found.source_range.end,
                    content_range: content_start..base + index + found.content_range.end,
                });
                collect(inner, content_start, matches);
                index += found.source_range.end;
                continue;
            }

            index += rest
                .chars()
                .next()
                .expect("non-empty extended-inline remainder")
                .len_utf8();
        }
    }

    let mut matches = Vec::new();
    collect(text, 0, &mut matches);
    matches
}

pub(crate) fn render_extended_inline_plain(text: &str) -> String {
    let mut output = String::new();
    for segment in parse_extended_inline_segments(text) {
        match segment {
            ExtendedInlineSegment::Text(text) | ExtendedInlineSegment::AutoLink(text) => {
                output.push_str(&text);
            }
            ExtendedInlineSegment::Highlight(children)
            | ExtendedInlineSegment::Superscript(children)
            | ExtendedInlineSegment::Subscript(children) => {
                output.push_str(&render_extended_segments_plain(&children));
            }
            ExtendedInlineSegment::Emoji(emoji) => output.push_str(emoji),
        }
    }
    output
}

fn render_extended_segments_plain(segments: &[ExtendedInlineSegment]) -> String {
    let mut output = String::new();
    for segment in segments {
        match segment {
            ExtendedInlineSegment::Text(text) | ExtendedInlineSegment::AutoLink(text) => {
                output.push_str(text);
            }
            ExtendedInlineSegment::Highlight(children)
            | ExtendedInlineSegment::Superscript(children)
            | ExtendedInlineSegment::Subscript(children) => {
                output.push_str(&render_extended_segments_plain(children));
            }
            ExtendedInlineSegment::Emoji(emoji) => output.push_str(emoji),
        }
    }
    output
}

pub(crate) fn render_extended_html_text_nodes(html: &str) -> String {
    let mut output = String::new();
    let mut index = 0usize;
    let mut raw_text_depth = 0usize;
    let mut anchor_depth = 0usize;
    // pulldown's math containers hold raw LaTeX; extended inline syntax
    // (superscript & co.) must not rewrite formula payloads.
    let mut math_depth = 0usize;

    while index < html.len() {
        if html[index..].starts_with('<') {
            let tag_end = html[index..]
                .find('>')
                .map_or(html.len(), |relative| index + relative + 1);
            let tag = &html[index..tag_end];
            if let Some((name, closing)) = html_tag_name(tag) {
                if name == "a" {
                    if closing {
                        anchor_depth = anchor_depth.saturating_sub(1);
                    } else if !tag.ends_with("/>") {
                        anchor_depth += 1;
                    }
                }
                if matches!(name.as_str(), "code" | "pre" | "script" | "style") {
                    if closing {
                        raw_text_depth = raw_text_depth.saturating_sub(1);
                    } else if !tag.ends_with("/>") {
                        raw_text_depth += 1;
                    }
                }
                if matches!(name.as_str(), "span" | "div") {
                    if closing {
                        math_depth = math_depth.saturating_sub(1);
                    } else if !tag.ends_with("/>") && (math_depth > 0 || is_math_container_tag(tag))
                    {
                        math_depth += 1;
                    }
                }
            }
            output.push_str(tag);
            index = tag_end;
            continue;
        }

        let next_tag = html[index..]
            .find('<')
            .map_or(html.len(), |relative| index + relative);
        let text = &html[index..next_tag];
        if raw_text_depth == 0 && math_depth == 0 {
            render_extended_segments_html(
                &parse_extended_inline_segments(text),
                &mut output,
                anchor_depth == 0,
            );
        } else {
            output.push_str(text);
        }
        index = next_tag;
    }

    output
}

pub fn html_preview_plain_text(html: &str) -> String {
    html_preview_parts(html)
        .into_iter()
        .filter_map(|part| match part {
            HtmlPreviewPart::Text { text, .. } if !text.is_empty() => Some(text.text.clone()),
            HtmlPreviewPart::Image { alt, url, .. } => {
                if alt.is_empty() {
                    Some(url)
                } else {
                    Some(alt)
                }
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Recognizes exactly one complete, non-closing raw-HTML `<img …>` tag with a
/// non-empty `src` attribute — the narrow exact form the Visual Edit inline
/// projection can map byte-for-byte. `source` must be a single tag slice (no
/// surrounding content, no second tag, no inner angle brackets), so anything
/// else — other tags, partial tags, comments, missing `src` — returns `None`
/// and callers keep their conservative fallback.
pub(crate) fn parse_inline_html_image(source: &str) -> Option<VisualHtmlImage> {
    let trimmed = source.trim();
    let inner = trimmed.strip_prefix('<')?.strip_suffix('>')?;
    if inner.trim().is_empty() || inner.contains('<') || inner.contains('>') {
        return None;
    }
    let tag = ParsedHtmlTag::parse(trimmed)?;
    if tag.closing || tag.name != "img" {
        return None;
    }
    let url = tag.attr("src").filter(|url| !url.is_empty())?;
    let identity = ImageSourceIdentity::for_url(&url);
    Some(VisualHtmlImage {
        alt: tag.attr("alt").unwrap_or_default(),
        url,
        title: tag.attr("title").filter(|title| !title.is_empty()),
        width: tag.attr("width").as_deref().and_then(parse_html_img_length),
        height: tag
            .attr("height")
            .as_deref()
            .and_then(parse_html_img_length),
        identity,
    })
}

pub(crate) fn parse_html_img_length(value: &str) -> Option<HtmlImgLength> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(percent) = trimmed.strip_suffix('%') {
        let n: u16 = percent.trim().parse().ok()?;
        return Some(HtmlImgLength::Percent(n));
    }
    let px = trimmed
        .strip_suffix("px")
        .or_else(|| trimmed.strip_suffix("PX"))
        .unwrap_or(trimmed)
        .trim();
    let n: u32 = px.parse().ok()?;
    (n > 0).then_some(HtmlImgLength::Px(n))
}

pub fn resolve_html_img_display_size(
    width: Option<HtmlImgLength>,
    height: Option<HtmlImgLength>,
    intrinsic_w: f32,
    intrinsic_h: f32,
) -> Option<(f32, f32)> {
    if width.is_none() && height.is_none() {
        return None;
    }
    let resolve = |len: HtmlImgLength, intrinsic: f32| match len {
        HtmlImgLength::Px(px) => px as f32,
        HtmlImgLength::Percent(percent) => intrinsic * f32::from(percent) / 100.0,
    };
    match (width, height) {
        (Some(width), Some(height)) => {
            Some((resolve(width, intrinsic_w), resolve(height, intrinsic_h)))
        }
        (Some(width), None) => {
            let width = resolve(width, intrinsic_w);
            let height = if intrinsic_w > 0.0 {
                width * intrinsic_h / intrinsic_w
            } else {
                intrinsic_h
            };
            Some((width, height))
        }
        (None, Some(height)) => {
            let height = resolve(height, intrinsic_h);
            let width = if intrinsic_h > 0.0 {
                height * intrinsic_w / intrinsic_h
            } else {
                intrinsic_w
            };
            Some((width, height))
        }
        (None, None) => None,
    }
}

/// One style flag the supported inline-HTML subset can contribute to the
/// Visual Edit inline projection. Each kind maps to exactly one `InlineStyle`
/// flag; the mapping itself lives in the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InlineHtmlStyleKind {
    Emphasis,
    Strong,
    Strikethrough,
    Code,
    Highlight,
    Subscript,
    Superscript,
    Underline,
    Plain,
}

/// Semantic contribution of one exact inline element. Source ranges belong
/// to callers; this descriptor is shared by reading, cells and Visual Edit.
#[derive(Debug, Clone)]
pub(crate) struct HtmlInlineElement {
    pub name: String,
    pub closing: bool,
    pub kind: InlineHtmlStyleKind,
    pub style: InlineStyle,
    pub href: Option<String>,
}

pub(crate) fn compose_inline_style(mut base: InlineStyle, added: InlineStyle) -> InlineStyle {
    base.bold |= added.bold;
    base.italic |= added.italic;
    base.strikethrough |= added.strikethrough;
    base.underline |= added.underline;
    base.code |= added.code;
    base.highlight |= added.highlight;
    if added.superscript || added.subscript {
        base.superscript = added.superscript;
        base.subscript = added.subscript;
    }
    base.color = added.color.or(base.color);
    base
}

#[derive(Default)]
pub(crate) struct HtmlInlineState {
    frames: Vec<HtmlInlineElement>,
}

impl HtmlInlineState {
    pub fn handle(&mut self, source: &str) -> bool {
        let Some(element) = parse_html_inline_element(source) else {
            return false;
        };
        if element.closing {
            if let Some(index) = self
                .frames
                .iter()
                .rposition(|frame| frame.name == element.name)
            {
                self.frames.truncate(index);
            } else {
                return false;
            }
        } else {
            self.frames.push(element);
        }
        true
    }

    pub fn style(&self, base: InlineStyle) -> InlineStyle {
        self.frames.iter().fold(base, |style, frame| {
            compose_inline_style(style, frame.style)
        })
    }

    pub fn link(&self) -> Option<&str> {
        self.frames
            .iter()
            .rev()
            .find_map(|frame| frame.href.as_deref())
    }

    pub fn clear(&mut self) {
        self.frames.clear();
    }
}

pub(crate) fn parse_html_inline_element(source: &str) -> Option<HtmlInlineElement> {
    let trimmed = source.trim();
    // ParsedHtmlTag is deliberately tolerant for block HTML; an inline
    // descriptor must own exactly one complete tag, including quoted `>`.
    if !trimmed.starts_with('<') || find_html_tag_end(trimmed, 0)? != trimmed.len() {
        return None;
    }
    let tag = ParsedHtmlTag::parse(trimmed)?;
    if tag.self_closing {
        return None;
    }
    let mut style = InlineStyle::default();
    let kind = match tag.name.as_str() {
        "em" | "i" => {
            style.italic = true;
            InlineHtmlStyleKind::Emphasis
        }
        "strong" | "b" => {
            style.bold = true;
            InlineHtmlStyleKind::Strong
        }
        "s" | "del" | "strike" => {
            style.strikethrough = true;
            InlineHtmlStyleKind::Strikethrough
        }
        "code" | "kbd" | "samp" => {
            style.code = true;
            InlineHtmlStyleKind::Code
        }
        "mark" => {
            style.highlight = true;
            InlineHtmlStyleKind::Highlight
        }
        "sub" => {
            style.subscript = true;
            InlineHtmlStyleKind::Subscript
        }
        "sup" => {
            style.superscript = true;
            InlineHtmlStyleKind::Superscript
        }
        "u" | "ins" => {
            style.underline = true;
            InlineHtmlStyleKind::Underline
        }
        "span" | "font" | "a" => InlineHtmlStyleKind::Plain,
        _ => return None,
    };
    for (name, value) in &tag.attrs {
        match name.as_str() {
            "class" | "id" | "clear" | "title" | "lang" => {}
            "href" | "target" | "rel" if tag.name == "a" => {}
            "color" if tag.name == "font" => {
                style.color = Some(parse_css_color(value)?);
            }
            "style" => {
                for declaration in value.split(';').filter(|decl| !decl.trim().is_empty()) {
                    let (property, value) = declaration.split_once(':')?;
                    let value = value.trim();
                    let lower_value = value.to_ascii_lowercase();
                    if lower_value.contains("url(")
                        || lower_value.contains("var(")
                        || lower_value.contains("expression")
                    {
                        return None;
                    }
                    match property.trim().to_ascii_lowercase().as_str() {
                        "color" => style.color = Some(parse_css_color(value)?),
                        "background-color" | "background" => {
                            let _ = parse_css_color(value)?;
                            style.highlight = true;
                        }
                        "font-weight" => match lower_value.as_str() {
                            "bold" | "bolder" => style.bold = true,
                            "normal" | "lighter" => {}
                            _ => match lower_value.parse::<u16>() {
                                Ok(600..=900) => style.bold = true,
                                Ok(100..=599) => {}
                                _ => return None,
                            },
                        },
                        "font-style" => match lower_value.as_str() {
                            "italic" | "oblique" => style.italic = true,
                            "normal" => {}
                            _ => return None,
                        },
                        "text-decoration" | "text-decoration-line" => {
                            for token in value.split_whitespace() {
                                match token.to_ascii_lowercase().as_str() {
                                    "underline" => style.underline = true,
                                    "line-through" => style.strikethrough = true,
                                    "none" => {}
                                    _ => return None,
                                }
                            }
                        }
                        // Harmless typography declarations may co-occur with
                        // supported inline formatting (e.g. `font-weight:bold;
                        // font-size:18px`) without discarding the formatting.
                        "font-size" | "font-family" | "line-height" | "letter-spacing"
                        | "white-space" => {}
                        _ => return None,
                    }
                }
            }
            _ if name.starts_with("data-") || name.starts_with("aria-") => {}
            _ => return None,
        }
    }
    Some(HtmlInlineElement {
        href: (tag.name == "a" && !tag.closing)
            .then(|| tag.attr("href"))
            .flatten(),
        name: tag.name,
        closing: tag.closing,
        kind,
        style,
    })
}

/// Recognized form of one supported inline-HTML tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InlineHtmlStyleTag {
    Open { kind: InlineHtmlStyleKind },
    Close { kind: InlineHtmlStyleKind },
    LineBreak,
}

/// Recognizes supported inline element pairs and the void line-break forms.
/// Inline elements share the style/link classifier; breaks accept inert metadata.
/// Unknown attributes, self-closing pairs and closing `</br>` stay conservative.
pub(crate) fn parse_inline_html_style_tag(source: &str) -> Option<InlineHtmlStyleTag> {
    if let Some(element) = parse_html_inline_element(source) {
        return Some(if element.closing {
            InlineHtmlStyleTag::Close { kind: element.kind }
        } else {
            InlineHtmlStyleTag::Open { kind: element.kind }
        });
    }
    let trimmed = source.trim();
    if !trimmed.starts_with('<') || find_html_tag_end(trimmed, 0)? != trimmed.len() {
        return None;
    }
    let tag = ParsedHtmlTag::parse(trimmed)?;
    if !tag.attrs.iter().all(|(name, _)| {
        matches!(name.as_str(), "class" | "id" | "clear" | "title" | "lang")
            || name.starts_with("data-")
            || name.starts_with("aria-")
    }) {
        return None;
    }
    (tag.name == "br" && !tag.closing).then_some(InlineHtmlStyleTag::LineBreak)
}

/// Style aliases (such as `em` and `i`) are not interchangeable end tags.
pub(crate) fn inline_html_tag_names_match(open: &str, close: &str) -> bool {
    matches!(
        (ParsedHtmlTag::parse(open.trim()), ParsedHtmlTag::parse(close.trim())),
        (Some(open), Some(close)) if !open.closing && close.closing && open.name == close.name
    )
}

/// Image sources in document order (standalone `<img>`, table-cell images,
/// and inline images inside HTML text). Computed once per Html preview block.
pub fn html_image_descriptors(html: &str) -> Vec<HtmlImageDescriptor> {
    crate::work_counters::count(WorkCounter::HtmlDescriptorPasses, 1);
    let mut out = Vec::new();
    collect_html_image_descriptors_from_parts(&html_preview_parts(html), &mut out);
    out
}

fn collect_html_image_descriptors_from_parts(
    parts: &[HtmlPreviewPart],
    out: &mut Vec<HtmlImageDescriptor>,
) {
    for part in parts {
        match part {
            HtmlPreviewPart::Image { url, .. } => out.push(HtmlImageDescriptor::from_url(url)),
            HtmlPreviewPart::Text { text, .. } => {
                for span in &text.spans {
                    if let Some(image) = &span.image {
                        out.push(HtmlImageDescriptor::from_url(&image.url));
                    }
                }
            }
            HtmlPreviewPart::Table { grid } => {
                for row in &grid.rows {
                    for cell in row {
                        if let Some(image) = &cell.image {
                            out.push(HtmlImageDescriptor::from_url(&image.url));
                        }
                        for span in &cell.content.spans {
                            if let Some(image) = &span.image {
                                out.push(HtmlImageDescriptor::from_url(&image.url));
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn html_preview_parts(html: &str) -> Vec<HtmlPreviewPart> {
    HtmlPreview::parse(html).parts
}

/// The source editor distinguishes an empty bookmark from deliberately hidden
/// content. Only the former can safely use its source as a compact marker.
pub struct HtmlPreview {
    pub parts: Vec<HtmlPreviewPart>,
    pub has_raw_text: bool,
}

impl HtmlPreview {
    pub fn parse(html: &str) -> Self {
        let mut tokens = HtmlTokens::new(html);
        let mut parts = Vec::new();
        let mut builder = HtmlPreviewBuilder::new();
        while let Some(token) = tokens.next() {
            if let HtmlToken::Tag(tag) = token
                && starts_html_tag(tag, "table")
                && !tag.ends_with("/>")
            {
                // A grid ends the current run of styled text. Share the cursor
                // so neither discovery nor cell parsing sees raw-text bodies.
                parts.extend(builder.finish());
                builder = HtmlPreviewBuilder::new();
                let start = tokens.index - tag.len();
                let table = std::iter::once(token).chain(&mut tokens);
                if let Some(grid) = HtmlTableParser::new().parse(table) {
                    parts.push(HtmlPreviewPart::Table { grid });
                } else {
                    // Preserve the existing flat fallback for unsupported grids.
                    // Retry once, with table discovery disabled for the suffix.
                    let mut fallback = HtmlTokens::new(&html[start..]);
                    for token in &mut fallback {
                        builder.push(token);
                    }
                    tokens.has_raw_text |= fallback.has_raw_text;
                    break;
                }
            } else {
                builder.push(token);
            }
        }
        parts.extend(builder.finish());
        Self {
            parts,
            has_raw_text: tokens.has_raw_text,
        }
    }
}

#[derive(Clone, Copy)]
enum HtmlToken<'a> {
    Tag(&'a str),
    Text(&'a str),
}

/// Only this cursor advances through HTML. Consumers cannot overwrite the
/// position following a skipped script or style element.
struct HtmlTokens<'a> {
    html: &'a str,
    index: usize,
    has_raw_text: bool,
    // At the current offset, which initial quote states are known never to
    // reach an unquoted '>'? Slots are outside, single-quoted, double-quoted.
    failed: [bool; 3],
}

impl<'a> HtmlTokens<'a> {
    fn new(html: &'a str) -> Self {
        Self {
            html,
            index: 0,
            has_raw_text: false,
            failed: [false; 3],
        }
    }

    // A single quote swaps the outside/single states and leaves double alone
    // (and conversely for a double quote). These transitions are permutations:
    // each failed scan rules out one more state for the entire remaining input.
    // Thus at most three lookaheads can run to EOF, with no suffix allocation.
    fn advance_quote_states(&mut self, byte: u8) {
        match byte {
            b'\'' => self.failed.swap(0, 1),
            b'"' => self.failed.swap(0, 2),
            _ => {}
        }
    }

    fn advance_tag(&mut self, end: usize) {
        if self.failed != [false; 3] {
            for &byte in &self.html.as_bytes()[self.index..end] {
                self.advance_quote_states(byte);
            }
            crate::work_counters::count(WorkCounter::HtmlScanBytes, (end - self.index) as u64);
        }
        self.index = end;
    }
}

impl<'a> Iterator for HtmlTokens<'a> {
    type Item = HtmlToken<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let bytes = self.html.as_bytes();
        while self.index < bytes.len() {
            let start = self.index;
            if bytes[start] == b'<' && !self.failed[0] {
                if let Some(end) = find_html_tag_end(self.html, start) {
                    let tag = &self.html[start..end];
                    if let Some(name) = raw_text_name(tag)
                        && !tag.ends_with("/>")
                    {
                        self.has_raw_text = true;
                        let close =
                            find_html_closing_tag(self.html, end, name).unwrap_or(bytes.len());
                        self.advance_tag(close);
                        continue;
                    }
                    self.advance_tag(end);
                    return Some(HtmlToken::Tag(tag));
                }
                self.failed[0] = true;
            }

            // A failed candidate is literal. Keep going until another '<'
            // can possibly start a tag, including inside an unmatched quote.
            while self.index < bytes.len() {
                let byte = bytes[self.index];
                if byte == b'<' && !self.failed[0] {
                    break;
                }
                self.advance_quote_states(byte);
                self.index += 1;
            }
            crate::work_counters::count(WorkCounter::HtmlScanBytes, (self.index - start) as u64);
            return Some(HtmlToken::Text(&self.html[start..self.index]));
        }
        None
    }
}

/// The caller has located '<'. The rest may be a complete tag or the
/// beginning of a multi-line tag in one Markdown HTML event.
fn starts_html_tag(tag: &str, name: &str) -> bool {
    let bytes = tag.as_bytes();
    bytes
        .get(1..=name.len())
        .is_some_and(|s| s.eq_ignore_ascii_case(name.as_bytes()))
        && bytes
            .get(1 + name.len())
            .is_some_and(|&b| b == b'>' || b.is_ascii_whitespace())
}

fn raw_text_name(tag: &str) -> Option<&'static str> {
    ["script", "style"]
        .into_iter()
        .find(|name| starts_html_tag(tag, name))
}

pub(crate) fn may_open_html_raw_text(fragment: &str) -> bool {
    fragment
        .match_indices('<')
        .any(|(at, _)| raw_text_name(&fragment[at..]).is_some())
}

/// Byte offset of the first ASCII-case-insensitive match of `needle`.
///
/// Equivalent to `haystack.to_ascii_lowercase().find(needle)` over the same
/// bytes, without copying the haystack. The scan steps used to allocate a
/// lowercased copy of the whole remaining fragment, so one block holding N
/// tables paid N fragment copies. A match offset always lands on a UTF-8
/// character boundary because the needle is ASCII.
fn find_ascii_case_insensitive(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    let last = haystack.len() - needle.len();
    let mut index = 0;
    while index <= last {
        if haystack[index..index + needle.len()].eq_ignore_ascii_case(needle) {
            crate::work_counters::count(WorkCounter::HtmlScanBytes, (index + needle.len()) as u64);
            return Some(index);
        }
        index += 1;
    }
    crate::work_counters::count(WorkCounter::HtmlScanBytes, haystack.len() as u64);
    None
}

/// Resolves a raw HTML `<table>...</table>` into a grid honoring `rowspan` and
/// `colspan`. Returns `None` for non-table HTML or any structure that cannot be
/// turned into a grid, so callers fall back to the flattener instead of
/// panicking.
///
/// The grid uses browser-style placement: each `<td>`/`<th>` is dropped at the
/// next free column in its row, skipping cells still held open by a `rowspan`
/// from an earlier row. Spacer slots mark those held-open cells so the renderer
/// can reserve width without drawing content.
#[cfg(test)]
pub(crate) fn parse_html_table_grid(html: &str) -> Option<HtmlTableGrid> {
    HtmlTableParser::new().parse(HtmlTokens::new(html))
}

struct HtmlTableParser {
    /// Whether the parser is still inside a `<table>` element.
    in_table: bool,
    /// Whether we ever opened a `<table>` (stays true after it closes).
    saw_table: bool,
    /// Whether the current row is inside `<thead>` (forced header cells) —
    /// any explicit `<th>` is a header regardless of this flag.
    in_thead: bool,
    /// Per-column remaining rows held open by an active rowspan. Index = column.
    row_spans: Vec<usize>,
    current_row: Option<Vec<HtmlTableCell>>,
    /// Column total of `current_row`, tracked so placing a cell never re-sums
    /// the row it is appending to.
    current_row_columns: usize,
    current_row_is_header: bool,
    current_cell_spans: Vec<InlineSpan>,
    grid: HtmlTableGrid,
    failed: bool,
    /// Pending cell flags captured on `<td>`/`<th>` open, consumed on close.
    pending_is_header: bool,
    pending_colspan: usize,
    pending_rowspan: usize,
    /// True between a `<td>`/`<th>` opening tag and its close (or the next open).
    cell_open: bool,
    /// Inline style depths tracked while inside a cell.
    bold_depth: usize,
    italic_depth: usize,
    code_depth: usize,
    strike_depth: usize,
    /// Open `<a href>` destinations while inside a cell.
    links: Vec<String>,
    /// Last `<img>` captured in the current cell.
    pending_image: Option<HtmlTableCellImage>,
    inline: HtmlInlineState,
}

impl HtmlTableParser {
    fn new() -> Self {
        Self {
            inline: HtmlInlineState::default(),
            in_table: false,
            saw_table: false,
            in_thead: false,
            row_spans: Vec::new(),
            current_row: None,
            current_row_columns: 0,
            current_row_is_header: false,
            current_cell_spans: Vec::new(),
            grid: HtmlTableGrid::default(),
            failed: false,
            pending_is_header: false,
            pending_colspan: 1,
            pending_rowspan: 1,
            cell_open: false,
            bold_depth: 0,
            italic_depth: 0,
            code_depth: 0,
            strike_depth: 0,
            links: Vec::new(),
            pending_image: None,
        }
    }

    fn parse<'a>(mut self, tokens: impl Iterator<Item = HtmlToken<'a>>) -> Option<HtmlTableGrid> {
        for token in tokens {
            match token {
                HtmlToken::Tag(tag) => {
                    self.handle_tag(tag);
                    if self.failed {
                        return None;
                    }
                    if self.saw_table && !self.in_table {
                        break;
                    }
                }
                HtmlToken::Text(text) if self.cell_open => self.append_cell_text(text),
                HtmlToken::Text(_) => {}
            }
        }

        // Flush a trailing open row so unclosed tables still render their cells.
        self.flush_row();
        if !self.saw_table || self.grid.rows.is_empty() {
            return None;
        }
        Some(self.grid)
    }

    fn handle_tag(&mut self, tag: &str) {
        if self.cell_open && self.inline.handle(tag) {
            return;
        }
        let Some(parsed) = ParsedHtmlTag::parse(tag) else {
            return;
        };
        match parsed.name.as_str() {
            "table" => {
                if parsed.closing {
                    self.flush_row();
                    self.in_table = false;
                } else if !parsed.self_closing {
                    if self.in_table {
                        // Nested tables are out of scope; bail to the flattener.
                        self.failed = true;
                    } else {
                        self.in_table = true;
                        self.saw_table = true;
                    }
                }
            }
            "thead" => {
                if parsed.closing {
                    self.in_thead = false;
                } else if !parsed.self_closing {
                    self.in_thead = true;
                }
            }
            "tbody" | "tfoot" | "colgroup" | "caption" => {
                // Section containers: ignored; rows inside them still parse.
            }
            "tr" => {
                if parsed.closing || parsed.self_closing {
                    self.flush_row();
                } else {
                    // Unclosed previous `<tr>`: flush before starting the new row.
                    if self.current_row.is_some() {
                        self.flush_row();
                    }
                    self.begin_row();
                }
            }
            "td" | "th" => {
                let is_header = parsed.name == "th" || self.in_thead;
                if parsed.closing {
                    self.finish_cell();
                } else {
                    // Tolerate an unclosed previous cell: finish it first.
                    if self.cell_open {
                        self.finish_cell();
                    }
                    let colspan = parse_span_attr(parsed.attr("colspan"));
                    let rowspan = parse_span_attr(parsed.attr("rowspan"));
                    self.begin_cell(is_header, colspan, rowspan);
                    if parsed.self_closing {
                        self.finish_cell();
                    }
                }
            }
            "br" if self.cell_open && !parsed.closing => {
                let style = self.cell_style();
                append_leaf_span(
                    &mut self.current_cell_spans,
                    "\n",
                    style,
                    self.inline.link(),
                );
            }
            "strong" | "b" if self.cell_open => {
                self.adjust_depth(parsed.closing, |s| &mut s.bold_depth)
            }
            "em" | "i" if self.cell_open => {
                self.adjust_depth(parsed.closing, |s| &mut s.italic_depth)
            }
            "code" | "kbd" | "samp" if self.cell_open => {
                self.adjust_depth(parsed.closing, |s| &mut s.code_depth)
            }
            "s" | "del" | "strike" if self.cell_open => {
                self.adjust_depth(parsed.closing, |s| &mut s.strike_depth)
            }
            "a" if self.cell_open => {
                if parsed.closing {
                    self.links.pop();
                } else if let Some(href) = parsed.attr("href") {
                    self.links.push(href);
                }
            }
            "img" if self.cell_open && !parsed.closing => {
                if let Some(url) = parsed.attr("src") {
                    self.pending_image = Some(HtmlTableCellImage {
                        link: self.inline.link().map(str::to_string),
                        alt: parsed.attr("alt").unwrap_or_default(),
                        url,
                        title: parsed.attr("title").filter(|title| !title.is_empty()),
                        width: parsed
                            .attr("width")
                            .as_deref()
                            .and_then(parse_html_img_length),
                        height: parsed
                            .attr("height")
                            .as_deref()
                            .and_then(parse_html_img_length),
                        identity: ImageSourceIdentity::default(),
                    });
                }
            }
            _ => {}
        }
    }

    fn begin_row(&mut self) {
        self.current_row = Some(Vec::new());
        self.current_row_columns = 0;
        self.current_row_is_header = self.in_thead;
        if self.row_spans.is_empty() {
            self.row_spans.push(0);
        }
    }

    fn begin_cell(&mut self, is_header: bool, colspan: usize, rowspan: usize) {
        self.pending_is_header = is_header;
        self.pending_colspan = colspan;
        self.pending_rowspan = rowspan;
        self.current_cell_spans.clear();
        self.bold_depth = 0;
        self.italic_depth = 0;
        self.code_depth = 0;
        self.strike_depth = 0;
        self.links.clear();
        self.inline.clear();
        self.pending_image = None;
        self.cell_open = true;
    }

    fn finish_cell(&mut self) {
        if !self.cell_open {
            return;
        }
        self.cell_open = false;
        if self.current_row.is_none() {
            self.current_cell_spans.clear();
            return;
        }
        let colspan = self.pending_colspan.max(1);
        let rowspan = self.pending_rowspan.max(1);
        let is_header = self.pending_is_header;
        let content = finish_html_rich_text(std::mem::take(&mut self.current_cell_spans));
        let image = self.pending_image.take();
        self.place_cell(HtmlTableCell {
            content,
            image,
            colspan,
            rowspan,
            is_header,
            is_header_row: self.current_row_is_header,
            is_spacer: false,
        });
        self.pending_is_header = false;
        self.pending_colspan = 1;
        self.pending_rowspan = 1;
    }

    /// Places a cell at the next free column, skipping rowspan-held columns,
    /// and emits spacer slots for held-open columns. Decrement rowspan counters.
    fn place_cell(&mut self, mut cell: HtmlTableCell) {
        if cell.colspan == 0 {
            cell.colspan = 1;
        }
        if cell.rowspan == 0 {
            cell.rowspan = 1;
        }
        // Snapshot the columns already consumed in the current row and the
        // rowspan-held columns, so we never hold a borrow of self across pushes.
        let (col, spacers) = if self.current_row.is_some() {
            let used = self.current_row_columns;
            let mut advance = used;
            let mut to_add = Vec::new();
            while advance < self.row_spans.len() && self.row_spans[advance] > 0 {
                // Each held-open column gets a single-column spacer; runs of
                // consecutive held columns become multiple width-1 spacers,
                // which is visually equivalent for border alignment.
                to_add.push(advance);
                advance += 1;
            }
            (advance, to_add)
        } else {
            (0usize, Vec::new())
        };

        // Spans are clamped by `parse_span_attr`, so this cannot overflow in
        // practice; saturating keeps a future caller from panicking here.
        let end_col = col.saturating_add(cell.colspan);
        while self.row_spans.len() < end_col {
            self.row_spans.push(0);
        }
        if cell.rowspan > 1 {
            for c in col..end_col {
                self.row_spans[c] = self.row_spans[c].max(cell.rowspan);
            }
            self.grid.has_rowspan = true;
        }

        let is_header_row = self.current_row_is_header;
        let row = self
            .current_row
            .as_mut()
            .expect("row in progress when placing a cell");
        for _ in spacers {
            row.push(HtmlTableCell {
                content: RichText::default(),
                image: None,
                colspan: 1,
                rowspan: 0,
                is_header: false,
                is_header_row,
                is_spacer: true,
            });
        }
        row.push(cell);
        // The row's column total is `end_col`: it already summed `used` columns,
        // every skipped held column added one spacer column, and this cell adds
        // its own span. Tracking it keeps placement O(1) per cell instead of
        // re-summing the row for each cell in it.
        self.current_row_columns = end_col;
        if end_col > self.grid.columns {
            self.grid.columns = end_col;
        }
    }

    fn flush_row(&mut self) {
        // First, finish a pending open cell.
        if self.cell_open {
            self.finish_cell();
        }
        if let Some(mut row) = self.current_row.take() {
            // Top up trailing spacer slots for any remaining rowspan-held columns.
            let mut col = row.iter().map(|c| c.colspan).sum::<usize>();
            while col < self.row_spans.len() && self.row_spans[col] > 0 {
                row.push(HtmlTableCell {
                    content: RichText::default(),
                    image: None,
                    colspan: 1,
                    rowspan: 0,
                    is_header: false,
                    is_header_row: self.current_row_is_header,
                    is_spacer: true,
                });
                col += 1;
            }
            // Decrement rowspan counters for the row we just finished.
            for c in 0..self.row_spans.len() {
                if self.row_spans[c] > 0 {
                    self.row_spans[c] -= 1;
                }
            }
            if !row.is_empty() {
                let repeat_header = self.current_row_is_header
                    || (self.grid.rows.is_empty()
                        && row.iter().all(|cell| cell.is_spacer || cell.is_header));
                for cell in &mut row {
                    cell.is_header_row = repeat_header;
                }
                let row_columns = row.iter().map(|c| c.colspan).sum::<usize>();
                if row_columns > self.grid.columns {
                    self.grid.columns = row_columns;
                }
                self.grid.rows.push(row);
            }
        }
        self.current_row_columns = 0;
        self.current_row_is_header = false;
        self.pending_is_header = false;
        self.pending_colspan = 1;
        self.pending_rowspan = 1;
    }

    fn append_cell_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let decoded = decode_html_entities(text);
        let style = self.cell_style();
        let link = self
            .inline
            .link()
            .map(str::to_string)
            .or_else(|| self.links.last().cloned());
        for ch in decoded.chars() {
            if ch.is_whitespace() {
                // Collapse runs of whitespace to a single space, mirroring HTML.
                if self.current_cell_spans.last().is_some_and(|span| {
                    span.math.is_none() && span.style == style && span.text.ends_with(' ')
                }) {
                    continue;
                }
                append_span(&mut self.current_cell_spans, " ", style, link.as_deref());
                continue;
            }
            let mut buf = [0u8; 4];
            append_span(
                &mut self.current_cell_spans,
                ch.encode_utf8(&mut buf),
                style,
                link.as_deref(),
            );
        }
    }

    fn cell_style(&self) -> InlineStyle {
        self.inline.style(InlineStyle {
            bold: self.bold_depth > 0,
            italic: self.italic_depth > 0,
            code: self.code_depth > 0,
            strikethrough: self.strike_depth > 0,
            ..InlineStyle::default()
        })
    }

    /// Adjust an inline-style depth counter on opening/closing style tags,
    /// matching the saturating add/sub used by the HTML flattener.
    fn adjust_depth(&mut self, closing: bool, get: impl Fn(&mut Self) -> &mut usize) {
        let depth = get(self);
        if closing {
            *depth = depth.saturating_sub(1);
        } else {
            *depth += 1;
        }
    }
}

/// Largest `rowspan`/`colspan` the grid honors.
///
/// Browsers cap table columns at 1000. Without a cap, one declared span made
/// grid placement allocate per declared column — `colspan="10000000"` reserved
/// about 80 MB and `colspan="18446744073709551615"` aborted the process on a
/// failed 128 GiB allocation — so out-of-range spans are clamped here, before
/// any per-column state exists for them.
const MAX_TABLE_SPAN: usize = 1000;

/// Parses a `rowspan`/`colspan` attribute value into a `usize >= 1`. Non-numeric,
/// zero, or negative values (per HTML spec, `0` is clamped to `1`) fall back to 1,
/// and values above [`MAX_TABLE_SPAN`] are clamped to it.
fn parse_span_attr(value: Option<String>) -> usize {
    value
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| *n >= 1)
        .map(|n| n.min(MAX_TABLE_SPAN))
        .unwrap_or(1)
}

struct HtmlPreviewBuilder {
    parts: Vec<HtmlPreviewPart>,
    spans: Vec<InlineSpan>,
    style: InlineStyle,
    pending_space: Option<HtmlPendingSpace>,
    bold_depth: usize,
    italic_depth: usize,
    code_depth: usize,
    strike_depth: usize,
    links: Vec<String>,
    centered_depth: usize,
    text_centered: bool,
    underline_depth: usize,
    pre_depth: usize,
    heading_level: Option<u8>,
    align: HtmlAlign,
    align_stack: Vec<HtmlAlign>,
    colors: Vec<Option<u32>>,
    list_stack: Vec<Option<u64>>,
    list_marker: Option<HtmlListMarker>,
    text_heading_level: Option<u8>,
    text_list_marker: Option<HtmlListMarker>,
    text_pre: bool,
    text_align: HtmlAlign,
    image_line_open: bool,
    inline: HtmlInlineState,
}

struct HtmlPendingSpace {
    style: InlineStyle,
    link: Option<String>,
    centered: bool,
}

impl HtmlPreviewBuilder {
    fn new() -> Self {
        Self {
            inline: HtmlInlineState::default(),
            parts: Vec::new(),
            spans: Vec::new(),
            style: InlineStyle::default(),
            pending_space: None,
            bold_depth: 0,
            italic_depth: 0,
            code_depth: 0,
            strike_depth: 0,
            links: Vec::new(),
            centered_depth: 0,
            text_centered: false,
            underline_depth: 0,
            pre_depth: 0,
            heading_level: None,
            align: HtmlAlign::Start,
            align_stack: Vec::new(),
            colors: Vec::new(),
            list_stack: Vec::new(),
            list_marker: None,
            text_heading_level: None,
            text_list_marker: None,
            text_pre: false,
            text_align: HtmlAlign::Start,
            image_line_open: false,
        }
    }

    fn push(&mut self, token: HtmlToken<'_>) {
        match token {
            HtmlToken::Tag(tag) => self.handle_tag(tag),
            HtmlToken::Text(text) => self.push_text(text),
        }
    }

    fn finish(mut self) -> Vec<HtmlPreviewPart> {
        self.flush_text();
        self.parts
    }

    fn handle_tag(&mut self, tag: &str) {
        if self.inline.handle(tag) {
            self.update_style();
            return;
        }
        let Some(parsed) = ParsedHtmlTag::parse(tag) else {
            return;
        };
        match parsed.name.as_str() {
            "br" if !parsed.closing => {
                self.image_line_open = false;
                self.pending_space = None;
                self.capture_text_meta();
                append_leaf_span(&mut self.spans, "\n", self.style, self.inline.link());
            }
            "hr" => self.image_line_open = false,
            "pre" => {
                self.image_line_open = false;
                self.pending_space = None;
                if parsed.closing {
                    self.flush_text();
                    self.pre_depth = self.pre_depth.saturating_sub(1);
                } else if !parsed.self_closing {
                    if self.has_text() {
                        self.flush_text();
                    }
                    self.pre_depth += 1;
                    self.apply_open_align(&parsed);
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.pending_space = None;
                let level = parsed.name.as_bytes()[1].saturating_sub(b'0');
                if parsed.closing {
                    self.flush_text();
                    self.heading_level = None;
                    self.pop_align();
                } else if !parsed.self_closing {
                    if self.has_text() {
                        self.flush_text();
                    }
                    self.heading_level = Some(level);
                    self.apply_open_align(&parsed);
                }
            }
            "ul" => {
                if parsed.closing {
                    self.list_stack.pop();
                    self.pop_align();
                } else if !parsed.self_closing {
                    self.list_stack.push(None);
                    self.apply_open_align(&parsed);
                }
            }
            "ol" => {
                if parsed.closing {
                    self.list_stack.pop();
                    self.pop_align();
                } else if !parsed.self_closing {
                    self.list_stack.push(Some(1));
                    self.apply_open_align(&parsed);
                }
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "li" | "tr" | "table"
            | "blockquote" => {
                self.pending_space = None;
                if parsed.name == "li" && !parsed.closing && !parsed.self_closing {
                    self.list_marker = Some(match self.list_stack.last_mut() {
                        Some(Some(counter)) => {
                            let marker = HtmlListMarker::Decimal(*counter);
                            *counter = counter.saturating_add(1);
                            marker
                        }
                        _ => HtmlListMarker::Disc,
                    });
                }
                if parsed.closing {
                    self.flush_text();
                    if parsed.name == "li" {
                        self.list_marker = None;
                    }
                    self.pop_align();
                    self.push_line_break();
                } else {
                    if self.has_text() {
                        self.flush_text();
                    }
                    self.apply_open_align(&parsed);
                }
            }
            "u" | "ins" => {
                if parsed.closing {
                    self.underline_depth = self.underline_depth.saturating_sub(1);
                } else if !parsed.self_closing {
                    self.underline_depth += 1;
                }
                self.update_style();
            }
            "font" => {
                if parsed.closing {
                    self.pop_color();
                } else if !parsed.self_closing {
                    self.push_color(parsed.attr("color").as_deref().and_then(parse_css_color));
                }
                self.update_style();
            }
            "span" => {
                if parsed.closing {
                    self.pop_color();
                    self.pop_align();
                } else if !parsed.self_closing {
                    self.apply_open_align(&parsed);
                    self.push_color(parsed.attr("style").as_deref().and_then(color_from_style));
                }
                self.update_style();
            }
            "strong" | "b" => {
                if parsed.closing {
                    self.bold_depth = self.bold_depth.saturating_sub(1);
                    self.pop_color();
                } else if !parsed.self_closing {
                    self.bold_depth += 1;
                    self.push_color(parsed.attr("style").as_deref().and_then(color_from_style));
                }
                self.update_style();
            }
            "em" | "i" => {
                if parsed.closing {
                    self.italic_depth = self.italic_depth.saturating_sub(1);
                    self.pop_color();
                } else if !parsed.self_closing {
                    self.italic_depth += 1;
                    self.push_color(parsed.attr("style").as_deref().and_then(color_from_style));
                }
                self.update_style();
            }
            "code" | "kbd" | "samp" => {
                if parsed.closing {
                    self.code_depth = self.code_depth.saturating_sub(1);
                } else if !parsed.self_closing {
                    self.code_depth += 1;
                }
                self.update_style();
            }
            "s" | "del" | "strike" => {
                if parsed.closing {
                    self.strike_depth = self.strike_depth.saturating_sub(1);
                } else if !parsed.self_closing {
                    self.strike_depth += 1;
                }
                self.update_style();
            }
            "a" => {
                if parsed.closing {
                    self.links.pop();
                } else if let Some(href) = parsed.attr("href") {
                    self.links.push(href);
                }
            }
            "img" if !parsed.closing => {
                if let Some(url) = parsed.attr("src") {
                    self.pending_space = None;
                    self.flush_text();
                    let align = self.current_align().combine(parsed.html_align());
                    let continues_image_line = self.image_line_open
                        && matches!(self.parts.last(), Some(HtmlPreviewPart::Image { align: previous, .. }) if *previous == align);
                    self.parts.push(HtmlPreviewPart::Image {
                        link: self
                            .inline
                            .link()
                            .map(str::to_string)
                            .or_else(|| self.links.last().cloned()),
                        alt: parsed.attr("alt").unwrap_or_default(),
                        url,
                        title: parsed.attr("title").filter(|title| !title.is_empty()),
                        centered: align == HtmlAlign::Center,
                        width: parsed
                            .attr("width")
                            .as_deref()
                            .and_then(parse_html_img_length),
                        height: parsed
                            .attr("height")
                            .as_deref()
                            .and_then(parse_html_img_length),
                        align,
                        continues_image_line,
                    });
                    self.image_line_open = true;
                }
            }
            _ => {}
        }
    }

    fn update_style(&mut self) {
        self.style = InlineStyle::default();
        self.style.bold = self.bold_depth > 0;
        self.style.italic = self.italic_depth > 0;
        self.style.code = self.code_depth > 0;
        self.style.strikethrough = self.strike_depth > 0;
        self.style.underline = self.underline_depth > 0;
        self.style.color = self.colors.iter().rev().find_map(|color| *color);
        self.style = self.inline.style(self.style);
    }

    fn apply_open_align(&mut self, parsed: &ParsedHtmlTag) {
        self.image_line_open = false;
        self.align_stack.push(self.align);
        self.align = self.align.combine(parsed.html_align());
        self.centered_depth = usize::from(self.align == HtmlAlign::Center);
    }

    fn pop_align(&mut self) {
        self.image_line_open = false;
        self.align = self.align_stack.pop().unwrap_or(HtmlAlign::Start);
        self.centered_depth = usize::from(self.align == HtmlAlign::Center);
    }

    fn current_align(&self) -> HtmlAlign {
        self.align
    }

    fn push_color(&mut self, color: Option<u32>) {
        self.colors.push(color);
    }

    fn pop_color(&mut self) {
        self.colors.pop();
    }

    fn capture_text_meta(&mut self) {
        if self.spans.is_empty() {
            self.text_heading_level = self.heading_level;
            self.text_list_marker = self.list_marker;
            self.text_pre = self.pre_depth > 0;
            self.text_align = self.current_align();
            self.text_centered = self.text_align == HtmlAlign::Center;
        }
    }

    fn push_text(&mut self, text: &str) {
        let decoded = decode_html_entities(text);
        if self.pre_depth > 0 {
            for ch in decoded.chars() {
                if ch == '\n' {
                    self.push_line_break();
                    continue;
                }
                self.capture_text_meta();
                let mut buf = [0u8; 4];
                self.push_visible(ch.encode_utf8(&mut buf));
            }
            return;
        }
        for ch in decoded.chars() {
            if ch.is_whitespace() {
                self.pending_space = Some(HtmlPendingSpace {
                    style: self.style,
                    link: self
                        .inline
                        .link()
                        .map(str::to_string)
                        .or_else(|| self.links.last().cloned()),
                    centered: self.centered_depth > 0,
                });
                continue;
            }
            self.push_pending_space();
            self.capture_text_meta();
            let mut buf = [0u8; 4];
            self.push_visible(ch.encode_utf8(&mut buf));
        }
    }

    fn push_line_break(&mut self) {
        self.image_line_open = false;
        self.pending_space = None;
        if self.has_text() && !self.ends_with_line_break() {
            self.text_centered |= self.centered_depth > 0;
            append_span(
                &mut self.spans,
                "\n",
                InlineStyle::default(),
                self.inline
                    .link()
                    .or_else(|| self.links.last().map(String::as_str)),
            );
        }
    }

    fn push_pending_space(&mut self) {
        let Some(pending) = self.pending_space.take() else {
            return;
        };
        if self.needs_space_before_text() {
            self.text_centered |= pending.centered;
            append_span(&mut self.spans, " ", pending.style, pending.link.as_deref());
        }
    }

    fn push_visible(&mut self, text: &str) {
        self.capture_text_meta();
        self.text_centered |= self.centered_depth > 0 || self.current_align() == HtmlAlign::Center;
        append_span(
            &mut self.spans,
            text,
            self.style,
            self.inline
                .link()
                .or_else(|| self.links.last().map(String::as_str)),
        );
    }

    fn flush_text(&mut self) {
        self.pending_space = None;
        let pre = self.text_pre || self.pre_depth > 0;
        let spans = std::mem::take(&mut self.spans);
        let text = if pre {
            let joined: String = spans.iter().map(|span| span.text.as_str()).collect();
            RichText::new(joined, spans)
        } else {
            finish_html_rich_text(spans)
        };
        if self.text_list_marker.is_none() {
            self.text_list_marker = self.list_marker;
        }
        if self.text_heading_level.is_none() {
            self.text_heading_level = self.heading_level;
        }
        if self.text_align == HtmlAlign::Start {
            self.text_align = self.current_align();
        }
        if !text.is_empty() {
            let align = if self.text_centered || self.text_align == HtmlAlign::Center {
                HtmlAlign::Center
            } else {
                self.text_align
            };
            self.parts.push(HtmlPreviewPart::Text {
                text,
                centered: align == HtmlAlign::Center,
                heading_level: self.text_heading_level,
                list_marker: self.text_list_marker.take(),
                pre,
                align,
            });
            self.list_marker = None;
        }
        self.text_centered = false;
        self.text_heading_level = None;
        self.text_list_marker = None;
        self.text_pre = false;
        self.text_align = HtmlAlign::Start;
    }

    fn has_text(&self) -> bool {
        self.spans.iter().any(|span| !span.text.trim().is_empty())
    }

    fn ends_with_line_break(&self) -> bool {
        self.spans
            .last()
            .is_some_and(|span| span.text.ends_with('\n'))
    }

    fn needs_space_before_text(&self) -> bool {
        self.spans
            .last()
            .and_then(|span| span.text.chars().last())
            .is_some_and(|ch| !ch.is_whitespace())
    }
}

struct ParsedHtmlTag {
    name: String,
    closing: bool,
    self_closing: bool,
    attrs: Vec<(String, String)>,
}

impl ParsedHtmlTag {
    fn parse(tag: &str) -> Option<Self> {
        let mut rest = tag.strip_prefix('<')?.strip_suffix('>')?.trim();
        if rest.starts_with('!') || rest.starts_with('?') {
            return None;
        }
        let closing = rest.starts_with('/');
        if closing {
            rest = rest[1..].trim_start();
        }
        let self_closing = rest.ends_with('/');
        if self_closing {
            rest = rest[..rest.len() - 1].trim_end();
        }
        let name_end = rest
            .char_indices()
            .find_map(|(index, ch)| (!ch.is_ascii_alphanumeric()).then_some(index))
            .unwrap_or(rest.len());
        let name = rest[..name_end].to_ascii_lowercase();
        if name.is_empty() {
            return None;
        }
        Some(Self {
            name,
            closing,
            self_closing,
            attrs: parse_html_attrs(&rest[name_end..]),
        })
    }

    fn attr(&self, name: &str) -> Option<String> {
        self.attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }

    fn html_align(&self) -> HtmlAlign {
        if let Some(value) = self.attr("align") {
            return match value.to_ascii_lowercase().as_str() {
                "center" => HtmlAlign::Center,
                "right" => HtmlAlign::End,
                "left" => HtmlAlign::Start,
                _ => HtmlAlign::Start,
            };
        }
        if let Some(style) = self.attr("style") {
            let lower = style.to_ascii_lowercase();
            if css_decl_contains(&lower, "text-align", "center") {
                return HtmlAlign::Center;
            }
            if css_decl_contains(&lower, "text-align", "right") {
                return HtmlAlign::End;
            }
            if css_decl_contains(&lower, "text-align", "left") {
                return HtmlAlign::Start;
            }
        }
        HtmlAlign::Start
    }
}

fn css_decl_contains(style: &str, property: &str, value: &str) -> bool {
    let needle = format!("{property}:");
    style.split(';').any(|decl| {
        let decl = decl.trim();
        decl.starts_with(&needle)
            && decl[needle.len()..]
                .split_whitespace()
                .next()
                .is_some_and(|token| token.trim_end_matches(';') == value)
    })
}

fn color_from_style(style: &str) -> Option<u32> {
    let lower = style.to_ascii_lowercase();
    for (index, _) in lower.match_indices("color:") {
        if index > 0 {
            let previous = lower.as_bytes()[index - 1];
            if previous == b'-' || previous.is_ascii_alphabetic() {
                continue;
            }
        }
        let rest = style[index + "color:".len()..].trim();
        let token_end = rest.find(';').unwrap_or(rest.len());
        return parse_css_color(rest[..token_end].trim());
    }
    None
}

fn parse_css_color(value: &str) -> Option<u32> {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    if lower.contains("url(") || lower.contains("var(") || lower.contains("expression") {
        return None;
    }
    if let Some(hex) = lower.strip_prefix('#') {
        return parse_hex_color(hex);
    }
    if let Some(inner) = lower.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let mut parts = inner.split(',').map(|part| part.trim().parse::<u8>().ok());
        let red = parts.next()??;
        let green = parts.next()??;
        let blue = parts.next()??;
        if parts.next().is_some() {
            return None;
        }
        return Some((u32::from(red) << 16) | (u32::from(green) << 8) | u32::from(blue));
    }
    if let Some(inner) = lower
        .strip_prefix("rgba(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let mut parts = inner.split(',').map(str::trim);
        let red = parts.next()?.parse::<u8>().ok()?;
        let green = parts.next()?.parse::<u8>().ok()?;
        let blue = parts.next()?.parse::<u8>().ok()?;
        let alpha = parts.next()?.parse::<f32>().ok()?;
        if parts.next().is_some() || !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
            return None;
        }
        return Some((u32::from(red) << 16) | (u32::from(green) << 8) | u32::from(blue));
    }
    match lower.as_str() {
        "black" => Some(0x000000),
        "white" => Some(0xffffff),
        "red" => Some(0xff0000),
        "green" => Some(0x008000),
        "blue" => Some(0x0000ff),
        "yellow" => Some(0xffff00),
        "orange" => Some(0xffa500),
        "purple" => Some(0x800080),
        "pink" => Some(0xffc0cb),
        "gray" | "grey" => Some(0x808080),
        "silver" => Some(0xc0c0c0),
        "maroon" => Some(0x800000),
        "olive" => Some(0x808000),
        "lime" => Some(0x00ff00),
        "aqua" | "cyan" => Some(0x00ffff),
        "teal" => Some(0x008080),
        "navy" => Some(0x000080),
        "fuchsia" | "magenta" => Some(0xff00ff),
        "brown" => Some(0xa52a2a),
        "gold" => Some(0xffd700),
        "coral" => Some(0xff7f50),
        "crimson" => Some(0xdc143c),
        "indigo" => Some(0x4b0082),
        "violet" => Some(0xee82ee),
        "darkred" => Some(0x8b0000),
        "darkgreen" => Some(0x006400),
        "darkblue" => Some(0x00008b),
        "darkgray" | "darkgrey" => Some(0xa9a9a9),
        "lightgray" | "lightgrey" => Some(0xd3d3d3),
        _ => None,
    }
}

fn parse_hex_color(hex: &str) -> Option<u32> {
    let hex = hex.trim();
    if !hex.is_ascii() {
        return None;
    }
    match hex.len() {
        3 => {
            let red = u32::from_str_radix(&hex[0..1], 16).ok()?;
            let green = u32::from_str_radix(&hex[1..2], 16).ok()?;
            let blue = u32::from_str_radix(&hex[2..3], 16).ok()?;
            Some((red << 20) | (red << 16) | (green << 12) | (green << 8) | (blue << 4) | blue)
        }
        6 if hex.chars().all(|ch| ch.is_ascii_hexdigit()) => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}

pub(crate) fn find_html_tag_end(html: &str, start: usize) -> Option<usize> {
    let mut quote = None;
    for (relative, &byte) in html.as_bytes()[start..].iter().enumerate().skip(1) {
        match (quote, byte) {
            (Some(q), c) if c == q => quote = None,
            (None, b'"' | b'\'') => quote = Some(byte),
            (None, b'>') => {
                crate::work_counters::count(WorkCounter::HtmlScanBytes, (relative + 1) as u64);
                return Some(start + relative + 1);
            }
            _ => {}
        }
    }
    crate::work_counters::count(WorkCounter::HtmlScanBytes, (html.len() - start) as u64);
    None
}

fn find_html_closing_tag(html: &str, start: usize, name: &str) -> Option<usize> {
    let needle = format!("</{name}");
    let bytes = html.as_bytes();
    let mut index = start;
    while let Some(relative) = find_ascii_case_insensitive(&bytes[index..], needle.as_bytes()) {
        index += relative + needle.len();
        // A longer name, punctuation or a quote after the name is not a
        // closing tag. Never search past it for an unrelated '>'.
        let rest = bytes[index..].trim_ascii_start();
        let boundary = bytes.len() - rest.len();
        crate::work_counters::count(WorkCounter::HtmlScanBytes, (boundary - index) as u64);
        if rest.starts_with(b">") {
            return Some(boundary + 1);
        }
        if rest.starts_with(b"/>") {
            return Some(boundary + 2);
        }
        index = boundary;
    }
    None
}

fn parse_html_attrs(input: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let mut index = 0usize;
    while index < input.len() {
        while input[index..]
            .chars()
            .next()
            .is_some_and(char::is_whitespace)
        {
            index += input[index..].chars().next().unwrap().len_utf8();
            if index >= input.len() {
                return attrs;
            }
        }
        let name_start = index;
        while index < input.len()
            && input[index..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        {
            index += input[index..].chars().next().unwrap().len_utf8();
        }
        if index == name_start {
            break;
        }
        let name = input[name_start..index].to_ascii_lowercase();
        while index < input.len()
            && input[index..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
        {
            index += input[index..].chars().next().unwrap().len_utf8();
        }
        let mut value = String::new();
        if input[index..].starts_with('=') {
            index += 1;
            while index < input.len()
                && input[index..]
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace)
            {
                index += input[index..].chars().next().unwrap().len_utf8();
            }
            if let Some(quote @ ('"' | '\'')) = input[index..].chars().next() {
                index += quote.len_utf8();
                let value_start = index;
                while index < input.len() && !input[index..].starts_with(quote) {
                    index += input[index..].chars().next().unwrap().len_utf8();
                }
                value = decode_html_entities(&input[value_start..index]);
                if index < input.len() {
                    index += quote.len_utf8();
                }
            } else {
                let value_start = index;
                while index < input.len()
                    && input[index..]
                        .chars()
                        .next()
                        .is_some_and(|ch| !ch.is_whitespace())
                {
                    index += input[index..].chars().next().unwrap().len_utf8();
                }
                value = decode_html_entities(&input[value_start..index]);
            }
        }
        attrs.push((name, value));
    }
    attrs
}

pub(crate) fn decode_html_entities(text: &str) -> String {
    let mut output = String::new();
    let mut index = 0usize;
    while index < text.len() {
        if text[index..].starts_with('&')
            && let Some(end) = text[index + 1..].find(';')
        {
            let entity = &text[index + 1..index + 1 + end];
            if let Some(decoded) = decode_html_entity(entity) {
                output.push(decoded);
                index += end + 2;
                continue;
            }
        }
        let ch = text[index..].chars().next().unwrap();
        output.push(ch);
        index += ch.len_utf8();
    }
    output
}

fn decode_html_entity(entity: &str) -> Option<char> {
    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" | "#39" => Some('\''),
        "nbsp" => Some(' '),
        _ if entity.starts_with("#x") || entity.starts_with("#X") => {
            u32::from_str_radix(&entity[2..], 16)
                .ok()
                .and_then(char::from_u32)
        }
        _ if entity.starts_with('#') => entity[1..].parse::<u32>().ok().and_then(char::from_u32),
        _ => None,
    }
}

fn is_math_container_tag(tag: &str) -> bool {
    let lower = tag.to_ascii_lowercase();
    lower.contains("math-inline") || lower.contains("math-display")
}

fn html_tag_name(tag: &str) -> Option<(String, bool)> {
    let mut rest = tag.strip_prefix('<')?.trim_start();
    if rest.starts_with('!') || rest.starts_with('?') {
        return None;
    }
    let closing = rest.starts_with('/');
    if closing {
        rest = rest[1..].trim_start();
    }
    let name = rest
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    (!name.is_empty()).then_some((name, closing))
}

fn render_extended_segment_html(
    segment: &ExtendedInlineSegment,
    output: &mut String,
    autolink: bool,
) {
    match segment {
        ExtendedInlineSegment::Text(text) => output.push_str(text),
        ExtendedInlineSegment::Highlight(children) => {
            output.push_str("<mark>");
            render_extended_segments_html(children, output, autolink);
            output.push_str("</mark>");
        }
        ExtendedInlineSegment::Superscript(children) => {
            output.push_str("<sup>");
            render_extended_segments_html(children, output, autolink);
            output.push_str("</sup>");
        }
        ExtendedInlineSegment::Subscript(children) => {
            output.push_str("<sub>");
            render_extended_segments_html(children, output, autolink);
            output.push_str("</sub>");
        }
        ExtendedInlineSegment::Emoji(emoji) => output.push_str(emoji),
        ExtendedInlineSegment::AutoLink(url) if !autolink => output.push_str(url),
        ExtendedInlineSegment::AutoLink(url) => {
            let decoded = decode_basic_html_entities(url);
            let href = if decoded.starts_with("www.") {
                format!("https://{decoded}")
            } else {
                decoded
            };
            output.push_str(&format!(
                "<a href=\"{}\">{}</a>",
                escape_html_attribute(&href),
                url
            ));
        }
    }
}

fn render_extended_segments_html(
    segments: &[ExtendedInlineSegment],
    output: &mut String,
    autolink: bool,
) {
    for segment in segments {
        render_extended_segment_html(segment, output, autolink);
    }
}

fn parse_extended_inline_segments(text: &str) -> Vec<ExtendedInlineSegment> {
    let mut segments = Vec::new();
    let mut index = 0usize;

    while index < text.len() {
        let rest = &text[index..];

        if rest.starts_with("~~") {
            push_extended_text(&mut segments, "~~");
            index += 2;
            continue;
        }
        if let Some(found) = consume_extended_inline_delimiter(rest) {
            let inner = &rest[found.content_range.clone()];
            let children = parse_extended_inline_segments(inner);
            segments.push(match found.kind {
                ExtendedInlineKind::Highlight => ExtendedInlineSegment::Highlight(children),
                ExtendedInlineKind::Superscript => ExtendedInlineSegment::Superscript(children),
                ExtendedInlineKind::Subscript => ExtendedInlineSegment::Subscript(children),
            });
            index += found.source_range.end;
            continue;
        }

        if let Some(stripped) = rest.strip_prefix(':')
            && let Some(end) = stripped.find(':')
        {
            let shortcode = &stripped[..end];
            if let Some(emoji) = crate::emoji::emoji_for_shortcode(shortcode) {
                segments.push(ExtendedInlineSegment::Emoji(emoji));
                index += end + 2;
                continue;
            }
        }

        if let Some((url, consumed)) = consume_autolink(rest) {
            segments.push(ExtendedInlineSegment::AutoLink(url.to_string()));
            index += consumed;
            continue;
        }

        let next = rest.chars().next().expect("non-empty rest");
        push_extended_text(&mut segments, &rest[..next.len_utf8()]);
        index += next.len_utf8();
    }

    segments
}

fn consume_extended_inline_delimiter(text: &str) -> Option<ExtendedInlineMatch> {
    if let Some(stripped) = text.strip_prefix("==")
        && let Some(end) = unescaped_delimiter(stripped, "==")
    {
        let inner = &stripped[..end];
        if !inner.trim().is_empty() {
            return Some(ExtendedInlineMatch {
                kind: ExtendedInlineKind::Highlight,
                source_range: 0..end + 4,
                content_range: 2..end + 2,
            });
        }
    }

    if let Some(stripped) = text.strip_prefix('^')
        && let Some(end) = unescaped_delimiter(stripped, "^")
    {
        let inner = &stripped[..end];
        if is_valid_short_inline_extent(inner) {
            return Some(ExtendedInlineMatch {
                kind: ExtendedInlineKind::Superscript,
                source_range: 0..end + 2,
                content_range: 1..end + 1,
            });
        }
    }

    if !text.starts_with("~~")
        && let Some(stripped) = text.strip_prefix('~')
        && let Some(end) = unescaped_delimiter(stripped, "~")
    {
        let inner = &stripped[..end];
        if is_valid_short_inline_extent(inner) {
            return Some(ExtendedInlineMatch {
                kind: ExtendedInlineKind::Subscript,
                source_range: 0..end + 2,
                content_range: 1..end + 1,
            });
        }
    }

    None
}

fn unescaped_delimiter(text: &str, delimiter: &str) -> Option<usize> {
    text.match_indices(delimiter)
        .map(|(index, _)| index)
        .find(|&index| !is_backslash_escaped(text, index))
}

pub(crate) fn is_backslash_escaped(source: &str, offset: usize) -> bool {
    source.as_bytes()[..offset]
        .iter()
        .rev()
        .take_while(|&&byte| byte == b'\\')
        .count()
        % 2
        == 1
}

/// Pulldown omits a consumed backslash from the offset of the next text
/// event. Retain that provenance when applying Markion's extensions.
pub(crate) fn escaped_extension_prefix(source: &str, offset: usize, text: &str) -> bool {
    text.as_bytes().first().is_some_and(|byte| {
        matches!(byte, b'^' | b'~' | b'=' | b':')
            && source.as_bytes().get(offset) == Some(byte)
            && is_backslash_escaped(source, offset)
    })
}

/// Preserve escaped delimiters across the HTML renderer's coalesced text.
pub(crate) fn protect_html_extension_escapes<'a>(
    events: Vec<(Event<'a>, Range<usize>)>,
    source: &str,
) -> Vec<(Event<'a>, Range<usize>)> {
    let mut output = Vec::with_capacity(events.len());
    for (event, range) in events {
        match event {
            Event::Text(text) if escaped_extension_prefix(source, range.start, &text) => {
                let encoded = format!("&#{};", text.as_bytes()[0]);
                output.push((
                    Event::InlineHtml(encoded.into()),
                    range.start..range.start + 1,
                ));
                if text.len() > 1 {
                    output.push((
                        Event::Text(text[1..].to_owned().into()),
                        range.start + 1..range.end,
                    ));
                }
            }
            event => output.push((event, range)),
        }
    }
    output
}

fn push_extended_text(segments: &mut Vec<ExtendedInlineSegment>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(ExtendedInlineSegment::Text(previous)) = segments.last_mut() {
        previous.push_str(text);
    } else {
        segments.push(ExtendedInlineSegment::Text(text.to_string()));
    }
}

pub(crate) fn is_valid_short_inline_extent(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains('\n') && text.chars().count() <= 80
}

fn consume_autolink(text: &str) -> Option<(&str, usize)> {
    let prefix = ["https://", "http://", "www."]
        .into_iter()
        .find(|prefix| text.starts_with(prefix))?;
    if !is_autolink_boundary(text, 0) {
        return None;
    }

    let mut end = prefix.len();
    for (relative, ch) in text[prefix.len()..].char_indices() {
        if ch.is_whitespace() || matches!(ch, '<' | '"' | '\'') {
            break;
        }
        end = prefix.len() + relative + ch.len_utf8();
    }

    while end > prefix.len() {
        let Some(ch) = text[..end].chars().next_back() else {
            break;
        };
        if matches!(ch, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']') {
            end -= ch.len_utf8();
        } else {
            break;
        }
    }

    let url = &text[..end];
    (url.contains('.') && end > prefix.len()).then_some((url, end))
}

fn is_autolink_boundary(text: &str, start: usize) -> bool {
    if start == 0 {
        return true;
    }
    text[..start]
        .chars()
        .next_back()
        .is_none_or(|ch| ch.is_whitespace() || matches!(ch, '(' | '[' | '{'))
}

/// pulldown events with adjacent, offset-contiguous `Text` fragments merged.
pub(crate) fn coalesced_offset_events<'a>(
    body: &'a str,
    options: Options,
    punctuation_adjacent_bold: bool,
) -> Vec<(Event<'a>, Range<usize>)> {
    let mut protected = Vec::new();
    let events = typune_markdown::coalesce_contiguous_text_events(
        Parser::new_ext(body, options)
            .with_punctuation_adjacent_bold(punctuation_adjacent_bold)
            .into_offset_iter()
            .inspect(|(event, range)| {
                collect_emoji_definition_marker(body, event, range, &mut protected);
            }),
    );
    if protected.is_empty() {
        return events;
    }

    // A definition marker can be adjacent to its content. Protect complete
    // emoji tokens before block parsing, without shifting any authored byte.
    // Only actual definition events are guarded, so fenced code and HTML keep
    // their original parsing. The guard is restored before text coalescing.
    let mut guarded = body.as_bytes().to_vec();
    loop {
        protected.sort_unstable();
        protected.dedup();
        for &offset in &protected {
            guarded[offset] = EMOJI_COLON_GUARD;
        }
        let guarded_text = std::str::from_utf8(&guarded).expect("ASCII guards preserve UTF-8");
        let mut additional = Vec::new();
        let events = typune_markdown::coalesce_contiguous_text_events(
            Parser::new_ext(guarded_text, options)
                .with_punctuation_adjacent_bold(punctuation_adjacent_bold)
                .into_offset_iter()
                .map(|(event, range)| {
                    collect_emoji_definition_marker(body, &event, &range, &mut additional);
                    let restore = |text| restore_emoji_colons(text, &range, body, &protected);
                    let event = match event {
                        Event::Text(text) => Event::Text(restore(text)),
                        Event::Code(text) => Event::Code(restore(text)),
                        Event::InlineMath(text) => Event::InlineMath(restore(text)),
                        Event::DisplayMath(text) => Event::DisplayMath(restore(text)),
                        Event::Html(text) => Event::Html(restore(text)),
                        Event::InlineHtml(text) => Event::InlineHtml(restore(text)),
                        event => event.into_static(),
                    };
                    (event, range)
                }),
        );
        if additional.is_empty() {
            return events;
        }
        protected.extend(additional);
    }
}

const EMOJI_COLON_GUARD: u8 = 1;

fn collect_emoji_definition_marker(
    body: &str,
    event: &Event<'_>,
    range: &Range<usize>,
    protected: &mut Vec<usize>,
) {
    let fragment = &body[range.clone()];
    let token = fragment.trim_start_matches([' ', '\t']);
    if matches!(event, Event::Start(Tag::DefinitionListDefinition))
        && let Some(after_colon) = token.strip_prefix(':')
        && let Some(end) = after_colon.find(':')
        && crate::emoji::emoji_for_shortcode(&after_colon[..end]).is_some()
    {
        protected.push(range.start + fragment.len() - token.len());
    }
}

fn restore_emoji_colons(
    text: CowStr<'_>,
    range: &Range<usize>,
    body: &str,
    protected: &[usize],
) -> CowStr<'static> {
    let first = protected.partition_point(|offset| *offset < range.start);
    if protected
        .get(first)
        .is_none_or(|offset| *offset >= range.end)
    {
        return text.into_static();
    }
    // Literal control characters already in the source are not guards. Raw
    // parser text events precede entity decoding coalescence; code/math retain
    // the same control-character order even when newlines are normalized.
    let mut origins = body[range.clone()]
        .bytes()
        .enumerate()
        .filter_map(|(index, byte)| {
            let guarded = protected.binary_search(&(range.start + index)).is_ok();
            (guarded || byte == EMOJI_COLON_GUARD).then_some(guarded)
        });
    text.chars()
        .map(|ch| {
            if ch == char::from(EMOJI_COLON_GUARD) && origins.next() == Some(true) {
                ':'
            } else {
                ch
            }
        })
        .collect::<String>()
        .into()
}

pub(crate) fn markdown_options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH
        | Options::ENABLE_SMART_PUNCTUATION
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_GFM
        | Options::ENABLE_DEFINITION_LIST
}

/// Visual Edit needs byte-identical visible text so every rendered character
/// maps back to authored source. Preview/Read/export keep smart punctuation.
pub(crate) fn visual_markdown_options() -> Options {
    let mut options = markdown_options();
    options.remove(Options::ENABLE_SMART_PUNCTUATION);
    options
}

pub(crate) fn heading_level_to_u8(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

pub(crate) fn gfm_alert_kind(kind: BlockQuoteKind) -> crate::AlertKind {
    match kind {
        BlockQuoteKind::Note => crate::AlertKind::Note,
        BlockQuoteKind::Tip => crate::AlertKind::Tip,
        BlockQuoteKind::Important => crate::AlertKind::Important,
        BlockQuoteKind::Warning => crate::AlertKind::Warning,
        BlockQuoteKind::Caution => crate::AlertKind::Caution,
    }
}

pub(crate) fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut previous_dash = false;

    for ch in input.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            slug.push(ch);
            previous_dash = false;
        } else if !previous_dash && !slug.is_empty() {
            slug.push('-');
            previous_dash = true;
        }
    }

    slug.trim_matches('-').to_string()
}

pub(crate) fn heading_anchor_base(authored_id: Option<&str>, title: &str) -> String {
    let authored = authored_id.map(str::trim).filter(|id| !id.is_empty());
    if let Some(id) = authored {
        return id.to_string();
    }
    let slug = slugify(title);
    if slug.is_empty() {
        "section".to_string()
    } else {
        slug
    }
}

pub(crate) fn uniquify_heading_anchors(headings: &mut [Heading]) {
    // Continue each base's suffix from the last one handed out instead of
    // probing `used` again from 1: a document with thousands of duplicate
    // titles used to pay one probe per already-taken suffix, which is
    // quadratic. Every suffix below the stored one was already found taken and
    // `used` only grows, so skipping them cannot change the assigned anchor.
    let mut used: HashSet<String> = HashSet::with_capacity(headings.len());
    let mut next_suffix: HashMap<String, usize> = HashMap::new();
    for heading in headings {
        let base = heading.anchor.clone();
        let mut candidate = base.clone();
        crate::work_counters::count(WorkCounter::AnchorCandidates, 1);
        if !used.insert(candidate.clone()) {
            let mut suffix = next_suffix.get(&base).copied().unwrap_or(1);
            loop {
                candidate = format!("{base}-{suffix}");
                crate::work_counters::count(WorkCounter::AnchorCandidates, 1);
                suffix += 1;
                if used.insert(candidate.clone()) {
                    break;
                }
            }
            next_suffix.insert(base, suffix);
        }
        heading.anchor = candidate;
    }
}

/// Typora-style in-document TOC token: a paragraph that is exactly `[TOC]`.
pub(crate) fn is_toc_marker(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("[toc]")
}

/// Replace standalone `[TOC]` paragraphs (including quote children) with a
/// live table-of-contents widget. List items stay ordinary text.
pub(crate) fn absorb_table_of_contents(blocks: &mut [PreviewBlock]) {
    let mut index = 0;
    while index < blocks.len() {
        if let PreviewBlock::Paragraph {
            text, source_range, ..
        } = &blocks[index]
            && is_toc_marker(&text.text)
        {
            let source_range = source_range.clone();
            blocks[index] = PreviewBlock::TableOfContents { source_range };
            index += 1;
            continue;
        }
        if let PreviewBlock::BlockQuote { children, .. } = &mut blocks[index] {
            absorb_table_of_contents(children);
        }
        index += 1;
    }
}

/// Bare in-document heading fragment (`#hello`). External URLs keep their `#`.
pub fn document_heading_fragment(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let fragment = trimmed.strip_prefix('#')?;
    if fragment.is_empty() {
        return None;
    }
    Some(percent_decode_fragment(fragment))
}

fn percent_decode_fragment(fragment: &str) -> String {
    let bytes = fragment.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Some(hi) = from_hex(bytes[index + 1])
            && let Some(lo) = from_hex(bytes[index + 2])
        {
            decoded.push((hi << 4) | lo);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(decoded).unwrap_or_else(|_| fragment.to_string())
}

fn from_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod extended_inline_range_tests {
    use super::{ExtendedInlineKind, extended_inline_matches, render_extended_inline_plain};

    #[test]
    fn matches_nested_utf8_extended_inline_ranges() {
        let source = "==高^2^亮== and H~2~O";
        let matches = extended_inline_matches(source);
        let found = matches
            .iter()
            .map(|item| {
                (
                    item.kind,
                    &source[item.source_range.clone()],
                    &source[item.content_range.clone()],
                )
            })
            .collect::<Vec<_>>();

        assert_eq!(
            found,
            vec![
                (ExtendedInlineKind::Highlight, "==高^2^亮==", "高^2^亮"),
                (ExtendedInlineKind::Superscript, "^2^", "2"),
                (ExtendedInlineKind::Subscript, "~2~", "2"),
            ]
        );
        assert!(matches.iter().all(|item| {
            source.is_char_boundary(item.source_range.start)
                && source.is_char_boundary(item.source_range.end)
                && source.is_char_boundary(item.content_range.start)
                && source.is_char_boundary(item.content_range.end)
        }));
        assert_eq!(render_extended_inline_plain(source), "高2亮 and H2O");
    }

    #[test]
    fn rejects_invalid_and_strikethrough_extended_delimiters() {
        for source in [
            "== ==",
            "^ ^",
            "~ ~",
            "^line\nbreak^",
            "~~strikethrough~~",
            "^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^",
        ] {
            assert!(
                extended_inline_matches(source).is_empty(),
                "unexpected match for {source:?}"
            );
        }
        assert_eq!(
            render_extended_inline_plain("~~strikethrough~~"),
            "~~strikethrough~~"
        );
    }

    #[test]
    fn preserves_adjacent_subscript_constructs() {
        let source = "~a~~b~";
        let matches = extended_inline_matches(source);
        assert_eq!(matches.len(), 2);
        assert!(
            matches
                .iter()
                .all(|item| item.kind == ExtendedInlineKind::Subscript)
        );
        assert_eq!(
            matches
                .iter()
                .map(|item| &source[item.source_range.clone()])
                .collect::<Vec<_>>(),
            vec!["~a~", "~b~"]
        );
        assert_eq!(render_extended_inline_plain(source), "ab");
    }
}

#[cfg(test)]
mod inline_html_image_tests {
    use super::parse_inline_html_image;

    #[test]
    fn recognizes_exact_img_tags_with_attrs() {
        let image = parse_inline_html_image(r#"<img src="a.png" alt="A" title="T">"#).unwrap();
        assert_eq!(image.url, "a.png");
        assert_eq!(image.alt, "A");
        assert_eq!(image.title.as_deref(), Some("T"));

        let image = parse_inline_html_image("<img src=b.png />").unwrap();
        assert_eq!(image.url, "b.png");
        assert_eq!(image.alt, "");
        assert!(image.title.is_none());

        let image = parse_inline_html_image(" <IMG SRC='c.png' ALT='C'> ").unwrap();
        assert_eq!(image.url, "c.png");
        assert_eq!(image.alt, "C");
        assert!(image.title.is_none());

        let image = parse_inline_html_image(r#"<img src="a&amp;b.png">"#).unwrap();
        assert_eq!(image.url, "a&b.png");

        let image = parse_inline_html_image(
            r#"<img src="assets/markion-logo.svg" alt="Markion logo" width="128" height="128">"#,
        )
        .unwrap();
        assert_eq!(image.width, Some(crate::model::HtmlImgLength::Px(128)));
        assert_eq!(image.height, Some(crate::model::HtmlImgLength::Px(128)));
    }

    #[test]
    fn rejects_non_exact_forms() {
        assert!(parse_inline_html_image("<img>").is_none(), "missing src");
        assert!(
            parse_inline_html_image(r#"<img src="">"#).is_none(),
            "empty src"
        );
        assert!(parse_inline_html_image("</img>").is_none(), "closing tag");
        assert!(
            parse_inline_html_image(r#"<a href="x">"#).is_none(),
            "non-img tag"
        );
        assert!(
            parse_inline_html_image(r#"<img src="a.png"><img src="b.png">"#).is_none(),
            "two tags in one slice"
        );
        assert!(
            parse_inline_html_image(r#"<img alt="a > b" src="x.png">"#).is_none(),
            "inner angle brackets stay conservative"
        );
        assert!(parse_inline_html_image("text").is_none());
        assert!(parse_inline_html_image("<!-- comment -->").is_none());
        assert!(parse_inline_html_image("<img").is_none(), "partial tag");
    }
}

#[cfg(test)]
mod inline_html_style_tag_tests {
    use super::{InlineHtmlStyleKind, InlineHtmlStyleTag, parse_inline_html_style_tag};

    #[test]
    fn recognizes_supported_style_pairs() {
        use InlineHtmlStyleKind as K;
        use InlineHtmlStyleTag as T;
        let cases = [
            ("<em>", T::Open { kind: K::Emphasis }),
            ("<i>", T::Open { kind: K::Emphasis }),
            ("</EM>", T::Close { kind: K::Emphasis }),
            ("<strong>", T::Open { kind: K::Strong }),
            ("<B>", T::Open { kind: K::Strong }),
            ("</b>", T::Close { kind: K::Strong }),
            (
                "<s>",
                T::Open {
                    kind: K::Strikethrough,
                },
            ),
            (
                "<del>",
                T::Open {
                    kind: K::Strikethrough,
                },
            ),
            (
                "</strike>",
                T::Close {
                    kind: K::Strikethrough,
                },
            ),
            ("<code>", T::Open { kind: K::Code }),
            ("</code>", T::Close { kind: K::Code }),
            ("<mark>", T::Open { kind: K::Highlight }),
            ("<sub>", T::Open { kind: K::Subscript }),
            ("<u>", T::Open { kind: K::Underline }),
            ("</U>", T::Close { kind: K::Underline }),
            ("<ins>", T::Open { kind: K::Underline }),
            ("</ins>", T::Close { kind: K::Underline }),
            (
                "<u class=\"toc\" id=\"title\">",
                T::Open { kind: K::Underline },
            ),
            (
                "</sup>",
                T::Close {
                    kind: K::Superscript,
                },
            ),
            ("<br>", T::LineBreak),
            ("<br/>", T::LineBreak),
            ("<br />", T::LineBreak),
            ("<BR>", T::LineBreak),
            ("<br title=\"a > b\" data-id=\"x\">", T::LineBreak),
            ("<em class=\"x\">", T::Open { kind: K::Emphasis }),
            ("</em class=\"x\">", T::Close { kind: K::Emphasis }),
            ("<br class=\"clear\">", T::LineBreak),
            ("<br id=\"b\" class=\"clear\">", T::LineBreak),
            ("<code class=\"l\">", T::Open { kind: K::Code }),
        ];
        for (source, expected) in cases {
            assert_eq!(parse_inline_html_style_tag(source), Some(expected));
        }
    }

    #[test]
    fn rejects_unsupported_forms() {
        let rejected = [
            "<widget>",
            "</widget>",
            "<u/>",
            "<u style=\"position:fixed\">",
            "<span onclick=\"x\">",
            "<em onclick>",
            "<em/>",
            "</br>",
            "text",
            "<em",
            "<em>x</em>",
            "<!-- c -->",
            "<img src=\"a.png\">",
        ];
        for source in rejected {
            assert!(parse_inline_html_style_tag(source).is_none(), "{source:?}");
        }
    }

    #[test]
    fn inline_html_insertions_render_in_shared_html_blocks() {
        let parts = super::html_preview_parts("<p>plain <ins>新增</ins> tail</p>");
        let spans = parts
            .iter()
            .flat_map(|part| match part {
                super::HtmlPreviewPart::Text { text, .. } => text.spans.as_slice(),
                _ => &[],
            })
            .collect::<Vec<_>>();
        assert!(
            spans
                .iter()
                .any(|span| span.text.contains("新增") && span.style.underline)
        );
        assert!(
            spans
                .iter()
                .filter(|span| span.text.contains("tail"))
                .all(|span| !span.style.underline)
        );
    }
}

#[cfg(test)]
mod html_table_tests {
    use super::{
        HtmlPreviewPart, html_preview_parts, html_table_grid_line_end, parse_html_table_grid,
    };

    /// Returns `(row_index, col_index, text, colspan, rowspan, is_header)` for
    /// every non-spacer cell in the grid, in document order.
    fn grid_cells(grid: &super::HtmlTableGrid) -> Vec<(usize, usize, String, usize, usize, bool)> {
        let mut out = Vec::new();
        for (row_index, row) in grid.rows.iter().enumerate() {
            let mut col = 0usize;
            for cell in row {
                if cell.is_spacer {
                    col += cell.colspan;
                    continue;
                }
                out.push((
                    row_index,
                    col,
                    cell.content.text.clone(),
                    cell.colspan,
                    cell.rowspan,
                    cell.is_header,
                ));
                col += cell.colspan;
            }
        }
        out
    }

    #[test]
    fn cover_table_weights_content_over_empty_spacers() {
        // The reported cover-sheet table: empty `<th>` frame columns at both
        // edges, content in the middle columns, a full-width banner row at the
        // bottom, and an empty full-width strut row.
        let html = "<table>\n\
<tr><th rowspan=\"5\"></th><th colspan=\"3\"></th><th></th></tr>\n\
<tr><td colspan=\"3\">瀚博载天VA16 AIGC大模型训推一体加速卡</td><td rowspan=\"4\"></td></tr>\n\
<tr><td colspan=\"3\">测试报告</td></tr>\n\
<tr><td>文档版本</td><td colspan=\"2\">01</td></tr>\n\
<tr><td>发布日期</td><td colspan=\"2\">2026-08-10</td></tr>\n\
<tr><td colspan=\"5\"></td></tr>\n\
<tr><td></td><td colspan=\"2\"></td><td></td><td></td></tr>\n\
<tr><td colspan=\"5\">版权所有 瀚博半导体（上海）股份有限公司2026。</td></tr>\n\
</table>";
        let parts = html_preview_parts(html);
        let HtmlPreviewPart::Table { grid } = &parts[0] else {
            panic!("expected a table part, got {parts:?}");
        };
        assert_eq!(grid.columns, 5);
        let weights = super::html_table_column_weights(grid);
        assert_eq!(weights.len(), 5);
        assert!(
            weights
                .iter()
                .all(|weight| weight.is_finite() && *weight > 0f32),
            "weights must be finite and positive, got {weights:?}"
        );
        // The empty frame columns are floored to slivers while the content
        // columns keep the width.
        let content_min = weights[1..=3].iter().copied().fold(f32::MAX, f32::min);
        assert!(
            weights[0] < content_min / 2f32 && weights[4] < content_min / 2f32,
            "empty edge columns must be far narrower than content columns, got {weights:?}"
        );
        // The full-width copyright banner constrains no column: the edge
        // columns stay at the floor even though that row spans all five.
        let floor = (weights[1..=3].iter().copied().fold(0f32, f32::max) * 0.1).clamp(0.75, 3.0);
        assert!(
            (weights[0] - floor).abs() < f32::EPSILON && (weights[4] - floor).abs() < f32::EPSILON,
            "full-width banner must not inflate edge columns, got {weights:?} (floor {floor})"
        );
    }

    #[test]
    fn cover_sheet_label_and_value_use_non_overlapping_grid_lines() {
        // Reported Word cover sheet: a left rowspan strut, a right rowspan
        // strut, and a body row with a label plus a colspan value.
        let html = "<table>\n\
<tr><th rowspan=\"5\"></th><th colspan=\"3\"></th><th></th></tr>\n\
<tr><td colspan=\"3\">瀚博载天VA16 AIGC大模型训推一体加速卡</td><td rowspan=\"4\"></td></tr>\n\
<tr><td colspan=\"3\">测试报告</td></tr>\n\
<tr><td>文档版本</td><td colspan=\"2\">01</td></tr>\n\
<tr><td>发布日期</td><td colspan=\"2\">2026-08-10</td></tr>\n\
<tr><td colspan=\"5\"></td></tr>\n\
<tr><td></td><td colspan=\"2\"></td><td></td><td></td></tr>\n\
</table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        let cells = grid_cells(&grid);
        let version = cells
            .iter()
            .find(|cell| cell.2 == "文档版本")
            .unwrap_or_else(|| panic!("文档版本 missing; got {cells:?}"));
        let value = cells
            .iter()
            .find(|cell| cell.2 == "01")
            .unwrap_or_else(|| panic!("01 missing; got {cells:?}"));
        assert_eq!(version.0, value.0, "label and value share a row");
        assert_ne!(
            version.1, value.1,
            "label and value must occupy different columns, got {cells:?}"
        );
        assert_eq!(
            version.1, 1,
            "文档版本 is column 1 (0-based) after the strut"
        );
        assert_eq!(value.1, 2, "01 starts at column 2");
        assert_eq!(version.3, 1);
        assert_eq!(value.3, 2);

        let version_start = (version.1 + 1) as i16;
        let value_start = (value.1 + 1) as i16;
        let version_end = html_table_grid_line_end(version_start, version.3 as u16);
        let value_end = html_table_grid_line_end(value_start, value.3 as u16);
        assert_eq!((version_start, version_end), (2, 3));
        assert_eq!((value_start, value_end), (3, 5));
        assert!(
            version_end <= value_start || value_end <= version_start,
            "exclusive line ranges must not overlap: {version_start}..{version_end} vs {value_start}..{value_end}"
        );

        let left_strut = cells
            .iter()
            .find(|cell| cell.0 == 0 && cell.1 == 0 && cell.4 == 5)
            .unwrap_or_else(|| panic!("left rowspan=5 strut missing; got {cells:?}"));
        let right_strut = cells
            .iter()
            .find(|cell| cell.0 == 1 && cell.4 == 4)
            .unwrap_or_else(|| panic!("right rowspan=4 strut missing; got {cells:?}"));
        assert_eq!(left_strut.1, 0);
        assert_eq!(right_strut.1, 4);
    }

    #[test]
    fn table_without_visible_content_keeps_equal_weights() {
        let html = "<table><tr><td></td><td></td></tr><tr><td colspan=\"2\"> </td></tr></table>";
        let parts = html_preview_parts(html);
        let HtmlPreviewPart::Table { grid } = &parts[0] else {
            panic!("expected a table part, got {parts:?}");
        };
        assert_eq!(
            super::html_table_column_weights(grid),
            vec![1f32, 1f32],
            "no scorable content yields equal weights"
        );
    }

    #[test]
    fn long_banner_row_constrains_no_column() {
        // A three-column table of short labels plus a very long full-width
        // banner row: the banner must not change column proportions at all,
        // so weights equal those of the same table without the banner.
        let with_banner = "<table>\n\
<tr><td>名称</td><td>数值</td><td>单位</td></tr>\n\
<tr><td>voltage</td><td>0.8</td><td>V</td></tr>\n\
<tr><td colspan=\"3\">averylongunbreakableidentifiervalueusedinbannerposition0123456789</td></tr>\n\
</table>";
        let without_banner = "<table>\n\
<tr><td>名称</td><td>数值</td><td>单位</td></tr>\n\
<tr><td>voltage</td><td>0.8</td><td>V</td></tr>\n\
</table>";
        let mut expected = None;
        for html in [without_banner, with_banner] {
            let parts = html_preview_parts(html);
            let HtmlPreviewPart::Table { grid } = &parts[0] else {
                panic!("expected a table part, got {parts:?}");
            };
            let weights = super::html_table_column_weights(grid);
            match &expected {
                None => expected = Some(weights),
                Some(baseline) => assert_eq!(
                    &weights, baseline,
                    "banner row must not change column weights"
                ),
            }
        }
    }

    #[test]
    fn header_row_visibility_predicate_separates_frame_from_matrix() {
        let frame =
            "<table><tr><th rowspan=\"2\"></th><th colspan=\"3\"></th><th></th></tr></table>";
        let matrix = "<table><tr><th></th><th>峰值电流</th><th>单位</th></tr></table>";
        let body_only = "<table><tr><td>名称</td><td>数值</td></tr></table>";
        for (html, expected) in [(frame, false), (matrix, true), (body_only, false)] {
            let parts = html_preview_parts(html);
            let HtmlPreviewPart::Table { grid } = &parts[0] else {
                panic!("expected a table part, got {parts:?}");
            };
            assert_eq!(
                super::html_table_row_has_visible_header(&grid.rows[0]),
                expected,
                "{html}"
            );
        }
    }

    #[test]
    fn image_bearing_cell_outranks_empty_column() {
        let html = "<table><tr><td><img src=\"a.png\" alt=\"logo\"></td><td></td></tr></table>";
        let parts = html_preview_parts(html);
        let HtmlPreviewPart::Table { grid } = &parts[0] else {
            panic!("expected a table part, got {parts:?}");
        };
        let weights = super::html_table_column_weights(grid);
        assert!(
            weights[0] > weights[1],
            "image column must outweigh the empty column: {weights:?}"
        );
    }

    #[test]
    fn rowspan_three_places_cell_across_rows() {
        // The exact table from the bug report: a `12 V` cell spans three rows.
        let html = "<table>\n\
<tr><th>电源接口</th><th>峰值电流</th><th>最大持续时间</th></tr>\n\
<tr><td rowspan=\"3\">12 V</td><td>20 A</td><td>200 us</td></tr>\n\
<tr><td>17 A</td><td>1 ms</td></tr>\n\
<tr><td>13 A</td><td>5 ms</td></tr>\n\
</table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        assert!(grid.has_rowspan);
        assert_eq!(grid.columns, 3);
        assert_eq!(grid.rows.len(), 4);

        let cells = grid_cells(&grid);
        // The `12 V` cell is a header-spanning body cell at row 1, column 0,
        // colspan 1, rowspan 3.
        let twelve = cells
            .iter()
            .find(|c| c.2 == "12 V")
            .unwrap_or_else(|| panic!("12 V cell missing; got {cells:?}"));
        assert_eq!(twelve.0, 1, "12 V is in row 1");
        assert_eq!(twelve.1, 0, "12 V is in column 0");
        assert_eq!(twelve.3, 1, "12 V colspan is 1");
        assert_eq!(twelve.4, 3, "12 V rowspan is 3");

        // The cells in rows 2 and 3 are shifted to columns 1 and 2.
        let seventeen = cells.iter().find(|c| c.2 == "17 A").unwrap();
        assert_eq!(seventeen.0, 2);
        assert_eq!(seventeen.1, 1, "17 A shifts to column 1");
        let one_ms = cells.iter().find(|c| c.2 == "1 ms").unwrap();
        assert_eq!(one_ms.0, 2);
        assert_eq!(one_ms.1, 2, "1 ms shifts to column 2");
        let thirteen = cells.iter().find(|c| c.2 == "13 A").unwrap();
        assert_eq!(thirteen.0, 3);
        assert_eq!(thirteen.1, 1);

        // Renderer placement uses exclusive 1-based lines. The `12 V` cell
        // occupies column 0 for three rows; following-row cells stay to its right.
        let twelve_start = (twelve.1 + 1) as i16;
        let twelve_col_end = html_table_grid_line_end(twelve_start, twelve.3 as u16);
        let twelve_row_start = (twelve.0 + 1) as i16;
        let twelve_row_end = html_table_grid_line_end(twelve_row_start, twelve.4 as u16);
        assert_eq!((twelve_start, twelve_col_end), (1, 2));
        assert_eq!((twelve_row_start, twelve_row_end), (2, 5));
        let seventeen_start = (seventeen.1 + 1) as i16;
        assert!(
            seventeen_start >= twelve_col_end,
            "17 A must start at or after the 12 V column end, got col line {seventeen_start}"
        );
    }

    #[test]
    fn colspan_widens_cell_across_columns() {
        let html = "<table>\
<tr><th>A</th><th>B</th><th>C</th></tr>\
<tr><td colspan=\"2\">wide</td><td>x</td></tr>\
</table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        assert_eq!(grid.columns, 3);
        let cells = grid_cells(&grid);
        let wide = cells.iter().find(|c| c.2 == "wide").unwrap();
        assert_eq!(wide.0, 1);
        assert_eq!(wide.1, 0);
        assert_eq!(wide.3, 2, "wide cell colspan is 2");
        // The trailing cell lands in column 2.
        let x = cells.iter().find(|c| c.2 == "x").unwrap();
        assert_eq!(x.1, 2);
    }

    #[test]
    fn combined_rowspan_and_colspan() {
        let html = "<table>\
<tr><th>A</th><th>B</th><th>C</th></tr>\
<tr><td rowspan=\"2\" colspan=\"2\">block</td><td>1</td></tr>\
<tr><td>2</td></tr>\
</table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        assert!(grid.has_rowspan);
        let cells = grid_cells(&grid);
        let block = cells.iter().find(|c| c.2 == "block").unwrap();
        assert_eq!(block.1, 0);
        assert_eq!(block.3, 2, "block colspan is 2");
        assert_eq!(block.4, 2, "block rowspan is 2");
        // Row 2 only has one real cell, which lands in column 2 (columns 0/1
        // are still held by the rowspan from above).
        let two = cells.iter().find(|c| c.2 == "2").unwrap();
        assert_eq!(two.0, 2);
        assert_eq!(two.1, 2);
    }

    #[test]
    fn invalid_span_values_fall_back_to_one() {
        let html = "<table>\
<tr><td rowspan=\"zero\">a</td><td colspan=\"-1\">b</td></tr>\
<tr><td>c</td><td>d</td></tr>\
</table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        assert!(!grid.has_rowspan, "zero/negative spans collapse to 1");
        let cells = grid_cells(&grid);
        assert_eq!(cells.len(), 4);
        // Every cell is a single-cell footprint.
        assert!(cells.iter().all(|c| c.3 == 1 && c.4 == 1));
    }

    #[test]
    fn non_numeric_span_falls_back_to_one() {
        let html = "<table><tr><td rowspan=\"wide\">a</td><td>b</td></tr></table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        assert!(!grid.has_rowspan);
    }

    #[test]
    fn malformed_table_returns_none_and_falls_back_to_text() {
        // Not a table at all.
        assert!(parse_html_table_grid("<p>hello</p>").is_none());
        // Nested table is out of scope.
        assert!(parse_html_table_grid("<table><table></table></table>").is_none());
        // An empty table with no rows cannot become a grid.
        assert!(parse_html_table_grid("<table></table>").is_none());

        // A truncated-but-structured table (one open cell) is tolerated and
        // rendered as a single-cell table rather than crashing.
        let parts = html_preview_parts("<table><tr><td>oops");
        assert_eq!(parts.len(), 1, "got {parts:?}");
        assert!(matches!(parts[0], HtmlPreviewPart::Table { .. }));

        // Non-table HTML always goes through the flattener.
        let parts = html_preview_parts("<div>still text</div>");
        assert!(
            parts
                .iter()
                .any(|p| matches!(p, HtmlPreviewPart::Text { .. }))
        );
    }

    /// A raw-HTML fragment that ends inside a tag must not stall the scanner:
    /// pulldown-cmark can end an `Event::Html` piece in the middle of a tag, and
    /// the HTML-block merge re-runs this decomposition on every merged piece. The
    /// watchdog turns a regression into a failure instead of a hung test run.
    #[test]
    fn unterminated_tag_does_not_stall_preview_parts() {
        let (sender, receiver) = std::sync::mpsc::channel::<String>();
        std::thread::spawn(move || {
            let text: String = html_preview_parts("<p>ok</p>\n  <path \n")
                .iter()
                .filter_map(|part| match part {
                    HtmlPreviewPart::Text { text, .. } => Some(text.text.clone()),
                    _ => None,
                })
                .collect();
            let _ = sender.send(text);
        });
        let text = receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("html_preview_parts must terminate on an unterminated tag");
        assert!(
            text.contains("ok"),
            "complete tags must still parse, got {text:?}"
        );
        assert!(
            text.contains("<path"),
            "an unterminated tag must stay literal text, got {text:?}"
        );
    }

    /// The table-grid scanner shares the defect: a fragment that ends inside a
    /// tag must fall back instead of looping.
    #[test]
    fn unterminated_tag_does_not_stall_table_grid() {
        let (sender, receiver) = std::sync::mpsc::channel::<bool>();
        std::thread::spawn(move || {
            let parsed = parse_html_table_grid("<table><tr><td>a</td><td").is_some();
            let _ = sender.send(parsed);
        });
        let parsed = receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("table grid parsing must terminate on an unterminated tag");
        assert!(
            parsed,
            "the complete table rows must still resolve into a grid"
        );
    }

    #[test]
    fn unclosed_cell_tags_are_tolerated() {
        // No closing `</td>`/`</tr>` — browsers auto-close; we should too.
        let html = "<table><tr><th>H1<th>H2<tr><td>a<td>b</table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        let texts: Vec<&str> = grid
            .rows
            .iter()
            .flat_map(|row| row.iter().filter(|c| !c.is_spacer))
            .map(|c| c.content.text.as_str())
            .collect();
        assert_eq!(texts, vec!["H1", "H2", "a", "b"]);
    }

    #[test]
    fn inline_formatting_resolves_inside_cells() {
        let html = "<table><tr><td><strong>bold</strong> and <em>it</em></td></tr></table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        let cell = grid.rows[0]
            .iter()
            .find(|c| !c.is_spacer)
            .expect("a real cell");
        assert_eq!(cell.content.text, "bold and it");
        // The "bold" run carries the bold style.
        let bold_span = cell
            .content
            .spans
            .iter()
            .find(|s| s.text.contains("bold"))
            .expect("bold span");
        assert!(bold_span.style.bold, "bold span should be bold");
        let italic_span = cell
            .content
            .spans
            .iter()
            .find(|s| s.text.contains("it"))
            .expect("italic span");
        assert!(italic_span.style.italic, "it span should be italic");
    }

    #[test]
    fn html_preview_parts_empty_anchor_and_containers_flatten_to_nothing() {
        for html in [
            "<a id=\"english\"></a>",
            "<a name='x'></a>",
            "<a id=\"english\"></a>\n",
            "<div></div>",
            "<span>   </span>",
        ] {
            let parts = html_preview_parts(html);
            assert!(
                parts.is_empty()
                    || parts.iter().all(|part| match part {
                        HtmlPreviewPart::Text { text, .. } => text.text.trim().is_empty(),
                        _ => false,
                    }),
                "{html:?} should carry no visible parts, got {parts:?}"
            );
        }
        let parts = html_preview_parts("<div>内容</div>");
        assert!(
            matches!(&parts[..], [HtmlPreviewPart::Text { text, .. }] if text.text == "内容"),
            "text-bearing container keeps its visible part, got {parts:?}"
        );
    }

    #[test]
    fn html_preview_parts_routes_table_to_table_part() {
        let html = "<table><tr><th>X</th></tr><tr><td>1</td></tr></table>";
        let parts = html_preview_parts(html);
        assert_eq!(parts.len(), 1, "one table part expected, got {parts:?}");
        match &parts[0] {
            HtmlPreviewPart::Table { grid } => {
                assert_eq!(grid.columns, 1);
                assert_eq!(grid.rows.len(), 2);
            }
            other => panic!("expected Table part, got {other:?}"),
        }
    }

    #[test]
    fn html_preview_parts_finds_table_inside_wrapper() {
        let html = "<div align=\"center\"><table><tr><td>A</td></tr></table></div>";
        let parts = html_preview_parts(html);
        assert!(
            parts
                .iter()
                .any(|part| matches!(part, HtmlPreviewPart::Table { .. })),
            "wrapped table should still be a grid, got {parts:?}"
        );
    }

    #[test]
    fn html_preview_parts_keeps_caption_after_table() {
        let html = "<table><tr><td>A</td></tr></table><p>caption</p>";
        let parts = html_preview_parts(html);
        assert!(matches!(parts.first(), Some(HtmlPreviewPart::Table { .. })));
        assert!(
            parts.iter().any(|part| matches!(
                part,
                HtmlPreviewPart::Text { text, .. } if text.text.contains("caption")
            )),
            "suffix caption must remain, got {parts:?}"
        );
    }

    #[test]
    fn html_preview_parts_honors_img_pixel_size() {
        let parts = html_preview_parts(
            "<p align=\"center\"><img src=\"assets/markion-logo.svg\" alt=\"Markion logo\" width=\"128\" height=\"128\"></p>",
        );
        match &parts[0] {
            HtmlPreviewPart::Image {
                url,
                alt,
                centered,
                width,
                height,
                ..
            } => {
                assert_eq!(url, "assets/markion-logo.svg");
                assert_eq!(alt, "Markion logo");
                assert!(*centered);
                assert_eq!(*width, Some(crate::model::HtmlImgLength::Px(128)));
                assert_eq!(*height, Some(crate::model::HtmlImgLength::Px(128)));
            }
            other => panic!("expected sized image, got {other:?}"),
        }
    }

    #[test]
    fn html_badge_image_lines_respect_links_and_authored_boundaries() {
        let parts = html_preview_parts(concat!(
            "<p align=\"center\"><a href=\"release\"><img src=\"a\"></a>\r\n",
            "  <img src=\"b\">\r\n  <a href=\"license\"><img src=\"c\"></a>",
            "<br><img src=\"d\"> label <img src=\"e\"></p>\r\n",
            "<p align=\"center\"><img src=\"f\"><img src=\"g\" align=\"right\">",
            "<img src=\"h\" align=\"right\"></p>",
            "<pre><img src=\"i\">\n<img src=\"j\"></pre>",
        ));
        let images: Vec<_> = parts
            .iter()
            .filter_map(|part| match part {
                HtmlPreviewPart::Image {
                    url,
                    link,
                    continues_image_line,
                    ..
                } => Some((url.as_str(), link.as_deref(), *continues_image_line)),
                _ => None,
            })
            .collect();
        assert_eq!(
            images,
            [
                ("a", Some("release"), false),
                ("b", None, true),
                ("c", Some("license"), true),
                ("d", None, false),
                ("e", None, false),
                ("f", None, false),
                ("g", None, false),
                ("h", None, true),
                ("i", None, false),
                ("j", None, false),
            ]
        );
    }

    #[test]
    fn non_table_html_still_uses_flattener() {
        let parts = html_preview_parts("<p>hello <strong>world</strong></p>");
        assert!(
            parts
                .iter()
                .any(|p| matches!(p, HtmlPreviewPart::Text { .. }))
        );
        assert!(
            !parts
                .iter()
                .any(|p| matches!(p, HtmlPreviewPart::Table { .. }))
        );
    }

    #[test]
    fn header_cells_are_marked() {
        let html = "<table><tr><th>H</th></tr><tr><td>b</td></tr></table>";
        let grid = parse_html_table_grid(html).expect("table should parse");
        let header = grid.rows[0]
            .iter()
            .find(|c| !c.is_spacer)
            .expect("header cell");
        assert!(header.is_header);
        let body = grid.rows[1]
            .iter()
            .find(|c| !c.is_spacer)
            .expect("body cell");
        assert!(!body.is_header);
    }

    #[test]
    fn html_preview_parts_headings_lists_pre_align_underline_and_color() {
        let parts = html_preview_parts(
            "<h1>Title</h1><ul><li>one</li></ul><ol><li>two</li></ol>\
<pre>  spaced\nline</pre><p align=\"right\"><u>under</u></p>\
<span style=\"color:#cc0000\">red</span>\
<span style=\"color:rgb(0, 128, 0)\">green</span>\
<span style=\"color:url(evil)\">ignored</span>",
        );
        let heading = parts.iter().find_map(|part| match part {
            HtmlPreviewPart::Text {
                text,
                heading_level,
                ..
            } if text.text.contains("Title") => Some(*heading_level),
            _ => None,
        });
        assert_eq!(heading, Some(Some(1)));

        let disc = parts.iter().find_map(|part| match part {
            HtmlPreviewPart::Text {
                text, list_marker, ..
            } if text.text.contains("one") => Some(*list_marker),
            _ => None,
        });
        assert_eq!(disc, Some(Some(super::HtmlListMarker::Disc)));

        let numbered = parts.iter().find_map(|part| match part {
            HtmlPreviewPart::Text {
                text, list_marker, ..
            } if text.text.contains("two") => Some(*list_marker),
            _ => None,
        });
        assert_eq!(numbered, Some(Some(super::HtmlListMarker::Decimal(1))));

        let pre = parts
            .iter()
            .find_map(|part| match part {
                HtmlPreviewPart::Text { text, pre, .. } if *pre => Some(text.text.as_str()),
                _ => None,
            })
            .expect("pre part");
        assert!(
            pre.contains("  spaced"),
            "pre keeps leading spaces: {pre:?}"
        );
        assert!(pre.contains('\n') || pre.contains("spaced"), "{pre:?}");

        let right = parts.iter().find(|part| match part {
            HtmlPreviewPart::Text { text, .. } => text.text.contains("under"),
            _ => false,
        });
        match right {
            Some(HtmlPreviewPart::Text { text, align, .. }) => {
                assert_eq!(*align, super::HtmlAlign::End);
                assert!(
                    text.spans.iter().any(|span| span.style.underline),
                    "underline flag, got {:?}",
                    text.spans
                );
            }
            other => panic!("expected right-aligned underlined text, got {other:?}"),
        }

        let red = parts.iter().find_map(|part| match part {
            HtmlPreviewPart::Text { text, .. } => text
                .spans
                .iter()
                .find(|span| span.text.contains("red"))
                .map(|span| span.style.color),
            _ => None,
        });
        assert_eq!(red, Some(Some(0xcc0000)));

        let green = parts.iter().find_map(|part| match part {
            HtmlPreviewPart::Text { text, .. } => text
                .spans
                .iter()
                .find(|span| span.text.contains("green"))
                .map(|span| span.style.color),
            _ => None,
        });
        assert_eq!(green, Some(Some(0x008000)));

        let ignored = parts.iter().find_map(|part| match part {
            HtmlPreviewPart::Text { text, .. } => text
                .spans
                .iter()
                .find(|span| span.text.contains("ignored"))
                .map(|span| span.style.color),
            _ => None,
        });
        assert_eq!(ignored, Some(None));
    }

    #[test]
    fn html_table_cell_parses_image_and_link() {
        let html = "<table><tr>\
<td><img src=\"pic.png\" alt=\"P\" width=\"32\"></td>\
<td><a href=\"https://example.com\">go</a></td>\
</tr></table>";
        let grid = parse_html_table_grid(html).expect("table");
        let image_cell = grid.rows[0]
            .iter()
            .find(|cell| cell.image.is_some())
            .expect("image cell");
        let image = image_cell.image.as_ref().unwrap();
        assert_eq!(image.url, "pic.png");
        assert_eq!(image.alt, "P");
        assert_eq!(image.width, Some(crate::model::HtmlImgLength::Px(32)));

        let link_cell = grid.rows[0]
            .iter()
            .find(|cell| cell.content.text.contains("go"))
            .expect("link cell");
        assert!(
            link_cell.content.spans.iter().any(
                |span| span.text == "go" && span.link.as_deref() == Some("https://example.com")
            )
        );
    }
}

#[cfg(test)]
mod heading_anchor_and_toc_tests {
    use super::{
        document_heading_fragment, heading_anchor_base, is_toc_marker, slugify,
        uniquify_heading_anchors,
    };
    use crate::model::Heading;

    #[test]
    fn slugify_keeps_unicode_letters_and_collapses_punctuation() {
        assert_eq!(slugify("Hello World"), "hello-world");
        assert_eq!(slugify("中文标题"), "中文标题");
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(slugify(""), "");
    }

    #[test]
    fn heading_anchor_prefers_authored_id_and_section_fallback() {
        assert_eq!(heading_anchor_base(Some("custom"), "Hello"), "custom");
        assert_eq!(heading_anchor_base(Some("  "), "Hello"), "hello");
        assert_eq!(heading_anchor_base(None, ""), "section");
        assert_eq!(heading_anchor_base(None, "中文标题"), "中文标题");
    }

    #[test]
    fn uniquify_heading_anchors_appends_numeric_suffixes() {
        let mut headings = vec![
            Heading {
                level: 1,
                title: "Hello".into(),
                anchor: "hello".into(),
                offset: 0,
            },
            Heading {
                level: 2,
                title: "Hello".into(),
                anchor: "hello".into(),
                offset: 10,
            },
        ];
        uniquify_heading_anchors(&mut headings);
        assert_eq!(headings[0].anchor, "hello");
        assert_eq!(headings[1].anchor, "hello-1");
    }

    #[test]
    fn toc_marker_is_exactly_the_token() {
        assert!(is_toc_marker("[TOC]"));
        assert!(is_toc_marker("  [toc]\n"));
        assert!(!is_toc_marker("[TOC] more"));
        assert!(!is_toc_marker("[toc]: https://example.com"));
    }

    #[test]
    fn document_heading_fragment_accepts_bare_hashes() {
        assert_eq!(document_heading_fragment("#hello"), Some("hello".into()));
        assert_eq!(
            document_heading_fragment("#%E4%B8%AD%E6%96%87"),
            Some("中文".into())
        );
        assert_eq!(document_heading_fragment("https://example.com#hello"), None);
        assert_eq!(document_heading_fragment("#"), None);
    }
}

#[cfg(test)]
mod derived_work_gates {
    use std::collections::HashSet;

    use super::{
        HtmlPreviewPart, MAX_TABLE_SPAN, html_preview_parts, html_table_grid_line_end,
        parse_html_table_grid, uniquify_heading_anchors,
    };
    use crate::model::Heading;
    use crate::work_counters::{WorkCounter, take};

    fn heading(anchor: &str) -> Heading {
        Heading {
            level: 1,
            title: anchor.to_string(),
            anchor: anchor.to_string(),
            offset: 0,
        }
    }

    /// The probe-based uniquification this change replaced, kept as the
    /// behavioral reference the new anchors must reproduce.
    fn probe_based_reference(headings: &mut [Heading]) {
        let mut used: HashSet<String> = HashSet::new();
        for heading in headings {
            let base = heading.anchor.clone();
            let mut candidate = base.clone();
            let mut suffix = 1;
            while !used.insert(candidate.clone()) {
                candidate = format!("{base}-{suffix}");
                suffix += 1;
            }
            heading.anchor = candidate;
        }
    }

    #[test]
    fn heading_anchor_uniquification_matches_the_probe_based_result() {
        let bases = [
            "a", "a", "a-1", "a", "b", "a", "a-2", "a", "section", "section", "a-1", "a-1", "a",
        ];
        let mut expected: Vec<Heading> = bases.iter().map(|base| heading(base)).collect();
        probe_based_reference(&mut expected);
        let mut actual: Vec<Heading> = bases.iter().map(|base| heading(base)).collect();
        uniquify_heading_anchors(&mut actual);
        let expected_anchors: Vec<&str> =
            expected.iter().map(|item| item.anchor.as_str()).collect();
        let actual_anchors: Vec<&str> = actual.iter().map(|item| item.anchor.as_str()).collect();
        assert_eq!(actual_anchors, expected_anchors);
        // Spot-check the sequence so the reference itself stays honest.
        assert_eq!(expected_anchors[0..4], ["a", "a-1", "a-1-1", "a-2"]);
    }

    #[test]
    fn heading_anchor_uniquification_stays_linear() {
        let mut headings: Vec<Heading> = (0..4000).map(|_| heading("a")).collect();
        headings.push(heading("a-1"));
        headings.extend((0..50).map(|_| heading("a")));
        take(WorkCounter::AnchorCandidates);
        uniquify_heading_anchors(&mut headings);
        let candidates = take(WorkCounter::AnchorCandidates);
        assert_eq!(headings[0].anchor, "a");
        assert_eq!(headings[1].anchor, "a-1");
        assert_eq!(headings[3999].anchor, "a-3999");
        // The counter must see every heading plus the suffixes it handed out; a
        // probe-based rewrite reports nothing and fails the lower bound.
        assert!(
            candidates >= headings.len() as u64,
            "uniquification must report the candidates it considered, saw {candidates}"
        );
        assert!(
            candidates <= 3 * headings.len() as u64,
            "uniquification must stay linear, saw {candidates} for {} headings",
            headings.len()
        );
    }

    #[test]
    fn malformed_html_scan_work_is_bounded_in_fragments_and_cells() {
        for count in [512, 4096] {
            let tail = "<".repeat(count);
            let quoted = format!("{tail}x title=\"a<b>ok</b>");
            for input in [
                tail.clone(),
                quoted,
                format!("<table><tr><td>{tail}"),
                "<script>".repeat(count),
                "<style>".repeat(count),
            ] {
                take(WorkCounter::HtmlScanBytes);
                let parts = html_preview_parts(&input);
                let examined = take(WorkCounter::HtmlScanBytes);
                assert!(
                    (count as u64..=8 * input.len() as u64).contains(&examined),
                    "examined {examined} bytes for {} input bytes",
                    input.len()
                );
                if input == tail {
                    assert!(
                        matches!(&parts[..], [HtmlPreviewPart::Text { text, .. }] if text.text == tail)
                    );
                } else if input.starts_with("<table>") {
                    assert!(
                        matches!(&parts[..], [HtmlPreviewPart::Table { grid }] if grid.rows[0][0].content.text == tail)
                    );
                } else if input.ends_with("</b>") {
                    assert!(matches!(&parts[..], [HtmlPreviewPart::Text { text, .. }]
                        if text.text.ends_with("aok") && text.spans.last().unwrap().style.bold));
                } else {
                    assert!(parts.is_empty());
                }
            }
        }
    }

    #[test]
    fn malformed_html_scan_preserves_quotes_and_recovery() {
        for (html, expected) in [
            ("<script\n", "<script"),
            ("<div\n", "<div"),
            ("<p title='1 > 0'>ok</p>", "ok"),
            ("<bad x='甲<strong>乙</strong><i>丙</i>", "<bad x='甲乙丙"),
            ("<bad x=\"甲<b title='>'>乙</b>", "<bad x=\"甲乙"),
        ] {
            assert_eq!(super::html_preview_plain_text(html), expected);
        }
    }

    #[test]
    fn malformed_html_scan_matches_independent_tag_lookahead() {
        // Exhaust all short combinations of the four bytes that affect tag
        // boundaries. Compare with retrying every candidate from scratch.
        for mut bits in 0..4usize.pow(8) {
            let mut input = String::from("<");
            for _ in 0..8 {
                input.push(['<', '>', '\'', '"'][bits % 4]);
                bits /= 4;
            }
            let mut found = super::HtmlTokens::new(&input).filter_map(|token| match token {
                super::HtmlToken::Tag(tag) => Some(tag),
                super::HtmlToken::Text(_) => None,
            });
            let mut cursor = 0;
            while cursor < input.len() {
                if input.as_bytes()[cursor] == b'<'
                    && let Some(end) = super::find_html_tag_end(&input, cursor)
                {
                    assert_eq!(found.next(), Some(&input[cursor..end]), "{input}");
                    cursor = end;
                } else {
                    cursor += 1;
                }
            }
            assert!(found.next().is_none(), "{input}");
        }
    }

    #[test]
    fn table_scan_work_stays_linear_for_one_block_with_many_tables() {
        let mut html = String::from("<div>\n");
        for index in 0..400 {
            html.push_str(&format!("<table><tr><td>{index}</td></tr></table>\n"));
        }
        html.push_str("</div>\n");
        take(WorkCounter::HtmlScanBytes);
        let parts = html_preview_parts(&html);
        let examined = take(WorkCounter::HtmlScanBytes);
        let tables = parts
            .iter()
            .filter(|part| matches!(part, HtmlPreviewPart::Table { .. }))
            .count();
        assert_eq!(tables, 400, "every table must still resolve to a grid part");
        // The scan must report the bytes it examined (at least one needle per
        // resolved table, since the table parser consumes the table bodies); a
        // copy-based scan reports none and fails this bound.
        assert!(
            examined >= 6 * tables as u64,
            "scan must report examined bytes, saw {examined} for {tables} tables"
        );
        assert!(
            examined <= 8 * html.len() as u64 + 64 * tables as u64,
            "scan work must stay linear, saw {examined} for {} bytes",
            html.len()
        );
    }

    #[test]
    fn out_of_range_spans_are_clamped_before_any_allocation() {
        for value in ["1001", "100000", "10000000", "18446744073709551615"] {
            let html = format!("<table><tr><td colspan=\"{value}\">x</td><td>y</td></tr></table>");
            let grid = parse_html_table_grid(&html).expect("table should still parse");
            let cell = grid
                .rows
                .first()
                .and_then(|row| row.first())
                .expect("placed cell");
            assert_eq!(
                cell.colspan, MAX_TABLE_SPAN,
                "colspan {value} must clamp to the supported maximum"
            );
            assert!(
                grid.columns <= MAX_TABLE_SPAN + 1,
                "grid columns must stay bounded, saw {} for colspan {value}",
                grid.columns
            );
        }
        let html = "<table><tr><td rowspan=\"18446744073709551615\">x</td><td>y</td></tr></table>";
        let grid = parse_html_table_grid(html).expect("table should still parse");
        let cell = grid
            .rows
            .first()
            .and_then(|row| row.first())
            .expect("placed cell");
        assert_eq!(cell.rowspan, MAX_TABLE_SPAN);
    }

    #[test]
    fn grid_line_end_stays_ordered_for_out_of_range_spans() {
        assert_eq!(html_table_grid_line_end(1, 2), 3);
        for span in [32768u16, 40000, u16::MAX] {
            let end = html_table_grid_line_end(1, span);
            assert!(
                end > 1,
                "span {span} must keep the end line after the start line, got {end}"
            );
        }
    }
}
