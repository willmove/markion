use super::*;

mod table_rows;
use table_rows::sticky_table_rows;

#[cfg(test)]
thread_local! {
    pub(super) static PREVIEW_TEXT_LAYOUTS: std::cell::RefCell<Option<Vec<(usize, TextLayout)>>> =
        const { std::cell::RefCell::new(None) };
}

pub(super) fn read_mode_preview_is_constrained(
    view_mode: ViewMode,
    preview_adaptive_width: bool,
) -> bool {
    matches!(view_mode, ViewMode::Read | ViewMode::VisualEdit) && !preview_adaptive_width
}

pub(super) fn view_mode_status_message(view_mode: ViewMode) -> Msg {
    match view_mode {
        ViewMode::Edit => Msg::StatusEditMode,
        ViewMode::VisualEdit => Msg::StatusVisualEditMode,
        ViewMode::Split => Msg::StatusSplitPreviewMode,
        ViewMode::Read => Msg::StatusReadMode,
    }
}

pub(super) fn assign_view_mode(current: &mut ViewMode, target: ViewMode) {
    *current = target;
}

/// The view mode the layout should render for a tab of `kind`: data-text
/// documents have no Markdown derivation, so every non-source mode clamps to
/// `Edit`. The stored app-level mode is untouched by this clamp and resumes
/// when a Markdown/plain-text tab becomes active again.
pub(super) fn effective_view_mode(view_mode: ViewMode, kind: DocumentKind) -> ViewMode {
    if kind.is_source_only() {
        ViewMode::Edit
    } else if kind.is_diagram() {
        match view_mode {
            ViewMode::VisualEdit => ViewMode::Split,
            other => other,
        }
    } else {
        view_mode
    }
}

pub(super) fn view_mode_pane_widths(view_mode: ViewMode, split_ratio: f32) -> (f32, f32) {
    match view_mode {
        ViewMode::Edit | ViewMode::VisualEdit => (1.0, 0.0),
        ViewMode::Split => (split_ratio, 1.0 - split_ratio),
        ViewMode::Read => (0.0, 1.0),
    }
}

/// Whether source-mapped scroll coupling should run this frame. It is active
/// only in Split Preview, the sole mode where both panes are visible.
pub(super) fn sync_scroll_is_active(view_mode: ViewMode, sync_scroll: bool) -> bool {
    matches!(view_mode, ViewMode::Split) && sync_scroll
}

pub(super) fn sync_scroll_mapping_is_current(
    document_version: u64,
    source_layout_key: Option<SourceLayoutKey>,
    preview_reflects_version: Option<u64>,
    has_preview_blocks: bool,
) -> bool {
    source_layout_key.is_some_and(|key| key.version == document_version)
        && preview_reflects_version == Some(document_version)
        && has_preview_blocks
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PreviewScrollAnchor {
    Start,
    End,
    Block { item_ix: usize },
}

pub(super) const SYNC_SCROLL_PIXEL_EPSILON: f32 = 1.0;

/// Return the preview-list row for the exact outline heading source offset.
///
/// Outline headings and preview heading blocks are derived from the same
/// Markdown source positions. Matching that identity avoids ambiguities from
/// duplicate titles or generated anchors and keeps this click-time lookup free
/// of parsing or additional cached state.
pub(super) fn preview_heading_index_for_source_offset(
    blocks: &[PreviewBlock],
    heading_offset: usize,
) -> Option<usize> {
    blocks.iter().position(|block| {
        matches!(
            block,
            PreviewBlock::Heading { source_range, .. }
                if source_range.start == heading_offset
        )
    })
}

/// Find the preview row that owns `source_offset`. Gaps with no rendered row
/// collapse to the following row boundary; leading/trailing gaps become the
/// document boundaries.
pub(super) fn preview_anchor_for_source_offset(
    blocks: &[PreviewBlock],
    source_offset: usize,
    document_len: usize,
) -> Option<PreviewScrollAnchor> {
    if blocks.is_empty() {
        return None;
    }
    if source_offset == 0 {
        return Some(PreviewScrollAnchor::Start);
    }
    if source_offset >= document_len {
        return Some(PreviewScrollAnchor::End);
    }
    if source_offset < blocks[0].source_range().start {
        return Some(PreviewScrollAnchor::Start);
    }
    let item_ix = blocks.partition_point(|block| block.source_range().end <= source_offset);
    if item_ix >= blocks.len() {
        Some(PreviewScrollAnchor::End)
    } else {
        Some(PreviewScrollAnchor::Block { item_ix })
    }
}

pub(super) fn sync_interval_progress(value: f32, start: f32, end: f32) -> f32 {
    let extent = end - start;
    if extent <= SYNC_SCROLL_PIXEL_EPSILON {
        return 0.;
    }
    ((value - start) / extent).clamp(0., 1.)
}

pub(super) fn sync_interpolate(start: f32, end: f32, progress: f32) -> f32 {
    start + (end - start) * progress.clamp(0., 1.)
}

fn preview_position_changed(left: SyncPreviewPosition, right: SyncPreviewPosition) -> bool {
    left.item_ix != right.item_ix
        || (left.offset_in_item - right.offset_in_item).abs() > SYNC_SCROLL_PIXEL_EPSILON
}

/// Resolve the current driver while consuming one expected follower write.
/// Explicit interaction wins; a deferred driver wins over raw geometry drift;
/// otherwise exactly one changed pane may drive.
pub(super) fn select_sync_scroll_driver(
    state: &mut SyncScrollState,
    editor_offset: f32,
    preview_position: SyncPreviewPosition,
) -> Option<PaneScrollTarget> {
    let explicit = state.driver_hint.take();
    let mut suppress_editor = false;
    let mut suppress_preview = false;
    if let Some(expected) = state.expected_follower.take() {
        state.expected_follower_retried = false;
        match expected {
            ExpectedSyncFollower::Editor(expected_offset) => {
                suppress_editor = explicit != Some(PaneScrollTarget::Editor)
                    || (editor_offset - expected_offset).abs() <= SYNC_SCROLL_PIXEL_EPSILON;
            }
            ExpectedSyncFollower::Preview(expected_position) => {
                suppress_preview = explicit != Some(PaneScrollTarget::Preview)
                    || !preview_position_changed(preview_position, expected_position);
            }
        }
    }

    let editor_changed = state
        .last_editor_offset
        .is_some_and(|previous| (previous - editor_offset).abs() > SYNC_SCROLL_PIXEL_EPSILON)
        && !suppress_editor;
    let preview_changed = state
        .last_preview_position
        .is_some_and(|previous| preview_position_changed(previous, preview_position))
        && !suppress_preview;
    let deferred = if explicit.is_none() {
        state.deferred_driver.take()
    } else {
        state.deferred_driver = None;
        None
    };
    let driver = explicit
        .or(deferred)
        .or(match (editor_changed, preview_changed) {
            (true, false) => Some(PaneScrollTarget::Editor),
            (false, true) => Some(PaneScrollTarget::Preview),
            _ => None,
        });
    state.last_editor_offset = Some(editor_offset);
    state.last_preview_position = Some(preview_position);
    driver
}

/// Clamp a byte offset to a UTF-8 char boundary within `run_text`.
pub(super) fn clamp_preview_offset(run_text: &str, offset: usize) -> usize {
    let mut offset = offset.min(run_text.len());
    while offset < run_text.len() && !run_text.is_char_boundary(offset) {
        offset += 1;
    }
    if offset > run_text.len() {
        return run_text.len();
    }
    while offset > 0 && !run_text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Normalize a preview selection range against `run_text`, clamping to UTF-8
/// char boundaries and ensuring `start <= end`.
pub(super) fn normalize_preview_selection_range(
    run_text: &str,
    range: Range<usize>,
) -> Range<usize> {
    let start = clamp_preview_offset(run_text, range.start.min(range.end));
    let end = clamp_preview_offset(run_text, range.start.max(range.end));
    start..end
}

/// Plain text of a single selectable run inside a preview block.
pub(super) fn preview_run_plain_text(
    block: &PreviewBlock,
    run_id: PreviewTextRunId,
) -> Option<String> {
    match (block, run_id) {
        (
            PreviewBlock::Heading { text, .. }
            | PreviewBlock::Paragraph { text, .. }
            | PreviewBlock::ListItem { text, .. }
            | PreviewBlock::FootnoteDefinition { text, .. }
            | PreviewBlock::DefinitionTerm { text, .. }
            | PreviewBlock::DefinitionDetail { text, .. },
            PreviewTextRunId::Body,
        ) => Some(text.text.clone()),
        (PreviewBlock::BlockQuote { children, .. }, PreviewTextRunId::QuoteChild(index)) => {
            children.get(index).map(|child| child.plain_text())
        }
        (
            PreviewBlock::BlockQuote { children, .. },
            PreviewTextRunId::QuoteTableCell { child, row, col },
        ) => preview_run_plain_text(
            children.get(child)?,
            PreviewTextRunId::TableCell { row, col },
        ),
        (PreviewBlock::CodeBlock { code, .. }, PreviewTextRunId::CodeBody) => Some(code.clone()),
        (PreviewBlock::CodeBlock { code, .. }, PreviewTextRunId::CodeLine(line_index)) => {
            code.lines().nth(line_index).map(|line| line.to_string())
        }
        (PreviewBlock::MathBlock { authored, .. }, PreviewTextRunId::MathLatex) => {
            Some(authored.clone())
        }
        (PreviewBlock::Html { html, .. }, PreviewTextRunId::HtmlText) => {
            Some(html_preview_plain_text(html))
        }
        (PreviewBlock::Table { rows, .. }, PreviewTextRunId::TableCell { row, col }) => rows
            .get(row)
            .and_then(|r| r.get(col))
            .map(|cell| cell.text.clone()),
        _ => None,
    }
}

/// Document-order list of selectable runs for a preview block.
pub(super) fn preview_block_runs(block: &PreviewBlock) -> Vec<PreviewTextRunId> {
    match block {
        PreviewBlock::Heading { .. }
        | PreviewBlock::Paragraph { .. }
        | PreviewBlock::ListItem { .. }
        | PreviewBlock::FootnoteDefinition { .. }
        | PreviewBlock::DefinitionTerm { .. }
        | PreviewBlock::DefinitionDetail { .. } => vec![PreviewTextRunId::Body],
        PreviewBlock::BlockQuote { children, .. } => {
            let mut runs = Vec::new();
            for (child, block) in children.iter().enumerate() {
                match block {
                    PreviewBlock::Table { rows, .. } => {
                        runs.extend(preview_table_runs(rows, Some(child)))
                    }
                    _ if !block.plain_text().is_empty() => {
                        runs.push(PreviewTextRunId::QuoteChild(child))
                    }
                    _ => {}
                }
            }
            runs
        }
        PreviewBlock::CodeBlock { .. } => vec![PreviewTextRunId::CodeBody],
        PreviewBlock::MathBlock { .. } => vec![PreviewTextRunId::MathLatex],
        PreviewBlock::Html { html, .. } => (!html_preview_plain_text(html).is_empty())
            .then_some(PreviewTextRunId::HtmlText)
            .into_iter()
            .collect(),
        PreviewBlock::Image { .. } => Vec::new(),
        PreviewBlock::Table { rows, .. } => preview_table_runs(rows, None).collect(),
        PreviewBlock::Rule { .. } | PreviewBlock::TableOfContents { .. } => Vec::new(),
    }
}

fn preview_table_run(quote_child: Option<usize>, row: usize, col: usize) -> PreviewTextRunId {
    match quote_child {
        Some(child) => PreviewTextRunId::QuoteTableCell { child, row, col },
        None => PreviewTextRunId::TableCell { row, col },
    }
}

fn preview_table_runs(
    rows: &[Vec<RichText>],
    quote_child: Option<usize>,
) -> impl Iterator<Item = PreviewTextRunId> + '_ {
    rows.iter().enumerate().flat_map(move |(row, columns)| {
        (0..columns.len()).map(move |col| preview_table_run(quote_child, row, col))
    })
}

fn footnote_tooltip_text(app: &MarkionApp, label: &str) -> Option<SharedString> {
    app.active_tab()
        .document
        .footnote_definition_text(label)
        .filter(|text| !text.trim().is_empty())
        .map(SharedString::from)
}

fn with_footnote_tooltip(
    app: &MarkionApp,
    label: Option<&str>,
    child: gpui::AnyElement,
    element_id: ElementId,
) -> gpui::AnyElement {
    let Some(label) = label else {
        return child;
    };
    let Some(text) = footnote_tooltip_text(app, label) else {
        return child;
    };
    let palette = app.palette();
    div()
        .id(element_id)
        .tooltip(move |_, cx| {
            cx.new(|_| FootnoteTooltip {
                palette,
                text: text.clone(),
            })
            .into()
        })
        .child(child)
        .into_any_element()
}

fn document_toc_view(
    app: &MarkionApp,
    selector_prefix: &'static str,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let headings = app.active_tab().document.outline();
    div()
        .debug_selector(move || selector_prefix.to_string())
        .mb_3()
        .py_2()
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(0xcbd5e1))
        .bg(rgb(0xf8fafc))
        .children(headings.into_iter().enumerate().map(|(index, heading)| {
            let offset = heading.offset;
            let title = heading.title.clone();
            let indent = heading.level.saturating_sub(1) as f32 * 16.;
            let selector = format!("{selector_prefix}-heading-{index}");
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector.clone())
                .ml(px(indent))
                .py(px(3.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(rgb(PREVIEW_LINK_COLOR))
                .cursor(CursorStyle::PointingHand)
                .hover(|style| style.bg(rgba(0x2563eb22)))
                .child(title)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        let focus_handle = app.focus_handle.clone();
                        window.focus(&focus_handle, cx);
                        app.navigate_to_outline_heading(offset, cx);
                    }),
                )
        }))
}

struct FootnoteTooltip {
    palette: ThemePalette,
    text: SharedString,
}

impl Render for FootnoteTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_1()
            .px_2()
            .max_w(px(360.))
            .rounded_md()
            .border_1()
            .border_color(self.palette.border)
            .bg(self.palette.panel_bg)
            .text_size(px(12.))
            .text_color(self.palette.text)
            .child(self.text.clone())
    }
}

/// Canonical rendered-text runs searched in Read mode. This deliberately
/// differs from selection runs: authored math is selectable as a fallback,
/// but it is a non-text rendered atom and therefore is not searchable. Code
/// uses one canonical body run so line-number presentation cannot duplicate
/// results.
pub(super) fn preview_search_runs(block: &PreviewBlock) -> Vec<PreviewTextRunId> {
    preview_block_runs(block)
        .into_iter()
        .filter(|run_id| {
            !matches!(
                run_id,
                PreviewTextRunId::MathLatex | PreviewTextRunId::CodeLine(_)
            )
        })
        .collect()
}

pub(super) fn preview_search_matches(
    blocks: &[PreviewBlock],
    pattern: &SearchPattern,
) -> Vec<PreviewSearchMatch> {
    let mut matches = Vec::new();
    for (block_index, block) in blocks.iter().enumerate() {
        for run_id in preview_search_runs(block) {
            let Some(text) = preview_run_plain_text(block, run_id) else {
                continue;
            };
            matches.extend(pattern.find_ranges(&text).into_iter().map(|range| {
                PreviewSearchMatch {
                    block_index,
                    run_id,
                    range,
                }
            }));
        }
    }
    matches
}

/// Search ranges to paint for a displayed preview run. Canonical code-body
/// ranges are translated into line-local ranges when line-number mode splits
/// the block into separate shaped lines.
pub(super) fn active_preview_search_ranges(
    app: &MarkionApp,
    block_index: usize,
    run_id: PreviewTextRunId,
    run_text: &str,
) -> Vec<(Range<usize>, bool)> {
    if !app.search_visible || !matches!(app.view_mode, ViewMode::Read) {
        return Vec::new();
    }
    let current = app.current_search_index;
    let mut ranges = Vec::new();
    for (index, target) in app.search_matches.iter().enumerate() {
        let SearchTarget::ReadPreview(target) = target else {
            continue;
        };
        if target.block_index != block_index {
            continue;
        }
        if target.run_id == run_id {
            ranges.push((
                normalize_preview_selection_range(run_text, target.range.clone()),
                current == Some(index),
            ));
            continue;
        }
        if target.run_id == PreviewTextRunId::CodeBody
            && let PreviewTextRunId::CodeLine(line_index) = run_id
        {
            let Some(block) = app.active_tab().preview_list_blocks.get(block_index) else {
                continue;
            };
            let Some(code) = preview_run_plain_text(block, PreviewTextRunId::CodeBody) else {
                continue;
            };
            let mut line_start = 0usize;
            for (code_line_index, line) in code.split('\n').enumerate() {
                let line_end = line_start + line.len();
                if code_line_index == line_index {
                    let start = target.range.start.max(line_start);
                    let end = target.range.end.min(line_end);
                    if start <= end
                        && target.range.start <= line_end
                        && target.range.end >= line_start
                    {
                        ranges.push((start - line_start..end - line_start, current == Some(index)));
                    }
                    break;
                }
                line_start = line_end + 1;
            }
        }
    }
    ranges.retain(|(range, _)| range.start <= range.end && range.end <= run_text.len());
    ranges
}

/// Byte range to highlight inside `run_id` for a free-range selection, if any.
pub(super) fn preview_run_highlight_range(
    selection: &PreviewSelection,
    block_index: usize,
    run_id: PreviewTextRunId,
    run_text: &str,
) -> Option<Range<usize>> {
    let run_len = run_text.len();
    let (start, end) = selection.ordered_carets();
    let caret = PreviewCaret {
        block_index,
        run_id,
        offset: 0,
    };
    let caret_end = PreviewCaret {
        block_index,
        run_id,
        offset: run_len,
    };
    // Run entirely before or after the selection.
    if caret_end.cmp_doc_order(start) != std::cmp::Ordering::Greater
        || caret.cmp_doc_order(end) != std::cmp::Ordering::Less
    {
        return None;
    }
    let range_start = if start.block_index == block_index && start.run_id == run_id {
        start.offset.min(run_len)
    } else {
        0
    };
    let range_end = if end.block_index == block_index && end.run_id == run_id {
        end.offset.min(run_len)
    } else {
        run_len
    };
    let range = normalize_preview_selection_range(run_text, range_start..range_end);
    if range.is_empty() { None } else { Some(range) }
}

/// Plain text for a free-range preview selection across contiguous runs.
pub(super) fn preview_selection_plain_text(
    selection: &PreviewSelection,
    blocks: &[PreviewBlock],
) -> Option<String> {
    if selection.is_empty_carets() {
        return None;
    }
    let (start, end) = selection.ordered_carets();
    if start.block_index >= blocks.len() || end.block_index >= blocks.len() {
        return None;
    }
    let mut parts = Vec::new();
    for (block_index, block) in blocks
        .iter()
        .enumerate()
        .take(end.block_index + 1)
        .skip(start.block_index)
    {
        let runs = preview_block_runs(block);
        for run_id in runs {
            let Some(text) = preview_run_plain_text(block, run_id) else {
                continue;
            };
            let run_start = PreviewCaret {
                block_index,
                run_id,
                offset: 0,
            };
            let run_end = PreviewCaret {
                block_index,
                run_id,
                offset: text.len(),
            };
            if run_end.cmp_doc_order(start) != std::cmp::Ordering::Greater
                || run_start.cmp_doc_order(end) != std::cmp::Ordering::Less
            {
                continue;
            }
            let from = if start.block_index == block_index && start.run_id == run_id {
                clamp_preview_offset(&text, start.offset)
            } else {
                0
            };
            let to = if end.block_index == block_index && end.run_id == run_id {
                clamp_preview_offset(&text, end.offset)
            } else {
                text.len()
            };
            if from < to {
                parts.push(text[from..to].to_string());
            }
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
    }
}

/// Whether Copy should prefer the preview selection over the source editor.
pub(super) fn preview_selection_takes_copy_precedence(
    preview: Option<&PreviewSelection>,
    blocks: &[PreviewBlock],
) -> bool {
    preview.is_some_and(|selection| preview_selection_plain_text(selection, blocks).is_some())
}

/// Drop a preview selection when either caret's block index is out of range.
pub(super) fn invalidate_preview_selection_if_stale(
    selection: Option<PreviewSelection>,
    block_count: usize,
) -> Option<PreviewSelection> {
    match selection {
        Some(sel) if sel.anchor.block_index < block_count && sel.head.block_index < block_count => {
            Some(sel)
        }
        _ => None,
    }
}

/// Source Markdown for the blocks covered by a preview selection.
pub(super) fn preview_selection_markdown(
    selection: &PreviewSelection,
    blocks: &[PreviewBlock],
    document: &str,
) -> Option<String> {
    if selection.is_empty_carets() {
        return None;
    }
    let (start, end) = selection.ordered_carets();
    if start.block_index >= blocks.len() || end.block_index >= blocks.len() {
        return None;
    }
    let mut slices = Vec::new();
    for block in blocks
        .iter()
        .take(end.block_index + 1)
        .skip(start.block_index)
    {
        let range = preview_block_source_range(block)?;
        if range.start >= document.len() {
            continue;
        }
        let end_byte = range.end.min(document.len());
        let start_byte = range.start.min(end_byte);
        if start_byte < end_byte {
            slices.push(document[start_byte..end_byte].trim_end().to_string());
        }
    }
    if slices.is_empty() {
        None
    } else {
        Some(slices.join("\n\n"))
    }
}

pub(super) fn preview_block_source_range(block: &PreviewBlock) -> Option<Range<usize>> {
    Some(block.source_range().clone())
}

/// Preview color accents shared across themes. Block chrome colors stay in
/// line with the previous hardcoded preview styling.
const PREVIEW_LINK_COLOR: u32 = 0x2563eb;
const PREVIEW_SELECTION_COLOR: u32 = 0x2563eb30;
const PREVIEW_INLINE_CODE_COLOR: u32 = 0xdb2777;
const PREVIEW_INLINE_CODE_BG: u32 = 0x64748b26;
const PREVIEW_HIGHLIGHT_BG: u32 = 0xfde04766;
const PREVIEW_SUPER_SUB_COLOR: u32 = 0x64748b;

/// Builds selection highlight quads for a byte range inside a shaped
/// [`TextLayout`], mirroring the source editor's wrap-aware selection paint.
pub(super) fn preview_selection_paint_quads(
    layout: &TextLayout,
    range: Range<usize>,
) -> Vec<PaintQuad> {
    if range.is_empty() {
        return Vec::new();
    }
    let bounds = layout.bounds();
    let line_height = layout.line_height();
    let text_len = layout.len();
    let start = range.start.min(text_len);
    let end = range.end.min(text_len);
    if start >= end {
        return Vec::new();
    }

    let Some(start_pos) = layout.position_for_index(start) else {
        return Vec::new();
    };
    let end_pos = layout
        .position_for_index(end)
        .unwrap_or_else(|| point(bounds.right(), start_pos.y));
    let selection_color = rgba(PREVIEW_SELECTION_COLOR);
    let mut quads = Vec::new();
    if start_pos.y == end_pos.y {
        quads.push(fill(
            Bounds::from_corners(
                point(start_pos.x, start_pos.y),
                point(end_pos.x.max(start_pos.x), start_pos.y + line_height),
            ),
            selection_color,
        ));
    } else {
        quads.push(fill(
            Bounds::from_corners(
                point(start_pos.x, start_pos.y),
                point(bounds.right(), start_pos.y + line_height),
            ),
            selection_color,
        ));
        let mid_top = start_pos.y + line_height;
        if end_pos.y > mid_top {
            quads.push(fill(
                Bounds::from_corners(
                    point(bounds.left(), mid_top),
                    point(bounds.right(), end_pos.y),
                ),
                selection_color,
            ));
        }
        quads.push(fill(
            Bounds::from_corners(
                point(bounds.left(), end_pos.y),
                point(end_pos.x, end_pos.y + line_height),
            ),
            selection_color,
        ));
    }
    quads
}

#[derive(Clone, Copy, Default)]
pub(super) struct SelectionToolbarGeometry {
    lines: Option<(Bounds<Pixels>, Bounds<Pixels>)>,
}

impl SelectionToolbarGeometry {
    fn include(&mut self, bounds: Bounds<Pixels>) {
        if bounds.size.width <= Pixels::ZERO || bounds.size.height <= Pixels::ZERO {
            return;
        }
        let (mut first, mut last) = self.lines.unwrap_or((bounds, bounds));
        if bounds.top() < first.top() {
            first = bounds;
        } else if bounds.top() == first.top() {
            first = first.union(&bounds);
        }
        if bounds.bottom() > last.bottom() {
            last = bounds;
        } else if bounds.bottom() == last.bottom() {
            last = last.union(&bounds);
        }
        self.lines = Some((first, last));
    }

    fn toolbar_origin(
        &self,
        viewport: Bounds<Pixels>,
        toolbar: Size<Pixels>,
    ) -> Option<Point<Pixels>> {
        let (first, last) = self.lines?;
        if toolbar.width > viewport.size.width || toolbar.height > viewport.size.height {
            return None;
        }
        let gap = px(4.);
        let above = first.top() - gap - toolbar.height;
        let below = last.bottom() + gap;
        let (line, y) = if above >= viewport.top() {
            (first, above)
        } else if below + toolbar.height <= viewport.bottom() {
            (last, below)
        } else if first == last {
            let right = first.right() + gap;
            let left = first.left() - gap - toolbar.width;
            let x = if right + toolbar.width <= viewport.right() {
                right
            } else if left >= viewport.left() {
                left
            } else {
                return None;
            };
            return Some(point(
                x,
                first.top().min(viewport.bottom() - toolbar.height),
            ));
        } else {
            return None;
        };
        let x = line
            .left()
            .min(viewport.right() - toolbar.width)
            .max(viewport.left());
        Some(point(x, y))
    }
}

/// Collect the visible selection from this row's text elements and draw the
/// toolbar outside the list's layout. A list prepaint retry rebuilds both.
pub(super) struct SelectionToolbarRow {
    pub(super) app: Entity<MarkionApp>,
    pub(super) row: AnyElement,
    pub(super) toolbar: Option<AnyElement>,
}

impl Element for SelectionToolbarRow {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.row.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.app
            .read(cx)
            .selection_toolbar_geometry
            .set(Some(SelectionToolbarGeometry::default()));
        self.row.prepaint(window, cx);
        let geometry = self
            .app
            .read(cx)
            .selection_toolbar_geometry
            .take()
            .unwrap_or_default();
        if geometry.lines.is_none() {
            return;
        }
        let viewport = window.content_mask().bounds;
        let Some(mut toolbar) = self.toolbar.take() else {
            return;
        };
        let toolbar_size = toolbar.layout_as_root(
            size(viewport.size.width.into(), gpui::AvailableSpace::MinContent),
            window,
            cx,
        );
        if let Some(origin) = geometry.toolbar_origin(viewport, toolbar_size) {
            window.defer_draw(toolbar, origin, 0, None);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.row.paint(window, cx);
    }
}

/// Index into shaped text for a pointer position. Falls back to the nearest
/// boundary when the pointer is outside the glyph bounds (above/below/side).
pub(super) fn preview_index_for_position(layout: &TextLayout, position: Point<Pixels>) -> usize {
    match layout.index_for_position(position) {
        Ok(index) => index,
        Err(index) => index,
    }
}

/// GPUI paints a separate horizontal offset for each aligned, wrapped row.
/// Its TextLayout coordinate queries still use the left edge of the element.
/// Keep the adjustment with the measured layout, including in navigation snapshots.
#[derive(Clone)]
pub(super) struct VisualTextLayout {
    pub(super) raw: TextLayout,
    cell_alignment: Option<TableAlignment>,
}

impl VisualTextLayout {
    pub(super) fn bounds(&self) -> Bounds<Pixels> {
        self.raw.bounds()
    }

    pub(super) fn line_height(&self) -> Pixels {
        self.raw.line_height()
    }

    // Mirror GPUI's aligned_origin_x using the advances at the actual wrap
    // boundaries. The last row can be much narrower than the wrapping width.
    fn row_span(&self, y: Pixels) -> Range<Pixels> {
        let bounds = self.raw.bounds();
        let mut row = ((y - bounds.top()) / self.line_height()) as usize;
        for line in self.raw.line_layouts() {
            let wraps = line.wrap_boundaries();
            if row > wraps.len() {
                row -= wraps.len() + 1;
                continue;
            }
            let x = |i: usize| {
                wraps
                    .get(i)
                    .map_or(line.unwrapped_layout.width, |boundary| {
                        line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix]
                            .position
                            .x
                    })
            };
            let width = x(row) - if row == 0 { Pixels::ZERO } else { x(row - 1) };
            let left = match self.cell_alignment {
                Some(TableAlignment::Right) => bounds.right() - width,
                Some(TableAlignment::Center) => bounds.center().x - width * 0.5,
                _ => bounds.left(),
            };
            return left..left + width;
        }
        bounds.left()..bounds.right()
    }

    fn row_offset(&self, y: Pixels) -> Pixels {
        match self.cell_alignment {
            Some(TableAlignment::Center | TableAlignment::Right) => {
                self.row_span(y).start - self.raw.bounds().left()
            }
            _ => Pixels::ZERO,
        }
    }

    pub(super) fn position_for_index(&self, index: usize) -> Option<Point<Pixels>> {
        let mut position = self.raw.position_for_index(index)?;
        position.x += self.row_offset(position.y + self.line_height() * 0.5);
        Some(position)
    }

    pub(super) fn index_for_position(&self, mut position: Point<Pixels>) -> Result<usize, usize> {
        position.x -= self.row_offset(position.y);
        self.raw.index_for_position(position)
    }

    /// A glyph hit is appropriate for selecting a word. A caret belongs to
    /// the closer edge, including clicks a fraction of a pixel before it.
    pub(super) fn closest_index(
        &self,
        position: Point<Pixels>,
        text: &str,
        range: Range<usize>,
    ) -> usize {
        let index = self
            .index_for_position(position)
            .unwrap_or_else(|i| i)
            .clamp(range.start, range.end);
        text.get(index..range.end)
            .and_then(|tail| tail.graphemes(true).next())
            .map(|glyph| index + glyph.len())
            .filter(|&next| {
                let Some(left) = self.position_for_index(index) else {
                    return false;
                };
                let Some(right) = self.position_for_index(next) else {
                    return false;
                };
                let left_x = if left.y == right.y {
                    left.x
                } else if self.cell_alignment.is_some()
                    && position.y >= right.y
                    && position.y < right.y + self.line_height()
                {
                    // GPUI places a soft-wrap boundary on the previous row.
                    // Compare the first glyph on the row under the pointer.
                    self.row_span(position.y).start
                } else {
                    return false;
                };
                (position.x - right.x).abs() < (position.x - left_x).abs()
            })
            .unwrap_or(index)
    }

    fn pointer_index(&self, position: Point<Pixels>, text: &str, single: bool) -> usize {
        if self.cell_alignment.is_some() && single {
            self.closest_index(position, text, 0..text.len())
        } else {
            self.index_for_position(position).unwrap_or_else(|i| i)
        }
    }

    fn selection_quads(&self, range: Range<usize>) -> Vec<PaintQuad> {
        if self.cell_alignment.is_none() {
            return preview_selection_paint_quads(&self.raw, range);
        }
        let (Some(start), Some(end)) = (
            self.position_for_index(range.start),
            self.position_for_index(range.end),
        ) else {
            return Vec::new();
        };
        let height = self.line_height();
        let count = ((end.y - start.y) / height).round() as usize;
        let mut quads = Vec::new();
        for i in 0..=count {
            let y = start.y + height * i as f32;
            let span = self.row_span(y + height * 0.5);
            let left = if i == 0 { start.x } else { span.start };
            let right = if i == count { end.x } else { span.end };
            if right > left {
                quads.push(fill(
                    Bounds::new(point(left, y), size(right - left, height)),
                    rgba(PREVIEW_SELECTION_COLOR),
                ));
            }
        }
        quads
    }
}

/// Resolves which edge of an atomic token's display range a pointer x is
/// closer to, so clicks and drags inside the token land on a boundary.
fn nearest_token_edge_affinity(
    layout: &VisualTextLayout,
    token: &Range<usize>,
    x: Pixels,
) -> VisualCaretAffinity {
    let start_x = layout
        .position_for_index(token.start)
        .map(|position| position.x)
        .unwrap_or(x);
    let end_x = layout
        .position_for_index(token.end)
        .map(|position| position.x)
        .unwrap_or(x);
    if (x - start_x).abs() <= (end_x - x).abs() {
        VisualCaretAffinity::Upstream
    } else {
        VisualCaretAffinity::Downstream
    }
}

/// Registers the existing source-backed input handler exactly once for the
/// Visual Edit surface. It deliberately creates no hitbox; visual rows keep
/// owning pointer-to-source mapping.
pub(super) struct VisualInputElement {
    pub(super) app: Entity<MarkionApp>,
}

/// Publish current viewport geometry before List measures its rows. In
/// particular, the first typed row needs its leading space on its first frame.
pub(super) struct VisualListElement {
    pub(super) list: gpui::List,
    pub(super) app: Entity<MarkionApp>,
}

impl Element for VisualListElement {
    type RequestLayoutState = <gpui::List as Element>::RequestLayoutState;
    type PrepaintState = <gpui::List as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.list.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.app.update(cx, |app, _| {
            let enabled = app.typewriter_mode;
            let tab = app.active_tab_mut();
            let changed = tab.visual_typewriter_viewport != Some(bounds);
            tab.visual_typewriter_viewport = Some(bounds);
            tab.refresh_visual_end_padding_for_height(bounds.size.height);
            if enabled && changed {
                tab.request_typewriter_recenter(TypewriterSurface::Visual);
            }
        });
        self.list
            .prepaint(id, inspector_id, bounds, state, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.app.update(cx, |app, _| {
            app.active_tab_mut().begin_navigation_paint();
        });
        self.list
            .paint(id, inspector_id, bounds, state, prepaint, window, cx);
    }
}

impl Element for VisualInputElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::from("visual-input-bridge"))
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = gpui::relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _state: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.app.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.app.clone()),
            cx,
        );
        let request_follow_frame = self.app.update(cx, |app, _| {
            let inset = px(app.typography_metrics().preview_row_line_height);
            let typewriter_visual_active =
                app.typewriter_mode && matches!(app.view_mode, ViewMode::VisualEdit);
            let tab = app.active_tab_mut();
            tab.visual_input_bounds = Some(bounds);
            if tab.visual_caret_follow_frames == 0 {
                return false;
            }
            let Some(caret) = tab.visual_caret_bounds else {
                tab.visual_caret_follow_frames = tab.visual_caret_follow_frames.saturating_sub(1);
                return tab.visual_caret_follow_frames > 0;
            };
            let list = tab.visual_list.clone();
            let center_request = typewriter_visual_active
                && tab.typewriter_request_is_current(TypewriterSurface::Visual);
            if typewriter_visual_active
                && tab
                    .typewriter_recenter
                    .is_some_and(|request| request.surface == TypewriterSurface::Visual)
                && !center_request
            {
                tab.clear_typewriter_recenter();
            }
            let scrolled = if center_request {
                false
            } else {
                follow_visual_caret_in_list(&list, caret, inset)
            };
            tab.visual_caret_follow_frames = tab.visual_caret_follow_frames.saturating_sub(1);
            // A caret actually drawn inside the inset already has up-to-date
            // geometry. Keep refinement for clipped, deferred and centered rows.
            if !typewriter_visual_active
                && !scrolled
                && tab.visual_caret_painted
                && list.viewport_bounds().size.height > inset * 2.
                && caret.size.height > px(0.)
            {
                tab.visual_caret_follow_frames = 0;
            }
            scrolled || tab.visual_caret_follow_frames > 0
        });
        if request_follow_frame {
            window.request_animation_frame();
        }
    }
}

/// Shaped text whose visible byte positions map back to canonical Markdown
/// byte positions. A click updates the existing source selection, so all
/// keyboard, clipboard, IME, undo, and formatting actions keep using the
/// source editor's mutation path.
struct VisualEditableText {
    element_id: ElementId,
    block_index: usize,
    source_island: bool,
    text: StyledText,
    projection: VisualProjection,
    source_selection: Range<usize>,
    source_cursor: usize,
    marked_range: Option<Range<usize>>,
    /// Whether this row is the single owner of the document caret. Every
    /// visible row paints per frame, and the visible→source mapping clamps to
    /// its own segments, so an unfocused row would otherwise paint a stray
    /// caret at its nearest boundary.
    caret_active: bool,
    /// Tables register every cell; navigation scopes their shared block
    /// snapshot to the active cell. Other multi-field blocks retain the
    /// active-field gate.
    navigation_active: bool,
    /// The focused table field needs to follow the visible part of its row group.
    table_cell: Option<(usize, TableAlignment)>,
    /// Script glyphs move vertically inside their body line; navigation
    /// groups them with that line instead of inventing an extra arrow stop.
    navigation_y_offset: Pixels,
    /// Source position clicks resolve to when this row has no segments
    /// (an empty block still needs to place the caret inside itself).
    entity: Entity<MarkionApp>,
    /// When set, this element is a whitespace insertion row: it fills the
    /// parent, paints the caret at `caret_shift` from the top, and maps
    /// clicks by Y onto the covered source newlines.
    whitespace_caret: Option<WhitespaceCaretLayout>,
    #[cfg(test)]
    test_projection: Option<(String, Vec<Range<usize>>)>,
    #[cfg(test)]
    test_projection_styles: Option<Vec<InlineStyle>>,
}

/// Geometry for a caret-owning Visual Edit whitespace row.
#[derive(Clone)]
struct WhitespaceCaretLayout {
    caret_shift: Pixels,
    source_range: Range<usize>,
    line_height: f32,
    paragraph_spacing: f32,
    caret_height: f32,
}

impl VisualEditableText {
    fn visual_layout(&self) -> VisualTextLayout {
        VisualTextLayout {
            raw: self.text.layout().clone(),
            cell_alignment: self.table_cell.map(|(_, alignment)| alignment),
        }
    }

    fn selection_display_ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.projection.segments.iter().filter_map(|segment| {
            let start = self.source_selection.start.max(segment.source_range.start);
            let end = self.source_selection.end.min(segment.source_range.end);
            (start < end).then(|| {
                let display = &segment.display_range;
                let source_start = segment.source_range.start;
                let start = display.start + (start - source_start).min(display.len());
                let end = display.start + (end - source_start).min(display.len());
                start..end
            })
        })
    }

    /// Resolve the same current-layout caret during prepaint and paint.
    fn caret_bounds(&self, bounds: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
        if !self.caret_active {
            return None;
        }
        if let Some(whitespace) = &self.whitespace_caret {
            return Some(Bounds::new(
                point(bounds.origin.x, bounds.origin.y + whitespace.caret_shift),
                size(px(2.), px(whitespace.caret_height)),
            ));
        }
        let layout = self.visual_layout();
        let index = self.projection.display_for_source(self.source_cursor)?;
        let position = layout.position_for_index(index)?;
        Some(Bounds::new(position, size(px(2.), layout.line_height())))
    }
}

impl Element for VisualEditableText {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.element_id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        if self.whitespace_caret.is_some() {
            let mut style = Style::default();
            style.size.width = gpui::relative(1.).into();
            style.size.height = gpui::relative(1.).into();
            return (window.request_layout(style, [], cx), ());
        }
        self.text.request_layout(None, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        if self.whitespace_caret.is_none() {
            self.text
                .prepaint(None, inspector_id, bounds, state, window, cx);
        }
        // Include horizontal cell padding so a click just beyond the final
        // glyph resolves to that line's end rather than the outer fallback.
        let mut hit_bounds = bounds;
        if self.table_cell.is_some() {
            let padding = window.rem_size() * TABLE_CELL_PADDING_REM;
            hit_bounds.origin.x -= padding;
            hit_bounds.size.width += padding * 2.;
        }
        let app = self.entity.read(cx);
        if self.whitespace_caret.is_none()
            && !self.source_selection.is_empty()
            && let Some(mut geometry) = app.selection_toolbar_geometry.get()
        {
            let layout = self.visual_layout();
            let viewport = window.content_mask().bounds;
            for range in self.selection_display_ranges() {
                for quad in layout.selection_quads(range) {
                    geometry.include(quad.bounds.intersect(&viewport));
                }
            }
            app.selection_toolbar_geometry.set(Some(geometry));
        }
        let tab = app.active_tab();
        if self.caret_active
            && tab.visual_caret_follow_frames > 0
            && let Some((row, _)) = self.table_cell
            && let Some(viewport) = tab.visual_typewriter_viewport
            && let Some(caret) = self.caret_bounds(bounds)
        {
            let visible = window.content_mask().bounds;
            if row == 0
                && visible.top() == viewport.top()
                && caret.top() >= visible.top()
                && caret.bottom() <= visible.bottom()
            {
                // Scrolling cannot move a pinned caret into the normal inset.
                // Following it would shift the data rows on every keystroke.
                self.entity.update(cx, |app, _| {
                    let tab = app.active_tab_mut();
                    tab.visual_caret_follow_frames = 0;
                    tab.clear_typewriter_recenter();
                });
                return window.insert_hitbox(hit_bounds, HitboxBehavior::Normal);
            }
            if row > 0 && caret.top() < visible.top() && visible.top() > viewport.top() {
                // Include the area occupied by the header in the list's reveal
                // request so Up/Down cannot leave the caret behind it.
                let covered = visible.top() - viewport.top();
                window.request_autoscroll(Bounds::new(
                    point(caret.left(), caret.top() - covered),
                    caret.size,
                ));
            }
        }
        if app.typewriter_mode
            && matches!(app.view_mode, ViewMode::VisualEdit)
            && tab.typewriter_request_is_current(TypewriterSurface::Visual)
            && let Some(caret) = self.caret_bounds(bounds)
            && let Some(viewport) = tab.visual_typewriter_viewport
        {
            // List retries prepaint before painting if a child requests autoscroll.
            // A viewport-height rectangle around the caret centers it in this
            // frame instead of displaying a jump and fixing it next frame.
            if let Some(delta) = typewriter_center_delta(viewport, caret)
                && typewriter_delta_requires_scroll(delta)
            {
                window.request_autoscroll(Bounds::new(
                    point(caret.left(), viewport.top() + delta),
                    size(caret.size.width, viewport.size.height),
                ));
            }
        }
        window.insert_hitbox(hit_bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let whitespace_caret = self.whitespace_caret.clone();
        let is_whitespace_row = whitespace_caret.is_some();
        let layout = (!is_whitespace_row).then(|| self.visual_layout());
        if let Some(layout) = &layout
            && self.table_cell.is_none()
            && !self.source_island
        {
            desktop::track_prose_anchor(
                &self.entity,
                self.block_index,
                0,
                false,
                bounds,
                &layout.raw,
                window,
                cx,
            );
        }
        let caret_bounds = self.caret_bounds(bounds);
        let caret_emitted = self.source_selection.is_empty()
            && self.entity.read(cx).focus_handle.is_focused(window);
        if self.source_selection.is_empty() {
            if let Some(caret_bounds) = caret_bounds {
                #[cfg(test)]
                self.entity.update(cx, |app, _| {
                    app.active_tab_mut().visual_caret_paint_count += 1;
                });
                if caret_emitted {
                    window.paint_quad(fill(
                        caret_bounds,
                        self.entity.read(cx).palette().controls().focus,
                    ));
                }
            }
        } else if let Some(layout) = layout.as_ref() {
            for range in self.selection_display_ranges() {
                for quad in layout.selection_quads(range) {
                    window.paint_quad(quad);
                }
            }
        }

        if let Some(caret_bounds) = caret_bounds {
            self.entity.update(cx, |app, cx| {
                let completion_open = app.slash_commands.is_some() || app.emoji_completer.is_some();
                let tab = app.active_tab_mut();
                let caret_changed = tab.visual_caret_bounds != Some(caret_bounds);
                tab.visual_caret_bounds = Some(caret_bounds);
                tab.visual_caret_painted = caret_emitted;
                #[cfg(test)]
                if let Some(block_id) = tab
                    .visual_list_blocks
                    .get(self.block_index)
                    .map(|block| block.id)
                {
                    tab.visual_last_caret_paint = Some(VisualCaretPaintObservation {
                        frame_generation: tab.visual_frame_generation,
                        document_instance: tab.document.instance_id(),
                        document_version: tab.document.version(),
                        source_selection: self.source_selection.clone(),
                        source_cursor: self.source_cursor,
                        block_index: self.block_index,
                        block_id,
                        bounds: caret_bounds,
                        caret_emitted,
                    });
                }
                app.finish_visual_input_profile();
                if completion_open && caret_changed {
                    cx.defer_in(window, |_, _, cx| cx.notify());
                }
            });
        }
        if super::performance::enabled() {
            self.entity
                .update(cx, |app, _| app.finish_visual_open_profile());
        }
        if let (Some(marked_range), Some(layout)) = (self.marked_range.clone(), layout.as_ref()) {
            let mut marked_bounds: Option<Bounds<Pixels>> = None;
            for segment in &self.projection.segments {
                let start = marked_range.start.max(segment.source_range.start);
                let end = marked_range.end.min(segment.source_range.end);
                if start >= end {
                    continue;
                }
                let display_start = segment.display_range.start
                    + (start - segment.source_range.start).min(segment.display_range.len());
                let display_end = segment.display_range.start
                    + (end - segment.source_range.start).min(segment.display_range.len());
                for quad in layout.selection_quads(display_start..display_end) {
                    marked_bounds = Some(
                        marked_bounds.map_or(quad.bounds, |bounds| bounds.union(&quad.bounds)),
                    );
                }
            }
            if let Some(marked_bounds) = marked_bounds {
                self.entity.update(cx, |app, _| {
                    app.active_tab_mut().visual_marked_range_bounds =
                        Some((marked_range, marked_bounds));
                });
            }
        }
        let document_version = self.entity.read(cx).active_tab().document.version();
        let marked_range = self.entity.read(cx).active_tab().marked_range.clone();
        if self.navigation_active {
            if let Some(layout) = layout.as_ref() {
                #[cfg(test)]
                let line_count = {
                    let line_height = layout.line_height();
                    if line_height > Pixels::ZERO {
                        ((layout.bounds().size.height / line_height).round() as usize).max(1)
                    } else {
                        1
                    }
                };
                let mut navigation_snapshot = visual_navigation_snapshot(
                    document_version,
                    self.block_index,
                    self.source_selection.clone(),
                    marked_range,
                    self.source_island,
                    &self.projection,
                    layout,
                );
                for line in &mut navigation_snapshot.lines {
                    line.y -= self.navigation_y_offset;
                    for window in &mut line.windows {
                        window.y_offset = self.navigation_y_offset;
                    }
                }
                let deferred_navigation = self.entity.update(cx, |app, _| {
                    #[cfg(test)]
                    {
                        // The build issues one index query per wrapped line;
                        // the display-bounded gate asserts this counter stays
                        // proportional to lines, never characters.
                        app.active_tab_mut().visual_navigation_position_queries += line_count;
                    }
                    app.active_tab_mut()
                        .register_visual_navigation_snapshot(navigation_snapshot);
                    app.queue_pending_visual_navigation_completion(self.block_index)
                });
                if let Some(expected) = deferred_navigation {
                    let entity = self.entity.clone();
                    window.defer(cx, move |_, cx| {
                        entity.update(cx, |app, cx| {
                            app.complete_deferred_visual_navigation(expected, cx);
                        });
                    });
                }
            }
        }
        #[cfg(test)]
        if let Some(projection) = self.test_projection.clone() {
            let styles = self.test_projection_styles.clone();
            self.entity.update(cx, move |app, _| {
                let tab = app.active_tab_mut();
                tab.visual_last_projection = Some(projection);
                tab.visual_last_projection_styles = styles;
                tab.visual_projection_paint_count += 1;
            });
        }

        let entity = self.entity.clone();
        let projection = self.projection.clone();
        let text_layout = layout.clone();
        let whitespace_click = whitespace_caret.clone();
        let row_top = bounds.top();
        let hitbox_for_down = hitbox.clone();
        let block_index = self.block_index;
        if let Some(whitespace) = whitespace_caret.as_ref() {
            let entity = self.entity.clone();
            let hitbox = hitbox.clone();
            let whitespace = whitespace.clone();
            let target = {
                let tab = self.entity.read(cx).active_tab();
                tab.visual_list_blocks
                    .get(block_index)
                    .map(|block| BlockTarget::from_block(tab.document.version(), block))
            };
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Right
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let Some(target) = target.as_ref() else {
                    return;
                };
                let tab = entity.read(cx).active_tab();
                if tab.document.version() != target.document_version {
                    return;
                }
                let source = whitespace_source_at_y(
                    whitespace.source_range.clone(),
                    event.position.y - row_top,
                    tab.document.text(),
                    whitespace.line_height,
                    whitespace.paragraph_spacing,
                );
                let focus = entity.read(cx).focus_handle.clone();
                window.focus(&focus, cx);
                cx.stop_propagation();
                entity.update(cx, |app, cx| {
                    app.open_visual_whitespace_context_menu(
                        target.clone(),
                        event.position,
                        source,
                        cx,
                    )
                });
            });
        } else if !self.source_island
            && self.navigation_active
            && let Some(layout) = layout.clone()
            && let Some(target) = {
                let app = self.entity.read(cx);
                let tab = app.active_tab();
                tab.visual_list_blocks
                    .get(block_index)
                    .filter(|block| {
                        app.stable_visual_inline
                            && !matches!(block.kind, VisualBlockKind::Table { .. })
                    })
                    .map(|block| BlockTarget::from_block(tab.document.version(), block))
            }
        {
            let hitbox = hitbox.clone();
            let entity = self.entity.clone();
            let projection = self.projection.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Right
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                // Use the glyph in the current paint. Caret snapping can
                // resolve a neighboring click to the end of a link label.
                let Ok(display) = layout.index_for_position(event.position) else {
                    return;
                };
                let Some(segment) = projection
                    .segments
                    .iter()
                    .find(|segment| segment.display_range.contains(&display))
                else {
                    return;
                };
                let source = if segment.atomic
                    || segment.source_range.len() != segment.display_range.len()
                {
                    segment.source_range.start
                } else {
                    segment.source_range.start + display - segment.display_range.start
                };
                if entity.update(cx, |app, cx| {
                    app.open_visual_link_context_menu(target.clone(), event.position, source, cx)
                }) {
                    let focus = entity.read(cx).focus_handle.clone();
                    window.focus(&focus, cx);
                    cx.stop_propagation();
                }
            });
        }
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || event.button != MouseButton::Left
                || !hitbox_for_down.is_hovered(window)
            {
                return;
            }
            let mut block_click_selection = None;
            let (source, affinity) = if let Some(whitespace) = whitespace_click.as_ref() {
                let text = entity.read(cx).active_tab().document.text().to_string();
                (
                    whitespace_source_at_y(
                        whitespace.source_range.clone(),
                        event.position.y - row_top,
                        &text,
                        whitespace.line_height,
                        whitespace.paragraph_spacing,
                    ),
                    None,
                )
            } else if let Some(text_layout) = text_layout.as_ref() {
                let visible = text_layout.pointer_index(
                    event.position,
                    &projection.text,
                    event.click_count == 1,
                );
                if event.click_count >= 3 && !event.modifiers.shift {
                    let source = projection.boundary_candidates(visible).downstream_source;
                    block_click_selection = entity
                        .read(cx)
                        .visual_block_text_range_at(block_index, source);
                } else if event.click_count == 2 && !event.modifiers.shift {
                    block_click_selection = {
                        let app = entity.read(cx);
                        let block = &app.active_tab().visual_list_blocks[block_index];
                        markion::visual_word_selection_range(&projection, block, visible)
                    };
                }
                let candidates = projection.boundary_candidates(visible);
                let affinity =
                    if let Some(token) = projection.atomic_display_range_containing(visible) {
                        // A click inside an atomic token snaps to its nearer
                        // displayed edge instead of the generic midpoint rule.
                        Some(nearest_token_edge_affinity(
                            text_layout,
                            &token,
                            event.position.x,
                        ))
                    } else {
                        let boundary_x = text_layout
                            .position_for_index(candidates.display_offset)
                            .map(|position| position.x)
                            .unwrap_or(event.position.x);
                        if candidates.is_ambiguous() && event.position.x < boundary_x {
                            Some(VisualCaretAffinity::Upstream)
                        } else if candidates.is_ambiguous() {
                            Some(VisualCaretAffinity::Downstream)
                        } else {
                            None
                        }
                    };
                (
                    candidates.resolve(affinity.unwrap_or(VisualCaretAffinity::Downstream)),
                    affinity,
                )
            } else {
                return;
            };
            if entity
                .read(cx)
                .active_tab()
                .visual_list_blocks
                .get(block_index)
                .is_some_and(|block| matches!(block.editor, Some(VisualBlockEditor::Table { .. })))
            {
                // The outer cell owns padding clicks; it must not replace a
                // precise text click or double-click word selection.
                cx.stop_propagation();
            }
            let focus_handle = entity.read(cx).focus_handle.clone();
            window.focus(&focus_handle, cx);
            entity.update(cx, |app, cx| {
                let source = app.active_tab().pointer_boundary(source);
                if app.structured_pointer_down(block_index, source, event, cx) {
                    return;
                }
                app.file_tree_query_focused = false;
                app.search_focus = None;
                app.search_control_focus = None;
                app.input_marked_len = 0;
                app.active_tab_mut().clear_preview_selection();
                if app.token_editor.is_some() {
                    app.cancel_token_editor(cx);
                }
                if event.modifiers.secondary(cx) && !event.modifiers.shift {
                    app.active_tab_mut().end_text_selection();
                    if app.activate_visual_navigation_at(source, cx) {
                        return;
                    }
                }
                app.active_tab_mut().begin_text_selection(event);
                if event.modifiers.shift {
                    app.select_to(source, cx);
                    app.active_tab_mut().set_visual_caret_affinity(affinity);
                } else if let Some(range) = block_click_selection {
                    // move_to_visual_editor_target clears caret affinity
                    // itself; a selection has no collapsed-affinity side.
                    app.move_to_visual_editor_target(range, cx);
                } else {
                    app.move_to(source, cx);
                    app.active_tab_mut().set_visual_caret_affinity(affinity);
                    app.open_stable_token_at(source, cx);
                }
            });
            window.refresh();
        });

        let entity = self.entity.clone();
        let projection = self.projection.clone();
        let text_layout = layout.clone();
        let whitespace_drag = whitespace_caret;
        let rendered_inline =
            !self.source_island && (self.table_cell.is_none() || !projection.spans.is_empty());
        let row_top = bounds.top();
        let hitbox_for_move = hitbox.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || !event.dragging()
                || !hitbox_for_move.is_hovered(window)
                || !entity.read(cx).active_tab().is_selecting()
            {
                return;
            }
            let source = if let Some(whitespace) = whitespace_drag.as_ref() {
                let text = entity.read(cx).active_tab().document.text().to_string();
                whitespace_source_at_y(
                    whitespace.source_range.clone(),
                    event.position.y - row_top,
                    &text,
                    whitespace.line_height,
                    whitespace.paragraph_spacing,
                )
            } else if let Some(text_layout) = text_layout.as_ref() {
                let visible = text_layout.pointer_index(event.position, &projection.text, true);
                let candidates = projection.boundary_candidates(visible);
                if let Some(token) = projection.atomic_display_range_containing(visible) {
                    candidates.resolve(nearest_token_edge_affinity(
                        text_layout,
                        &token,
                        event.position.x,
                    ))
                } else {
                    candidates.resolve(VisualCaretAffinity::Downstream)
                }
            } else {
                return;
            };
            entity.update(cx, |app, cx| {
                if app.active_tab_mut().should_extend_selection(event) {
                    let source = app.active_tab().pointer_boundary(source);
                    app.select_to(source, cx);
                    if rendered_inline && app.stable_visual_inline {
                        let tab = app.active_tab_mut();
                        if let Some(block) = tab.visual_list_blocks.get(block_index) {
                            tab.selected_range = visual_drag_range(
                                block,
                                tab.selected_range.clone(),
                                tab.selection_reversed,
                            );
                        }
                    }
                    app.active_tab_mut().set_visual_caret_affinity(None);
                }
            });
        });

        let entity = self.entity.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble {
                entity.update(cx, |app, cx| app.finish_visual_text_selection(cx));
            }
        });

        window.set_cursor_style(CursorStyle::IBeam, hitbox);
        if !is_whitespace_row {
            self.text
                .paint(None, inspector_id, bounds, &mut (), &mut (), window, cx);
            #[cfg(test)]
            self.entity.update(cx, |app, _| {
                if let Some(paints) = app.active_tab_mut().visual_text_paints.as_mut() {
                    paints.push((
                        self.block_index,
                        bounds.intersect(&window.content_mask().bounds),
                    ));
                }
            });
        }
    }
}

/// A caret can sit on either side of hidden syntax. A drag has two edges:
/// take the first and last visible bytes, regardless of which edge moved.
pub(super) fn visual_drag_range(
    block: &VisualBlock,
    range: Range<usize>,
    reversed: bool,
) -> Range<usize> {
    if range.is_empty()
        || block.editable_runs.len() < 2
        || range.start < block.source_range.start
        || range.end > block.source_range.end
        || !matches!(
            block.kind,
            VisualBlockKind::Paragraph
                | VisualBlockKind::Heading { .. }
                | VisualBlockKind::ListItem { .. }
                | VisualBlockKind::BlockQuote
                | VisualBlockKind::Table { .. }
        )
    {
        return range;
    }

    // Code and script spans split a paragraph into independently painted
    // fragments. Only the block knows the runs on both sides of a gap.
    let runs = &block.editable_runs;
    let first = runs.partition_point(|run| run.content_range.end <= range.start);
    let last = runs.partition_point(|run| run.content_range.start < range.end);
    if first >= last {
        // Returning to the anchor must not select an invisible delimiter.
        let anchor = if reversed { range.end } else { range.start };
        return anchor..anchor;
    }
    let start = range.start.max(runs[first].content_range.start);
    let end = range.end.min(runs[last - 1].content_range.end);
    // A single displayed run has exact edges even if another construct
    // in the block prevented the parser from proving wrapper pairs.
    if first + 1 == last {
        return start..end;
    }
    if block.reveal_groups.is_empty() {
        return range;
    }

    let mut selected = start..end;
    // If the drag also covers adjacent prose, keep BOTH markers of a
    // fully covered wrapper. This also preserves complete nested spans.
    for group in &block.reveal_groups {
        let (Some(left), Some(right)) = (group.content_ranges.first(), group.content_ranges.last())
        else {
            continue;
        };
        if start == left.start && end > right.end {
            selected.start = selected.start.min(group.source_range.start);
        }
        if end == right.end && start < left.start {
            selected.end = selected.end.max(group.source_range.end);
        }
    }
    selected
}

fn visual_navigation_snapshot(
    document_version: u64,
    block_index: usize,
    source_selection: Range<usize>,
    marked_range: Option<Range<usize>>,
    source_island: bool,
    projection: &VisualProjection,
    layout: &VisualTextLayout,
) -> VisualNavigationSnapshot {
    // Line-driven build: one constant-work index query per wrapped line.
    // Never walk per character — `position_for_index` is linear in wrapped
    // lines inside gpui, so a per-grapheme loop is quadratic overall.
    let bounds = layout.bounds();
    let line_height = layout.line_height();
    let wrapped_lines = if line_height > Pixels::ZERO {
        ((bounds.size.height / line_height).round() as usize).max(1)
    } else {
        1
    };
    let mut starts = Vec::with_capacity(wrapped_lines);
    for line in 0..wrapped_lines {
        let sample = point(
            bounds.left(),
            bounds.top() + line_height * (line as f32 + 0.5),
        );
        starts.push(preview_index_for_position(&layout.raw, sample));
    }
    // Guard against rounding quirks producing a non-monotonic sequence.
    let mut monotone_starts = Vec::with_capacity(starts.len());
    for start in starts {
        if monotone_starts.last().is_none_or(|&last| start > last) {
            monotone_starts.push(start);
        }
    }
    let starts = monotone_starts;
    let projection = std::sync::Arc::new(projection.clone());
    let mut lines = Vec::with_capacity(starts.len());
    for (index, &start_display) in starts.iter().enumerate() {
        let end_display = starts
            .get(index + 1)
            .copied()
            .unwrap_or_else(|| layout.raw.len())
            .max(start_display);
        lines.push(VisualNavigationLine {
            y: bounds.top() + line_height * index as f32,
            windows: vec![VisualNavigationWindow {
                y_offset: Pixels::ZERO,
                projection: projection.clone(),
                layout: layout.clone(),
                start_display,
                end_display,
            }],
        });
    }

    VisualNavigationSnapshot {
        document_version,
        block_index,
        source_selection,
        marked_range,
        source_island,
        lines,
    }
}

/// Selectable preview text: paints [`StyledText`], supports drag-selection into
/// app state, optional link clicks (only when the gesture did not create a
/// meaningful selection), and selection highlight quads.
struct SelectablePreviewText {
    element_id: ElementId,
    text: StyledText,
    block_index: usize,
    run_id: PreviewTextRunId,
    run_text: SharedString,
    /// Byte offset of this shaped fragment inside `run_text`.
    run_offset: usize,
    selection_range: Option<Range<usize>>,
    search_ranges: Vec<(Range<usize>, bool)>,
    link_ranges: Vec<Range<usize>>,
    link_urls: Vec<String>,
    entity: Entity<MarkionApp>,
}

impl SelectablePreviewText {
    fn new(
        id: impl Into<ElementId>,
        text: StyledText,
        block_index: usize,
        run_id: PreviewTextRunId,
        run_text: impl Into<SharedString>,
        selection_range: Option<Range<usize>>,
        entity: Entity<MarkionApp>,
    ) -> Self {
        Self {
            element_id: id.into(),
            text,
            block_index,
            run_id,
            run_text: run_text.into(),
            run_offset: 0,
            selection_range,
            search_ranges: Vec::new(),
            link_ranges: Vec::new(),
            link_urls: Vec::new(),
            entity,
        }
    }

    fn with_links(mut self, ranges: Vec<Range<usize>>, urls: Vec<String>) -> Self {
        self.link_ranges = ranges;
        self.link_urls = urls;
        self
    }

    fn with_run_offset(mut self, offset: usize) -> Self {
        self.run_offset = offset;
        self
    }

    fn with_search_ranges(mut self, ranges: Vec<(Range<usize>, bool)>) -> Self {
        self.search_ranges = ranges;
        self
    }
}

impl Element for SelectablePreviewText {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.element_id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.text.request_layout(None, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        self.text
            .prepaint(None, inspector_id, bounds, state, window, cx);
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let text_layout = self.text.layout().clone();
        if self.run_id == PreviewTextRunId::Body {
            desktop::track_prose_anchor(
                &self.entity,
                self.block_index,
                self.run_offset,
                true,
                bounds,
                &text_layout,
                window,
                cx,
            );
        }
        #[cfg(test)]
        PREVIEW_TEXT_LAYOUTS.with_borrow_mut(|observed| {
            if self.block_index == 0
                && matches!(
                    self.run_id,
                    PreviewTextRunId::Body | PreviewTextRunId::HtmlText
                )
                && let Some(layouts) = observed
            {
                layouts.push((self.run_offset, text_layout.clone()));
            }
        });
        let palette = self.entity.read(cx).palette();
        for (range, current) in self.search_ranges.clone() {
            let color = if current {
                palette.search_current
            } else {
                palette.search_match
            };
            for quad in preview_selection_paint_quads(&text_layout, range) {
                window.paint_quad(fill(quad.bounds, color));
            }
        }
        if let Some(range) = self.selection_range.clone() {
            for quad in preview_selection_paint_quads(&text_layout, range) {
                window.paint_quad(quad);
            }
        }

        let entity = self.entity.clone();
        let block_index = self.block_index;
        let run_id = self.run_id;
        let run_text = self.run_text.clone();
        let run_offset = self.run_offset;
        let link_ranges = self.link_ranges.clone();
        let link_urls = self.link_urls.clone();

        // Both edges can arrive in the same frame. Only the hovered run
        // resolves the release; the pane finishes releases in empty space.
        {
            let hitbox = hitbox.clone();
            let text_layout = text_layout.clone();
            let entity = entity.clone();
            let run_text = run_text.clone();
            let link_ranges = link_ranges.clone();
            let link_urls = link_urls.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                    || !entity
                        .read(cx)
                        .active_tab()
                        .document_tab()
                        .is_some_and(|tab| tab.preview_is_selecting)
                {
                    return;
                }
                let index = run_offset + preview_index_for_position(&text_layout, event.position);
                entity.update(cx, |app, cx| {
                    app.update_preview_selection_head(
                        block_index,
                        run_id,
                        index,
                        run_text.clone(),
                        cx,
                    );
                    app.end_preview_selection(cx);
                    if let Some(selection) = &app.active_tab().preview_selection
                        && selection.is_empty_carets()
                        && let Some((_, url)) = link_ranges
                            .iter()
                            .zip(&link_urls)
                            .find(|(range, _)| range.contains(&index))
                    {
                        app.activate_document_or_external_link(url, cx);
                    }
                });
                window.refresh();
            });
        }
        {
            let hitbox = hitbox.clone();
            let text_layout = text_layout.clone();
            let entity = entity.clone();
            let run_text = run_text.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let index = run_offset + preview_index_for_position(&text_layout, event.position);
                entity.update(cx, |app, cx| {
                    app.begin_preview_selection(block_index, run_id, index, run_text.clone(), cx);
                });
                window.refresh();
            });
        }

        // Any run under the pointer may update head during a drag (cross-block).
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let text_layout = text_layout.clone();
            let entity = entity.clone();
            let run_text = run_text.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || !event.dragging() {
                    return;
                }
                if !entity.read(cx).active_tab().preview_is_selecting {
                    return;
                }
                if !hitbox.is_hovered(window) {
                    return;
                }
                let index = run_offset + preview_index_for_position(&text_layout, event.position);
                entity.update(cx, |app, cx| {
                    app.update_preview_selection_head(
                        block_index,
                        run_id,
                        index,
                        run_text.clone(),
                        cx,
                    );
                });
            }
        });

        if !link_ranges.is_empty() {
            let mouse_position = window.mouse_position();
            if let Ok(ix) = text_layout.index_for_position(mouse_position)
                && let ix = run_offset + ix
                && link_ranges.iter().any(|range| range.contains(&ix))
            {
                window.set_cursor_style(CursorStyle::PointingHand, hitbox);
            }
        }

        // Right-click opens the preview context menu; resolve link under cursor.
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let text_layout = text_layout.clone();
            let entity = entity.clone();
            let link_ranges = link_ranges.clone();
            let link_urls = link_urls.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Right
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let index = run_offset + preview_index_for_position(&text_layout, event.position);
                let mut link_url = None;
                for (range, url) in link_ranges.iter().zip(link_urls.iter()) {
                    if range.contains(&index) {
                        link_url = Some(url.clone());
                        break;
                    }
                }
                entity.update(cx, |app, cx| {
                    app.show_preview_context_menu(event.position, link_url, cx);
                    app.set_read_edit_target(PreviewCaret {
                        block_index,
                        run_id,
                        offset: index,
                    });
                });
                window.refresh();
            }
        });

        self.text
            .paint(None, inspector_id, bounds, &mut (), &mut (), window, cx);
    }
}

/// Highlight byte range for a preview text run under the active free-range
/// selection, if that run intersects the selection.
pub(super) fn active_preview_run_selection(
    app: &MarkionApp,
    block_index: usize,
    run_id: PreviewTextRunId,
    run_text: &str,
) -> Option<Range<usize>> {
    app.active_tab()
        .preview_selection
        .as_ref()
        .and_then(|sel| preview_run_highlight_range(sel, block_index, run_id, run_text))
}

/// Renders block-level rich text as one selectable shaped text element, mapping
/// the document's inline spans (bold, italic, code, links, ...) to text runs.
/// Link spans open in the system browser when the click does not create a
/// meaningful text selection.
pub(super) fn rich_text_element(
    app: &MarkionApp,
    id: ElementId,
    rich: &RichText,
    block_index: usize,
    run_id: PreviewTextRunId,
    metrics: (f32, f32),
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    if rich.text.contains('\n')
        || rich
            .spans
            .iter()
            .any(|span| span.style.code || span.style.superscript || span.style.subscript)
    {
        let prose = rich_inline_fragments(app, id, rich, block_index, run_id, metrics, cx);
        return div()
            .w_full()
            .flex()
            .flex_col()
            .children(
                prose
                    .into_aligned_rows(metrics.1, TableAlignment::Default)
                    .enumerate()
                    .map(|(line_index, row)| {
                        row.debug_selector(move || {
                            format!("read-inline-line-{block_index}-{line_index}")
                        })
                    }),
            )
            .into_any_element();
    }
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut link_ranges: Vec<Range<usize>> = Vec::new();
    let mut link_urls: Vec<String> = Vec::new();
    let mut offset = 0usize;

    for span in &rich.spans {
        let range = offset..offset + span.text.len();
        offset = range.end;

        let mut style = HighlightStyle::default();
        let mut styled = false;
        if span.style.bold {
            style.font_weight = Some(FontWeight::BOLD);
            styled = true;
        }
        if span.style.italic {
            style.font_style = Some(FontStyle::Italic);
            styled = true;
        }
        if span.style.strikethrough {
            style.strikethrough = Some(StrikethroughStyle {
                thickness: px(1.),
                color: None,
            });
            styled = true;
        }
        if span.style.highlight {
            style.background_color = Some(rgba(PREVIEW_HIGHLIGHT_BG).into());
            styled = true;
        }
        if span.style.superscript || span.style.subscript {
            style.color = Some(rgb(PREVIEW_SUPER_SUB_COLOR).into());
            styled = true;
        }
        if span.style.underline {
            style.underline = Some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            });
            styled = true;
        }
        if let Some(color) = span.style.color {
            style.color = Some(rgb(color).into());
            styled = true;
        }
        if let Some(url) = &span.link {
            style.color = Some(rgb(PREVIEW_LINK_COLOR).into());
            style.underline = Some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            });
            styled = true;
            link_ranges.push(range.clone());
            link_urls.push(url.clone());
        }
        if styled {
            highlights.push((range, style));
        }
    }

    let styled_text =
        StyledText::new(SharedString::from(rich.text.clone())).with_highlights(highlights);
    let selection = active_preview_run_selection(app, block_index, run_id, &rich.text);
    let search_ranges = active_preview_search_ranges(app, block_index, run_id, &rich.text);
    SelectablePreviewText::new(
        id,
        styled_text,
        block_index,
        run_id,
        rich.text.clone(),
        selection,
        cx.entity().clone(),
    )
    .with_search_ranges(search_ranges)
    .with_links(link_ranges, link_urls)
    .into_any_element()
}

/// (font size, line height, top offset) for a script fragment. The offset
/// aligns actual font baselines instead of approximating with text color.
pub(super) fn inline_script_metrics(
    font_size: f32,
    line_height: f32,
    ascent: f32,
    descent: f32,
    subscript: bool,
) -> (f32, f32, f32) {
    let scale = 0.75;
    let baseline = ((line_height - ascent - descent) / 2.).max(0.) + ascent;
    let script_line = line_height * scale;
    let script_baseline =
        ((script_line - (ascent + descent) * scale) / 2.).max(0.) + ascent * scale;
    let shift = font_size * if subscript { 0.2 } else { -0.35 };
    (
        font_size * scale,
        script_line,
        baseline + shift - script_baseline,
    )
}

fn resolved_script_metrics(
    style: InlineStyle,
    metrics: (f32, f32),
    app: &MarkionApp,
    cx: &App,
) -> Option<(f32, f32, f32)> {
    if !style.superscript && !style.subscript {
        return None;
    }
    let font_id = cx
        .text_system()
        .resolve_font(&font(app.resolved_font_families.rendered.clone()));
    let ascent = f32::from(cx.text_system().ascent(font_id, px(metrics.0)));
    let descent = f32::from(cx.text_system().descent(font_id, px(metrics.0)));
    Some(inline_script_metrics(
        metrics.0,
        metrics.1,
        ascent,
        descent,
        style.subscript,
    ))
}

/// A soft break divides the layout, but only the span's outer edges own
/// padding and rounded corners. Adjacent fragments meet flush on one line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FragmentEdges {
    first: bool,
    last: bool,
}

impl FragmentEdges {
    const BOTH: Self = Self {
        first: true,
        last: true,
    };
}

fn script_fragment(
    child: gpui::AnyElement,
    style: InlineStyle,
    edges: FragmentEdges,
    metrics: (f32, f32),
    app: &MarkionApp,
    cx: &App,
) -> gpui::AnyElement {
    let child = if style.code {
        div()
            .font(code_slot_font(&app.resolved_font_families.code))
            .text_size(px(metrics.0 * 0.94))
            .line_height(px(metrics.1))
            .when(edges.first, |part| part.pl(px(3.)).rounded_l_sm())
            .when(edges.last, |part| part.pr(px(3.)).rounded_r_sm())
            .bg(Rgba {
                a: 0.085,
                ..app.palette().text
            })
            .max_w_full()
            .child(child)
            .into_any_element()
    } else {
        child
    };
    let Some((font_size, line_height, top)) = resolved_script_metrics(style, metrics, app, cx)
    else {
        return child;
    };
    div()
        .flex_none()
        .h(px(metrics.1))
        .child(
            div()
                .debug_selector(move || {
                    if style.subscript {
                        "inline-subscript".into()
                    } else {
                        "inline-superscript".into()
                    }
                })
                .relative()
                .top(px(top))
                .text_size(px(font_size))
                .line_height(px(line_height))
                .child(child),
        )
        .into_any_element()
}

fn rich_inline_fragments(
    app: &MarkionApp,
    id: ElementId,
    rich: &RichText,
    block_index: usize,
    run_id: PreviewTextRunId,
    metrics: (f32, f32),
    cx: &mut Context<MarkionApp>,
) -> MixedProse {
    let selection = active_preview_run_selection(app, block_index, run_id, &rich.text);
    let searches = active_preview_search_ranges(app, block_index, run_id, &rich.text);
    let run_text = SharedString::from(rich.text.clone());
    let mut prose = MixedProse::default();
    let breaks = ProseWrapBreaks::new(&rich.text);
    let mut offset = 0;
    let mut index = 0;
    for span in &rich.spans {
        for piece in span.text.split_inclusive('\n') {
            let content = piece.strip_suffix('\n').unwrap_or(piece);
            let content_range = offset..offset + content.len();
            for (range, can_wrap_after, edges) in breaks.fragments(content_range, span.style.code) {
                let fragment = &rich.text[range.clone()];
                let style = preview_span_highlight(span)
                    .map(|style| vec![(0..fragment.len(), style)])
                    .unwrap_or_default();
                let child = SelectablePreviewText::new(
                    ElementId::from(SharedString::from(format!("{id:?}-inline-{index}"))),
                    StyledText::new(SharedString::from(fragment.to_string()))
                        .with_highlights(style),
                    block_index,
                    run_id,
                    run_text.clone(),
                    preview_fragment_selection(selection.as_ref(), range.clone()),
                    cx.entity(),
                )
                .with_search_ranges(preview_fragment_search_ranges(&searches, range.clone()))
                .with_run_offset(range.start)
                .with_links(
                    span.link
                        .as_ref()
                        .map_or_else(Vec::new, |_| vec![range.clone()]),
                    span.link.clone().into_iter().collect(),
                )
                .into_any_element();
                prose.push_text(
                    script_fragment(child, span.style, edges, metrics, app, cx),
                    can_wrap_after,
                );
                index += 1;
            }
            offset += piece.len();
            if piece.ends_with('\n') {
                prose.break_line();
            }
        }
    }
    prose
}

fn linked_preview_image(child: Div, href: Option<&str>, cx: &mut Context<MarkionApp>) -> Div {
    if let Some(href) = href.filter(|href| !href.trim().is_empty()) {
        let target = VisualNavigationTarget::Url(href.to_string());
        child.cursor(CursorStyle::PointingHand).on_mouse_up(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                cx.stop_propagation();
                app.activate_visual_navigation(&target, cx);
            }),
        )
    } else {
        child
    }
}

fn preview_fragment_selection(
    selection: Option<&Range<usize>>,
    fragment: Range<usize>,
) -> Option<Range<usize>> {
    let selection = selection?;
    let start = selection.start.max(fragment.start);
    let end = selection.end.min(fragment.end);
    (start < end).then(|| start - fragment.start..end - fragment.start)
}

fn preview_fragment_search_ranges(
    ranges: &[(Range<usize>, bool)],
    fragment: Range<usize>,
) -> Vec<(Range<usize>, bool)> {
    ranges
        .iter()
        .filter_map(|(range, current)| {
            let start = range.start.max(fragment.start);
            let end = range.end.min(fragment.end);
            (start <= end && range.start <= fragment.end && range.end >= fragment.start)
                .then(|| (start - fragment.start..end - fragment.start, *current))
        })
        .collect()
}

fn preview_span_highlight(span: &InlineSpan) -> Option<HighlightStyle> {
    let mut style = HighlightStyle::default();
    let mut styled = false;
    if span.style.bold {
        style.font_weight = Some(FontWeight::BOLD);
        styled = true;
    }
    if span.style.italic {
        style.font_style = Some(FontStyle::Italic);
        styled = true;
    }
    if span.style.strikethrough {
        style.strikethrough = Some(StrikethroughStyle {
            thickness: px(1.),
            color: None,
        });
        styled = true;
    }
    if span.style.highlight {
        style.background_color = Some(rgba(PREVIEW_HIGHLIGHT_BG).into());
        styled = true;
    }
    if span.style.superscript || span.style.subscript {
        style.color = Some(rgb(PREVIEW_SUPER_SUB_COLOR).into());
        styled = true;
    }
    if span.style.underline {
        style.underline = Some(UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        });
        styled = true;
    }
    if let Some(color) = span.style.color {
        style.color = Some(rgb(color).into());
        styled = true;
    }
    if span.link.is_some() {
        style.color = Some(rgb(PREVIEW_LINK_COLOR).into());
        style.underline = Some(UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        });
        styled = true;
    }
    styled.then_some(style)
}

fn preview_math_hit_target(
    block_index: usize,
    run_id: PreviewTextRunId,
    boundary: usize,
    run_text: SharedString,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let down_text = run_text.clone();
    let move_text = run_text.clone();
    let up_text = run_text;
    div()
        .flex_1()
        .h_full()
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseDownEvent, _, cx| {
                app.begin_preview_selection(block_index, run_id, boundary, down_text.clone(), cx);
            }),
        )
        .on_mouse_move(cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
            if event.dragging() {
                app.update_preview_selection_head(
                    block_index,
                    run_id,
                    boundary,
                    move_text.clone(),
                    cx,
                );
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                app.update_preview_selection_head(
                    block_index,
                    run_id,
                    boundary,
                    up_text.clone(),
                    cx,
                );
                app.end_preview_selection(cx);
            }),
        )
}

pub(super) fn math_atom_boundary(authored_range: &Range<usize>, trailing_half: bool) -> usize {
    if trailing_half {
        authored_range.end
    } else {
        authored_range.start
    }
}

/// Bottom margin that places a math atom's baseline on the surrounding text
/// baseline inside an `items_end` flex row.
///
/// GPUI measured text does not report baselines to taffy, so `items_baseline`
/// cannot align image atoms with prose. With `items_end`, both boxes share a
/// bottom edge; this margin lifts the formula so `ascent` from its top meets
/// the text baseline (mirroring HTML `vertical-align: -descent` relative to
/// GPUI's half-leading baseline offset).
///
/// GPUI's `TextSystem::descent` returns a negative `FontMetrics` value on all
/// platforms whereas `paint_line` uses a positive `LineLayout::descent`
/// magnitude without clamping `padding_top`; normalize `font_descent` with
/// `.abs()` so the computed baseline matches `paint_line`.
pub(super) fn inline_math_baseline_margin_from_metrics(
    line_height: Pixels,
    font_ascent: Pixels,
    font_descent: Pixels,
    math_descent: Pixels,
) -> Pixels {
    let font_descent = font_descent.abs();
    let padding_top = (line_height - font_ascent - font_descent) / 2.;
    let text_baseline_from_bottom = line_height - padding_top - font_ascent;
    text_baseline_from_bottom - math_descent
}

pub(super) fn inline_math_baseline_margin(
    cx: &App,
    font_family: &SharedString,
    font_size: f32,
    line_height: f32,
    math_descent: Pixels,
) -> Pixels {
    let font_id = cx.text_system().resolve_font(&font(font_family.clone()));
    let font_size = px(font_size);
    let line_height = px(line_height);
    let font_ascent = cx.text_system().ascent(font_id, font_size);
    let font_descent = cx.text_system().descent(font_id, font_size);
    inline_math_baseline_margin_from_metrics(line_height, font_ascent, font_descent, math_descent)
}

fn visual_inline_text_metrics(
    block: &VisualBlock,
    typography: DocumentTypographyMetrics,
) -> (f32, f32) {
    if block.quote_context.is_some() {
        return (typography.quote_font_size, typography.quote_line_height);
    }
    match &block.kind {
        VisualBlockKind::Heading { level } => {
            let size = typography.heading_font_size((*level).into());
            (size, typography.text_line_height(size))
        }
        VisualBlockKind::BlockQuote => (typography.quote_font_size, typography.quote_line_height),
        VisualBlockKind::ListItem { .. } => {
            (typography.rendered_font_size, typography.list_line_height)
        }
        _ => (
            typography.rendered_font_size,
            typography.paragraph_line_height,
        ),
    }
}

/// Rendered formula with two atomic hit targets. Pointer positions resolve to
/// the complete authored span's leading or trailing boundary; glyph internals
/// are never exposed as selectable offsets.
///
/// When `inline_metrics` is `Some((font_size, line_height))`, the atom is
/// baseline-compensated for an `items_end` prose row. Display/block callers
/// pass `None`. With `fit_cell` the atom may narrow with its table cell.
fn preview_math_atom(
    app: &MarkionApp,
    image: Arc<MathImage>,
    block_index: usize,
    run_id: PreviewTextRunId,
    authored_range: Range<usize>,
    run_text: SharedString,
    inline_metrics: Option<(f32, f32)>,
    fit_cell: bool,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let selected = active_preview_run_selection(app, block_index, run_id, run_text.as_ref())
        .is_some_and(|range| range.start < authored_range.end && range.end > authored_range.start);
    let start = math_atom_boundary(&authored_range, false);
    let end = math_atom_boundary(&authored_range, true);
    let baseline_margin = inline_metrics.map_or(px(0.), |(font_size, line_height)| {
        inline_math_baseline_margin(
            cx,
            &app.resolved_font_families.rendered,
            font_size,
            line_height,
            image.descent,
        )
    });
    formula_atom_frame(
        image,
        baseline_margin,
        fit_cell,
        format!("preview-math-{block_index}-{}", authored_range.start),
        selected,
    )
    .child(math_hit_overlay(vec![
        preview_math_hit_target(block_index, run_id, start, run_text.clone(), cx),
        preview_math_hit_target(block_index, run_id, end, run_text, cx),
    ]))
    .into_any_element()
}

/// Mixed prose/math preview path. Text fragments retain their offsets in the
/// single source-backed run, while ready formulas become baseline-aligned,
/// indivisible image atoms. Pending and failed formulas remain exact source.
pub(super) fn rich_text_with_math_element(
    app: &MarkionApp,
    id_prefix: &'static str,
    rich: &RichText,
    block_index: usize,
    run_id: PreviewTextRunId,
    display_scale: f32,
    font_size: f32,
    line_height: f32,
    alignment: TableAlignment,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let typography = app.typography_metrics();
    if !rich
        .spans
        .iter()
        .any(|span| span.math.is_some() || span.image.is_some() || span.footnote.is_some())
    {
        return rich_text_element(
            app,
            ElementId::from((id_prefix, block_index)),
            rich,
            block_index,
            run_id,
            (font_size, line_height),
            cx,
        );
    }

    let full_selection = active_preview_run_selection(app, block_index, run_id, &rich.text);
    let full_search_ranges = active_preview_search_ranges(app, block_index, run_id, &rich.text);
    let table_prefix = match run_id {
        PreviewTextRunId::TableCell { row, col } => Some(format!("{id_prefix}-{row}-{col}")),
        PreviewTextRunId::QuoteTableCell { child, row, col } => {
            Some(format!("{id_prefix}-{child}-{row}-{col}"))
        }
        _ => None,
    };
    let fit_table_cell = table_prefix.is_some();
    let id_prefix = table_prefix.as_deref().unwrap_or(id_prefix);
    let run_text = SharedString::from(rich.text.clone());
    let inline_metrics = Some((font_size, line_height));
    let mut prose = MixedProse::default();
    let breaks = ProseWrapBreaks::new(&rich.text);
    let mut offset = 0usize;
    let mut fragment_index = 0usize;
    for span in &rich.spans {
        let span_range = offset..offset + span.text.len();
        offset = span_range.end;
        if let Some(image) = &span.image {
            let selector = format!("{id_prefix}-{block_index}-image-{fragment_index}");
            prose.push_atom(
                linked_preview_image(
                    preview_inline_image_view(
                        app,
                        &image.url,
                        &image.identity,
                        &image.alt,
                        document_dir,
                        None,
                        None,
                    )
                    .debug_selector(move || selector.clone()),
                    span.link.as_deref(),
                    cx,
                )
                .into_any_element(),
            );
            fragment_index += 1;
            continue;
        }
        if let Some(math) = &span.math {
            match app.math_entry(
                &math.latex,
                math.style,
                typography.math_font_size(math.style),
                1.0,
                display_scale,
                app.palette().text,
            ) {
                MathCacheEntry::Ready(image) => prose.push_atom(preview_math_atom(
                    app,
                    image,
                    block_index,
                    run_id,
                    span_range,
                    run_text.clone(),
                    inline_metrics,
                    // A cell may be narrower than its formula; prose and
                    // display atoms keep their measured width.
                    fit_table_cell,
                    cx,
                )),
                MathCacheEntry::Pending | MathCacheEntry::Error(_) => {
                    let local_len = span.text.len();
                    let mut style = HighlightStyle {
                        color: Some(rgb(PREVIEW_INLINE_CODE_COLOR).into()),
                        background_color: Some(rgba(PREVIEW_INLINE_CODE_BG).into()),
                        ..Default::default()
                    };
                    if matches!(
                        app.math_entry(
                            &math.latex,
                            math.style,
                            typography.math_font_size(math.style),
                            1.0,
                            display_scale,
                            app.palette().text,
                        ),
                        MathCacheEntry::Error(_)
                    ) {
                        style.color = Some(rgb(0xb91c1c).into());
                    }
                    let selection =
                        preview_fragment_selection(full_selection.as_ref(), span_range.clone());
                    let search_ranges =
                        preview_fragment_search_ranges(&full_search_ranges, span_range.clone());
                    prose.push_atom(
                        SelectablePreviewText::new(
                            ElementId::from(SharedString::from(format!(
                                "{id_prefix}-{block_index}-{fragment_index}"
                            ))),
                            StyledText::new(SharedString::from(span.text.clone()))
                                .with_highlights(vec![(0..local_len, style)]),
                            block_index,
                            run_id,
                            run_text.clone(),
                            selection,
                            cx.entity(),
                        )
                        .with_search_ranges(search_ranges)
                        .with_run_offset(span_range.start)
                        .into_any_element(),
                    );
                    fragment_index += 1;
                }
            }
            continue;
        }
        if span.footnote.is_some() {
            let local_len = span.text.len();
            let mut highlights = Vec::new();
            if let Some(style) = preview_span_highlight(span) {
                highlights.push((0..local_len, style));
            }
            let selection = preview_fragment_selection(full_selection.as_ref(), span_range.clone());
            let search_ranges =
                preview_fragment_search_ranges(&full_search_ranges, span_range.clone());
            let child = SelectablePreviewText::new(
                ElementId::from(SharedString::from(format!(
                    "{id_prefix}-{block_index}-{fragment_index}"
                ))),
                StyledText::new(SharedString::from(span.text.clone())).with_highlights(highlights),
                block_index,
                run_id,
                run_text.clone(),
                selection,
                cx.entity(),
            )
            .with_search_ranges(search_ranges)
            .with_run_offset(span_range.start)
            .into_any_element();
            prose.push_atom(script_fragment(
                with_footnote_tooltip(
                    app,
                    span.footnote.as_deref(),
                    child,
                    ElementId::from(SharedString::from(format!(
                        "{id_prefix}-footnote-{block_index}-{fragment_index}"
                    ))),
                ),
                span.style,
                FragmentEdges::BOTH,
                (font_size, line_height),
                app,
                cx,
            ));
            fragment_index += 1;
            continue;
        }

        let mut piece_start = span_range.start;
        for piece in span.text.split_inclusive('\n') {
            let content = piece.strip_suffix('\n').unwrap_or(piece);
            let content_range = piece_start..piece_start + content.len();
            for (fragment_range, can_wrap_after, edges) in
                breaks.fragments(content_range, span.style.code)
            {
                let fragment = &rich.text[fragment_range.clone()];
                let local_range = 0..fragment.len();
                let mut highlights = Vec::new();
                if let Some(style) = preview_span_highlight(span) {
                    highlights.push((local_range, style));
                }
                let links = span
                    .link
                    .as_ref()
                    .map_or_else(Vec::new, |_| vec![fragment_range.clone()]);
                let urls = span.link.clone().into_iter().collect();
                let selection =
                    preview_fragment_selection(full_selection.as_ref(), fragment_range.clone());
                let search_ranges =
                    preview_fragment_search_ranges(&full_search_ranges, fragment_range.clone());
                prose.push_text(
                    script_fragment(
                        SelectablePreviewText::new(
                            ElementId::from(SharedString::from(format!(
                                "{id_prefix}-{block_index}-{fragment_index}"
                            ))),
                            StyledText::new(SharedString::from(fragment.to_string()))
                                .with_highlights(highlights),
                            block_index,
                            run_id,
                            run_text.clone(),
                            selection,
                            cx.entity(),
                        )
                        .with_search_ranges(search_ranges)
                        .with_run_offset(fragment_range.start)
                        .with_links(links, urls)
                        .into_any_element(),
                        span.style,
                        edges,
                        (font_size, line_height),
                        app,
                        cx,
                    ),
                    can_wrap_after,
                );
                fragment_index += 1;
            }
            piece_start += piece.len();
            if piece.ends_with('\n') {
                prose.break_line();
            }
        }
    }

    prose.into_aligned_element(line_height, alignment)
}

/// Selectable plain / highlighted preview text (code, captions, table cells).
pub(super) fn selectable_plain_text(
    app: &MarkionApp,
    id: ElementId,
    styled: StyledText,
    plain: impl Into<SharedString>,
    block_index: usize,
    run_id: PreviewTextRunId,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let plain = plain.into();
    let selection = active_preview_run_selection(app, block_index, run_id, plain.as_ref());
    let search_ranges = active_preview_search_ranges(app, block_index, run_id, plain.as_ref());
    SelectablePreviewText::new(
        id,
        styled,
        block_index,
        run_id,
        plain,
        selection,
        cx.entity().clone(),
    )
    .with_search_ranges(search_ranges)
    .into_any_element()
}

/// One shaped line of highlighted code (used when line numbers are shown).
pub(super) fn code_line_text(
    line: &[HighlightedSpan],
    palette: &CodePalette,
) -> (StyledText, String) {
    let mut text = String::new();
    let mut highlights = Vec::new();
    for span in line {
        let start = text.len();
        text.push_str(&span.text);
        if span.kind != HighlightKind::Plain {
            highlights.push((
                start..text.len(),
                HighlightStyle {
                    color: Some(palette.token_color(span.kind).into()),
                    ..HighlightStyle::default()
                },
            ));
        }
    }
    let plain = text.clone();
    if text.is_empty() {
        text.push(' ');
    }
    (
        StyledText::new(SharedString::from(text)).with_highlights(highlights),
        plain,
    )
}

/// Color the displayed text in place. The lexer strips line endings, but
/// editable projections retain CRLF and any final newline for caret mapping.
fn code_block_text(
    code: &str,
    lines: &[Vec<HighlightedSpan>],
    palette: &CodePalette,
) -> StyledText {
    let mut highlights = Vec::new();
    let starts = std::iter::once(0).chain(code.match_indices('\n').map(|(i, _)| i + 1));
    for (mut offset, line) in starts.zip(lines) {
        for span in line {
            let start = offset;
            offset += span.text.len();
            if span.kind != HighlightKind::Plain {
                highlights.push((
                    start..offset,
                    HighlightStyle {
                        color: Some(palette.token_color(span.kind).into()),
                        ..HighlightStyle::default()
                    },
                ));
            }
        }
    }
    let text = if code.is_empty() { " " } else { code };
    StyledText::new(SharedString::from(text.to_owned())).with_highlights(highlights)
}

/// Compute the minimal [`ListState::splice`] arguments to turn `old` into
/// `new`: the range of `old` indices that changed, and how many `new` items
/// replace them. Found via a common-prefix / common-suffix scan, which is exact
/// for the localized edits typing produces (one or a few adjacent blocks change)
/// and always correct — an identical slice yields an empty range and zero count.
pub(super) fn preview_block_splice(
    old: &[PreviewBlock],
    new: &[PreviewBlock],
) -> (std::ops::Range<usize>, usize) {
    block_splice(old, new)
}

/// Visual rows reconcile by stable source lineage rather than byte ranges.
/// The row builder still reads the fresh block slice after the splice, so
/// preserved rows receive current offsets without losing cached heights.
/// Height-mutable rows (whitespace) additionally compare their clamped line
/// count — identity alone would let a grown or shrunk whitespace row keep
/// a stale cached list height and under-report the scroll extent. Zero body
/// lines stay zero so a structural separator is distinct from one authored
/// blank line. Pixel height is a render-time `paragraph_line_height`
/// multiplier plus the separator band; splice only needs the clamped line
/// count so growth past the sanity bound (which no longer changes the
/// rendered height) also stops forcing re-measures.
pub(super) fn visual_block_splice(
    old: &[VisualBlock],
    new: &[VisualBlock],
) -> (std::ops::Range<usize>, usize) {
    let row_identity = |block: &VisualBlock| {
        (
            block.id,
            block
                .row_height_signature()
                .map(|lines| whitespace_clamped_line_count(lines as usize)),
        )
    };
    block_splice_by(old, new, |a, b| row_identity(a) == row_identity(b))
}

pub(super) fn block_splice<T: PartialEq>(old: &[T], new: &[T]) -> (std::ops::Range<usize>, usize) {
    block_splice_by(old, new, PartialEq::eq)
}

fn block_splice_by<T>(
    old: &[T],
    new: &[T],
    same: impl Fn(&T, &T) -> bool,
) -> (Range<usize>, usize) {
    let max_prefix = old.len().min(new.len());
    let mut prefix = 0;
    while prefix < max_prefix && same(&old[prefix], &new[prefix]) {
        prefix += 1;
    }
    // Longest common suffix, bounded so it cannot overlap the shared prefix in
    // the shorter slice.
    let max_suffix = max_prefix - prefix;
    let mut suffix = 0;
    while suffix < max_suffix && same(&old[old.len() - 1 - suffix], &new[new.len() - 1 - suffix]) {
        suffix += 1;
    }
    (prefix..(old.len() - suffix), new.len() - suffix - prefix)
}

/// Decide whether a render with a stale preview should parse now or keep
/// showing the previous blocks. Callers only ask when the preview IS stale
/// (blocks don't reflect the current document version).
///
/// Parse when typing has settled (`since_change` has outlived the debounce) or
/// when the last parse is so old that waiting longer would visibly freeze the
/// preview (`since_parse` past `PREVIEW_MAX_STALE`). `None` means "never":
/// never-changed (first render of a document) and never-parsed both must parse
/// immediately.
pub(super) fn should_parse_preview_now(
    since_change: Option<Duration>,
    since_parse: Option<Duration>,
) -> bool {
    let settled = since_change.is_none_or(|d| d >= PREVIEW_DEBOUNCE);
    let too_stale = since_parse.is_none_or(|d| d >= PREVIEW_MAX_STALE);
    settled || too_stale
}

/// Globally unique id for a background preview parse (see
/// `EditorTab::preview_parse_inflight`). Global uniqueness is what lets a
/// landing result safely locate its owning tab: `text_version`s can collide
/// across documents, but two tabs can never carry the same task id.
pub(super) fn next_preview_parse_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub(super) fn visual_highlight_style(
    inline_style: InlineStyle,
    link: bool,
) -> Option<HighlightStyle> {
    let mut style = HighlightStyle::default();
    let mut styled = false;
    if inline_style.bold {
        style.font_weight = Some(FontWeight::BOLD);
        styled = true;
    }
    if inline_style.italic {
        style.font_style = Some(FontStyle::Italic);
        styled = true;
    }
    if inline_style.strikethrough {
        style.strikethrough = Some(StrikethroughStyle {
            thickness: px(1.),
            color: None,
        });
        styled = true;
    }
    if inline_style.highlight {
        style.background_color = Some(rgba(PREVIEW_HIGHLIGHT_BG).into());
        styled = true;
    }
    if inline_style.superscript || inline_style.subscript {
        style.color = Some(rgb(PREVIEW_SUPER_SUB_COLOR).into());
        styled = true;
    }
    if inline_style.underline {
        style.underline = Some(UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        });
        styled = true;
    }
    if let Some(color) = inline_style.color {
        style.color = Some(rgb(color).into());
        styled = true;
    }
    if link {
        style.color = Some(rgb(PREVIEW_LINK_COLOR).into());
        style.underline = Some(UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        });
        styled = true;
    }
    styled.then_some(style)
}

fn overlay_highlight_style(mut base: HighlightStyle, overlay: HighlightStyle) -> HighlightStyle {
    if overlay.color.is_some() {
        base.color = overlay.color;
    }
    if overlay.font_weight.is_some() {
        base.font_weight = overlay.font_weight;
    }
    if overlay.font_style.is_some() {
        base.font_style = overlay.font_style;
    }
    if overlay.background_color.is_some() {
        base.background_color = overlay.background_color;
    }
    if overlay.underline.is_some() {
        base.underline = overlay.underline;
    }
    if overlay.strikethrough.is_some() {
        base.strikethrough = overlay.strikethrough;
    }
    if overlay.fade_out.is_some() {
        base.fade_out = overlay.fade_out;
    }
    base
}

/// Adds one visual overlay while preserving StyledText's contract: highlight
/// ranges must be UTF-8 boundaries, sorted, and non-overlapping. IME marked
/// text is an overlay on the projection's existing inline styles, so simply
/// appending it after later bold/link runs corrupts the resulting TextRun
/// lengths on Windows DirectWrite.
fn overlay_visual_highlight(
    text: &str,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    overlay_range: Range<usize>,
    overlay_style: HighlightStyle,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut highlights = highlights
        .into_iter()
        .filter(|(range, _)| !range.is_empty() && text.get(range.clone()).is_some())
        .collect::<Vec<_>>();
    highlights.sort_by_key(|(range, _)| (range.start, range.end));
    if overlay_range.is_empty() || text.get(overlay_range.clone()).is_none() {
        return highlights;
    }

    let mut boundaries = vec![overlay_range.start, overlay_range.end];
    boundaries.extend(
        highlights
            .iter()
            .flat_map(|(range, _)| [range.start, range.end]),
    );
    boundaries.sort_unstable();
    boundaries.dedup();

    let mut result: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for pair in boundaries.windows(2) {
        let range = pair[0]..pair[1];
        if range.is_empty() {
            continue;
        }
        let base = highlights.iter().find_map(|(highlighted, style)| {
            (highlighted.start <= range.start && highlighted.end >= range.end).then_some(*style)
        });
        let overlaid = overlay_range.start <= range.start && overlay_range.end >= range.end;
        let style = match (base, overlaid) {
            (Some(base), true) => overlay_highlight_style(base, overlay_style),
            (Some(base), false) => base,
            (None, true) => overlay_style,
            (None, false) => continue,
        };
        if let Some((previous, previous_style)) = result.last_mut()
            && previous.end == range.start
            && *previous_style == style
        {
            previous.end = range.end;
        } else {
            result.push((range, style));
        }
    }
    result
}

pub(super) fn visual_projection_highlights(
    projection: &VisualProjection,
    marked_range: Option<&Range<usize>>,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let highlights = projection
        .spans
        .iter()
        .filter_map(|span| {
            let style = if span.source {
                Some(HighlightStyle {
                    color: Some(rgb(PREVIEW_INLINE_CODE_COLOR).into()),
                    background_color: Some(rgba(PREVIEW_INLINE_CODE_BG).into()),
                    ..Default::default()
                })
            } else {
                visual_highlight_style(span.style, span.link)
            }?;
            Some((span.display_range.clone(), style))
        })
        .collect::<Vec<_>>();
    let Some(display_range) = marked_range
        .and_then(|range| projection.display_range_for_source_range(range.clone()))
        .filter(|range| !range.is_empty())
    else {
        return highlights;
    };
    overlay_visual_highlight(
        &projection.text,
        highlights,
        display_range,
        HighlightStyle {
            underline: Some(UnderlineStyle {
                color: Some(rgb(0x2563eb).into()),
                thickness: px(1.),
                wavy: false,
            }),
            ..Default::default()
        },
    )
}

pub(super) fn visual_text_element(
    block: &VisualBlock,
    block_index: usize,
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let source_selection = app.active_tab().selected_range.clone();
    let source_cursor = app.active_tab().cursor_offset();
    let marked_range = app.active_tab().marked_range.clone();
    let projection = build_visual_projection_with_marked_range(
        app.active_tab().document.text(),
        block,
        source_selection.clone(),
        source_cursor,
        marked_range.clone(),
        !app.stable_visual_inline,
    );
    let mut highlights = visual_projection_highlights(&projection, marked_range.as_ref());
    if app.search_visible {
        for (index, target) in app.search_matches.iter().enumerate() {
            let SearchTarget::Source(found) = target else {
                continue;
            };
            let Some(display_range) = projection
                .display_range_for_source_range(found.range.clone())
                .filter(|range| !range.is_empty())
            else {
                continue;
            };
            highlights = overlay_visual_highlight(
                &projection.text,
                highlights,
                display_range,
                HighlightStyle {
                    background_color: Some(
                        if app.current_search_index == Some(index) {
                            app.palette().search_current
                        } else {
                            app.palette().search_match
                        }
                        .into(),
                    ),
                    ..Default::default()
                },
            );
        }
    }
    #[cfg(test)]
    let test_projection = visual_block_is_focused(app, block).then_some((
        projection.text.clone(),
        projection.revealed_source_ranges.clone(),
    ));
    #[cfg(test)]
    let test_projection_styles = visual_block_is_focused(app, block).then(|| {
        projection
            .spans
            .iter()
            .filter(|span| !span.source)
            .map(|span| span.style)
            .collect()
    });
    VisualEditableText {
        element_id: ElementId::from(("visual-text", block_index)),
        block_index,
        source_island: false,
        text: StyledText::new(SharedString::from(projection.text.clone()))
            .with_highlights(highlights),
        projection,
        source_selection,
        source_cursor,
        marked_range,
        caret_active: visual_block_owns_caret(app, block_index),
        navigation_active: true,
        table_cell: None,
        navigation_y_offset: Pixels::ZERO,
        entity: cx.entity(),
        whitespace_caret: None,
        #[cfg(test)]
        test_projection,
        #[cfg(test)]
        test_projection_styles,
    }
    .into_any_element()
}

fn visual_math_hit_target(
    source_range: Range<usize>,
    boundary: usize,
    open_editor: bool,
    cx: &mut Context<MarkionApp>,
) -> Div {
    div()
        .flex_1()
        .h_full()
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                let focus_handle = app.focus_handle.clone();
                window.focus(&focus_handle, cx);
                app.file_tree_query_focused = false;
                app.search_focus = None;
                app.search_control_focus = None;
                app.input_marked_len = 0;
                app.active_tab_mut().clear_preview_selection();
                app.active_tab_mut().begin_text_selection(event);
                if event.click_count >= 2 && !event.modifiers.shift {
                    app.move_to_visual_editor_target(source_range.clone(), cx);
                } else if event.modifiers.shift {
                    app.select_to(boundary, cx);
                } else {
                    app.move_to(boundary, cx);
                    if open_editor {
                        app.open_inline_math_editor(source_range.clone(), cx);
                    }
                }
            }),
        )
        .on_mouse_move(cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
            if app.active_tab_mut().should_extend_selection(event) {
                app.select_to(boundary, cx);
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                app.finish_visual_text_selection(cx);
            }),
        )
}

/// Leading/trailing hit target of a formula atom inside an unfocused Visual
/// Edit table cell. Unlike the prose target it owns the click, so the outer
/// cell's padding fallback cannot replace the formula's exact source boundary,
/// and modified clicks still enter the shared cell-selection gate.
fn visual_table_math_hit_target(
    block_index: usize,
    source_range: Range<usize>,
    boundary: usize,
    cx: &mut Context<MarkionApp>,
) -> Div {
    div()
        .flex_1()
        .h_full()
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                window.focus(&app.focus_handle, cx);
                if event.click_count >= 2 && !event.modifiers.shift {
                    app.move_to_visual_editor_target(source_range.clone(), cx);
                    return;
                }
                if app.structured_pointer_down(block_index, boundary, event, cx) {
                    return;
                }
                app.file_tree_query_focused = false;
                app.search_focus = None;
                app.search_control_focus = None;
                app.input_marked_len = 0;
                app.active_tab_mut().clear_preview_selection();
                app.active_tab_mut().begin_text_selection(event);
                if app.token_editor.is_some() {
                    app.cancel_token_editor(cx);
                }
                if event.modifiers.shift {
                    app.select_to(boundary, cx);
                } else {
                    app.move_to(boundary, cx);
                }
            }),
        )
        .on_mouse_move(cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
            if app.active_tab_mut().should_extend_selection(event) {
                app.select_to(boundary, cx);
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                app.finish_visual_text_selection(cx);
            }),
        )
}

/// Lets a formula atom narrow with its table cell. The box never exceeds the
/// cell's content width, and keeps the raster's aspect ratio so a clamped box
/// scales the formula down instead of overflowing into the neighboring cell.
fn formula_atom_fits_cell(mut atom: Div, raster: Size<Pixels>) -> Div {
    // GPUI has no builder for `aspect-ratio`; refine the style directly.
    let style = atom.style();
    style.aspect_ratio = Some(f32::from(raster.width) / f32::from(raster.height));
    atom.max_w_full()
}

/// Image box of a rendered formula: the raster, an optional selection
/// highlight, the bottom margin that lifts its baseline to the surrounding
/// text, and its debug selector. With `fit_cell` the box may narrow with a
/// table cell (see `formula_atom_fits_cell`); otherwise it keeps the raster's
/// metric height. Callers attach the hit targets suited to their context.
fn formula_atom_frame(
    image: Arc<MathImage>,
    baseline_margin: Pixels,
    fit_cell: bool,
    selector: String,
    selected: bool,
) -> Div {
    let scalable = fit_cell && image.size.width > Pixels::ZERO && image.size.height > Pixels::ZERO;
    let frame = div()
        .relative()
        .flex_none()
        .w(image.size.width)
        .mb(baseline_margin);
    let frame = if scalable {
        formula_atom_fits_cell(frame, image.size)
    } else {
        frame.h(image.ascent + image.descent)
    };
    let raster = img(ImageSource::Render(image.image.clone()))
        .absolute()
        .top_0()
        .left_0();
    let raster = if scalable {
        raster.w_full().h_full()
    } else {
        raster.w(image.size.width).h(image.size.height)
    };
    frame
        .debug_selector(move || selector.clone())
        .when(selected, |atom| atom.bg(rgba(PREVIEW_SELECTION_COLOR)))
        .child(raster)
}

/// Image frame of a Visual Edit formula atom; `inline_metrics` is `None` for
/// display/block callers.
fn visual_math_atom_frame(
    app: &MarkionApp,
    image: Arc<MathImage>,
    source_range: Range<usize>,
    inline_metrics: Option<(f32, f32)>,
    fit_cell: bool,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let selected = {
        let selection = &app.active_tab().selected_range;
        !selection.is_empty()
            && selection.start < source_range.end
            && selection.end > source_range.start
    };
    let baseline_margin = inline_metrics.map_or(px(0.), |(font_size, line_height)| {
        inline_math_baseline_margin(
            cx,
            &app.resolved_font_families.rendered,
            font_size,
            line_height,
            image.descent,
        )
    });
    formula_atom_frame(
        image,
        baseline_margin,
        fit_cell,
        format!("visual-math-atom-{}", source_range.start),
        selected,
    )
}

/// Two equal hit halves filling an absolutely positioned box.
fn math_hit_overlay(children: Vec<Div>) -> Div {
    div()
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .left_0()
        .flex()
        .children(children)
}

fn visual_math_atom(
    app: &MarkionApp,
    image: Arc<MathImage>,
    source_range: Range<usize>,
    inline_metrics: Option<(f32, f32)>,
    open_editor: bool,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let source_start = source_range.start;
    let source_end = source_range.end;
    visual_math_atom_frame(app, image, source_range.clone(), inline_metrics, false, cx)
        .child(math_hit_overlay(vec![
            visual_math_hit_target(source_range.clone(), source_start, open_editor, cx),
            visual_math_hit_target(source_range, source_end, open_editor, cx),
        ]))
        .into_any_element()
}

/// Rendered formula inside an unfocused Visual Edit table cell. The frame is
/// the prose atom's, narrowed to the cell when needed; the halves use the
/// cell-scoped target so the outer cell's padding fallback cannot replace the
/// formula's exact source boundary.
fn visual_table_math_atom(
    app: &MarkionApp,
    image: Arc<MathImage>,
    source_range: Range<usize>,
    block_index: usize,
    inline_metrics: (f32, f32),
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let source_start = source_range.start;
    let source_end = source_range.end;
    visual_math_atom_frame(
        app,
        image,
        source_range.clone(),
        Some(inline_metrics),
        true,
        cx,
    )
    .child(math_hit_overlay(vec![
        visual_table_math_hit_target(block_index, source_range.clone(), source_start, cx),
        visual_table_math_hit_target(block_index, source_range, source_end, cx),
    ]))
    .into_any_element()
}

/// Test-only counter of inline HTML image atoms built during rendering.
#[cfg(test)]
pub(super) static VISUAL_HTML_IMAGE_ATOM_BUILDS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Inline raw-HTML `<img>` atom inside Visual Edit prose. Mirrors the math
/// atom: the loaded image (or a compact alt/URL chip while pending or on
/// error) with a selection highlight and start/end hit targets that place the
/// caret at the authored tag's byte boundaries.
fn visual_html_image_atom(
    app: &MarkionApp,
    image: &VisualHtmlImage,
    source_range: Range<usize>,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let selected = {
        let selection = &app.active_tab().selected_range;
        !selection.is_empty()
            && selection.start < source_range.end
            && selection.end > source_range.start
    };
    #[cfg(test)]
    {
        VISUAL_HTML_IMAGE_ATOM_BUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    let content = match app.preview_image_entry(&image.url, &image.identity, document_dir) {
        PreviewImageEntry::Ready(ready) => {
            // Same presentation rules as `preview_image_view`: supersampled
            // (SVG) entries present at their intrinsic display width, plain
            // rasters keep implicit pixel sizing, and authored HTML width/height
            // hints override both when present.
            let supersampled = ready.display_width != ready.width;
            let sized = resolve_html_img_display_size(
                image.width,
                image.height,
                ready.display_width as f32,
                ready.display_height as f32,
            );
            let rendered = img(ImageSource::Render(ready.image)).max_w_full();
            if let Some((width, height)) = sized {
                rendered.w(px(width)).h(px(height)).into_any_element()
            } else if supersampled {
                rendered
                    .w(px(ready.display_width as f32))
                    .into_any_element()
            } else {
                rendered.into_any_element()
            }
        }
        PreviewImageEntry::Pending | PreviewImageEntry::Error(_) => {
            let label = if image.alt.is_empty() {
                image.url.as_str()
            } else {
                image.alt.as_str()
            };
            div()
                .max_w(px(240.))
                .overflow_x_hidden()
                .truncate()
                .px_2()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(rgb(0xcbd5e1))
                .bg(rgb(0xf8fafc))
                .text_size(px(11.))
                .text_color(rgb(0x64748b))
                .child(label.to_string())
                .into_any_element()
        }
    };
    div()
        .relative()
        .flex_none()
        .max_w_full()
        .when(selected, |atom| atom.bg(rgba(PREVIEW_SELECTION_COLOR)))
        .child(content)
        .child(
            div()
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .left_0()
                .flex()
                .child(visual_math_hit_target(
                    source_range.clone(),
                    source_range.start,
                    false,
                    cx,
                ))
                .child(visual_math_hit_target(
                    source_range.clone(),
                    source_range.end,
                    false,
                    cx,
                )),
        )
        .into_any_element()
}

fn visual_projection_fragment(
    block_index: usize,
    fragment_index: usize,
    visible: String,
    source_range: Range<usize>,
    style: Option<HighlightStyle>,
    pending_caret: &mut Option<usize>,
    navigation_active: bool,
    navigation_y_offset: Pixels,
    footnote_label: Option<&str>,
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
    #[cfg(test)] test_projection: Option<(String, Vec<Range<usize>>)>,
    #[cfg(test)] test_projection_styles: Option<Vec<InlineStyle>>,
) -> gpui::AnyElement {
    // Resolve hidden markers through the full projection before choosing a
    // fragment. Shared endpoints belong to one fragment, including at wraps.
    let caret_active = visual_block_owns_caret(app, block_index)
        && pending_caret
            .is_some_and(|cursor| source_range.contains(&cursor) || cursor == source_range.end);
    if caret_active {
        *pending_caret = None;
    }
    let visible_len = visible.len();
    let highlights = style
        .map(|style| vec![(0..visible_len, style)])
        .unwrap_or_default();
    let element = VisualEditableText {
        element_id: ElementId::from(SharedString::from(format!(
            "visual-mixed-{block_index}-{fragment_index}"
        ))),
        block_index,
        source_island: false,
        text: StyledText::new(SharedString::from(visible.clone())).with_highlights(highlights),
        projection: VisualProjection {
            text: visible,
            segments: vec![markion::VisualProjectionSegment {
                display_range: 0..visible_len,
                source_range: source_range.clone(),
                atomic: visible_len != source_range.len(),
            }],
            spans: Vec::new(),
            revealed_source_ranges: Vec::new(),
            source_anchor: source_range.start,
        },
        source_selection: app.active_tab().selected_range.clone(),
        source_cursor: app.active_tab().cursor_offset(),
        marked_range: app.active_tab().marked_range.clone(),
        caret_active,
        navigation_active,
        table_cell: None,
        navigation_y_offset,
        entity: cx.entity(),
        whitespace_caret: None,
        #[cfg(test)]
        test_projection,
        #[cfg(test)]
        test_projection_styles,
    }
    .into_any_element();
    with_footnote_tooltip(
        app,
        footnote_label,
        element,
        ElementId::from((
            "visual-footnote-hover",
            block_index * 10_000 + fragment_index,
        )),
    )
}

/// Compute break opportunities on the whole displayed string, across style boundaries.
struct ProseWrapBreaks(Vec<usize>);

impl ProseWrapBreaks {
    fn new(text: &str) -> Self {
        Self(
            unicode_linebreak::linebreaks(text)
                .map(|(offset, _)| offset)
                .collect(),
        )
    }

    fn fragments(
        &self,
        range: Range<usize>,
        code: bool,
    ) -> impl Iterator<Item = (Range<usize>, bool, FragmentEdges)> + '_ {
        // Keep short command names together while preserving the Unicode
        // break decision at the boundary (including following punctuation).
        let atomic = code && range.len() <= 32;
        let first = self.0.partition_point(|offset| {
            if atomic {
                *offset < range.end
            } else {
                *offset <= range.start
            }
        });
        let last = self.0.partition_point(|offset| *offset <= range.end);
        let mut start = range.start;
        self.0[first..last]
            .iter()
            .map(|&end| (end, true))
            .chain(std::iter::once((range.end, false)))
            .filter_map(move |(end, can_wrap_after)| {
                let fragment = start..end;
                start = end;
                let edges = FragmentEdges {
                    first: fragment.start == range.start,
                    last: fragment.end == range.end,
                };
                (!fragment.is_empty()).then_some((fragment, can_wrap_after, edges))
            })
    }

    fn can_wrap_at(&self, offset: usize) -> bool {
        self.0.binary_search(&offset).is_ok()
    }
}

#[test]
fn short_inline_commands_stay_whole_but_long_ones_keep_breaks() {
    for code in [
        "xdg-user-dirs-update",
        "xdg-user-dirs-update --force --another-very-long-option",
    ] {
        let breaks = ProseWrapBreaks::new(code);
        let fragments = breaks.fragments(0..code.len(), true).collect::<Vec<_>>();
        assert_eq!(fragments.len() == 1, code.len() <= 32);
        assert_eq!(fragments.last().unwrap().0.end, code.len());
        for (i, (_, _, edges)) in fragments.iter().enumerate() {
            assert_eq!(edges.first, i == 0);
            assert_eq!(edges.last, i + 1 == fragments.len());
        }
    }
}

#[derive(Default)]
struct MixedProse {
    complete_lines: Vec<Vec<gpui::AnyElement>>,
    line: Vec<gpui::AnyElement>,
    pending_text: Vec<gpui::AnyElement>,
}

impl MixedProse {
    fn finish_text(&mut self) {
        let child = match self.pending_text.len() {
            0 => return,
            1 => self.pending_text.pop().unwrap(),
            // Keep each child's style and interaction ranges while letting the
            // outer flex row wrap this text as one item.
            _ => div()
                .flex_none()
                .flex()
                .items_end()
                .children(self.pending_text.drain(..))
                .into_any_element(),
        };
        self.line.push(child);
    }

    fn push_text(&mut self, child: gpui::AnyElement, can_wrap_after: bool) {
        self.pending_text.push(child);
        if can_wrap_after {
            self.finish_text();
        }
    }

    fn push_atom(&mut self, child: gpui::AnyElement) {
        self.finish_text();
        self.line.push(child);
    }

    fn break_line(&mut self) {
        self.finish_text();
        self.complete_lines.push(std::mem::take(&mut self.line));
    }

    fn into_lines(mut self) -> Vec<Vec<gpui::AnyElement>> {
        self.break_line();
        self.complete_lines
    }

    fn into_aligned_element(self, line_height: f32, alignment: TableAlignment) -> gpui::AnyElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .children(self.into_aligned_rows(line_height, alignment))
            .into_any_element()
    }

    fn into_aligned_rows(
        self,
        line_height: f32,
        alignment: TableAlignment,
    ) -> impl Iterator<Item = Div> {
        self.into_lines().into_iter().map(move |line| {
            div()
                .w_full()
                .min_h(px(line_height))
                .flex()
                .flex_wrap()
                .items_end()
                .when(alignment == TableAlignment::Center, |row| {
                    row.justify_center()
                })
                .when(alignment == TableAlignment::Right, |row| row.justify_end())
                .children(line)
        })
    }
}

/// Source-backed mixed layout for Visual Edit. Focused formulas and image tags
/// are source pieces in the projection. Other formulas and images stay inline
/// atoms alongside editable prose and footnote tooltips.
pub(super) fn visual_text_with_math_element(
    block: &VisualBlock,
    block_index: usize,
    app: &MarkionApp,
    display_scale: f32,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let typography = app.typography_metrics();
    let inline_metrics = visual_inline_text_metrics(block, typography);
    let has_math = block.editable_runs.iter().any(|run| run.math.is_some());
    let has_html_image = block
        .editable_runs
        .iter()
        .any(|run| run.html_image.is_some());
    // Ordinary URL and heading links need only source-mapped shaped text, which
    // lets CJK labels wrap at natural character boundaries.
    let has_footnote_navigation = block.editable_runs.iter().any(|run| {
        matches!(
            run.navigation.as_ref(),
            Some(VisualNavigationTarget::Footnote { .. })
        )
    });
    // Reveal groups have already proven the tag syntax. Only authored HTML
    // breaks need explicit empty rows; ordinary prose keeps its shaped flow.
    let has_html_break = block.reveal_groups.iter().any(|group| {
        group.kind == markion::VisualRevealKind::InlineHtml
            && app
                .active_tab()
                .document
                .text()
                .get(group.source_range.clone())
                .and_then(|tag| tag.get(..3))
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("<br"))
    });
    if !has_math
        && !has_html_image
        && !has_html_break
        && !has_footnote_navigation
        && !block
            .editable_runs
            .iter()
            .any(|run| run.style.code || run.style.superscript || run.style.subscript)
    {
        return visual_text_element(block, block_index, app, cx);
    }

    let projection = build_visual_projection_with_marked_range(
        app.active_tab().document.text(),
        block,
        app.active_tab().selected_range.clone(),
        app.active_tab().cursor_offset(),
        app.active_tab().marked_range.clone(),
        !app.stable_visual_inline,
    );
    #[cfg(test)]
    let focused_test_projection = visual_block_is_focused(app, block).then(|| {
        (
            projection.text.clone(),
            projection.revealed_source_ranges.clone(),
        )
    });
    #[cfg(test)]
    let focused_test_projection_styles = visual_block_is_focused(app, block).then(|| {
        projection
            .spans
            .iter()
            .filter(|span| !span.source)
            .map(|span| span.style)
            .collect::<Vec<_>>()
    });
    #[cfg(test)]
    let mut recorded_full_projection = false;
    let mut pending_caret = projection
        .display_for_source(app.active_tab().cursor_offset())
        .map(|display| projection.source_for_display(display));
    let mut prose = MixedProse::default();
    let breaks = ProseWrapBreaks::new(&projection.text);
    let mut fragment_index = 0usize;
    for (segment, projected_span) in projection.segments.iter().zip(&projection.spans) {
        let navigation_y_offset = if projected_span.source {
            Pixels::ZERO
        } else {
            px(
                resolved_script_metrics(projected_span.style, inline_metrics, app, cx)
                    .map_or(0., |(_, _, top)| top),
            )
        };
        let math = (!projected_span.source).then(|| {
            block
                .editable_runs
                .iter()
                .find(|run| run.math.is_some() && run.content_range == segment.source_range)
        });
        if let Some(Some(run)) = math
            && let Some(math) = &run.math
            && let MathCacheEntry::Ready(image) = app.math_entry(
                &math.latex,
                math.style,
                typography.math_font_size(math.style),
                1.0,
                display_scale,
                app.palette().text,
            )
        {
            prose.push_atom(visual_math_atom(
                app,
                image,
                math.source_range.clone(),
                Some(inline_metrics),
                app.stable_visual_inline && math.style == MathLayoutStyle::Text,
                cx,
            ));
            continue;
        }

        let html_image = (!projected_span.source).then(|| {
            block
                .editable_runs
                .iter()
                .find(|run| run.html_image.is_some() && run.content_range == segment.source_range)
        });
        if let Some(Some(run)) = html_image
            && let Some(image) = &run.html_image
        {
            prose.push_atom(visual_html_image_atom(
                app,
                image,
                segment.source_range.clone(),
                document_dir,
                cx,
            ));
            continue;
        }

        let visible = &projection.text[segment.display_range.clone()];
        let style = if projected_span.source {
            Some(HighlightStyle {
                color: Some(rgb(PREVIEW_INLINE_CODE_COLOR).into()),
                background_color: Some(rgba(PREVIEW_INLINE_CODE_BG).into()),
                ..Default::default()
            })
        } else {
            visual_highlight_style(projected_span.style, projected_span.link)
        };
        let can_split = visible.len() == segment.source_range.len();
        let mut piece_start = segment.display_range.start;
        for piece in visible.split_inclusive('\n') {
            let had_break = piece.ends_with('\n');
            let content = if let Some(without_lf) = piece.strip_suffix('\n') {
                without_lf.strip_suffix('\r').unwrap_or(without_lf)
            } else {
                piece
            };
            let content_range = piece_start..piece_start + content.len();
            let fragments = if can_split {
                Some(breaks.fragments(
                    content_range.clone(),
                    projected_span.style.code && !projected_span.source,
                ))
            } else {
                None
            };
            let atomic = (!can_split && !content.is_empty()).then(|| {
                let can_wrap_after = breaks.can_wrap_at(content_range.end);
                (content_range, can_wrap_after, FragmentEdges::BOTH)
            });
            for (range, can_wrap_after, edges) in fragments.into_iter().flatten().chain(atomic) {
                // Non-identity segments use their original source bounds for
                // hit testing, even when visible and source byte lengths differ.
                let local_start = range.start - segment.display_range.start;
                let source_start =
                    (segment.source_range.start + local_start).min(segment.source_range.end);
                let source_end = source_start
                    .saturating_add(range.len())
                    .min(segment.source_range.end);
                let source_range = source_start..source_end;
                #[cfg(test)]
                let (test_projection, test_projection_styles) = if !recorded_full_projection {
                    recorded_full_projection = true;
                    (
                        focused_test_projection.clone(),
                        focused_test_projection_styles.clone(),
                    )
                } else {
                    (None, None)
                };
                prose.push_text(
                    script_fragment(
                        visual_projection_fragment(
                            block_index,
                            fragment_index,
                            projection.text[range].to_string(),
                            source_range.clone(),
                            style.clone(),
                            &mut pending_caret,
                            true,
                            navigation_y_offset,
                            visual_run_footnote_label(block, &source_range),
                            app,
                            cx,
                            #[cfg(test)]
                            test_projection,
                            #[cfg(test)]
                            test_projection_styles,
                        ),
                        if projected_span.source {
                            InlineStyle::default()
                        } else {
                            projected_span.style
                        },
                        edges,
                        inline_metrics,
                        app,
                        cx,
                    ),
                    can_wrap_after,
                );
                fragment_index += 1;
            }
            piece_start += piece.len();
            if had_break {
                prose.break_line();
            }
        }
    }

    let mut lines = prose.into_lines();

    // Blank list lines have source positions but no glyphs. Mixed prose
    // (links/math/scripts) still needs a hit target and caret on those rows.
    if matches!(block.kind, VisualBlockKind::ListItem { .. }) {
        let mut display_start = 0;
        for (line_index, text) in projection.text.split('\n').enumerate() {
            if text.is_empty()
                && let Some(line) = lines.get_mut(line_index)
                && line.is_empty()
            {
                let anchor = projection.source_for_display(display_start);
                line.push(visual_projection_fragment(
                    block_index,
                    fragment_index,
                    " ".into(),
                    anchor..anchor,
                    None,
                    &mut pending_caret,
                    true,
                    Pixels::ZERO,
                    None,
                    app,
                    cx,
                    #[cfg(test)]
                    None,
                    #[cfg(test)]
                    None,
                ));
                fragment_index += 1;
            }
            display_start += text.len() + 1;
        }
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .children(lines.into_iter().enumerate().map(|(line_index, line)| {
            div()
                .w_full()
                .min_h(px(inline_metrics.1))
                .flex()
                .flex_wrap()
                .items_end()
                .debug_selector(move || format!("visual-mixed-line-{block_index}-{line_index}"))
                .children(line)
        }))
        .into_any_element()
}

fn visual_run_footnote_label<'a>(
    block: &'a VisualBlock,
    source_range: &std::ops::Range<usize>,
) -> Option<&'a str> {
    block.editable_runs.iter().find_map(|run| {
        let VisualNavigationTarget::Footnote { label } = run.navigation.as_ref()? else {
            return None;
        };
        let range = &run.content_range;
        (source_range.start < range.end && source_range.end > range.start).then_some(label.as_str())
    })
}

pub(super) fn visual_source_island_view(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let document_text = app.active_tab().document.text();
    let source = document_text[block.source_range.clone()].to_string();
    // Unprovable data-URI image spans fall back to this island; their opaque
    // payload collapses into the shared token instead of raw base64.
    let (projection, token_displays) = visual_payload_field_projection(
        document_text,
        &VisualEditorField {
            kind: VisualEditorFieldKind::HtmlSource,
            source_range: block.source_range.clone(),
        },
    );
    let styled = if token_displays.is_empty() {
        StyledText::new(SharedString::from(source))
    } else {
        StyledText::new(SharedString::from(projection.text.clone())).with_highlights(
            token_displays
                .iter()
                .map(|range| (range.clone(), elided_token_highlight()))
                .collect::<Vec<_>>(),
        )
    };
    div()
        .mb_2()
        .px_2()
        .py_1()
        .border_l_2()
        .border_color(rgb(0xcbd5e1))
        .bg(rgb(0xf8fafc))
        .font(code_slot_font(&app.resolved_font_families.code))
        .text_size(px(typography.source_island_font_size))
        .line_height(px(typography.source_island_line_height))
        .child(VisualEditableText {
            element_id: ElementId::from(("visual-source-island", block_index)),
            block_index,
            source_island: true,
            text: styled,
            projection,
            source_selection: app.active_tab().selected_range.clone(),
            source_cursor: app.active_tab().cursor_offset(),
            marked_range: app.active_tab().marked_range.clone(),
            caret_active: visual_block_owns_caret(app, block_index),
            navigation_active: true,
            table_cell: None,
            navigation_y_offset: Pixels::ZERO,
            entity: cx.entity(),
            whitespace_caret: None,
            #[cfg(test)]
            test_projection: None,
            #[cfg(test)]
            test_projection_styles: None,
        })
}

/// Hit-testable empty-paragraph surface for a `Whitespace` row. The caret
/// Y is derived from how many covered newlines sit before the source caret,
/// so repeated Enter at the document tail moves the insertion line down
/// the row. Clicks map the same way even when the row does not own the
/// caret. IME bounds still fall back to `visual_input_bounds` before the
/// row has painted.
pub(super) fn visual_whitespace_caret_element(
    app: &MarkionApp,
    source_range: Range<usize>,
    block_index: usize,
    line_height: f32,
    paragraph_spacing: f32,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let text = app.active_tab().document.text();
    let cursor = app.active_tab().cursor_offset();
    let caret_line = whitespace_caret_line(source_range.clone(), cursor, text);
    let band = whitespace_separator_band(source_range.clone(), text, paragraph_spacing);
    let caret_height = if band > 0. && caret_line == 0 {
        band.max(1.)
    } else {
        line_height
    };
    let anchor = source_range.start;
    let projection = VisualProjection {
        text: String::new(),
        segments: vec![markion::VisualProjectionSegment {
            display_range: 0..0,
            source_range: anchor..anchor,
            atomic: false,
        }],
        spans: Vec::new(),
        revealed_source_ranges: Vec::new(),
        source_anchor: anchor,
    };
    VisualEditableText {
        element_id: ElementId::from(("visual-whitespace-caret", block_index)),
        block_index,
        source_island: false,
        text: StyledText::new(SharedString::from("")),
        projection,
        source_selection: app.active_tab().selected_range.clone(),
        source_cursor: cursor,
        marked_range: app.active_tab().marked_range.clone(),
        caret_active: visual_block_owns_caret(app, block_index),
        navigation_active: false,
        table_cell: None,
        navigation_y_offset: Pixels::ZERO,
        entity: cx.entity(),
        whitespace_caret: Some(WhitespaceCaretLayout {
            caret_shift: px(whitespace_line_top(
                source_range.clone(),
                caret_line,
                text,
                line_height,
                paragraph_spacing,
            )),
            source_range,
            line_height,
            paragraph_spacing,
            caret_height,
        }),
        #[cfg(test)]
        test_projection: None,
        #[cfg(test)]
        test_projection_styles: None,
    }
    .into_any_element()
}

/// True when `block_index` is the single visual row that should paint the
/// document caret. Block source ranges can touch (and, for recovered parser
/// overlaps, even intersect), so ownership is resolved through the same
/// first-match lookup that drives caret reveal scrolling.
pub(super) fn visual_block_owns_caret(app: &MarkionApp, block_index: usize) -> bool {
    if app.active_tab().structured_selection.is_some() {
        return false;
    }
    let tab = app.active_tab();
    // Most visible rows cannot own the caret. Only resolve precedence
    // (including overlapping rows, math ends and EOF) for possible owners.
    if !tab
        .visual_list_blocks
        .get(block_index)
        .is_some_and(|b| b.touches_offset(tab.cursor_offset()))
    {
        return false;
    }
    visual_block_index_for_offset(
        &tab.visual_list_blocks,
        tab.cursor_offset(),
        tab.document.text().len(),
    ) == Some(block_index)
}

#[cfg(test)]
pub(super) fn visual_block_is_focused(app: &MarkionApp, block: &VisualBlock) -> bool {
    let cursor = app.active_tab().cursor_offset();
    visual_source_range_is_focused(
        &block.source_range,
        cursor,
        app.active_tab().document.text().len(),
    )
}

pub(super) fn visual_source_range_is_focused(
    source_range: &Range<usize>,
    cursor: usize,
    document_len: usize,
) -> bool {
    source_range.contains(&cursor) || (cursor == document_len && cursor == source_range.end)
}

/// Canonical GFM alert label, rendered bold in the callout title row. Like
/// list bullet glyphs this is document content, not app chrome, so it stays
/// untranslated.
fn callout_label(kind: AlertKind) -> &'static str {
    match kind {
        AlertKind::Note => "Note",
        AlertKind::Tip => "Tip",
        AlertKind::Important => "Important",
        AlertKind::Warning => "Warning",
        AlertKind::Caution => "Caution",
    }
}

fn callout_menu_label(language: Language, kind: AlertKind) -> &'static str {
    let message = match kind {
        AlertKind::Note => ContextMenuMsg::CalloutNote,
        AlertKind::Tip => ContextMenuMsg::CalloutTip,
        AlertKind::Important => ContextMenuMsg::CalloutImportant,
        AlertKind::Warning => ContextMenuMsg::CalloutWarning,
        AlertKind::Caution => ContextMenuMsg::CalloutCaution,
    };
    context_menu_t(language, message)
}

/// GitHub-style alert accents; readable on both light and dark themes, like
/// the fixed quote-decoration grays used alongside them.
fn callout_accent_color(kind: AlertKind) -> Rgba {
    match kind {
        AlertKind::Note => rgb(0x0969da),
        AlertKind::Tip => rgb(0x1a7f37),
        AlertKind::Important => rgb(0x8250df),
        AlertKind::Warning => rgb(0x9a6700),
        AlertKind::Caution => rgb(0xcf222e),
    }
}

/// Gap between a definition-list term and its first definition.
const DEFINITION_TERM_GAP: f32 = 2.;
/// Left indent of a definition-list definition.
const DEFINITION_DETAIL_INDENT: f32 = 24.;

/// Lucide counterparts of GitHub's alert Octicons.
fn callout_icon(kind: AlertKind) -> crate::ui::icon::Icon {
    use crate::ui::icon::Icon;
    match kind {
        AlertKind::Note => Icon::Info,
        AlertKind::Tip => Icon::Lightbulb,
        AlertKind::Important => Icon::MessageSquareWarning,
        AlertKind::Warning => Icon::TriangleAlert,
        AlertKind::Caution => Icon::OctagonAlert,
    }
}

fn quote_rule(palette: ThemePalette) -> Rgba {
    Rgba {
        a: 0.28,
        ..palette.text
    }
}

/// A faint left-to-right accent tint. Alpha-only, so it sits a few percent
/// off the theme surface in both light and dark themes.
fn callout_background(kind: AlertKind) -> gpui::Background {
    let accent = callout_accent_color(kind);
    gpui::linear_gradient(
        90.,
        gpui::linear_color_stop(Rgba { a: 0.10, ..accent }, 0.),
        gpui::linear_color_stop(Rgba { a: 0.03, ..accent }, 1.),
    )
}

/// The icon + bold accent label shared by preview callout cards and the
/// Visual Edit callout title row.
fn callout_title_row(kind: AlertKind, title: Option<&str>, font_size: f32) -> Div {
    let accent = callout_accent_color(kind);
    let label = SharedString::from(title.unwrap_or(callout_label(kind)).to_string());
    div()
        .flex()
        .items_center()
        .gap_1()
        .font_weight(FontWeight::BOLD)
        .text_size(px(font_size))
        .text_color(accent)
        .child(crate::ui::icon::icon(callout_icon(kind), font_size, accent))
        .child(label)
}

pub(super) fn visual_block_index_for_offset(
    blocks: &[VisualBlock],
    cursor: usize,
    document_len: usize,
) -> Option<usize> {
    // An explicit EOF insertion row takes precedence over the previous
    // block's inclusive EOF fallback, without changing ordinary boundaries.
    if cursor == document_len
        && let Some(index) = blocks
            .iter()
            .position(|block| block.source_span() == (cursor..cursor))
    {
        return Some(index);
    }
    blocks.iter().position(|block| {
        let span = block.source_span();
        visual_source_range_is_focused(&span, cursor, document_len)
            || (cursor == span.end && (block.is_math_block() || ends_in_table_cell(block)))
    })
}

// A row without a closing pipe shares its final caret with the start
// of the following gap. Direct field editing includes that endpoint.
fn ends_in_table_cell(block: &VisualBlock) -> bool {
    matches!(&block.editor, Some(VisualBlockEditor::Table { cells })
        if cells.last().is_some_and(|cell| cell.field.source_range.end == block.source_range.end))
}

/// Some blocks (notably tables) leave their line terminator in the gap.
/// Use the same writing positions for layout, pointer hits and navigation.
pub(super) fn visual_whitespace_range(
    blocks: &[VisualBlock],
    index: usize,
    text: &str,
) -> Range<usize> {
    let mut range = blocks[index].source_range.clone();
    if let Some(previous) = index.checked_sub(1).and_then(|i| blocks.get(i))
        && range.start == previous.source_range.end
        && range.start > 0
        && text.as_bytes().get(range.start - 1) != Some(&b'\n')
        && let Some(gap) = text.get(range.clone())
        && let Some(rest) = gap.strip_prefix("\r\n").or_else(|| gap.strip_prefix('\n'))
        // Preserve explicit trailing insertion positions unless the first
        // offset would actually type into a table cell.
        && ((range.end < text.len() && rest.contains('\n')) || ends_in_table_cell(previous))
    {
        range.start = range.end - rest.len();
    }
    range
}

/// Sanity bound for pathological documents; ~49k px of tail whitespace is far
/// beyond any real document while keeping row heights bounded.
pub(super) const WHITESPACE_ROW_MAX_LINES: usize = 4096;

/// Body-line count used for virtual-list splice identity. Zero stays zero so
/// a structural separator (no body line) is distinct from one authored blank
/// line. Pixel height is `count * paragraph_line_height` plus the separator
/// band at render time.
pub(super) fn whitespace_clamped_line_count(line_count: usize) -> usize {
    line_count.min(WHITESPACE_ROW_MAX_LINES)
}

/// Height of the body-line portion of a Visual Edit whitespace row. A
/// structural separator contributes paragraph spacing separately and may be
/// zero lines. Uncapped up to the sanity bound so authored trailing blank
/// lines stay visible.
pub(super) fn whitespace_row_height(line_count: usize, line_height: f32) -> f32 {
    whitespace_clamped_line_count(line_count) as f32 * line_height
}

/// Occupied height of a whitespace row: body lines plus the paragraph-spacing
/// band when the first newline is only the block separator.
pub(super) fn whitespace_row_extent(
    source_range: Range<usize>,
    text: &str,
    line_height: f32,
    paragraph_spacing: f32,
) -> f32 {
    whitespace_row_height(
        whitespace_painted_line_count(source_range.clone(), text),
        line_height,
    ) + whitespace_separator_band(source_range, text, paragraph_spacing)
}

/// Visual Edit preserves authored prose newlines as painted lines even when
/// CommonMark reparses those lines into fewer paragraph blocks after input.
/// Assigning paragraph spacing only to the final row of a same-context body
/// flow keeps its occupied height independent of that split/merge detail.
pub(super) fn visual_body_flow_paragraph_spacing(
    blocks: &[VisualBlock],
    block_index: usize,
    paragraph_spacing: f32,
) -> f32 {
    let Some(block) = blocks.get(block_index) else {
        return 0.;
    };
    if !matches!(
        block.kind,
        VisualBlockKind::Paragraph | VisualBlockKind::Whitespace
    ) {
        return 0.;
    }

    let same_context_body_row_follows = blocks.get(block_index + 1).is_some_and(|next| {
        matches!(
            next.kind,
            VisualBlockKind::Paragraph | VisualBlockKind::Whitespace
        ) && match (&block.quote_context, &next.quote_context) {
            (None, None) => true,
            (Some(current), Some(next)) => {
                current.depth == next.depth && current.group_source_range == next.group_source_range
            }
            _ => false,
        }
    });
    if same_context_body_row_follows {
        0.
    } else {
        paragraph_spacing
    }
}

pub(super) fn whitespace_painted_line_count(source_range: Range<usize>, text: &str) -> usize {
    whitespace_clamped_line_count(markion::whitespace_visible_line_count(text, source_range))
}

pub(super) fn whitespace_separator_band(
    source_range: Range<usize>,
    text: &str,
    paragraph_spacing: f32,
) -> f32 {
    if markion::whitespace_collapses_separator(text, source_range) {
        paragraph_spacing
    } else {
        0.
    }
}

fn whitespace_newline_offsets(source_range: Range<usize>, text: &str) -> Vec<usize> {
    let end = source_range.end.min(text.len());
    let start = source_range.start.min(end);
    let mut offsets: Vec<_> = text[start..end]
        .bytes()
        .enumerate()
        .filter(|(_, byte)| *byte == b'\n')
        .map(|(index, _)| {
            let offset = start + index;
            // Insert before the entire CRLF, never between CR and LF.
            if offset > start && text.as_bytes()[offset - 1] == b'\r' {
                offset - 1
            } else {
                offset
            }
        })
        .collect();
    // An empty document-end row is the insertion stop. A gap that already
    // contains newlines does not grow a phantom line past the last one.
    if offsets.is_empty() && end == text.len() {
        offsets.push(end);
    }
    offsets
}

pub(super) fn whitespace_navigation_line_count(source_range: Range<usize>, text: &str) -> usize {
    whitespace_newline_offsets(source_range, text).len()
}

/// Structural spacing remains a pointer target, never an extra arrow stop.
pub(super) fn whitespace_arrow_lines(range: Range<usize>, text: &str) -> Range<usize> {
    if range.is_empty() && range.end < text.len() {
        return 0..0;
    }
    let first = usize::from(markion::whitespace_collapses_separator(text, range.clone()));
    first..whitespace_navigation_line_count(range, text).max(1)
}

/// Line index within a whitespace row for a source caret. Each covered
/// newline is one painted empty-paragraph line: the caret on the first
/// newline sits on line 0; each later newline in the range moves it down.
pub(super) fn whitespace_caret_line(
    source_range: Range<usize>,
    cursor: usize,
    text: &str,
) -> usize {
    let end = source_range.end.min(text.len());
    let start = source_range.start.min(end);
    let cursor = cursor.clamp(start, end);
    let newlines_before = text[start..cursor]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count();
    let max_line = whitespace_navigation_line_count(start..end, text).saturating_sub(1);
    newlines_before.min(max_line)
}

/// Source offset of painted line `line` inside a whitespace range. Line 0 is
/// the first covered newline byte; later lines walk subsequent newlines. The
/// result stays inside `[start, end)` before another block; at EOF the final
/// empty line has its own `end` position.
pub(super) fn whitespace_source_at_line(
    source_range: Range<usize>,
    line: usize,
    text: &str,
) -> usize {
    let offsets = whitespace_newline_offsets(source_range.clone(), text);
    if offsets.is_empty() {
        return source_range.start.min(text.len());
    }
    offsets
        .get(line)
        .copied()
        .unwrap_or(*offsets.last().expect("non-empty newline list"))
}

/// Near-side landing offset when Up/Down enters a whitespace row: the first
/// covered newline when arriving from above, the last when arriving from below.
pub(super) fn whitespace_navigation_offset(
    source_range: Range<usize>,
    text: &str,
    from_above: bool,
) -> usize {
    let offsets = whitespace_newline_offsets(source_range.clone(), text);
    if offsets.is_empty() {
        return source_range.start.min(text.len());
    }
    if from_above {
        offsets[0]
    } else {
        *offsets.last().expect("non-empty newline list")
    }
}

pub(super) fn whitespace_line_top(
    source_range: Range<usize>,
    line: usize,
    text: &str,
    line_height: f32,
    paragraph_spacing: f32,
) -> f32 {
    let band = whitespace_separator_band(source_range, text, paragraph_spacing);
    if band > 0. {
        if line == 0 {
            0.
        } else {
            band + (line - 1) as f32 * line_height
        }
    } else {
        line as f32 * line_height
    }
}

pub(super) fn whitespace_source_at_y(
    source_range: Range<usize>,
    rel_y: Pixels,
    text: &str,
    line_height: f32,
    paragraph_spacing: f32,
) -> usize {
    let band = whitespace_separator_band(source_range.clone(), text, paragraph_spacing);
    let rel_y = f32::from(rel_y).max(0.);
    let line = if band > 0. && rel_y < band {
        0
    } else if band > 0. {
        1 + ((rel_y - band) / line_height.max(1.)).floor() as usize
    } else {
        (rel_y / line_height.max(1.)).floor() as usize
    };
    whitespace_source_at_line(source_range, line, text)
}

/// Viewport inset for the Visual Edit caret geometry gate. One default preview
/// line height so a caret on the last visible pixel has room for the next
/// glyph without pulling mid-pane clicks. Call sites pass the live
/// `preview_row_line_height` so custom typography stays aligned.
// Consumed only by the caret-viewport tests; production call sites pass the
// live typography metrics instead of this default.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) const VISUAL_CARET_VIEWPORT_INSET: f32 = PREVIEW_LINE_HEIGHT;

/// How the Visual Edit list should move to keep a caret usable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum VisualCaretScrollAction {
    None,
    /// Target row is too far away to reveal using local pixel geometry.
    PinItem,
    /// Item is known but has no usable bounds (typically above the scroll top).
    RevealItem,
    /// Scroll the current logical top by this pixel delta (positive = down).
    Pixel(Pixels),
}

/// Pure geometry gate: no document or derived-cache access.
pub(super) fn visual_caret_scroll_action(
    viewport: Bounds<Pixels>,
    caret: Option<Bounds<Pixels>>,
    item_bounds: Option<Bounds<Pixels>>,
    inset: Pixels,
    unmeasured_below: bool,
) -> VisualCaretScrollAction {
    // Heights of unvisited rows are absent from the list's pixel sum. A
    // previously measured distant row can have bounds even across such a
    // gap. Anchor there directly and refine with the next painted caret.
    if caret.is_none()
        && viewport.size.height > px(0.)
        && item_bounds.is_some_and(|row| row.top() >= viewport.bottom() + viewport.size.height)
    {
        return VisualCaretScrollAction::PinItem;
    }
    let target = caret
        .filter(|bounds| bounds.size.height > px(0.))
        .or(item_bounds.filter(|bounds| bounds.size.height > px(0.)));
    if let Some(rect) = target {
        return visual_caret_pixel_delta(viewport, rect, inset)
            .map(VisualCaretScrollAction::Pixel)
            .unwrap_or(VisualCaretScrollAction::None);
    }
    if unmeasured_below {
        return VisualCaretScrollAction::PinItem;
    }
    if viewport.size.height <= px(0.) {
        VisualCaretScrollAction::None
    } else {
        VisualCaretScrollAction::RevealItem
    }
}

/// Minimal pixel delta that places `target` inside `viewport` inset by `inset`.
/// `None` when the target is already inside, or when either rect has no height.
pub(super) fn visual_caret_pixel_delta(
    viewport: Bounds<Pixels>,
    target: Bounds<Pixels>,
    inset: Pixels,
) -> Option<Pixels> {
    if viewport.size.height <= px(0.) || target.size.height <= px(0.) {
        return None;
    }
    let mut view_top = viewport.top() + inset;
    let mut view_bottom = viewport.bottom() - inset;
    if view_bottom <= view_top {
        view_top = viewport.top();
        view_bottom = viewport.bottom();
    }
    if target.bottom() > view_bottom {
        Some(target.bottom() - view_bottom)
    } else if target.top() < view_top {
        Some(target.top() - view_top)
    } else {
        None
    }
}

/// Apply the geometry gate to a pending Visual Edit caret reveal.
/// Returns true when a scroll was requested.
pub(super) fn apply_visual_caret_reveal(
    list: &ListState,
    item_ix: usize,
    caret: Option<Bounds<Pixels>>,
    inset: Pixels,
) -> bool {
    let viewport = list.viewport_bounds();
    let item_bounds = list.bounds_for_item(item_ix);
    let top = list.logical_scroll_top();
    let unmeasured_below = item_bounds.is_none() && item_ix > top.item_ix;
    match visual_caret_scroll_action(viewport, caret, item_bounds, inset, unmeasured_below) {
        VisualCaretScrollAction::None => false,
        VisualCaretScrollAction::PinItem => {
            list.scroll_to(gpui::ListOffset {
                item_ix,
                offset_in_item: px(0.),
            });
            true
        }
        VisualCaretScrollAction::RevealItem => {
            list.scroll_to_reveal_item(item_ix);
            true
        }
        VisualCaretScrollAction::Pixel(delta) => {
            if delta == px(0.) {
                return false;
            }
            // scroll_by advances the anchor across measured rows. Keeping
            // the old index with a multi-row offset lays out every skipped
            // row again on each subsequent frame.
            list.scroll_by(delta);
            true
        }
    }
}

/// Scroll the Visual Edit list just enough to keep `caret` inside the
/// viewport inset. Returns true when a scroll was requested.
pub(super) fn follow_visual_caret_in_list(
    list: &ListState,
    caret: Bounds<Pixels>,
    inset: Pixels,
) -> bool {
    let Some(delta) = visual_caret_pixel_delta(list.viewport_bounds(), caret, inset) else {
        return false;
    };
    if delta == px(0.) {
        return false;
    }
    list.scroll_by(delta);
    true
}

/// Trailing Visual Edit list item after the last `VisualBlock`. Empty
/// documents keep the placeholder surface and have no spacer.
pub(super) fn visual_list_item_count(block_count: usize) -> usize {
    if block_count == 0 { 0 } else { block_count + 1 }
}

/// Half the current Visual Edit viewport; 0 before the first layout.
pub(super) fn visual_end_padding_height(viewport_height: Pixels) -> Pixels {
    if viewport_height <= px(0.) {
        px(0.)
    } else {
        px(f32::from(viewport_height) * 0.5)
    }
}

pub(super) fn ensure_visual_list_spacer(list: &ListState, block_count: usize) {
    let desired = visual_list_item_count(block_count);
    let current = list.item_count();
    if current == desired {
        return;
    }
    if current < desired {
        list.splice(current..current, desired - current);
    } else {
        list.splice(desired..current, 0);
    }
}

pub(super) fn visual_end_padding_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    // The caret on the document-end insertion row hangs half a line below
    // that zero-height row, so the trailing spacer must reach half a line
    // beyond viewport/2 for typewriter centering to be scroll-reachable.
    let height = app
        .active_tab()
        .visual_end_padding_height
        .unwrap_or_else(|| {
            visual_end_padding_height(app.active_tab().visual_list.viewport_bounds().size.height)
        })
        + px(app.typography_metrics().paragraph_line_height * 0.5);
    div()
        .id("visual-document-end-padding")
        .debug_selector(|| "visual-document-end-padding".to_string())
        .w_full()
        .h(height)
        .cursor(CursorStyle::IBeam)
        .on_mouse_up(
            MouseButton::Right,
            cx.listener(|app, event: &MouseUpEvent, window, cx| {
                let tab = app.active_tab();
                let blocks = tab.document.visual_blocks_shared();
                if let Some(block) = blocks.last().filter(|block| {
                    markion::block_edit::empty_paragraph_range(
                        tab.document.text(),
                        block,
                        tab.document.text().len(),
                    )
                    .is_some()
                }) {
                    let target = BlockTarget::from_block(tab.document.version(), block);
                    cx.stop_propagation();
                    window.focus(&app.focus_handle, cx);
                    app.open_visual_pointer_context_menu(target, event.position, None, cx);
                }
            }),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, event: &MouseDownEvent, window, cx| {
                let focus_handle = app.focus_handle.clone();
                window.focus(&focus_handle, cx);
                app.file_tree_query_focused = false;
                app.search_focus = None;
                app.search_control_focus = None;
                app.input_marked_len = 0;
                app.active_tab_mut().clear_preview_selection();
                let end = app.active_tab().document.text().len();
                if event.modifiers.shift {
                    app.select_to(end, cx);
                } else if !app.move_below_terminal_table(event.position.x, cx) {
                    app.move_to(end, cx);
                }
            }),
        )
}

pub(super) fn visual_block_view(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    document_dir: Option<&Path>,
    display_scale: f32,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let owns_caret = visual_block_owns_caret(app, block_index);
    // Style the complete row so rich content and early-return source islands
    // share the same focus cue without changing document-derived caches.
    visual_block_content_view(
        app,
        block,
        block_index,
        owns_caret,
        document_dir,
        display_scale,
        cx,
    )
    .when(
        matches!(&app.active_tab().structured_selection,
        Some(markion::selection::SelectionState::Blocks(selection))
            if selection.version == app.active_tab().document.version()
                && block.source_range.start < app.active_tab().selected_range.end
                && block.source_range.end > app.active_tab().selected_range.start),
        |row| row.bg(app.palette().active_bg),
    )
    .when(matches!(block.kind, VisualBlockKind::Image { .. })
        && block.editor.as_ref().is_some_and(|editor| matches!(editor,
            VisualBlockEditor::Image { payload, .. } if app.active_tab().selected_range == payload.source_range)),
        |row| row.bg(app.palette().active_bg))
    .when(app.focus_mode && !owns_caret, |row| row.opacity(0.4))
}

fn visual_block_content_view(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    owns_caret: bool,
    document_dir: Option<&Path>,
    display_scale: f32,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let body_flow_spacing = visual_body_flow_paragraph_spacing(
        &app.active_tab().document.visual_blocks_shared(),
        block_index,
        typography.paragraph_spacing,
    );
    let is_whitespace = matches!(block.kind, VisualBlockKind::Whitespace);
    let is_reference_definition = matches!(block.kind, VisualBlockKind::ReferenceDefinition);
    // A callout title row owns only structural marker bytes; focused, it
    // reveals them through the inline projection instead of a source-island
    // box, so it is excluded from the conservative gate like whitespace rows.
    let is_callout_title = matches!(block.kind, VisualBlockKind::CalloutTitle { .. });
    let has_html_image = block
        .editable_runs
        .iter()
        .any(|run| run.html_image.is_some());
    let always_source = matches!(
        block.source_island,
        Some(VisualSourceIslandKind::Code | VisualSourceIslandKind::Unsupported)
    );
    // Conservative inline-HTML fragments stay in the mixed rendered path
    // (verbatim tag atoms) instead of promoting the whole paragraph to a
    // source island. Unclosed code and unsupported parser gaps still use
    // the whole-block source box. YAML front matter is a collapsible header.
    // A Whitespace row that owns the caret is ordinary inter-paragraph
    // spacing, not a code-like block. Promoting it to a source-island box
    // (border + padding + monospace + gray background) makes a normal blank
    // line look like a source island — see change
    // `fix-visual-edit-whitespace-caret-box`. Whitespace owning the caret
    // is painted as a thin caret line in the `Whitespace` arm below.
    // Link reference definitions keep a muted editable row without island
    // chrome even when they own the caret (empty editable_runs by design).
    // Empty editable_runs alone must not island a rendered kind: empty ATX
    // headings and empty list items keep heading/list typography and reveal
    // their structural prefix. Island chrome is reserved for blocks that
    // actually carry a source_island kind (unclosed code, residual
    // unsupported gaps). YAML front matter uses the collapsible header.
    let focused_conservative = owns_caret
        && !is_whitespace
        && !is_reference_definition
        && !is_callout_title
        && block.editor.is_none()
        && !matches!(block.kind, VisualBlockKind::Image { .. })
        && !has_html_image
        && block.source_island.is_some();
    if focused_conservative || always_source {
        let row = visual_source_island_view(app, block, block_index, cx);
        let blocks = app.active_tab().document.visual_blocks_shared();
        let row = if block_has_context_menu_at(&blocks, block_index) {
            visual_block_chrome(app, block, block_index, owns_caret, row, cx)
        } else {
            row
        };
        return indent_list_nested_row(block, row);
    }

    let row = match &block.kind {
        VisualBlockKind::Heading { level } => {
            let heading_size = typography.heading_font_size((*level).into());
            let size = px(heading_size);
            div()
                .mt_1()
                .mb_1()
                .text_size(size)
                .line_height(px(typography.text_line_height(heading_size)))
                .font_weight(FontWeight::BOLD)
                .child(visual_text_with_math_element(
                    block,
                    block_index,
                    app,
                    display_scale,
                    document_dir,
                    cx,
                ))
        }
        VisualBlockKind::Paragraph => div()
            .mb(px(body_flow_spacing))
            .line_height(px(typography.paragraph_line_height))
            .text_size(px(typography.rendered_font_size))
            .child(visual_text_with_math_element(
                block,
                block_index,
                app,
                display_scale,
                document_dir,
                cx,
            )),
        // A definition-list term sits tight above its definitions; each
        // definition is indented, with its `:` marker hidden until revealed.
        VisualBlockKind::DefinitionTerm => div()
            .debug_selector(move || format!("visual-definition-term-{block_index}"))
            .mb(px(DEFINITION_TERM_GAP))
            .font_weight(FontWeight::BOLD)
            .line_height(px(typography.paragraph_line_height))
            .text_size(px(typography.rendered_font_size))
            .child(visual_text_with_math_element(
                block,
                block_index,
                app,
                display_scale,
                document_dir,
                cx,
            )),
        VisualBlockKind::DefinitionDetail => div()
            .debug_selector(move || format!("visual-definition-detail-{block_index}"))
            .mb(px(body_flow_spacing))
            .pl(px(DEFINITION_DETAIL_INDENT))
            .line_height(px(typography.paragraph_line_height))
            .text_size(px(typography.rendered_font_size))
            .child(visual_text_with_math_element(
                block,
                block_index,
                app,
                display_scale,
                document_dir,
                cx,
            )),
        VisualBlockKind::ListItem {
            level,
            ordered,
            index,
            checked,
        } => {
            let cursor = app.active_tab().cursor_offset();
            let prefix_revealed = !app.stable_visual_inline
                && block.block_prefix.as_ref().is_some_and(|prefix| {
                    prefix.source_range.contains(&cursor)
                        || cursor == prefix.source_range.end
                        || (owns_caret && block.editable_runs.is_empty())
                });
            let visual_level = if prefix_revealed { 1 } else { *level };
            div()
                .mb_1()
                .ml(px((visual_level as f32 - 1.).max(0.) * 18.))
                .text_size(px(typography.rendered_font_size))
                .line_height(px(typography.list_line_height))
                .flex()
                .items_start()
                // While the structural prefix is revealed the marker is
                // hidden; reserving its column would shift the raw `- ` right
                // of where the bullet sits unfocused, so the column unmounts.
                .when(!prefix_revealed, |row| {
                    let column = div().flex_none().min_w(px(22.)).pr_1();
                    if let Some(checked) = *checked {
                        let checkbox_size = typography.rendered_font_size;
                        let checked_bg = rgb(0x7659c6);
                        let checkbox = div()
                            .id(("visual-task-checkbox", block_index))
                            .debug_selector(move || format!("visual-task-checkbox-{block_index}"))
                            .size(px(checkbox_size))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(if checked {
                                checked_bg
                            } else {
                                app.palette().muted
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(checked, |checkbox| {
                                checkbox.bg(checked_bg).child(crate::ui::icon::icon(
                                    crate::ui::icon::Icon::Check,
                                    checkbox_size * 0.9,
                                    rgb(0xffffff),
                                ))
                            })
                            .when(matches!(app.view_mode, ViewMode::VisualEdit), |checkbox| {
                                checkbox.cursor_pointer().on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                                        if app.pending_block_grip.is_some() {
                                            return;
                                        }
                                        app.toggle_visual_task_checkbox(block_index, cx);
                                    }),
                                )
                            });
                        row.child(
                            column
                                .h(px(typography.list_line_height))
                                .flex()
                                .items_center()
                                .child(checkbox),
                        )
                    } else {
                        let marker = if *ordered {
                            format!("{}.", index.unwrap_or(1))
                        } else {
                            match level {
                                1 => "•".into(),
                                2 => "◦".into(),
                                _ => "▪".into(),
                            }
                        };
                        row.child(
                            column
                                .debug_selector(move || {
                                    format!("visual-task-checkbox-{block_index}")
                                })
                                .text_color(rgb(0x64748b))
                                .child(marker),
                        )
                    }
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(visual_text_with_math_element(
                            block,
                            block_index,
                            app,
                            display_scale,
                            document_dir,
                            cx,
                        )),
                )
        }
        VisualBlockKind::BlockQuote => div()
            .pl_3()
            .border_l_2()
            .border_color(quote_rule(app.palette()))
            .text_color(app.palette().text)
            .text_size(px(typography.quote_font_size))
            .line_height(px(typography.quote_line_height))
            .child(visual_text_with_math_element(
                block,
                block_index,
                app,
                display_scale,
                document_dir,
                cx,
            )),
        VisualBlockKind::Image {
            alt: image_alt,
            url,
            title: image_title,
            identity,
            presentation,
            inline,
        } => {
            let offset = block.source_range.start;
            let document_version = app.active_tab().document.version();
            let image_presentation = presentation.unwrap_or_default();
            let display_percent = app
                .active_tab()
                .visual_image_resize_drag
                .as_ref()
                .filter(|drag| drag.offset == offset && drag.document_version == document_version)
                .map(|drag| drag.live_percent)
                .unwrap_or(image_presentation.width_percent);
            let caption = image_title
                .as_deref()
                .filter(|title| !title.is_empty())
                .or_else(|| (!image_alt.is_empty()).then_some(image_alt.as_str()));
            let selected = &app.active_tab().selected_range;
            let image_selected = selected.start == offset
                && !selected.is_empty()
                && selected.end <= block.source_range.end
                || matches!(&app.active_tab().structured_selection,
                    Some(markion::selection::SelectionState::Blocks(selection))
                    if selection.indices(&app.active_tab().document, &app.active_tab().visual_list_blocks)
                        .is_ok_and(|indices| indices.start == block_index && indices.end == block_index + 1));
            let can_resize = (owns_caret || image_selected) && *inline;
            let image = div()
                .debug_selector(move || format!("visual-markdown-image-content-{offset}"))
                .relative()
                .w(gpui::relative(display_percent as f32 / 100.))
                .max_w_full()
                .on_drag_move::<DraggedImageResizeHandle>(cx.listener(
                    move |app, event: &DragMoveEvent<DraggedImageResizeHandle>, window, cx| {
                        if event.drag(cx).offset == offset {
                            app.on_visual_image_resize_drag_move(event, window, cx);
                        }
                    },
                ))
                .on_drop::<DraggedImageResizeHandle>(cx.listener(move |app, _, _, cx| {
                    if app
                        .active_tab()
                        .visual_image_resize_drag
                        .as_ref()
                        .is_some_and(|drag| drag.offset == offset)
                    {
                        app.commit_visual_image_resize_drag(cx);
                    }
                }))
                .child(preview_image_view(
                    app,
                    url,
                    identity,
                    document_dir,
                    None,
                    None,
                ))
                .when(can_resize, |image| {
                    let handle = DraggedImageResizeHandle {
                        offset,
                        document_version,
                    };
                    image.child(
                        div()
                            .id(("visual-image-resize-handle", offset))
                            .debug_selector(move || format!("visual-image-resize-handle-{offset}"))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w(px(8.))
                            .cursor(CursorStyle::ResizeColumn)
                            .block_mouse_except_scroll()
                            .on_drag(handle, |_, _, _, cx| cx.new(|_| Empty)),
                    )
                });
            let image = match image_presentation.alignment {
                ImageAlignment::Left => div()
                    .debug_selector(move || format!("visual-markdown-image-row-{offset}"))
                    .w_full()
                    .flex()
                    .justify_start()
                    .child(image),
                ImageAlignment::Center => div()
                    .debug_selector(move || format!("visual-markdown-image-row-{offset}"))
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(image),
                ImageAlignment::Right => div()
                    .debug_selector(move || format!("visual-markdown-image-row-{offset}"))
                    .w_full()
                    .flex()
                    .justify_end()
                    .child(image),
            };
            let presentation = div()
                .cursor(CursorStyle::PointingHand)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _, _, cx| app.move_to(offset, cx)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(image)
                        .children(caption.map(|text| {
                            div()
                                .mt_1()
                                .text_size(px(11.))
                                .text_color(rgb(0x64748b))
                                .child(text.to_string())
                        })),
                );
            // Images stay rendered in every Visual Edit focus/hover/error state.
            // Properties and resource changes belong to their context commands.
            presentation.mb_3()
        }

        VisualBlockKind::Rule => {
            let offset = block.source_range.start;
            div()
                .w_full()
                .h(px(36.))
                .flex()
                .items_center()
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _, _, cx| app.move_to(offset, cx)),
                )
                .child(
                    div()
                        .debug_selector(move || format!("visual-thematic-break-{block_index}"))
                        .w_full()
                        .h(px(1.))
                        .bg(rgb(0xcbd5e1)),
                )
        }
        VisualBlockKind::Table {
            rows, alignments, ..
        } => div()
            .child(visual_table_view(
                app,
                block,
                block_index,
                rows,
                alignments,
                display_scale,
                cx,
            ))
            .when(
                owns_caret && app.active_tab().at_visual_table_exit(),
                |row| {
                    // Hang the caret into document-end padding, just like an
                    // existing zero-height EOF row. Moving never resizes the table.
                    let end = block.source_range.end;
                    row.child(div().h(px(0.)).child(visual_whitespace_caret_element(
                        app,
                        end..end,
                        block_index,
                        typography.paragraph_line_height,
                        typography.paragraph_spacing,
                        cx,
                    )))
                },
            ),
        VisualBlockKind::CalloutTitle { kind, title } => {
            if owns_caret && !app.stable_visual_inline {
                // Focused, the projection reveals the authored marker line
                // (`> [!NOTE]`) as an editable source-backed range.
                div()
                    .line_height(px(typography.paragraph_line_height))
                    .text_size(px(typography.rendered_font_size))
                    .child(visual_text_element(block, block_index, app, cx))
            } else {
                // Normal label clicks enter the existing body; explicit
                // keyboard/source entry can still edit the marker/title.
                let source_range = &block.source_range;
                let text = app.active_tab().document.text();
                let click_target = callout_body_caret_target(
                    text,
                    &app.active_tab().document.visual_blocks_shared(),
                    block_index,
                )
                .or_else(|| callout_marker_line_caret_target(text, source_range))
                .unwrap_or(source_range.start);
                callout_title_row(*kind, title.as_deref(), typography.rendered_font_size)
                    .debug_selector(move || format!("visual-callout-title-{block_index}"))
                    .cursor(CursorStyle::IBeam)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _, window, cx| {
                            cx.stop_propagation();
                            window.focus(&app.focus_handle, cx);
                            app.move_to(click_target, cx);
                        }),
                    )
            }
        }
        VisualBlockKind::Whitespace => {
            let text = app.active_tab().document.text();
            let source_range =
                visual_whitespace_range(&app.active_tab().visual_list_blocks, block_index, text);
            let line_height = typography.paragraph_line_height;
            let row_height = whitespace_row_extent(
                source_range.clone(),
                text,
                line_height,
                typography.paragraph_spacing,
            );
            // The separator band already is the paragraph spacing, so a
            // collapsed row does not also take the body-flow margin. An
            // empty end row has no body lines either: a bottom margin on a
            // zero-height box is laid out above its border, which parks the
            // caret below the spacing and makes the next Enter jump upward.
            let margin = if row_height == 0.
                || markion::whitespace_collapses_separator(text, source_range.clone())
            {
                0.
            } else {
                body_flow_spacing
            };

            // Structural separators are a spacing hit target. Extra and
            // trailing blank lines keep body line height. The caret paints
            // only when `owns_caret`.
            div()
                .h(px(if text.is_empty() {
                    line_height
                } else {
                    row_height
                }))
                .mb(px(margin))
                .cursor(CursorStyle::IBeam)
                .debug_selector(|| "visual-whitespace-gap".to_string())
                .when(text.is_empty(), |row| {
                    row.relative().child(
                        div()
                            .debug_selector(|| "visual-empty-draft-prompt".into())
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .line_height(px(line_height))
                            .text_size(px(typography.rendered_font_size))
                            .text_color(app.palette().muted)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|app, _, window, cx| {
                                    window.focus(&app.focus_handle(cx), cx);
                                    app.move_to(0, cx);
                                }),
                            )
                            .child(app.tr(Msg::EmptyDraftPrompt)),
                    )
                })
                .child(visual_whitespace_caret_element(
                    app,
                    source_range,
                    block_index,
                    line_height,
                    typography.paragraph_spacing,
                    cx,
                ))
        }
        VisualBlockKind::MathBlock { latex, .. } => {
            if let Some(VisualBlockEditor::Math { payload, .. }) = block.editor.as_ref() {
                visual_math_editor(app, block, block_index, latex, payload, display_scale, cx)
            } else {
                visual_source_island_view(app, block, block_index, cx)
            }
        }
        VisualBlockKind::CodeBlock {
            language,
            diagram_source,
        } => {
            if let Some(VisualBlockEditor::Code { payload, info, .. }) = block.editor.as_ref() {
                // Diagram fences (e.g. `mermaid`) layer a rendered image on
                // top of the same source-backed payload editor used by ordinary
                // code blocks. Non-diagram CodeBlocks keep the highlighted
                // code editor.
                if let Some(source) = diagram_source {
                    visual_diagram_editor(
                        app,
                        block,
                        block_index,
                        language.as_deref(),
                        source,
                        payload,
                        info,
                        cx,
                    )
                } else {
                    // `visual_code_editor` is stateful so the fence can track
                    // hover for its language chip.
                    div().child(visual_code_editor(
                        app,
                        block.id,
                        block_index,
                        language.as_deref(),
                        payload,
                        info,
                        cx,
                    ))
                }
            } else {
                visual_source_island_view(app, block, block_index, cx)
            }
        }
        VisualBlockKind::Unsupported => visual_source_island_view(app, block, block_index, cx),
        VisualBlockKind::FrontMatter { title } => {
            if let Some(VisualBlockEditor::FrontMatter { payload }) = block.editor.as_ref() {
                visual_front_matter_editor(app, block, block_index, title.as_deref(), payload, cx)
            } else {
                visual_source_island_view(app, block, block_index, cx)
            }
        }
        VisualBlockKind::Html { html, images } => {
            if let Some(VisualBlockEditor::Html { payload }) = block.editor.as_ref() {
                visual_html_editor(
                    app,
                    block,
                    block_index,
                    html,
                    images,
                    payload,
                    document_dir,
                    cx,
                )
            } else {
                html_preview_block_view(app, html, images, block_index, document_dir, cx)
            }
        }
        VisualBlockKind::FootnoteDefinition { label } => div()
            .mb(px(typography.paragraph_spacing))
            .mt_2()
            .pt_2()
            .border_t_1()
            .border_color(rgb(0xe2e8f0))
            .flex()
            .items_start()
            .gap_2()
            .text_size(px(typography.rendered_font_size))
            .line_height(px(typography.paragraph_line_height))
            .child(
                div()
                    .flex_none()
                    .text_size(px(typography.rendered_font_size * 0.75))
                    .text_color(rgb(0x64748b))
                    .child(format!("[{label}]")),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(visual_text_with_math_element(
                        block,
                        block_index,
                        app,
                        display_scale,
                        document_dir,
                        cx,
                    )),
            ),
        VisualBlockKind::ReferenceDefinition => {
            visual_reference_definition_view(app, block, block_index, cx)
        }
        VisualBlockKind::TableOfContents => {
            let list = document_toc_view(app, "visual-toc", cx);
            if owns_caret {
                div()
                    .line_height(px(typography.paragraph_line_height))
                    .text_size(px(typography.rendered_font_size))
                    .child(visual_text_element(block, block_index, app, cx))
                    .child(list)
            } else {
                list
            }
        }
    };
    let blocks = app.active_tab().document.visual_blocks_shared();
    let row = if block_has_context_menu_at(&blocks, block_index) {
        visual_block_chrome(app, block, block_index, owns_caret, row, cx)
    } else {
        row
    };
    // Blocks nested inside list item(s) indent to the owning item's content
    // column; see `indent_list_nested_row`.
    let row = indent_list_nested_row(block, row);
    if let Some(quote) = &block.quote_context {
        let (padding_top, padding_bottom) = if quote.alert.is_none() {
            (0., 0.)
        } else {
            match quote.edge {
                VisualQuoteGroupEdge::Only => (4., 4.),
                VisualQuoteGroupEdge::First => (4., 0.),
                VisualQuoteGroupEdge::Middle => (0., 0.),
                VisualQuoteGroupEdge::Last => (0., 4.),
            }
        };
        let quote_row = div()
            .ml(px(quote.depth.saturating_sub(1) as f32 * 8.))
            .pl_3()
            .pt(px(padding_top))
            .pb(px(padding_bottom))
            .text_color(app.palette().text);
        // Alert groups carry the callout accent rule and tint on every row so
        // the title and body read as one card, like the preview callout.
        match quote.alert {
            Some(kind) => quote_row
                .border_l_2()
                .border_color(callout_accent_color(kind))
                .bg(callout_background(kind))
                .pr_2(),
            None => quote_row
                .border_l_2()
                .border_color(quote_rule(app.palette())),
        }
        .child(row)
    } else {
        row
    }
}

fn block_has_context_menu_at(blocks: &[VisualBlock], index: usize) -> bool {
    block_can_transform_at(blocks, index)
        || block_can_reorder_at(blocks, index)
        || blocks
            .get(index)
            .is_some_and(|block| matches!(block.kind, VisualBlockKind::Image { .. }))
}

const VISUAL_BLOCK_FORMAT_GRIP_WIDTH: f32 = 34.;
const VISUAL_BLOCK_FORMAT_GRIP_GAP: f32 = 3.;
// The list clips its children to the viewport, including absolute grips.
pub(super) const VISUAL_BLOCK_GRIP_GUTTER: f32 =
    VISUAL_BLOCK_FORMAT_GRIP_WIDTH + VISUAL_BLOCK_FORMAT_GRIP_GAP + 4.;

fn visual_block_grip_format(
    block: &VisualBlock,
    language: Language,
    color: Rgba,
) -> Option<(AnyElement, SharedString)> {
    use crate::ui::icon::{Icon, icon};

    if let Some(transform) = editing::visual_block_transform(block) {
        let symbol = match transform {
            BlockTransform::Heading(level) => div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(10.))
                .text_color(color)
                .child(format!("H{level}"))
                .into_any_element(),
            _ => icon(
                block_menu_item_icon(BlockMenuItem::Transform(transform)),
                13.,
                color,
            )
            .into_any_element(),
        };
        return Some((symbol, block_transform_label(language, transform).into()));
    }

    let (glyph, label) = match &block.kind {
        VisualBlockKind::CalloutTitle { kind, .. } => {
            (callout_icon(*kind), callout_menu_label(language, *kind))
        }
        VisualBlockKind::MathBlock { .. } => {
            (Icon::Sigma, t(language, Msg::VisualInlineFormulaLabel))
        }
        VisualBlockKind::Image { .. } => (Icon::FileImage, t(language, Msg::ItemImage)),
        VisualBlockKind::Html { .. } => {
            (Icon::FileCode, block_grip_t(language, BlockGripMsg::Html))
        }
        VisualBlockKind::FrontMatter { .. } => (Icon::FileCog, t(language, Msg::LabelYaml)),
        VisualBlockKind::FootnoteDefinition { .. } => (
            Icon::FileText,
            block_grip_t(language, BlockGripMsg::Footnote),
        ),
        VisualBlockKind::DefinitionTerm | VisualBlockKind::DefinitionDetail => (
            Icon::List,
            block_grip_t(language, BlockGripMsg::DefinitionList),
        ),
        VisualBlockKind::TableOfContents => (
            Icon::ListOrdered,
            block_grip_t(language, BlockGripMsg::TableOfContents),
        ),
        VisualBlockKind::ReferenceDefinition => (
            Icon::Link,
            block_grip_t(language, BlockGripMsg::LinkReference),
        ),
        _ => return None,
    };
    Some((icon(glyph, 13., color).into_any_element(), label.into()))
}

fn visual_block_chrome(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    owns_caret: bool,
    content: Div,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let target = BlockTarget::from_block(app.active_tab().document.version(), block);
    let blocks = app.active_tab().document.visual_blocks_shared();
    let reorderable = block_can_reorder_at(&blocks, block_index);
    let before_target = target.clone();
    let after_target = target.clone();
    let drag_target = target.clone();
    let drag_select_target = target.clone();
    let drag_app = cx.entity();
    let drag_label: SharedString = p1_t(app.language, P1Msg::DragBlock).into();
    let drop_version = target.document_version;
    let drop_id = target.block_id;
    let menu_target = target.clone();
    let press_target = target.clone();
    let click_target = target.clone();
    let hover_group = format!("visual-block-row-hover-{}", block.id.as_u64());
    let can_reveal = !app.typing_chrome_suppressed;

    div()
        .relative()
        .group(hover_group.clone())
        .debug_selector(move || format!("visual-block-row-{block_index}"))
        .w_full()
        .on_mouse_up(
            MouseButton::Right,
            cx.listener(move |app, event: &MouseUpEvent, window, cx| {
                cx.stop_propagation();
                window.focus(&app.focus_handle(cx), cx);
                app.open_visual_pointer_context_menu(menu_target.clone(), event.position, None, cx);
            }),
        )
        .child(
            div()
                .debug_selector(move || format!("visual-block-content-{block_index}"))
                .w_full()
                .min_w_0()
                .child(content),
        )
        .when(reorderable, |row| {
            let format = app
                .block_handle_menu
                .then(|| visual_block_grip_format(block, app.language, palette.active_text))
                .flatten();
            let grip_width = if format.is_some() {
                VISUAL_BLOCK_FORMAT_GRIP_WIDTH
            } else {
                14.
            };
            let grip_gap = if format.is_some() {
                VISUAL_BLOCK_FORMAT_GRIP_GAP
            } else {
                0.
            };
            row.child(
                div()
                    .id(("visual-block-drag-grip", block.id.as_u64()))
                    .debug_selector(move || format!("visual-block-drag-grip-{block_index}"))
                    .absolute()
                    .left(px(-grip_width - grip_gap))
                    .top(px(0.))
                    .w(px(grip_width))
                    .h(px(22.))
                    .rounded_sm()
                    .text_size(px(12.))
                    .line_height(px(14.))
                    .text_color(palette.muted)
                    .cursor(CursorStyle::OpenHand)
                    .opacity(if owns_caret && can_reveal { 1. } else { 0. })
                    .when(can_reveal, |grip| {
                        grip.group_hover(hover_group, |style| style.opacity(1.))
                    })
                    .active(|style| style.opacity(1.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when_some(format, |grip, (symbol, label)| {
                        let tooltip_label = label.clone();
                        grip.border_1()
                            .border_color(palette.border)
                            .bg(palette.surface_bg)
                            .tooltip(move |_, cx| {
                                cx.new(|_| SearchTooltip {
                                    palette,
                                    label: tooltip_label.clone(),
                                })
                                .into()
                            })
                            .child(
                                div()
                                    .debug_selector(move || {
                                        format!("visual-block-grip-format-{block_index}-{label}")
                                    })
                                    .w(px(18.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(symbol),
                            )
                    })
                    .hover(move |style| {
                        let style = style.bg(palette.panel_bg);
                        if can_reveal { style.opacity(1.) } else { style }
                    })
                    .child(div().w(px(12.)).text_center().child("⠿"))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            window.focus(&app.focus_handle, cx);
                            app.begin_visual_block_grip_press(
                                &press_target,
                                event.position,
                                event.modifiers,
                                cx,
                            );
                        }),
                    )
                    .on_click(cx.listener(move |app, event: &ClickEvent, _, cx| {
                        if event.is_keyboard()
                            && !MarkionApp::has_grip_click_modifiers(event.modifiers())
                        {
                            cx.stop_propagation();
                            app.open_visual_block_grip_menu(
                                click_target.clone(),
                                event.position(),
                                cx,
                            );
                        }
                    }))
                    .drag_threshold(px(VISUAL_BLOCK_GRIP_DRAG_THRESHOLD))
                    .on_drag(
                        DraggedVisualBlock {
                            target: drag_target,
                        },
                        move |_, _, _, cx| {
                            drag_app.update(cx, |app, cx| {
                                app.begin_visual_block_grip_drag(&drag_select_target, cx);
                            });
                            cx.new(|_| VisualBlockDragPreview {
                                label: drag_label.clone(),
                                background: palette.panel_bg.into(),
                                foreground: palette.text.into(),
                                border: palette.border.into(),
                            })
                        },
                    ),
            )
            .child(
                div()
                    .id(("visual-block-drop-before", block.id.as_u64()))
                    .debug_selector(move || format!("visual-block-drop-before-{block_index}"))
                    .absolute()
                    .top(px(-3.))
                    .left_0()
                    .right_0()
                    .h(px(6.))
                    .drag_over::<DraggedVisualBlock>(move |style, dragged, _, _| {
                        if dragged.target.document_version == drop_version
                            && dragged.target.block_id != drop_id
                        {
                            style
                                .bg(palette.active_bg)
                                .border_t_1()
                                .border_color(palette.text)
                        } else {
                            style
                        }
                    })
                    .on_drop::<DraggedVisualBlock>(cx.listener(
                        move |app, dragged: &DraggedVisualBlock, _, cx| {
                            app.reorder_visual_block(
                                dragged.target.clone(),
                                before_target.clone(),
                                BlockPlacement::Before,
                                cx,
                            );
                        },
                    )),
            )
            .child(
                div()
                    .id(("visual-block-drop-after", block.id.as_u64()))
                    .debug_selector(move || format!("visual-block-drop-after-{block_index}"))
                    .absolute()
                    .bottom(px(-3.))
                    .left_0()
                    .right_0()
                    .h(px(6.))
                    .drag_over::<DraggedVisualBlock>(move |style, dragged, _, _| {
                        if dragged.target.document_version == drop_version
                            && dragged.target.block_id != drop_id
                        {
                            style
                                .bg(palette.active_bg)
                                .border_b_1()
                                .border_color(palette.text)
                        } else {
                            style
                        }
                    })
                    .on_drop::<DraggedVisualBlock>(cx.listener(
                        move |app, dragged: &DraggedVisualBlock, _, cx| {
                            app.reorder_visual_block(
                                dragged.target.clone(),
                                after_target.clone(),
                                BlockPlacement::After,
                                cx,
                            );
                        },
                    )),
            )
        })
}

pub(super) fn visual_block_menu(
    language: Language,
    state: BlockMenuState,
    presentation: BlockMenuPresentation,
    palette: ThemePalette,
    max_height: Pixels,
    ai_controls: Option<Div>,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let root = block_menu_panel(
        language,
        &state,
        presentation,
        palette,
        max_height,
        None,
        ai_controls,
        cx,
    );
    let root_geometry = state.geometry.clone();
    let child = state.submenu.map(|page| {
        let panel = block_menu_panel(
            language,
            &state,
            presentation,
            palette,
            max_height,
            Some(page),
            None,
            cx,
        );
        ContextMenuFlyout {
            child: panel.into_any_element(),
            geometry: state.geometry.clone(),
            page,
        }
    });
    div()
        .id(("visual-block-menu", state.target.block_id.as_u64()))
        .relative()
        .child(root)
        .child(
            canvas(
                move |bounds, _, _| {
                    root_geometry.borrow_mut().root = Some(bounds);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0(),
        )
        .children(child)
}

fn block_menu_panel(
    language: Language,
    state: &BlockMenuState,
    presentation: BlockMenuPresentation,
    palette: ThemePalette,
    max_height: Pixels,
    page: Option<BlockContextSubmenu>,
    ai_controls: Option<Div>,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let mut panel = palette_controls::panel(
        palette,
        if page.is_some() {
            "visual-context-flyout-panel"
        } else {
            "visual-block-menu-root-panel"
        },
    )
    .debug_selector(move || {
        if page.is_some() {
            "visual-context-flyout".into()
        } else {
            "visual-block-menu-panel".into()
        }
    })
    .relative()
    .track_scroll(if page.is_some() {
        &state.submenu_scroll
    } else {
        &state.scroll
    })
    .max_h(max_height)
    .overflow_y_scroll()
    .scrollbar_width(px(8.))
    .gap(px(2.))
    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    .when(page.is_none(), |panel| {
        panel.on_mouse_down_out(cx.listener(move |app, event: &MouseDownEvent, _, cx| {
            let in_child = app.block_menu.as_ref().is_some_and(|menu| {
                let geometry = menu.geometry.borrow();
                geometry.child.is_some_and(|(page, bounds)| {
                    menu.submenu == Some(page) && bounds.contains(&event.position)
                })
            });
            if !in_child {
                app.close_visual_block_menu(cx);
            }
        }))
    })
    .child(
        div()
            .id(if page.is_some() {
                "visual-context-flyout-heading"
            } else {
                "visual-context-menu-heading"
            })
            .px_2()
            .py_1()
            .text_size(px(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(palette.muted)
            .when(page.is_some(), |header| {
                header
                    .debug_selector(|| "visual-context-submenu-back".into())
                    .cursor_pointer()
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|app, _, _, cx| {
                            cx.stop_propagation();
                            app.back_visual_context_submenu(cx);
                        }),
                    )
            })
            .child(page.map_or_else(
                || {
                    if state.selection_present() {
                        desktop_t(language, DesktopMsg::Selection).into()
                    } else if state.editing_context.is_some() && presentation.is_empty_paragraph {
                        context_menu_t(language, ContextMenuMsg::FormatBlock).to_string()
                    } else if state.editing_context.is_some() && !state.is_image && !state.is_table
                    {
                        match state.context {
                            BlockMenuContext::Heading(level) => {
                                block_transform_label(language, BlockTransform::Heading(level))
                            }
                            _ => block_menu_context_label(language, state.context),
                        }
                    } else if state.editing_context.is_some() {
                        t(language, Msg::MenuEdit).to_string()
                    } else {
                        format!(
                            "{} · {}",
                            p1_t(language, P1Msg::SlashCommands),
                            block_menu_context_label(language, state.context)
                        )
                    }
                },
                |page| {
                    format!(
                        "‹  {}",
                        block_menu_submenu_label(language, page, state.context)
                    )
                },
            )),
    );
    for (section_start, items) in state.rows_for(page) {
        panel = panel.child(
            div()
                .flex_none()
                .flex()
                .gap(px(2.))
                .when(section_start, |row| {
                    row.pt_2().border_t_1().border_color(palette.border)
                })
                .children(items.into_iter().map(|(index, item)| {
                    block_menu_item_button(
                        language,
                        item,
                        index,
                        state,
                        presentation,
                        palette,
                        page,
                        cx,
                    )
                })),
        );
    }
    if let Some(controls) = ai_controls {
        panel = panel.child(controls);
    }
    panel
}

/// Layout the side flyout after the root has published this frame's geometry.
/// It has no in-flow size, so opening it cannot move the root or document.
struct ContextMenuFlyout {
    child: AnyElement,
    geometry: Rc<RefCell<BlockMenuGeometry>>,
    page: BlockContextSubmenu,
}

impl Element for ContextMenuFlyout {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            position: gpui::Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let viewport = window.viewport_size();
        let child_size = self.child.layout_as_root(
            size(
                gpui::AvailableSpace::Definite(px(248.).min(viewport.width)),
                gpui::AvailableSpace::MinContent,
            ),
            window,
            cx,
        );
        let geometry = self.geometry.borrow();
        let root = geometry.root.unwrap_or_default();
        let parent = geometry
            .parents
            .iter()
            .find(|(page, _)| *page == self.page)
            .map(|(_, bounds)| *bounds)
            .unwrap_or(root);
        use markion_ui::menu::{Placement, flyout};
        let x = match flyout(
            f32::from(root.left()) - 2. ..f32::from(root.right()) + 2.,
            child_size.width.into(),
            4. ..f32::from(viewport.width) - 4.,
        ) {
            Placement::Beside(x) => px(x),
            Placement::Replace => root.left(),
        };
        let origin = point(
            x.max(px(4.))
                .min((viewport.width - child_size.width - px(4.)).max(px(4.))),
            (parent.top() - px(8.))
                .max(px(4.))
                .min((viewport.height - child_size.height - px(4.)).max(px(4.))),
        );
        drop(geometry);
        self.geometry.borrow_mut().child = Some((self.page, Bounds::new(origin, child_size)));
        self.child.prepaint_at(origin, window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

fn block_menu_context_label(language: Language, context: BlockMenuContext) -> String {
    let message = match context {
        BlockMenuContext::Paragraph => ContextMenuMsg::Paragraph,
        BlockMenuContext::Heading(_) => ContextMenuMsg::Heading,
        BlockMenuContext::Table => ContextMenuMsg::Table,
        BlockMenuContext::Image => ContextMenuMsg::Image,
        BlockMenuContext::Block => ContextMenuMsg::Block,
        BlockMenuContext::Diagram => return desktop_t(language, DesktopMsg::Diagram).into(),
        BlockMenuContext::Code => return desktop_t(language, DesktopMsg::Code).into(),
        BlockMenuContext::Math => return desktop_t(language, DesktopMsg::Math).into(),
    };
    context_menu_t(language, message).to_string()
}

fn block_menu_submenu_label(
    language: Language,
    page: BlockContextSubmenu,
    context: BlockMenuContext,
) -> String {
    match page {
        BlockContextSubmenu::Object => desktop_t(language, DesktopMsg::Object)
            .replace("{0}", &block_menu_context_label(language, context)),
        BlockContextSubmenu::Convert => desktop_t(language, DesktopMsg::Convert).into(),
        BlockContextSubmenu::TableRows => t(language, Msg::ContextTableRow).into(),
        BlockContextSubmenu::TableColumns => t(language, Msg::ContextTableColumn).into(),
        BlockContextSubmenu::Insertion if context == BlockMenuContext::Table => {
            context_menu_t(language, ContextMenuMsg::InsertBelow).into()
        }
        BlockContextSubmenu::Insertion => context_menu_t(language, ContextMenuMsg::Insert).into(),
        BlockContextSubmenu::ImageScale => {
            context_menu_t(language, ContextMenuMsg::ScaleImage).into()
        }
    }
}

pub(super) fn block_menu_item_element_id(item: BlockMenuItem) -> &'static str {
    match item {
        BlockMenuItem::CopyBlock => "visual-block-copy",
        BlockMenuItem::CutBlock => "visual-block-cut",
        BlockMenuItem::Paste => "visual-block-paste",
        BlockMenuItem::AddBelow => "visual-block-add-below",
        BlockMenuItem::AddDividerBelow => "visual-block-add-divider-below",
        BlockMenuItem::AddTableBelow => "visual-block-add-table-below",
        BlockMenuItem::CopySelection => "visual-selection-copy",
        BlockMenuItem::CutSelection => "visual-selection-cut",
        BlockMenuItem::DeleteSelection => "visual-selection-delete",
        BlockMenuItem::SelectAll => "visual-selection-select-all",
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Bold) => {
            "visual-selection-format-bold"
        }
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Italic) => {
            "visual-selection-format-italic"
        }
        BlockMenuItem::SelectionFormat(SelectionFormatAction::InlineCode) => {
            "visual-selection-format-inline-code"
        }
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Strikethrough) => {
            "visual-selection-format-strikethrough"
        }
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Link) => {
            "visual-selection-format-link"
        }
        BlockMenuItem::Insert(SlashPaletteCommand::Link) => "visual-block-insert-link",
        BlockMenuItem::Insert(SlashPaletteCommand::Formula) | BlockMenuItem::InsertDisplayMath => {
            "visual-block-insert-formula"
        }
        BlockMenuItem::Insert(SlashPaletteCommand::Image) => "visual-block-insert-image",
        BlockMenuItem::Insert(SlashPaletteCommand::Block(command)) => match command {
            SlashCommand::Text => "visual-block-insert-paragraph",
            SlashCommand::Heading(1) => "visual-block-insert-h1",
            SlashCommand::Heading(2) => "visual-block-insert-h2",
            SlashCommand::Heading(3) => "visual-block-insert-h3",
            SlashCommand::Heading(4) => "visual-block-insert-h4",
            SlashCommand::Heading(5) => "visual-block-insert-h5",
            SlashCommand::Heading(_) => "visual-block-insert-h6",
            SlashCommand::BulletedList => "visual-block-insert-bulleted-list",
            SlashCommand::NumberedList => "visual-block-insert-numbered-list",
            SlashCommand::TaskList => "visual-block-insert-task-list",
            SlashCommand::Quote => "visual-block-insert-quote",
            SlashCommand::CodeBlock => "visual-block-insert-code-block",
            SlashCommand::Divider => "visual-block-insert-divider",
            SlashCommand::Table => "visual-block-insert-table",
        },
        BlockMenuItem::InsertCallout(kind) => match kind {
            AlertKind::Note => "visual-block-insert-note",
            AlertKind::Tip => "visual-block-insert-tip",
            AlertKind::Important => "visual-block-insert-important",
            AlertKind::Warning => "visual-block-insert-warning",
            AlertKind::Caution => "visual-block-insert-caution",
        },
        BlockMenuItem::Transform(transform) => {
            visual_block_transform_element_id(block_transform_index(transform))
        }
        BlockMenuItem::TableRow(item) => context_table_item_id(true, item),
        BlockMenuItem::EqualizeTableColumns => "visual-table-equalize-columns",
        BlockMenuItem::CodeBlockFormat => "visual-code-format-block",
        BlockMenuItem::ToggleSource => "visual-context-source",
        BlockMenuItem::Submenu(BlockContextSubmenu::Object) => "visual-context-object",
        BlockMenuItem::Submenu(BlockContextSubmenu::Convert) => "visual-context-convert",
        BlockMenuItem::TableColumn(item) => context_table_item_id(false, item),
        BlockMenuItem::Submenu(BlockContextSubmenu::TableRows) => "visual-context-table-rows",
        BlockMenuItem::Submenu(BlockContextSubmenu::TableColumns) => "visual-context-table-columns",
        BlockMenuItem::Submenu(BlockContextSubmenu::Insertion) => "visual-context-insert",
        BlockMenuItem::Submenu(BlockContextSubmenu::ImageScale) => "visual-context-image-scale",
        BlockMenuItem::ImageWidth(25) => "visual-image-width-25",
        BlockMenuItem::ImageWidth(33) => "visual-image-width-33",
        BlockMenuItem::ImageWidth(50) => "visual-image-width-50",
        BlockMenuItem::ImageWidth(67) => "visual-image-width-67",
        BlockMenuItem::ImageWidth(80) => "visual-image-width-80",
        BlockMenuItem::ImageWidth(75) => "visual-image-width-75",
        BlockMenuItem::ImageWidth(_) => "visual-image-width-100",
        BlockMenuItem::ImageAlignment(ImageAlignment::Left) => "visual-image-align-left",
        BlockMenuItem::ImageAlignment(ImageAlignment::Center) => "visual-image-align-center",
        BlockMenuItem::ImageAlignment(ImageAlignment::Right) => "visual-image-align-right",
        BlockMenuItem::ImageProperties => "visual-image-properties",
        BlockMenuItem::ImageReplace => "visual-image-replace",
        BlockMenuItem::ImageSaveLocal => "visual-image-save-local",
        BlockMenuItem::ImageUpload => "visual-image-upload",
        BlockMenuItem::Duplicate => "visual-block-duplicate",
        BlockMenuItem::MoveUp => "visual-block-move-up",
        BlockMenuItem::MoveDown => "visual-block-move-down",
        BlockMenuItem::Delete => "visual-block-delete",
    }
}

fn block_menu_item_label(
    language: Language,
    item: BlockMenuItem,
    state: &BlockMenuState,
) -> String {
    let context = state.context;
    let scope = if state.quoted_table {
        block_transform_label(language, BlockTransform::Quote)
    } else {
        block_menu_context_label(language, context)
    };
    let scoped = |message| context_menu_t(language, message).replace("{0}", &scope);
    match item {
        BlockMenuItem::ToggleSource => desktop_t(
            language,
            if state.source_expanded {
                DesktopMsg::HideSource
            } else {
                DesktopMsg::ShowSource
            },
        )
        .into(),
        BlockMenuItem::CopyBlock => scoped(ContextMenuMsg::Copy),
        BlockMenuItem::CutBlock => scoped(ContextMenuMsg::Cut),
        BlockMenuItem::Paste => t(language, Msg::ItemPaste).to_string(),
        BlockMenuItem::AddBelow => scoped(ContextMenuMsg::AddBelow),
        BlockMenuItem::AddDividerBelow => scoped(ContextMenuMsg::AddDividerBelow),
        BlockMenuItem::AddTableBelow => scoped(ContextMenuMsg::AddTableBelow),
        BlockMenuItem::CopySelection => desktop_t(language, DesktopMsg::Copy).to_string(),
        BlockMenuItem::CutSelection => desktop_t(language, DesktopMsg::Cut).to_string(),
        BlockMenuItem::DeleteSelection => desktop_t(language, DesktopMsg::Delete).to_string(),
        BlockMenuItem::SelectAll => t(language, Msg::ItemSelectAll).to_string(),
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Link)
            if state
                .editing_context
                .as_ref()
                .is_some_and(|context| context.link_range.is_some()) =>
        {
            t(language, Msg::VisualInlineEditLink).to_string()
        }
        BlockMenuItem::SelectionFormat(action) => t(
            language,
            match action {
                SelectionFormatAction::Bold => Msg::ItemBold,
                SelectionFormatAction::Italic => Msg::ItemItalic,
                SelectionFormatAction::InlineCode => Msg::ItemInlineCode,
                SelectionFormatAction::Strikethrough => Msg::ItemStrikethrough,
                SelectionFormatAction::Link => Msg::ItemLink,
            },
        )
        .to_string(),
        BlockMenuItem::Insert(SlashPaletteCommand::Block(SlashCommand::Text)) => {
            t(language, Msg::ItemParagraph).into()
        }
        BlockMenuItem::Insert(command) => slash_command_label(language, command),
        BlockMenuItem::InsertDisplayMath => {
            slash_command_label(language, SlashPaletteCommand::Formula)
        }
        BlockMenuItem::InsertCallout(kind) => callout_menu_label(language, kind).into(),
        BlockMenuItem::CodeBlockFormat => {
            markion::code_format_t(language, markion::CodeFormatMsg::FormatCodeBlock).to_string()
        }
        BlockMenuItem::EqualizeTableColumns => {
            context_menu_t(language, ContextMenuMsg::EqualizeColumnWidths).into()
        }
        BlockMenuItem::Transform(BlockTransform::Quote) if state.is_table_block_menu() => {
            context_menu_t(language, ContextMenuMsg::WrapTableInQuote).into()
        }
        BlockMenuItem::Transform(transform) => block_transform_label(language, transform),
        BlockMenuItem::Submenu(page) => block_menu_submenu_label(language, page, context),
        BlockMenuItem::TableRow(item) => format!(
            "{} · {}",
            t(language, Msg::ContextTableRow),
            visual_table_menu_item_label(language, VisualTableAxis::Row(0), item)
        ),
        BlockMenuItem::TableColumn(item) => format!(
            "{} · {}",
            t(language, Msg::ContextTableColumn),
            visual_table_menu_item_label(language, VisualTableAxis::Column(0), item)
        ),
        BlockMenuItem::ImageWidth(width) => format!("{width}%"),
        BlockMenuItem::ImageAlignment(ImageAlignment::Left) => {
            p0_t(language, P0Msg::Left).to_string()
        }
        BlockMenuItem::ImageAlignment(ImageAlignment::Center) => {
            p0_t(language, P0Msg::Center).to_string()
        }
        BlockMenuItem::ImageAlignment(ImageAlignment::Right) => {
            p0_t(language, P0Msg::Right).to_string()
        }
        BlockMenuItem::ImageProperties => image_t(language, ImageMsg::EditImage).to_string(),
        BlockMenuItem::ImageReplace => p0_t(language, P0Msg::Replace).to_string(),
        BlockMenuItem::ImageSaveLocal => image_t(language, ImageMsg::SaveSelected).to_string(),
        BlockMenuItem::ImageUpload => image_t(language, ImageMsg::UploadSelected).to_string(),
        BlockMenuItem::Duplicate if state.is_table_block_menu() => {
            context_menu_t(language, ContextMenuMsg::DuplicateTable).into()
        }
        BlockMenuItem::Duplicate => {
            format!("{} · {}", desktop_t(language, DesktopMsg::Duplicate), scope)
        }
        BlockMenuItem::MoveUp => scoped(ContextMenuMsg::MoveUp),
        BlockMenuItem::MoveDown => scoped(ContextMenuMsg::MoveDown),
        BlockMenuItem::Delete => scoped(ContextMenuMsg::Delete),
    }
}

fn block_menu_item_is_current(item: BlockMenuItem, presentation: BlockMenuPresentation) -> bool {
    match item {
        BlockMenuItem::Transform(transform) => presentation.current == Some(transform),
        BlockMenuItem::ImageWidth(width) => presentation
            .image
            .is_some_and(|image| image.width_percent == width),
        BlockMenuItem::ImageAlignment(alignment) => presentation
            .image
            .is_some_and(|image| image.alignment == alignment),
        BlockMenuItem::TableColumn(VisualTableMenuItem::Align(alignment)) => presentation
            .table_context
            .is_some_and(|table| table.alignment == alignment),
        _ => false,
    }
}

fn block_menu_item_icon(item: BlockMenuItem) -> crate::ui::icon::Icon {
    use crate::ui::icon::Icon;
    match item {
        BlockMenuItem::CopySelection | BlockMenuItem::CopyBlock => Icon::Copy,
        BlockMenuItem::CutBlock | BlockMenuItem::CutSelection => Icon::Cut,
        BlockMenuItem::Paste => Icon::Clipboard,
        BlockMenuItem::Duplicate => Icon::CopyPlus,
        BlockMenuItem::MoveUp => Icon::Send,
        BlockMenuItem::MoveDown => Icon::ArrowDown,
        BlockMenuItem::AddBelow => Icon::Plus,
        BlockMenuItem::AddDividerBelow => Icon::Minus,
        BlockMenuItem::AddTableBelow => Icon::Table,
        BlockMenuItem::TableRow(_)
        | BlockMenuItem::TableColumn(_)
        | BlockMenuItem::Submenu(
            BlockContextSubmenu::TableRows | BlockContextSubmenu::TableColumns,
        ) => Icon::Table,
        BlockMenuItem::Submenu(BlockContextSubmenu::Insertion) => Icon::Plus,
        BlockMenuItem::Submenu(BlockContextSubmenu::ImageScale) => Icon::FileImage,
        BlockMenuItem::Delete | BlockMenuItem::DeleteSelection => Icon::Trash,
        BlockMenuItem::Insert(SlashPaletteCommand::Link)
        | BlockMenuItem::SelectionFormat(SelectionFormatAction::Link) => Icon::Link,
        BlockMenuItem::Insert(SlashPaletteCommand::Formula) | BlockMenuItem::InsertDisplayMath => {
            Icon::Sigma
        }
        BlockMenuItem::Insert(SlashPaletteCommand::Block(command)) => {
            block_menu_item_icon(BlockMenuItem::Transform(command.transform()))
        }
        BlockMenuItem::InsertCallout(kind) => callout_icon(kind),
        BlockMenuItem::Insert(SlashPaletteCommand::Image) | BlockMenuItem::ImageReplace => {
            Icon::FileImage
        }
        BlockMenuItem::ImageSaveLocal => Icon::Download,
        BlockMenuItem::ImageUpload => Icon::Upload,
        BlockMenuItem::CodeBlockFormat
        | BlockMenuItem::ToggleSource
        | BlockMenuItem::Submenu(BlockContextSubmenu::Object | BlockContextSubmenu::Convert) => {
            Icon::Braces
        }
        BlockMenuItem::EqualizeTableColumns => Icon::Columns,
        BlockMenuItem::ImageProperties => Icon::Settings,
        BlockMenuItem::ImageAlignment(ImageAlignment::Left) => Icon::AlignLeft,
        BlockMenuItem::ImageAlignment(ImageAlignment::Center) => Icon::AlignCenter,
        BlockMenuItem::ImageAlignment(ImageAlignment::Right) => Icon::AlignRight,
        BlockMenuItem::Transform(transform) => match transform {
            BlockTransform::Text | BlockTransform::Heading(_) => Icon::Text,
            BlockTransform::BulletedList => Icon::List,
            BlockTransform::NumberedList => Icon::ListOrdered,
            BlockTransform::TaskList => Icon::ListTodo,
            BlockTransform::Quote => Icon::Quote,
            BlockTransform::CodeBlock => Icon::Braces,
            BlockTransform::Divider => Icon::Minus,
            BlockTransform::Table => Icon::Table,
        },
        _ => Icon::FileText,
    }
}

fn block_menu_item_button(
    language: Language,
    item: BlockMenuItem,
    index: usize,
    state: &BlockMenuState,
    presentation: BlockMenuPresentation,
    palette: ThemePalette,
    page: Option<BlockContextSubmenu>,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let id = block_menu_item_element_id(item);
    // Only the precise layer that rendered this row may activate it.
    let owner = state.geometry.clone();
    let live = move |app: &MarkionApp| {
        app.block_menu.as_ref().is_some_and(|m| {
            Rc::ptr_eq(&owner, &m.geometry) && (page.is_none() || page == m.submenu)
        })
    };
    let live_move = live.clone();
    let live_hover = live.clone();
    let live_access = live.clone();
    let selected = if page.is_some() {
        state.submenu_focused && state.submenu_selected == index
    } else {
        !state.submenu_focused && state.root_selected == index
    };
    let compact =
        state.item_group(item).is_compact() && page != Some(BlockContextSubmenu::ImageScale);
    let current = block_menu_item_is_current(item, presentation);
    let enabled = presentation.item_enabled(item);
    let label = block_menu_item_label(language, item, state);
    let destructive =
        enabled && matches!(item, BlockMenuItem::Delete | BlockMenuItem::DeleteSelection);
    let color = if destructive {
        palette.destructive_text
    } else if (selected || current) && enabled {
        palette.active_text
    } else {
        palette.text
    };
    let content = match item {
        BlockMenuItem::Transform(BlockTransform::Heading(level))
        | BlockMenuItem::Insert(SlashPaletteCommand::Block(SlashCommand::Heading(level))) => {
            div().child(format!("H{level}")).into_any_element()
        }
        BlockMenuItem::ImageWidth(width) => div()
            .text_size(px(12.))
            .child(format!("{width}%"))
            .into_any_element(),
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Bold) => div()
            .font_weight(FontWeight::BOLD)
            .child("B")
            .into_any_element(),
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Italic) => {
            div().child("I").into_any_element()
        }
        BlockMenuItem::SelectionFormat(SelectionFormatAction::InlineCode) => {
            div().text_size(px(12.)).child("</>").into_any_element()
        }
        BlockMenuItem::SelectionFormat(SelectionFormatAction::Strikethrough) => {
            div().child("S̶").into_any_element()
        }
        _ => crate::ui::icon::icon(block_menu_item_icon(item), 18., color).into_any_element(),
    };
    let button = if compact {
        palette_controls::button(
            palette,
            id,
            (selected || current) && enabled,
            enabled,
            destructive,
            label.clone().into(),
        )
    } else {
        crate::ui::control::menu_row(
            id,
            palette.controls(),
            label.clone().into(),
            markion_ui::State {
                disabled: !enabled,
                selected: current,
                focused: selected && enabled,
                destructive,
            },
        )
    };
    button
        .debug_selector(move || {
            if enabled {
                id.to_string()
            } else {
                format!("{id}-disabled")
            }
        })
        .relative()
        .text_color(color)
        .when(compact, |button| {
            button.w(px(
                if state.from_grip && matches!(item, BlockMenuItem::Transform(_)) {
                    30.
                } else {
                    36.
                },
            ))
        })
        .when(!compact, |button| {
            button.w_full().px_2().justify_start().text_size(px(13.))
        })
        .when(!enabled, |v| {
            v.text_color(palette.controls().disabled)
                .aria_description(match item {
                    BlockMenuItem::MoveUp => desktop_t(language, DesktopMsg::First),
                    BlockMenuItem::MoveDown => desktop_t(language, DesktopMsg::Last),
                    _ => image_t(language, ImageMsg::Disabled),
                })
        })
        .border_1()
        .border_color(if selected && enabled {
            palette.controls().focus
        } else {
            palette.panel_bg
        })
        .child(
            div()
                .when(current, |content| {
                    content.debug_selector(|| "visual-block-current-indicator".to_string())
                })
                .child(content),
        )
        .when(
            !compact && !matches!(item, BlockMenuItem::ImageWidth(_)),
            |button| button.child(label),
        )
        .when(matches!(item, BlockMenuItem::Submenu(_)), |button| {
            button.child(div().flex_1()).child(crate::ui::icon::icon(
                crate::ui::icon::Icon::ChevronRight,
                14.,
                color,
            ))
        })
        .when(matches!(item, BlockMenuItem::Submenu(_)), |button| {
            let geometry = state.geometry.clone();
            let BlockMenuItem::Submenu(parent) = item else {
                unreachable!()
            };
            button.child(
                canvas(
                    move |bounds, _, _| {
                        let mut geometry = geometry.borrow_mut();
                        if let Some((_, stored)) = geometry
                            .parents
                            .iter_mut()
                            .find(|(page, _)| *page == parent)
                        {
                            *stored = bounds;
                        } else {
                            geometry.parents.push((parent, bounds));
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0(),
            )
        })
        .when(enabled, |button| {
            button
                .on_a11y_action(gpui::AccessibleAction::Click, {
                    let activate = cx.listener(move |app, _: &(), window, cx| {
                        if live_access(app) {
                            app.activate_visual_block_menu_item(item, Some(window), cx);
                        }
                    });
                    move |_, w, cx| activate(&(), w, cx)
                })
                .cursor_pointer()
                .on_mouse_move(cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
                    if live_move(app) {
                        app.hover_visual_context_item(index, page, event.position, true, cx);
                    }
                }))
                .on_hover(cx.listener(move |app, hovered: &bool, window, cx| {
                    if !live_hover(app) {
                        return;
                    }
                    if *hovered {
                        app.hover_visual_context_item(
                            index,
                            page,
                            window.mouse_position(),
                            false,
                            cx,
                        );
                    } else if page.is_none()
                        && let BlockMenuItem::Submenu(parent) = item
                        && let Some(menu) = &mut app.block_menu
                        && menu.suppressed_hover == Some(parent)
                    {
                        menu.suppressed_hover = None;
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                        cx.stop_propagation();
                        if live(app) {
                            app.activate_visual_block_menu_item(item, Some(window), cx);
                        }
                    }),
                )
        })
}

fn block_menu_separator(palette: ThemePalette) -> Div {
    div().flex_none().my(px(3.)).h(px(1.)).bg(palette.border)
}

fn visual_block_transform_element_id(index: usize) -> &'static str {
    const IDS: [&str; 14] = [
        "visual-block-transform-0",
        "visual-block-transform-1",
        "visual-block-transform-2",
        "visual-block-transform-3",
        "visual-block-transform-4",
        "visual-block-transform-5",
        "visual-block-transform-6",
        "visual-block-transform-7",
        "visual-block-transform-8",
        "visual-block-transform-9",
        "visual-block-transform-10",
        "visual-block-transform-11",
        "visual-block-transform-12",
        "visual-block-transform-13",
    ];
    IDS[index.min(IDS.len() - 1)]
}

fn block_transform_index(transform: BlockTransform) -> usize {
    match transform {
        BlockTransform::Text => 0,
        BlockTransform::Heading(level) => usize::from(level.clamp(1, 6)),
        BlockTransform::BulletedList => 7,
        BlockTransform::NumberedList => 8,
        BlockTransform::TaskList => 9,
        BlockTransform::Quote => 10,
        BlockTransform::CodeBlock => 11,
        BlockTransform::Divider => 12,
        BlockTransform::Table => 13,
    }
}

fn block_transform_label(language: Language, transform: BlockTransform) -> String {
    match transform {
        BlockTransform::Text => p1_t(language, P1Msg::TextBlock).to_string(),
        BlockTransform::Heading(level) => p1_tf(language, P1Msg::Heading, &[&level.to_string()]),
        BlockTransform::BulletedList => p1_t(language, P1Msg::BulletedList).to_string(),
        BlockTransform::NumberedList => p1_t(language, P1Msg::NumberedList).to_string(),
        BlockTransform::TaskList => p1_t(language, P1Msg::TaskList).to_string(),
        BlockTransform::Quote => p1_t(language, P1Msg::Quote).to_string(),
        BlockTransform::CodeBlock => p1_t(language, P1Msg::CodeBlock).to_string(),
        BlockTransform::Divider => p1_t(language, P1Msg::Divider).to_string(),
        BlockTransform::Table => p1_t(language, P1Msg::Table).to_string(),
    }
}

/// Editable link-reference definition row without Unsupported island chrome.
pub(super) fn visual_reference_definition_view(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let source = app.active_tab().document.text()[block.source_range.clone()].to_string();
    let source_len = source.len();
    div()
        .mb_1()
        .text_color(rgb(0x64748b))
        .font(code_slot_font(&app.resolved_font_families.code))
        .text_size(px(typography.source_island_font_size))
        .line_height(px(typography.source_island_line_height))
        .child(VisualEditableText {
            element_id: ElementId::from(("visual-reference-definition", block_index)),
            block_index,
            source_island: true,
            text: StyledText::new(SharedString::from(source.clone())),
            projection: VisualProjection {
                text: source.clone(),
                segments: vec![markion::VisualProjectionSegment {
                    display_range: 0..source_len,
                    source_range: block.source_range.clone(),
                    atomic: false,
                }],
                spans: Vec::new(),
                revealed_source_ranges: vec![block.source_range.clone()],
                source_anchor: block.source_range.start,
            },
            source_selection: app.active_tab().selected_range.clone(),
            source_cursor: app.active_tab().cursor_offset(),
            marked_range: app.active_tab().marked_range.clone(),
            caret_active: visual_block_owns_caret(app, block_index),
            navigation_active: true,
            table_cell: None,
            navigation_y_offset: Pixels::ZERO,
            entity: cx.entity(),
            whitespace_caret: None,
            #[cfg(test)]
            test_projection: None,
            #[cfg(test)]
            test_projection_styles: None,
        })
}

/// Whether the canonical caret sits inside this field, making its row the one
/// that paints the caret and, for a table cell, the one that reveals source.
fn visual_field_owns_caret(
    app: &MarkionApp,
    block_index: usize,
    field: &VisualEditorField,
) -> bool {
    let tab = app.active_tab();
    let cursor = tab.cursor_offset();
    if cursor < field.source_range.start
        || cursor > field.source_range.end
        || tab.at_visual_table_exit()
        || !visual_block_owns_caret(app, block_index)
    {
        return false;
    }
    // Missing GFM cells are padded at the same offset as the last
    // authored cell. Only the first matching field receives input.
    if field.source_range.is_empty()
        && let Some(VisualBlockEditor::Table { cells }) =
            &tab.visual_list_blocks[block_index].editor
    {
        return cells
            .iter()
            .find(|cell| {
                cell.field.source_range.start <= cursor && cursor <= cell.field.source_range.end
            })
            .is_some_and(|cell| cell.field.kind == field.kind);
    }
    true
}

const TABLE_CELL_PADDING_REM: f32 = 0.5;

fn apply_table_cell_alignment<E: Styled>(el: E, alignment: TableAlignment) -> E {
    match alignment {
        TableAlignment::Center => el.text_center(),
        TableAlignment::Right => el.text_right(),
        TableAlignment::Left | TableAlignment::Default => el.text_left(),
    }
}

/// A focused cell reveals authored source. Text-only cells share the field
/// layout with unfocused cells so both use the same wrapping. Images, script
/// runs, and ready formulas use the mixed renderer when unfocused.
fn visual_table_cell_element(
    app: &MarkionApp,
    block_index: usize,
    cell: &markion::VisualTableCell,
    rich: &RichText,
    alignment: TableAlignment,
    element_id: ElementId,
    display_scale: f32,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let field = &cell.field;
    let (row, column) = (cell.row, cell.column);
    if visual_field_owns_caret(app, block_index, field) {
        return visual_editor_field_element(
            app,
            block_index,
            field,
            element_id,
            None,
            Some((cell, rich, alignment)),
            cx,
        );
    }
    let typography = app.typography_metrics();
    let math_entry = |math: &MathSource| {
        app.math_entry(
            &math.latex,
            math.style,
            typography.math_font_size(math.style),
            1.0,
            display_scale,
            app.palette().text,
        )
    };
    // A formula that has not rendered yet leaves the cell in its ordinary
    // single-text form, so the layout only changes when an atom replaces it.
    let has_ready_math = rich.spans.iter().any(|span| {
        span.math
            .as_ref()
            .is_some_and(|math| matches!(math_entry(math), MathCacheEntry::Ready(_)))
    });
    let mixed = has_ready_math
        || rich.spans.iter().any(|span| {
            span.image.is_some()
                || span.footnote.is_some()
                || span.style.code
                || span.style.superscript
                || span.style.subscript
        });
    if !mixed {
        return visual_editor_field_element(
            app,
            block_index,
            field,
            element_id,
            None,
            Some((cell, rich, alignment)),
            cx,
        );
    }
    let source_projection = table_cell_rendered_projection(
        app.active_tab().document.text(),
        rich,
        field,
        &app.active_tab().visual_list_blocks[block_index].editable_runs,
    )
    .map(|(projection, _)| projection);
    let metrics = (
        typography.table_font_size,
        typography.text_line_height(typography.table_font_size),
    );
    let mut prose = MixedProse::default();
    let breaks = ProseWrapBreaks::new(&rich.text);
    let mut offset = 0;
    let mut index = field.source_range.start;
    let mut image_index = 0;
    for span in &rich.spans {
        let mut piece_start = offset;
        offset += span.text.len();
        if let Some(image) = &span.image {
            let document_dir = app.active_tab().resource_dir();
            let selector = format!("visual-table-image-{block_index}-{row}-{column}-{image_index}");
            prose.push_atom(
                preview_inline_image_view(
                    app,
                    &image.url,
                    &image.identity,
                    &image.alt,
                    document_dir,
                    None,
                    None,
                )
                .debug_selector(move || selector.clone())
                .into_any_element(),
            );
            image_index += 1;
            index += 1;
            continue;
        }
        if let Some(math) = &span.math
            && let MathCacheEntry::Ready(image) = math_entry(math)
        {
            prose.push_atom(visual_table_math_atom(
                app,
                image,
                math.source_range.clone(),
                block_index,
                metrics,
                cx,
            ));
            index += 1;
            continue;
        }
        for piece in span.text.split_inclusive('\n') {
            let content = piece.strip_suffix('\n').unwrap_or(piece);
            let content_range = piece_start..piece_start + content.len();
            for (range, can_wrap_after, edges) in breaks.fragments(content_range, span.style.code) {
                let fragment_source = table_fragment_source_range(
                    source_projection.as_ref(),
                    range.clone(),
                    field.source_range.clone(),
                );
                let child = visual_projection_fragment(
                    block_index,
                    index,
                    rich.text[range].to_string(),
                    fragment_source,
                    visual_highlight_style(span.style, span.link.is_some()),
                    &mut None,
                    true,
                    px(resolved_script_metrics(span.style, metrics, app, cx)
                        .map_or(0., |(_, _, top)| top)),
                    span.footnote.as_deref(),
                    app,
                    cx,
                    #[cfg(test)]
                    None,
                    #[cfg(test)]
                    None,
                );
                prose.push_text(
                    script_fragment(child, span.style, edges, metrics, app, cx),
                    can_wrap_after,
                );
                index += 1;
            }
            piece_start += piece.len();
            if piece.ends_with('\n') {
                prose.break_line();
            }
        }
    }
    prose.into_aligned_element(metrics.1, alignment)
}

#[allow(clippy::too_many_arguments)]
fn visual_editor_field_element(
    app: &MarkionApp,
    block_index: usize,
    field: &VisualEditorField,
    element_id: ElementId,
    styled_code: Option<(StyledText, VisualProjection)>,
    table_cell: Option<(&markion::VisualTableCell, &RichText, TableAlignment)>,
    cx: &mut Context<MarkionApp>,
) -> gpui::AnyElement {
    let source = app.active_tab().document.text();
    let source_cursor = app.active_tab().cursor_offset();
    let block_owns_caret = visual_block_owns_caret(app, block_index);
    let caret_active = visual_field_owns_caret(app, block_index, field);
    #[cfg(test)]
    {
        // Counting here (rather than in the projection builders) captures
        // every clone-bearing build, including table-cell projections; the
        // collapsed-affordance gate asserts this stays flat while hidden.
        // Construction runs inside the render borrow, so the counter is an
        // interior-mutable Cell on the app rather than a tab field.
        app.visual_field_projection_builds
            .set(app.visual_field_projection_builds.get() + 1);
    }
    let marked_range = app.active_tab().marked_range.clone().filter(|marked| {
        marked.start >= field.source_range.start && marked.end <= field.source_range.end
    });

    // An exactly mapped prose cell can keep the same layout while typing.
    // Embedded objects still require their dedicated cell source editor.
    let (styled_text, code_projection) = styled_code.unzip();
    let (mut projection, mut text, highlights, token_displays) =
        if let Some(proj) = code_projection {
            let txt = proj.text.clone();
            (proj, txt, Vec::new(), Vec::new())
        } else if let Some((cell, rich, _)) = table_cell {
            let cell_source = !app.stable_visual_inline
                || rich.spans.iter().any(|span| {
                    span.math.is_some() || span.image.is_some() || span.footnote.is_some()
                });
            let rendered = if caret_active && cell_source {
                None
            } else {
                let runs = &app.active_tab().visual_list_blocks[block_index].editable_runs;
                table_cell_rendered_projection(source, rich, field, runs)
            };
            if let Some((proj, hl)) = rendered {
                let txt = proj.text.clone();
                (proj, txt, hl, Vec::new())
            } else {
                // The object editor and the conservative fallback both use exact
                // editable source, with HTML breaks and opaque payloads projected.
                let (proj, token_displays) =
                    visual_table_editing_projection(source, field, &cell.hard_breaks);
                let txt = proj.text.clone();
                (proj, txt, Vec::new(), token_displays)
            }
        } else if matches!(
            field.kind,
            VisualEditorFieldKind::ImageSource
                | VisualEditorFieldKind::HtmlSource
                | VisualEditorFieldKind::FrontMatterSource
                | VisualEditorFieldKind::TableCell { .. }
        ) {
            // Opaque-payload fields (image source toggles, raw-HTML blocks, and
            // focused table cells revealing authored source) collapse
            // scanner-found data-URI payloads into atomic tokens.
            let (proj, token_displays) = visual_payload_field_projection(source, field);
            let txt = proj.text.clone();
            (proj, txt, Vec::new(), token_displays)
        } else {
            let proj = visual_editor_field_projection(source, field);
            let txt = proj.text.clone();
            (proj, txt, Vec::new(), Vec::new())
        };

    if matches!(field.kind, VisualEditorFieldKind::TableCell { .. }) && text.is_empty() {
        // A display-only blank supplies real line/caret geometry. Both edges
        // map to the existing insertion offset; it never enters Markdown.
        text.push('\u{a0}');
        projection.text = text.clone();
        projection.segments.push(markion::VisualProjectionSegment {
            display_range: 0..text.len(),
            source_range: field.source_range.start..field.source_range.start,
            atomic: true,
        });
    }

    #[cfg(test)]
    let test_projection = caret_active.then_some((text.clone(), Vec::new()));
    let styled = if !token_displays.is_empty() {
        // The elided-payload tokens must read as chrome, not authored bytes.
        StyledText::new(SharedString::from(text.clone())).with_highlights(
            token_displays
                .into_iter()
                .map(|range| (range, elided_token_highlight()))
                .collect::<Vec<_>>(),
        )
    } else if !highlights.is_empty() {
        StyledText::new(SharedString::from(text.clone())).with_highlights(highlights)
    } else {
        styled_text.unwrap_or_else(|| StyledText::new(SharedString::from(text)))
    };
    VisualEditableText {
        element_id,
        block_index,
        source_island: false,
        text: styled,
        projection,
        source_selection: app.active_tab().selected_range.clone(),
        source_cursor,
        marked_range,
        caret_active,
        navigation_active: matches!(field.kind, VisualEditorFieldKind::TableCell { .. })
            || caret_active
            || !block_owns_caret,
        table_cell: table_cell.map(|(cell, _, alignment)| (cell.row, alignment)),
        navigation_y_offset: Pixels::ZERO,
        entity: cx.entity(),
        whitespace_caret: None,
        #[cfg(test)]
        test_projection,
        #[cfg(test)]
        test_projection_styles: None,
    }
    .into_any_element()
}

/// Chip styling for the elided-payload summary token: a soft tint plus dimmed
/// text so the token reads as chrome rather than authored source bytes.
fn elided_token_highlight() -> HighlightStyle {
    HighlightStyle {
        background_color: Some(rgba(0xf1f5f9ff).into()),
        color: Some(rgb(0x64748b).into()),
        ..Default::default()
    }
}

/// Builds the elided projection for an opaque-payload field (image source or
/// raw-HTML block): everything stays verbatim identity segments except the
/// scanner-found data-URI payloads, which each collapse into one atomic
/// segment showing the shared `…{size}…` token. Returns the token display
/// ranges for chip highlighting.
pub(super) fn visual_payload_field_projection(
    source: &str,
    field: &VisualEditorField,
) -> (VisualProjection, Vec<Range<usize>>) {
    let span = field.source_range.clone();
    let payload_ranges = data_uri_payload_ranges(source, span.clone());
    if payload_ranges.is_empty() {
        return (visual_editor_field_projection(source, field), Vec::new());
    }
    let authored = &source[span.clone()];
    let mut text = String::new();
    let mut segments = Vec::with_capacity(payload_ranges.len() * 2 + 1);
    let mut token_display_ranges = Vec::with_capacity(payload_ranges.len());
    let mut cursor = 0usize;
    for token in payload_ranges {
        let token_start = token.start - span.start;
        let token_end = token.end - span.start;
        if cursor < token_start {
            let verbatim = &authored[cursor..token_start];
            let display_start = text.len();
            text.push_str(verbatim);
            segments.push(markion::VisualProjectionSegment {
                display_range: display_start..text.len(),
                source_range: span.start + cursor..token.start,
                atomic: false,
            });
        }
        let display_start = text.len();
        text.push_str(&elided_payload_token(token.len()));
        token_display_ranges.push(display_start..text.len());
        segments.push(markion::VisualProjectionSegment {
            display_range: display_start..text.len(),
            source_range: token,
            atomic: true,
        });
        cursor = token_end;
    }
    if cursor < authored.len() {
        let verbatim = &authored[cursor..];
        let display_start = text.len();
        text.push_str(verbatim);
        segments.push(markion::VisualProjectionSegment {
            display_range: display_start..text.len(),
            source_range: span.start + cursor..span.end,
            atomic: false,
        });
    }
    let projection = VisualProjection {
        text,
        segments,
        spans: Vec::new(),
        revealed_source_ranges: Vec::new(),
        source_anchor: span.start,
    };
    (projection, token_display_ranges)
}

/// Keep cell source markup editable while parsed HTML breaks occupy a real
/// line. Break ranges come from the shared visual derivation, never a render
/// parse; inline-code/escaped tags and elided payloads stay literal/atomic.
pub(super) fn visual_table_editing_projection(
    source: &str,
    field: &VisualEditorField,
    hard_breaks: &[Range<usize>],
) -> (VisualProjection, Vec<Range<usize>>) {
    let (mut projection, mut tokens) = visual_payload_field_projection(source, field);
    for source_range in hard_breaks.iter().rev() {
        let Some(start) = projection.display_for_source(source_range.start) else {
            continue;
        };
        let Some(end) = projection.display_for_source(source_range.end) else {
            continue;
        };
        if start >= end || projection.text.get(start..end) != source.get(source_range.clone()) {
            continue;
        }
        let shrink = end - start - 1;
        let mut segments = Vec::new();
        let mut inserted = false;
        for segment in projection.segments {
            let display = segment.display_range.clone();
            if display.end <= start {
                segments.push(segment);
            } else if display.start >= end {
                segments.push(markion::VisualProjectionSegment {
                    display_range: display.start - shrink..display.end - shrink,
                    ..segment
                });
            } else {
                if display.start < start {
                    segments.push(markion::VisualProjectionSegment {
                        display_range: display.start..start,
                        source_range: segment.source_range.start..source_range.start,
                        atomic: false,
                    });
                }
                if !inserted {
                    segments.push(markion::VisualProjectionSegment {
                        display_range: start..start + 1,
                        source_range: source_range.clone(),
                        atomic: true,
                    });
                    inserted = true;
                }
                if display.end > end {
                    segments.push(markion::VisualProjectionSegment {
                        display_range: start + 1..display.end - shrink,
                        source_range: source_range.end..segment.source_range.end,
                        atomic: false,
                    });
                }
            }
        }
        projection.segments = segments;
        projection.text.replace_range(start..end, "\n");
        for token in &mut tokens {
            if token.start >= end {
                *token = token.start - shrink..token.end - shrink;
            }
        }
    }
    (projection, tokens)
}

/// Pair the table's preview styles with the exact source runs already derived
/// for Visual Edit. Preview trims each hard-break line, so trim the runs at
/// those same edges before checking the projection against the rendered text.
pub(super) fn table_fragment_source_range(
    projection: Option<&VisualProjection>,
    range: Range<usize>,
    fallback: Range<usize>,
) -> Range<usize> {
    projection
        .and_then(|projection| {
            projection.segments.iter().find(|segment| {
                segment.display_range.start <= range.start && range.end <= segment.display_range.end
            })
        })
        .map(|segment| {
            if segment.atomic {
                segment.source_range.clone()
            } else {
                let start = segment.source_range.start + range.start - segment.display_range.start;
                start..start + range.len()
            }
        })
        .unwrap_or(fallback)
}

pub(super) fn table_cell_rendered_projection(
    source: &str,
    rich: &RichText,
    field: &VisualEditorField,
    runs: &[markion::VisualInlineRun],
) -> Option<(VisualProjection, Vec<(Range<usize>, HighlightStyle)>)> {
    let mut segments = Vec::new();
    let mut display = 0;
    let start = runs.partition_point(|run| run.content_range.start < field.source_range.start);
    let end = runs.partition_point(|run| run.content_range.start < field.source_range.end);
    for line in runs
        .get(start..end)?
        .split_inclusive(|run| run.visible_text == "\n")
    {
        let (content, line_break) = match line.split_last() {
            Some((last, content)) if last.visible_text == "\n" => (content, Some(last)),
            _ => (line, None),
        };
        let first = content
            .iter()
            .position(|run| !run.visible_text.trim().is_empty());
        let last = content
            .iter()
            .rposition(|run| !run.visible_text.trim().is_empty());
        for (index, run) in content
            .iter()
            .enumerate()
            .filter(|(index, _)| {
                first
                    .zip(last)
                    .is_some_and(|(first, last)| (first..=last).contains(index))
            })
            .chain(line_break.map(|run| (line.len(), run)))
        {
            let text = run.visible_text.as_str();
            let visible = if Some(index) == first {
                text.trim_start()
            } else {
                text
            };
            let leading = text.len() - visible.len();
            let visible = if Some(index) == last {
                visible.trim_end()
            } else {
                visible
            };
            let display_range = display..display + visible.len();
            if rich.text.get(display_range.clone()) != Some(visible)
                || run.content_range.end > field.source_range.end
            {
                return None;
            }
            let authored = source.get(run.content_range.clone())?;
            let (source_range, atomic) = if authored == text {
                let start = run.content_range.start + leading;
                (start..start + visible.len(), false)
            } else if visible == text && run.content_range.start < run.content_range.end {
                (run.content_range.clone(), true)
            } else {
                return None;
            };
            if segments
                .last()
                .is_some_and(|previous: &markion::VisualProjectionSegment| {
                    previous.source_range.end > source_range.start
                })
            {
                return None;
            }
            display = display_range.end;
            segments.push(markion::VisualProjectionSegment {
                display_range,
                source_range,
                atomic,
            });
        }
    }
    if display != rich.text.len() {
        return None;
    }
    let text = rich.text.clone();
    let mut highlights = Vec::new();
    let mut spans = Vec::new();
    let mut offset = 0usize;
    for span in &rich.spans {
        let range = offset..offset + span.text.len();
        offset = range.end;
        if let Some(style) = visual_highlight_style(span.style, span.link.is_some()) {
            highlights.push((range.clone(), style));
        }
        spans.push(markion::VisualProjectionSpan {
            display_range: range,
            style: span.style,
            link: span.link.is_some(),
            source: false,
        });
    }
    let projection = VisualProjection {
        text,
        segments,
        spans,
        revealed_source_ranges: Vec::new(),
        source_anchor: field.source_range.start,
    };
    Some((projection, highlights))
}

pub(super) fn visual_editor_field_projection(
    source: &str,
    field: &VisualEditorField,
) -> VisualProjection {
    let authored = &source[field.source_range.clone()];
    let hidden_prefix_pieces =
        match field.kind {
            VisualEditorFieldKind::CodePayload => {
                markion::fenced_code_display(source, field.source_range.clone())
            }
            VisualEditorFieldKind::IndentedCodePayload => Some(markion::indented_code_display(
                authored,
                field.source_range.start,
            )),
            VisualEditorFieldKind::QuotedCodePayload { depth } => Some(
                markion::quoted_code_display(authored, field.source_range.start, depth),
            ),
            _ => None,
        };
    if let Some((text, pieces)) = hidden_prefix_pieces {
        // Each body line's container prefix (four-space indent or blockquote
        // `> `) stays in the source but is not shown: its bytes belong to no
        // segment, so the caret skips over them.
        return VisualProjection {
            text,
            segments: pieces
                .into_iter()
                .map(
                    |(display_range, source_range)| markion::VisualProjectionSegment {
                        display_range,
                        source_range,
                        atomic: false,
                    },
                )
                .collect(),
            spans: Vec::new(),
            revealed_source_ranges: Vec::new(),
            source_anchor: field.source_range.start,
        };
    }
    let terminator = match field.kind {
        VisualEditorFieldKind::ImageAlt => Some(']'),
        VisualEditorFieldKind::ImageDestination => Some(')'),
        VisualEditorFieldKind::ImageTitle => field
            .source_range
            .start
            .checked_sub(1)
            .and_then(|offset| source[offset..].chars().next())
            .map(|delimiter| if delimiter == '(' { ')' } else { delimiter }),
        VisualEditorFieldKind::TableCell { .. } => Some('|'),
        VisualEditorFieldKind::CodePayload
        | VisualEditorFieldKind::IndentedCodePayload
        | VisualEditorFieldKind::QuotedCodePayload { .. }
        | VisualEditorFieldKind::MathPayload
        | VisualEditorFieldKind::HtmlSource
        | VisualEditorFieldKind::FrontMatterSource
        | VisualEditorFieldKind::ImageSource
        | VisualEditorFieldKind::CodeInfo => None,
    };
    let Some(terminator) = terminator else {
        return VisualProjection {
            text: authored.to_string(),
            segments: (!authored.is_empty())
                .then_some(markion::VisualProjectionSegment {
                    display_range: 0..authored.len(),
                    source_range: field.source_range.clone(),
                    atomic: false,
                })
                .into_iter()
                .collect(),
            spans: Vec::new(),
            revealed_source_ranges: Vec::new(),
            source_anchor: field.source_range.start,
        };
    };

    let mut text = String::with_capacity(authored.len());
    let mut segments = Vec::new();
    let mut chars = authored.char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        let source_start = field.source_range.start + offset;
        if ch == '\\'
            && let Some(&(next_offset, next)) = chars.peek()
            && next == terminator
        {
            chars.next();
            let display_start = text.len();
            text.push(next);
            segments.push(markion::VisualProjectionSegment {
                display_range: display_start..text.len(),
                source_range: source_start
                    ..field.source_range.start + next_offset + next.len_utf8(),
                atomic: false,
            });
            continue;
        }
        let display_start = text.len();
        text.push(ch);
        segments.push(markion::VisualProjectionSegment {
            display_range: display_start..text.len(),
            source_range: source_start..source_start + ch.len_utf8(),
            atomic: false,
        });
    }
    VisualProjection {
        text,
        segments,
        spans: Vec::new(),
        revealed_source_ranges: Vec::new(),
        source_anchor: field.source_range.start,
    }
}

fn visual_code_editor(
    app: &MarkionApp,
    block_id: VisualBlockId,
    block_index: usize,
    language: Option<&str>,
    payload: &VisualEditorField,
    info: &VisualEditorField,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let typography = app.typography_metrics();
    let palette = code_palette(app, app.code_theme);
    let authored = &app.active_tab().document.text()[payload.source_range.clone()];
    let folded = app.visual_code_folding
        && app
            .active_tab()
            .folded_visual_code_blocks
            .contains(&block_id);
    let fold_button = app.visual_code_folding.then(|| {
        let fold_target = BlockTarget::from_block(
            app.active_tab().document.version(),
            &app.active_tab().visual_list_blocks[block_index],
        );
        let fold_label = markion::i18n::advanced_t(
            app.language,
            if folded {
                markion::i18n::AdvancedMsg::ExpandCode
            } else {
                markion::i18n::AdvancedMsg::FoldCode
            },
        );
        div()
            .id(("visual-code-fold", block_id.as_u64()))
            .debug_selector(move || format!("visual-code-fold-{block_index}"))
            .px_2()
            .py_1()
            .text_size(px(11.))
            .text_color(app.palette().muted)
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, _, cx| cx.stop_propagation()),
            )
            .on_click(cx.listener(move |app, _, _, cx| {
                app.toggle_visual_code_fold(fold_target.clone(), cx);
            }))
            .child(fold_label)
    });
    if folded {
        let count = markion::i18n::advanced_t(app.language, markion::i18n::AdvancedMsg::CodeLines)
            .replace("{0}", &authored.lines().count().to_string());
        return div()
            .id(("visual-code", block_id.as_u64()))
            .debug_selector(move || format!("visual-code-surface-{block_index}"))
            .w_full()
            .min_w_0()
            .max_w_full()
            .mb_3()
            .p_2()
            .rounded_md()
            .bg(palette.bg)
            .flex()
            .items_center()
            .gap_2()
            .children(fold_button)
            .child(
                div()
                    .text_color(app.palette().muted)
                    .child(format!("{} · {count}", language.unwrap_or(""))),
            );
    }
    // An indented or blockquote-nested code body is highlighted (and copied) as
    // its display text, with each line's container prefix removed, so highlight
    // ranges line up with the projected text.
    let indented = payload.kind == VisualEditorFieldKind::IndentedCodePayload;
    let quoted = matches!(
        payload.kind,
        VisualEditorFieldKind::QuotedCodePayload { .. }
    );
    let projection = visual_editor_field_projection(app.active_tab().document.text(), payload);
    let code = projection.text.as_str();
    let highlighted = app.highlighted_code(language, code);
    let styled = code_block_text(code, &highlighted, palette);
    let block = &app.active_tab().visual_list_blocks[block_index];
    let numbers = app.visual_source_lines.then(|| {
        let plain = code.to_owned();
        let line = app
            .active_tab()
            .shared_line_offsets()
            .partition_point(|&start| start <= payload.source_range.start);
        let layout = styled.layout().clone();
        let indent = if block.list_depth > 0 {
            nested_list_block_indent_px(block.list_depth)
        } else {
            0.
        };
        let color = app.palette().muted;
        // Use the actual shaped line starts. Soft wraps must not acquire a
        // number of their own or shift the numbers of subsequent lines.
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let font = window.text_style().font();
                let starts =
                    std::iter::once(0).chain(plain.match_indices('\n').map(|(i, _)| i + 1));
                for (i, start) in starts.enumerate() {
                    let Some(point_on_line) = layout.position_for_index(start) else {
                        continue;
                    };
                    let text = SharedString::from((line + i).to_string());
                    let run = TextRun {
                        len: text.len(),
                        font: font.clone(),
                        color: color.into(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let label = window.text_system().shape_line(text, px(11.), &[run], None);
                    let origin = point(bounds.left() - label.width, point_on_line.y);
                    let _ = label.paint(
                        origin,
                        layout.line_height(),
                        gpui::TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }
            },
        )
        .absolute()
        .left(px(-VISUAL_BLOCK_GRIP_GUTTER - indent))
        .top_0()
        .h_full()
    });
    let copy_text = (visual_block_owns_caret(app, block_index)
        || app.active_tab().hovered_visual_code_block == Some(block_id)
        || app
            .code_language_menu
            .as_ref()
            .is_some_and(|menu| menu.belongs_to(block_id)))
    .then(|| {
        markion::fenced_code_copy_text(app.active_tab().document.text(), block.source_range.clone())
            .unwrap_or_else(|| code.to_string())
    });
    // Keep the header mounted as the pointer moves from it into the menu.
    // Indented code has no info string to edit, so it never shows the chip.
    let show_info = !indented && copy_text.is_some();
    let label = if show_info {
        CodeHeaderLanguage::Field(info, block_index, block_id)
    } else {
        CodeHeaderLanguage::Hidden
    };
    div()
        .id(ElementId::from(("visual-code", block_id.as_u64())))
        .debug_selector(move || format!("visual-code-surface-{block_index}"))
        // List rows are measured again after dormancy/tab activation. Give
        // the background its own column constraint instead of letting its
        // intrinsic payload/header width decide the surface width.
        .w_full()
        .min_w_0()
        .max_w_full()
        .relative()
        .px(px(CODE_INSET))
        .pt(px(code_top_inset(&typography)))
        .pb(px(11.))
        .rounded_md()
        .bg(palette.bg)
        .text_color(palette.text)
        .font(code_slot_font(&app.resolved_font_families.code))
        .text_size(px(typography.code_font_size))
        .line_height(px(typography.code_line_height))
        .on_hover(cx.listener(move |app, hovered: &bool, _, cx| {
            let tab = app.active_tab_mut();
            let next = hovered.then_some(block_id);
            let changed = if *hovered {
                tab.hovered_visual_code_block != Some(block_id)
            } else {
                tab.hovered_visual_code_block == Some(block_id)
            };
            if !changed {
                return;
            }
            tab.hovered_visual_code_block = next;
            cx.notify();
        }))
        .child(visual_editor_field_element(
            app,
            block_index,
            payload,
            ElementId::from(("visual-code-payload", block_id.as_u64())),
            Some((styled, projection)),
            None,
            cx,
        ))
        .children(numbers)
        .when_some(copy_text, |surface, copy_text| {
            surface.child(
                fence_controls(palette, &typography)
                    .children(fold_button)
                    .child(code_block_header_with_language(
                        app,
                        language,
                        copy_text,
                        palette,
                        label,
                        (!indented && !quoted).then(|| {
                            (
                                payload.source_range.clone(),
                                Some(block_id),
                                block_index,
                                "visual-code-format",
                            )
                        }),
                        cx,
                    )),
            )
        })
}

fn visual_math_editor(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    latex: &str,
    payload: &VisualEditorField,
    display_scale: f32,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let typography = app.typography_metrics();
    let entry = app.math_entry(
        latex,
        MathLayoutStyle::Display,
        typography.display_math_font_size,
        1.0,
        display_scale,
        palette.text,
    );
    let forced = !matches!(entry, MathCacheEntry::Ready(_));
    let presentation = match entry {
        MathCacheEntry::Ready(image) => {
            div()
                .w_full()
                .py_2()
                .flex()
                .justify_center()
                .child(visual_math_atom(
                    app,
                    image,
                    block.source_range.clone(),
                    None,
                    false,
                    cx,
                ))
        }
        MathCacheEntry::Pending => div()
            .py_2()
            .text_color(app.palette().muted)
            .child(app.tr(Msg::MathRendering)),
        MathCacheEntry::Error(error) => div()
            .py_2()
            .text_color(rgb(0xb91c1c))
            .child(app.math_error_message(&error)),
    };
    let payload_editor = move |cx: &mut Context<MarkionApp>| {
        visual_source_payload_container(palette)
            .font(code_slot_font(&app.resolved_font_families.code))
            .text_size(px(typography.code_font_size))
            .line_height(px(typography.code_line_height))
            .child(visual_editor_field_element(
                app,
                block_index,
                payload,
                ElementId::from(("visual-math-payload", block.id.as_u64())),
                None,
                None,
                cx,
            ))
            .into_any_element()
    };
    div().child(visual_collapsible_source_block(
        app,
        block.id,
        payload,
        forced,
        false,
        false,
        presentation.into_any_element(),
        payload_editor,
        cx,
    ))
}

fn visual_html_editor(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    html: &str,
    images: &[HtmlImageDescriptor],
    payload: &VisualEditorField,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let markion::HtmlPreview {
        parts,
        has_raw_text,
    } = markion::HtmlPreview::parse(html);
    let visible = html_parts_have_visible_content(&parts);
    if !visible && !has_raw_text {
        // Content-free HTML — bookmark anchors like `<a id="…"></a>` and empty
        // containers — has no rendered presentation, so the collapsible
        // island chrome (border, padding, block margins) would only stack
        // vertical whitespace around an invisible marker. Render one slim
        // muted source line; the payload field keeps the row editable. The
        // block's trailing line separator stays out of the field so the row
        // paints exactly one line.
        let document_text = app.active_tab().document.text();
        let mut field_end = payload.source_range.end;
        if document_text[payload.source_range.clone()].ends_with('\n') {
            field_end -= 1;
            if field_end > payload.source_range.start
                && document_text.as_bytes()[field_end - 1] == b'\r'
            {
                field_end -= 1;
            }
        }
        let field = VisualEditorField {
            kind: payload.kind,
            source_range: payload.source_range.start..field_end,
        };
        return div()
            .text_color(app.palette().muted)
            .font(code_slot_font(&app.resolved_font_families.code))
            .text_size(px(typography.source_island_font_size))
            .line_height(px(typography.source_island_line_height))
            .child(visual_editor_field_element(
                app,
                block_index,
                &field,
                ElementId::from(("visual-html-marker", block.id.as_u64())),
                None,
                None,
                cx,
            ));
    }
    // Retain an editable, hoverable row for hidden-only blocks. The normal
    // source toggle and caret can reveal the original payload on demand.
    let presentation = if visible {
        html_preview_block_view_with_parts(app, &parts, images, block_index, document_dir, cx)
    } else {
        div()
            .h(px(typography.source_island_line_height))
            .text_color(app.palette().muted)
            .child(block_grip_t(app.language, BlockGripMsg::Html))
    };
    let palette = app.palette();
    let payload_editor = move |cx: &mut Context<MarkionApp>| {
        visual_source_payload_container(palette)
            .font(code_slot_font(&app.resolved_font_families.code))
            .text_size(px(typography.source_island_font_size))
            .line_height(px(typography.source_island_line_height))
            .child(visual_editor_field_element(
                app,
                block_index,
                payload,
                ElementId::from(("visual-html-payload", block.id.as_u64())),
                None,
                None,
                cx,
            ))
            .into_any_element()
    };
    div().child(visual_collapsible_source_block(
        app,
        block.id,
        payload,
        false,
        false,
        false,
        presentation.into_any_element(),
        payload_editor,
        cx,
    ))
}

fn visual_front_matter_editor(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    title: Option<&str>,
    payload: &VisualEditorField,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let typography = app.typography_metrics();
    let payload_start = payload.source_range.start;
    let presentation = div()
        .px_3()
        .py_2()
        .bg(palette.control_bg)
        .flex()
        .items_center()
        .gap_2()
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, _, _, cx| app.move_to(payload_start, cx)),
        )
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(14.))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.control_text)
                .child(app.tr(Msg::LabelYaml)),
        )
        .children(title.filter(|title| !title.is_empty()).map(|title| {
            div()
                .text_size(px(typography.rendered_font_size))
                .line_height(px(typography.paragraph_line_height))
                .text_color(palette.control_text)
                .child(title.to_string())
        }));
    let payload_editor = move |cx: &mut Context<MarkionApp>| {
        visual_source_payload_container(palette)
            .font(code_slot_font(&app.resolved_font_families.code))
            .text_size(px(typography.source_island_font_size))
            .line_height(px(typography.source_island_line_height))
            .child(visual_editor_field_element(
                app,
                block_index,
                payload,
                ElementId::from(("visual-front-matter-payload", block.id.as_u64())),
                None,
                None,
                cx,
            ))
            .into_any_element()
    };
    div().child(visual_collapsible_source_block(
        app,
        block.id,
        payload,
        false,
        true,
        false,
        presentation.into_any_element(),
        payload_editor,
        cx,
    ))
}

/// Renders a diagram fence in Visual Edit by layering the rasterized diagram
/// on top of an on-demand source payload editor (collapsed by default; expand
/// via the hover `</>` control — same chrome as `visual_math_editor`).
///
/// The payload editor is the only editing path: it mutates the canonical
/// Markdown source via the normal visual-editor projection. The diagram image
/// is presentation-only; its completion or theme switch cannot rewrite the
/// fence (enforced by the diagram cache key scoping).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn visual_diagram_editor(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    language: Option<&str>,
    source: &str,
    payload: &VisualEditorField,
    info: &VisualEditorField,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let typography = app.typography_metrics();
    let (entry, marker) = app.diagram_presentation(language, source).unzip();
    let forced = !matches!(entry, Some((_, DiagramCacheEntry::Ready(_, _))));
    let presentation = match entry {
        Some((key, DiagramCacheEntry::Ready(image, size))) => div()
            .debug_selector(move || format!("visual-diagram-ready-{block_index}"))
            .w_full()
            .py_2()
            .flex()
            .justify_center()
            .child(diagram_inline_view(key, image, size, block_index, app, cx)),
        Some((_, DiagramCacheEntry::Pending)) | None => div()
            .w_full()
            .py_2()
            .text_color(app.palette().muted)
            .child(t(app.language, Msg::DiagramLoading)),
        Some((_, entry @ (DiagramCacheEntry::Error(_) | DiagramCacheEntry::NeedsSpace(_)))) => {
            div()
                .w_full()
                .py_2()
                .text_color(rgb(0xb91c1c))
                .child(app.diagram_error_message(&entry))
        }
    };
    let payload_editor = move |cx: &mut Context<MarkionApp>| {
        let text = app.active_tab().document.text();
        let colors = code_palette(app, app.code_theme);
        let projection = visual_editor_field_projection(text, payload);
        let highlighted = app.highlighted_code(language, &projection.text);
        let styled = code_block_text(&projection.text, &highlighted, colors);
        visual_source_payload_container(palette)
            .bg(colors.bg)
            .text_color(colors.text)
            .font(code_slot_font(&app.resolved_font_families.code))
            .text_size(px(typography.code_font_size))
            .line_height(px(typography.code_line_height))
            .child(
                code_block_header_with_language(
                    app,
                    language,
                    markion::fenced_code_copy_text(text, block.source_range.clone())
                        .unwrap_or_else(|| text[payload.source_range.clone()].to_owned()),
                    colors,
                    // The header only exists inside the payload editor, which is
                    // mounted when the user expanded the source — so the language
                    // chip is always editable while it is on screen.
                    CodeHeaderLanguage::Field(info, block_index, block.id),
                    None,
                    cx,
                )
                .mb_2(),
            )
            .child(visual_editor_field_element(
                app,
                block_index,
                payload,
                ElementId::from(("visual-diagram-payload", block.id.as_u64())),
                Some((styled, projection)),
                None,
                cx,
            ))
            .into_any_element()
    };
    div()
        .relative()
        .children(marker)
        .child(visual_collapsible_source_block(
            app,
            block.id,
            payload,
            forced,
            true,
            false,
            presentation.into_any_element(),
            payload_editor,
            cx,
        ))
}

/// Shared source chrome for non-image math, diagrams, HTML and front matter.
fn visual_source_payload_container(palette: ThemePalette) -> Div {
    div()
        .border_t_1()
        .border_color(palette.control_border)
        .bg(palette.control_bg)
        .p_2()
}

#[allow(clippy::too_many_arguments)]
fn visual_collapsible_source_block(
    app: &MarkionApp,
    block_id: VisualBlockId,
    payload: &VisualEditorField,
    forced: bool,
    bordered: bool,
    // Render the source payload above the presentation (image blocks) rather
    // than below it (math, diagrams, HTML).
    payload_first: bool,
    presentation: gpui::AnyElement,
    // The payload editor builds lazily: while collapsed the projection (which
    // for image spans can clone megabytes) is never constructed. The closure
    // receives the render context at construction time.
    payload_editor: impl FnOnce(&mut Context<MarkionApp>) -> gpui::AnyElement,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let palette = app.palette();
    let tab = app.active_tab();
    let cursor = tab.cursor_offset();
    let selected = tab.safe_selected_range();
    // Respect half-open selection boundaries: an exclusive block-selection end
    // touching the next block's start must not expand its collapsible payload.
    let caret_in_payload = tab.structured_selection.is_none()
        && if selected.is_empty() {
            payload.source_range.contains(&cursor) || cursor == payload.source_range.end
        } else {
            selected.start < payload.source_range.end && selected.end > payload.source_range.start
        };
    let user_expanded = tab.is_visual_source_expanded(block_id);
    let caret_opens_payload = caret_in_payload && !(payload_first && app.stable_visual_inline);
    let show_payload = forced || user_expanded || caret_opens_payload;
    let show_toggle = forced
        || user_expanded
        || caret_in_payload
        || tab.hovered_visual_source_block == Some(block_id);
    // Child order: payload-first blocks (images) stack the source editor above
    // the presentation; every other block stacks it below.
    let mut children: Vec<gpui::AnyElement> = Vec::with_capacity(2);
    if payload_first && show_payload {
        children.push(payload_editor(&mut *cx));
        children.push(presentation);
    } else {
        children.push(presentation);
        if show_payload {
            children.push(payload_editor(&mut *cx));
        }
    }

    div()
        .id(ElementId::from((
            "visual-collapsible-source",
            block_id.as_u64(),
        )))
        .relative()
        .mb_3()
        .when(bordered, |chrome| {
            chrome
                .border_1()
                .border_color(palette.control_border)
                .rounded_md()
                .overflow_hidden()
        })
        .on_hover(cx.listener(move |app, hovered: &bool, _, cx| {
            let tab = app.active_tab_mut();
            let next = hovered.then_some(block_id);
            let changed = if *hovered {
                tab.hovered_visual_source_block != Some(block_id)
            } else {
                tab.hovered_visual_source_block == Some(block_id)
            };
            if !changed {
                return;
            }
            tab.hovered_visual_source_block = next;
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseDownEvent, _, _| {
                app.active_tab_mut().retain_visual_source_expand = Some(block_id);
            }),
        )
        .children(children)
        .when(show_toggle, |chrome| {
            chrome.child(
                div()
                    .id(ElementId::from(("visual-source-toggle", block_id.as_u64())))
                    .absolute()
                    .top(px(4.))
                    .right(px(4.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded_sm()
                    .border_1()
                    .border_color(palette.control_border)
                    .bg(palette.control_bg)
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .text_color(palette.control_text)
                    .cursor(CursorStyle::PointingHand)
                    .hover(move |style| {
                        style
                            .bg(palette.control_hover_bg)
                            .text_color(palette.control_hover_text)
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            let focus_handle = app.focus_handle.clone();
                            window.focus(&focus_handle, cx);
                            let tab = app.active_tab_mut();
                            tab.retain_visual_source_expand = Some(block_id);
                            if !forced {
                                tab.toggle_visual_source_expanded(block_id);
                                if tab.is_visual_source_expanded(block_id) {
                                    tab.expanded_visual_source_blocks
                                        .retain(|id| *id == block_id);
                                }
                            } else {
                                tab.set_visual_source_expanded(block_id, true);
                            }
                            cx.notify();
                        }),
                    )
                    .child("</>"),
            )
        })
}

/// Row or column of a Visual Edit table addressed by an overlay handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum VisualTableAxis {
    Row(usize),
    Column(usize),
}

/// A row/column captured when its handle, menu, or edge strip was rendered.
/// Actions revalidate it against the live document before mutating, so a
/// target from an older version, another table, or a reshaped table is inert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct VisualTableAxisTarget {
    pub(super) document_version: u64,
    pub(super) block_id: VisualBlockId,
    pub(super) axis: VisualTableAxis,
    pub(super) row_count: usize,
    pub(super) column_count: usize,
}

/// Row count, column count, and a byte offset inside the pipe table of an
/// editable Visual Edit table block.
fn visual_table_shape(block: &VisualBlock) -> Option<(usize, usize, usize)> {
    if block.quote_context.is_some() {
        return None;
    }
    let VisualBlockKind::Table { rows, .. } = &block.kind else {
        return None;
    };
    let Some(VisualBlockEditor::Table { cells }) = block.editor.as_ref() else {
        return None;
    };
    let row_count = rows.len();
    let column_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let offset = cells.first()?.field.source_range.start;
    (row_count > 0 && column_count > 0).then_some((row_count, column_count, offset))
}

impl VisualTableAxisTarget {
    pub(super) fn for_block(
        document_version: u64,
        block: &VisualBlock,
        axis: VisualTableAxis,
    ) -> Option<Self> {
        let (row_count, column_count, _) = visual_table_shape(block)?;
        let in_range = match axis {
            VisualTableAxis::Row(row) => row < row_count,
            VisualTableAxis::Column(column) => column < column_count,
        };
        in_range.then_some(Self {
            document_version,
            block_id: block.id,
            axis,
            row_count,
            column_count,
        })
    }
}

/// Returns a byte offset inside the target's pipe table when the target still
/// names the same table, at the same version, with the same shape.
pub(super) fn revalidate_visual_table_axis_target(
    target: VisualTableAxisTarget,
    document_version: u64,
    blocks: &[VisualBlock],
) -> Option<usize> {
    if target.document_version != document_version {
        return None;
    }
    let block = blocks.iter().find(|block| block.id == target.block_id)?;
    let (row_count, column_count, offset) = visual_table_shape(block)?;
    (row_count == target.row_count && column_count == target.column_count).then_some(offset)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum VisualTableMenuItem {
    InsertBefore,
    InsertAfter,
    MoveBefore,
    MoveAfter,
    Align(TableAlignment),
    Duplicate,
    Clear,
    Delete,
}

const VISUAL_TABLE_ROW_MENU_ITEMS: [VisualTableMenuItem; 7] = [
    VisualTableMenuItem::InsertBefore,
    VisualTableMenuItem::InsertAfter,
    VisualTableMenuItem::MoveBefore,
    VisualTableMenuItem::MoveAfter,
    VisualTableMenuItem::Duplicate,
    VisualTableMenuItem::Clear,
    VisualTableMenuItem::Delete,
];

const VISUAL_TABLE_COLUMN_MENU_ITEMS: [VisualTableMenuItem; 10] = [
    VisualTableMenuItem::InsertBefore,
    VisualTableMenuItem::InsertAfter,
    VisualTableMenuItem::MoveBefore,
    VisualTableMenuItem::MoveAfter,
    VisualTableMenuItem::Align(TableAlignment::Left),
    VisualTableMenuItem::Align(TableAlignment::Center),
    VisualTableMenuItem::Align(TableAlignment::Right),
    VisualTableMenuItem::Duplicate,
    VisualTableMenuItem::Clear,
    VisualTableMenuItem::Delete,
];

pub(super) fn visual_table_menu_items(axis: VisualTableAxis) -> &'static [VisualTableMenuItem] {
    match axis {
        VisualTableAxis::Row(_) => &VISUAL_TABLE_ROW_MENU_ITEMS,
        VisualTableAxis::Column(_) => &VISUAL_TABLE_COLUMN_MENU_ITEMS,
    }
}

/// The structural edit a menu item performs on `target`, or `None` when the
/// item is disabled there (header-row guards, table edges, a lone column).
/// `alignment` is the targeted column's current alignment; choosing it again
/// resets the column to the default alignment.
pub(super) fn visual_table_menu_item_edit(
    target: VisualTableAxisTarget,
    item: VisualTableMenuItem,
    alignment: TableAlignment,
) -> Option<TableStructureEdit> {
    use VisualTableMenuItem as Item;
    match target.axis {
        VisualTableAxis::Row(row) => {
            let body = row >= 1;
            match item {
                Item::InsertBefore => body.then_some(TableStructureEdit::InsertRow { at: row }),
                Item::InsertAfter => Some(TableStructureEdit::InsertRow { at: row + 1 }),
                Item::MoveBefore => (row >= 2).then(|| TableStructureEdit::MoveRow {
                    from: row,
                    to: row - 1,
                }),
                Item::MoveAfter => {
                    (body && row + 1 < target.row_count).then(|| TableStructureEdit::MoveRow {
                        from: row,
                        to: row + 1,
                    })
                }
                Item::Duplicate => body.then_some(TableStructureEdit::DuplicateRow(row)),
                Item::Clear => Some(TableStructureEdit::ClearRow(row)),
                Item::Delete => body.then_some(TableStructureEdit::DeleteRow(row)),
                Item::Align(_) => None,
            }
        }
        VisualTableAxis::Column(column) => match item {
            Item::InsertBefore => Some(TableStructureEdit::InsertColumn { at: column }),
            Item::InsertAfter => Some(TableStructureEdit::InsertColumn { at: column + 1 }),
            Item::MoveBefore => (column >= 1).then(|| TableStructureEdit::MoveColumn {
                from: column,
                to: column - 1,
            }),
            Item::MoveAfter => {
                (column + 1 < target.column_count).then(|| TableStructureEdit::MoveColumn {
                    from: column,
                    to: column + 1,
                })
            }
            Item::Align(requested) => Some(TableStructureEdit::AlignColumn {
                column,
                alignment: if requested == alignment {
                    TableAlignment::Default
                } else {
                    requested
                },
            }),
            Item::Duplicate => Some(TableStructureEdit::DuplicateColumn(column)),
            Item::Clear => Some(TableStructureEdit::ClearColumn(column)),
            Item::Delete => {
                (target.column_count > 1).then_some(TableStructureEdit::DeleteColumn(column))
            }
        },
    }
}

/// Drag payload of a Visual Edit table body-row handle.
#[derive(Debug, Clone, Copy)]
pub(super) struct DraggedTableRow {
    pub(super) target: VisualTableAxisTarget,
}

/// Drag payload of a Visual Edit table column handle.
#[derive(Debug, Clone, Copy)]
pub(super) struct DraggedTableColumn {
    pub(super) target: VisualTableAxisTarget,
}

/// The move a drop performs, or `None` for self-drops, header rows, drags
/// from another table, and mismatched axes.
pub(super) fn visual_table_drop_edit(
    dragged: VisualTableAxisTarget,
    block_id: VisualBlockId,
    drop_axis: VisualTableAxis,
) -> Option<TableStructureEdit> {
    if dragged.block_id != block_id {
        return None;
    }
    match (dragged.axis, drop_axis) {
        (VisualTableAxis::Row(from), VisualTableAxis::Row(to))
            if from >= 1 && to >= 1 && from != to =>
        {
            Some(TableStructureEdit::MoveRow { from, to })
        }
        (VisualTableAxis::Column(from), VisualTableAxis::Column(to)) if from != to => {
            Some(TableStructureEdit::MoveColumn { from, to })
        }
        _ => None,
    }
}

/// Side of the padding-embedded row grip / top-padding column grip.
const VISUAL_TABLE_GRIP_THICKNESS_PX: f32 = 8.;
const VISUAL_TABLE_GRIP_LENGTH_PX: f32 = 18.;
/// Reserved gutter below / right of a Visual Edit table holding the edge add
/// strips. Reserved permanently so hovering never changes layout.
const VISUAL_TABLE_EDGE_GUTTER_PX: f32 = 12.;
const VISUAL_TABLE_EDGE_STRIP_PX: f32 = 10.;

/// Flex recipe matching `.flex_1().min_w_0()` with a content-based grow weight.
/// GPUI's public `flex_grow()` helper only sets `1.0`, so the weight is applied
/// on the style refinement the same way other preview views poke `style.size`.
fn preview_table_cell_flex(weight: f32) -> Div {
    let mut cell = div().min_w_0();
    let style = cell.style();
    style.flex_grow = Some(weight.max(0.0));
    style.flex_shrink = Some(1.0);
    style.flex_basis = Some(gpui::relative(0.).into());
    cell
}

fn preview_table_column_weights(
    rows: &[Vec<RichText>],
    typography: &DocumentTypographyMetrics,
    authored_percents: Option<&[u8]>,
) -> Vec<f32> {
    table_column_flex_weights_with_authored(rows, typography.table_font_size, authored_percents)
}

pub(super) fn visual_table_view(
    app: &MarkionApp,
    block: &VisualBlock,
    block_index: usize,
    rows: &[Vec<RichText>],
    alignments: &[TableAlignment],
    display_scale: f32,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let typography = app.typography_metrics();
    let palette = app.palette();
    let text = app.active_tab().document.text();
    let markdown_start = text
        .get(block.source_range.clone())
        .map(table_column_width_prefix_len)
        .unwrap_or(0);
    let table_offset = block.source_range.start + markdown_start;
    let column_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let overlay = app
        .active_tab()
        .visual_table_column_drag
        .as_ref()
        .filter(|drag| {
            drag.block_id == block.id
                && drag.document_version == app.active_tab().document.version()
        });
    let authored = overlay.map(|drag| drag.live_percents.clone()).or_else(|| {
        text.get(block.source_range.clone()).and_then(|source| {
            table_authored_percents(source, column_count, block.quote_context.is_some())
        })
    });
    let column_weights = preview_table_column_weights(rows, &typography, authored.as_deref());
    let block_id = block.id;
    let document_version = app.active_tab().document.version();
    let cells = match block.editor.as_ref() {
        Some(VisualBlockEditor::Table { cells }) => Some(cells),
        _ => None,
    };
    let row_count = rows.len();
    let structural_controls = cells.is_some() && block.quote_context.is_none();
    let axis_target = |axis| VisualTableAxisTarget::for_block(document_version, block, axis);
    let hovered_cell = app
        .active_tab()
        .hovered_visual_table_cell
        .filter(|(id, _, _)| *id == block_id)
        .map(|(_, row, column)| (row, column));
    let menu_axis = app
        .visual_table_menu
        .as_ref()
        .filter(|menu| menu.target.block_id == block_id)
        .map(|menu| menu.target.axis);
    let table_hovered = app.active_tab().hovered_visual_table_block == Some(block_id);
    let append_row = axis_target(VisualTableAxis::Row(row_count.saturating_sub(1)));
    let append_column = axis_target(VisualTableAxis::Column(column_count.saturating_sub(1)));
    let selected_cells = match app.active_tab().structured_selection.as_ref() {
        Some(markion::selection::SelectionState::Cells(selection))
            if selection.target.block_id == block_id
                && selection.target.document_version == document_version =>
        {
            Some(selection.bounds(row_count, column_count))
        }
        _ => None,
    };

    let grid = div()
        .debug_selector(move || format!("visual-table-chrome-{block_index}"))
        .border_1()
        .border_color(palette.control_border)
        .rounded_md()
        .child(sticky_table_rows(rows.iter().enumerate().map(|(row_index, row)| {
            let background = table_cell_background(palette, row_index == 0);
            let is_last_row = row_index + 1 == rows.len();
            let row_drop = VisualTableAxis::Row(row_index);
            let row_grip = axis_target(row_drop).filter(|_| {
                hovered_cell.is_some_and(|(row, _)| row == row_index) || menu_axis == Some(row_drop)
            });
            div()
                .flex()
                .bg(background)
                .when(!is_last_row, |style| {
                    style.border_b_1().border_color(palette.control_border)
                })
                .when(structural_controls && row_index >= 1, |row| {
                    row.drag_over::<DraggedTableRow>(move |style, dragged, _, _| {
                        if visual_table_drop_edit(dragged.target, block_id, row_drop).is_some() {
                            style.bg(palette.table_drop_target_bg)
                        } else {
                            style
                        }
                    })
                    .on_drop::<DraggedTableRow>(cx.listener(
                        move |app, dragged: &DraggedTableRow, _, cx| {
                            app.drop_visual_table_axis(dragged.target, block_id, row_drop, cx);
                        },
                    ))
                })
                .children(row.iter().enumerate().map(|(cell_index, cell)| {
                    let is_last_cell = cell_index + 1 == row.len();
                    let offset = table_offset;
                    let cell_key =
                        (block.id.as_u64() << 24) | ((row_index as u64) << 12) | cell_index as u64;
                    let column_drop = VisualTableAxis::Column(cell_index);
                    let column_grip = axis_target(column_drop).filter(|_| {
                        row_index == 0
                            && (hovered_cell.is_some_and(|(_, column)| column == cell_index)
                                || menu_axis == Some(column_drop))
                    });
                    let editor_cell = cells.and_then(|cells| {
                        cells
                            .iter()
                            .find(|cell| cell.row == row_index && cell.column == cell_index)
                    });
                    let field = editor_cell.map(|cell| &cell.field);
                    let col_alignment = alignments
                        .get(cell_index)
                        .copied()
                        .unwrap_or(TableAlignment::Default);
                    let cell_div = apply_table_cell_alignment(
                        preview_table_cell_flex(
                            column_weights.get(cell_index).copied().unwrap_or(1.0),
                        )
                        .id(ElementId::from(("visual-table-cell-chrome", cell_key)))
                        .debug_selector(move || {
                            format!("visual-table-cell-{block_index}-{row_index}-{cell_index}")
                        })
                        .relative()
                        .p(gpui::rems(TABLE_CELL_PADDING_REM))
                        .when(row_index == 0, |style| {
                            style.font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(selected_cells.as_ref().is_some_and(|(rows, columns)|
                            rows.contains(&row_index) && columns.contains(&cell_index)),
                            |style| style.bg(palette.table_selected_bg))
                        .when(!is_last_cell, |style| {
                            style.border_r_1().border_color(palette.control_border)
                        })
                        .text_size(px(typography.table_font_size)),
                        col_alignment,
                    );
                    cell_div
                        .cursor(CursorStyle::IBeam)
                        .on_mouse_up(
                            MouseButton::Right,
                            cx.listener(move |app, event: &MouseUpEvent, window, cx| {
                                cx.stop_propagation();
                                window.focus(&app.focus_handle, cx);
                                let tab = app.active_tab();
                                let blocks = tab.document.visual_blocks_shared();
                                let Some(block) = blocks.get(block_index).filter(|block| block.id == block_id) else { return };
                                let target = BlockTarget::from_block(document_version, block);
                                app.open_visual_pointer_context_menu(target, event.position, Some((row_index, cell_index)), cx);
                            }),
                        )
                        .when(field.is_none(), |view| {
                            view.on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |app, _, _, cx| app.move_to(offset, cx)),
                            )
                        })
                        .when_some(field, |view, field| {
                            let insertion = field.source_range.start;
                            view.on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                                    cx.stop_propagation();
                                    window.focus(&app.focus_handle, cx);
                                    if app.structured_pointer_down(block_index, insertion, event, cx) { return; }
                                    app.file_tree_query_focused = false;
                                    app.search_focus = None;
                                    app.search_control_focus = None;
                                    app.input_marked_len = 0;
                                    app.active_tab_mut().clear_preview_selection();
                                    app.active_tab_mut().begin_text_selection(event);
                                    if event.modifiers.shift {
                                        app.select_to(insertion, cx);
                                    } else {
                                        app.move_to(insertion, cx);
                                    }
                                }),
                            )
                        })
                        .when(cells.is_some(), |view| {
                            view.on_mouse_move(cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
                                if event.dragging() && app.active_tab().cell_drag_anchor.as_ref().is_some_and(|selection|
                                    selection.target.block_id == block_id
                                        && selection.target.document_version == app.active_tab().document.version()
                                        && (selection.anchor != (row_index, cell_index)
                                            || matches!(app.active_tab().structured_selection,
                                                Some(markion::selection::SelectionState::Cells(_)))))
                                {
                                    app.select_table_cells(block_index, (row_index, cell_index),
                                        markion::selection::CellSelectionAxis::Rectangle, true, cx);
                                }
                            }))
                            .on_mouse_up(MouseButton::Left, cx.listener(|app, _, _, _| {
                                app.active_tab_mut().cell_drag_anchor = None;
                            }))
                            .on_hover(cx.listener(move |app, hovered: &bool, _, cx| {
                                let key = (block_id, row_index, cell_index);
                                let tab = app.active_tab_mut();
                                if *hovered {
                                    if tab.hovered_visual_table_cell != Some(key) {
                                        tab.hovered_visual_table_cell = Some(key);
                                        cx.notify();
                                    }
                                } else if tab.hovered_visual_table_cell == Some(key) {
                                    tab.hovered_visual_table_cell = None;
                                    cx.notify();
                                }
                            }))
                            .drag_over::<DraggedTableColumn>(move |style, dragged, _, _| {
                                if visual_table_drop_edit(dragged.target, block_id, column_drop)
                                    .is_some()
                                {
                                    style.bg(palette.table_drop_target_bg)
                                } else {
                                    style
                                }
                            })
                            .on_drop::<DraggedTableColumn>(cx.listener(
                                move |app, dragged: &DraggedTableColumn, _, cx| {
                                    app.drop_visual_table_axis(
                                        dragged.target,
                                        block_id,
                                        column_drop,
                                        cx,
                                    );
                                },
                            ))
                        })
                        .child(if let Some(editor_cell) = editor_cell {
                            visual_table_cell_element(
                                app,
                                block_index,
                                editor_cell,
                                cell,
                                col_alignment,
                                ElementId::from(("visual-table-cell", cell_key)),
                                display_scale,
                                cx,
                            )
                        } else if cell
                            .spans
                            .iter()
                            .any(|span| {
                                span.image.is_some()
                                    || span.math.is_some()
                                    || span.footnote.is_some()
                            })
                        {
                            // A cell without a proven field stays read-only,
                            // but keeps the preview grid's mixed layout.
                            rich_text_with_math_element(
                                app,
                                "visual-table-cell-readonly",
                                cell,
                                block_index,
                                PreviewTextRunId::TableCell {
                                    row: row_index,
                                    col: cell_index,
                                },
                                display_scale,
                                typography.table_font_size,
                                typography.text_line_height(typography.table_font_size),
                                col_alignment,
                                None,
                                cx,
                            )
                        } else {
                            rich_text_element(
                                app,
                                ElementId::from(("visual-table-cell-readonly", cell_key)),
                                cell,
                                block_index,
                                PreviewTextRunId::TableCell {
                                    row: row_index,
                                    col: cell_index,
                                },
                                (
                                    typography.table_font_size,
                                    typography.text_line_height(typography.table_font_size),
                                ),
                                cx,
                            )
                        })
                        .when_some(row_grip.filter(|_| cell_index == 0), |cell_view, target| {
                            cell_view.child(visual_table_grip(
                                target,
                                menu_axis == Some(target.axis),
                                format!("visual-table-row-grip-{block_index}-{row_index}"),
                                palette,
                                cx,
                            ))
                        })
                        .when_some(column_grip, |cell_view, target| {
                            cell_view.child(visual_table_grip(
                                target,
                                menu_axis == Some(target.axis),
                                format!("visual-table-column-grip-{block_index}-{cell_index}"),
                                palette,
                                cx,
                            ))
                        })
                        .when(
                            structural_controls && !is_last_cell && column_count >= 2,
                            |cell_view| {
                                let handle = DraggedTableColumnHandle {
                                    block_id,
                                    left_column: cell_index,
                                    document_version,
                                    table_offset: offset,
                                };
                                cell_view.child(
                                    div()
                                        .id(ElementId::from(("visual-table-col-handle", cell_key)))
                                        .debug_selector(move || {
                                            format!(
                                                "visual-table-col-handle-{block_index}-{cell_index}"
                                            )
                                        })
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .right_0()
                                        .w(px(6.))
                                        .cursor(CursorStyle::ResizeColumn)
                                        .block_mouse_except_scroll()
                                        .on_drag(handle, |_, _, _, cx| cx.new(|_| Empty)),
                                )
                            },
                        )
                }))
        })));

    // The gutter below and to the right is always reserved (the right one is
    // pulled back into the pane padding by an equal negative margin), so the
    // edge strips appear inside the table's own hover area without moving
    // anything.
    div()
        .id(ElementId::from(("visual-table", block_id.as_u64())))
        .relative()
        .pb(px(VISUAL_TABLE_EDGE_GUTTER_PX))
        .pr(px(VISUAL_TABLE_EDGE_GUTTER_PX))
        .mr(px(-VISUAL_TABLE_EDGE_GUTTER_PX))
        .on_hover(cx.listener(move |app, hovered: &bool, _, cx| {
            let tab = app.active_tab_mut();
            let mut changed = false;
            if *hovered {
                changed |= tab.hovered_visual_table_block != Some(block_id);
                tab.hovered_visual_table_block = Some(block_id);
            } else {
                if tab.hovered_visual_table_block == Some(block_id) {
                    tab.hovered_visual_table_block = None;
                    changed = true;
                }
                if tab
                    .hovered_visual_table_cell
                    .is_some_and(|(id, _, _)| id == block_id)
                {
                    tab.hovered_visual_table_cell = None;
                    changed = true;
                }
            }
            if changed {
                cx.notify();
            }
        }))
        .on_drag_move::<DraggedTableColumnHandle>(
            cx.listener(MarkionApp::on_visual_table_column_drag_move),
        )
        .child(grid)
        .when(table_hovered, |table| {
            table
                .when_some(append_row, |table, target| {
                    table.child(
                        visual_table_edge_strip(
                            ElementId::from(("visual-table-add-row", block_id.as_u64())),
                            format!("visual-table-add-row-{block_index}"),
                            target,
                            TableStructureEdit::InsertRow {
                                at: target.row_count,
                            },
                            palette,
                            cx,
                        )
                        .left_0()
                        .right(px(VISUAL_TABLE_EDGE_GUTTER_PX))
                        .bottom(px(VISUAL_TABLE_EDGE_GUTTER_PX
                            - VISUAL_TABLE_EDGE_STRIP_PX
                            - 1.))
                        .h(px(VISUAL_TABLE_EDGE_STRIP_PX)),
                    )
                })
                .when_some(append_column, |table, target| {
                    table.child(
                        visual_table_edge_strip(
                            ElementId::from(("visual-table-add-column", block_id.as_u64())),
                            format!("visual-table-add-column-{block_index}"),
                            target,
                            TableStructureEdit::InsertColumn {
                                at: target.column_count,
                            },
                            palette,
                            cx,
                        )
                        .top_0()
                        .bottom(px(VISUAL_TABLE_EDGE_GUTTER_PX))
                        .right(px(VISUAL_TABLE_EDGE_GUTTER_PX
                            - VISUAL_TABLE_EDGE_STRIP_PX
                            - 1.))
                        .w(px(VISUAL_TABLE_EDGE_STRIP_PX)),
                    )
                })
        })
}

/// Row grip (in the first cell's left padding) or column grip (in the header
/// cell's top padding). Click opens the row/column menu; dragging a body-row
/// or column grip reorders it.
fn visual_table_grip(
    target: VisualTableAxisTarget,
    menu_open: bool,
    selector: String,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let is_row = matches!(target.axis, VisualTableAxis::Row(_));
    let (axis_kind, axis_index) = match target.axis {
        VisualTableAxis::Row(row) => (0u64, row as u64),
        VisualTableAxis::Column(column) => (1u64, column as u64),
    };
    let draggable = !matches!(target.axis, VisualTableAxis::Row(0));
    let pill_color = if menu_open {
        palette.control_hover_text
    } else {
        mix_rgba(palette.muted, palette.text, 0.25)
    };
    let grip = div()
        .id(ElementId::from((
            "visual-table-grip",
            (target.block_id.as_u64() << 24) | (axis_kind << 20) | axis_index,
        )))
        .debug_selector(move || selector.clone())
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .rounded_sm()
        .cursor(if draggable {
            CursorStyle::OpenHand
        } else {
            CursorStyle::PointingHand
        })
        .when(menu_open, |style| style.bg(palette.control_hover_bg))
        .hover(move |style| style.bg(palette.control_hover_bg))
        .child(
            div()
                .rounded_full()
                .bg(pill_color)
                .when(is_row, |pill| {
                    pill.w(px(3.)).h(px(VISUAL_TABLE_GRIP_LENGTH_PX))
                })
                .when(!is_row, |pill| {
                    pill.w(px(VISUAL_TABLE_GRIP_LENGTH_PX)).h(px(3.))
                }),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                window.focus(&app.focus_handle, cx);
                app.select_table_axis(target, event.modifiers.shift, cx);
            }),
        )
        .on_click(cx.listener(move |app, event: &ClickEvent, _, cx| {
            cx.stop_propagation();
            app.open_visual_table_menu(target, event.position(), cx);
        }));
    let grip = if is_row {
        grip.left_0()
            .top_0()
            .bottom_0()
            .w(px(VISUAL_TABLE_GRIP_THICKNESS_PX))
    } else {
        grip.top_0()
            .left_0()
            .right(px(6.))
            .h(px(VISUAL_TABLE_GRIP_THICKNESS_PX))
    };
    match (draggable, target.axis) {
        (false, _) => grip,
        (true, VisualTableAxis::Row(_)) => grip
            .drag_threshold(px(VISUAL_BLOCK_GRIP_DRAG_THRESHOLD))
            .on_drag(DraggedTableRow { target }, |_, _, _, cx| cx.new(|_| Empty)),
        (true, VisualTableAxis::Column(_)) => grip
            .drag_threshold(px(VISUAL_BLOCK_GRIP_DRAG_THRESHOLD))
            .on_drag(DraggedTableColumn { target }, |_, _, _, cx| {
                cx.new(|_| Empty)
            }),
    }
}

/// Thin "+" strip below (append row) or right of (append column) a table.
fn visual_table_edge_strip(
    id: ElementId,
    selector: String,
    target: VisualTableAxisTarget,
    edit: TableStructureEdit,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || selector.clone())
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .rounded_sm()
        .bg(palette.control_bg)
        .hover(move |style| {
            style
                .bg(palette.control_hover_bg)
                .text_color(palette.control_hover_text)
        })
        .text_size(px(10.))
        .line_height(px(10.))
        .text_color(palette.control_text)
        .cursor_pointer()
        .child("+")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, _: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                window.focus(&app.focus_handle, cx);
            }),
        )
        .on_click(cx.listener(move |app, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            app.apply_visual_table_structure_edit(target, edit, cx);
        }))
}

fn html_preview_block_view(
    app: &MarkionApp,
    html: &str,
    images: &[HtmlImageDescriptor],
    block_index: usize,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    html_preview_block_view_with_parts(
        app,
        &html_preview_parts(html),
        images,
        block_index,
        document_dir,
        cx,
    )
}

/// True when the flattened parts carry anything a reader can see: an image, a
/// table, non-whitespace text, or an authored `<br>` line break. Bookmark
/// anchors (`<a id="…"></a>`) and empty containers flatten to nothing and
/// render as compact marker rows.
fn html_parts_have_visible_content(parts: &[HtmlPreviewPart]) -> bool {
    parts.iter().any(|part| match part {
        HtmlPreviewPart::Text { text, .. } => text
            .text
            .chars()
            .any(|ch| ch == '\n' || !ch.is_whitespace()),
        HtmlPreviewPart::Image { .. } | HtmlPreviewPart::Table { .. } => true,
    })
}

fn html_preview_block_view_with_parts(
    app: &MarkionApp,
    parts: &[HtmlPreviewPart],
    images: &[HtmlImageDescriptor],
    block_index: usize,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    if parts.is_empty() {
        return div();
    }
    let image_index = std::cell::Cell::new(0usize);
    let mut next_part_index = 0;

    div().mb_3().children(
        parts
            .chunk_by(|_, next| {
                matches!(
                    next,
                    HtmlPreviewPart::Image {
                        continues_image_line: true,
                        ..
                    }
                )
            })
            .map(|group| {
                let part_index = next_part_index;
                next_part_index += group.len();
                (part_index, group)
            })
            .map(|(part_index, group)| match &group[0] {
                HtmlPreviewPart::Text {
                    text,
                    heading_level,
                    list_marker,
                    pre,
                    align,
                    ..
                } => {
                    let font_size = heading_level
                        .map(|level| typography.heading_font_size(u32::from(level)))
                        .unwrap_or(if *pre {
                            typography.code_font_size
                        } else {
                            typography.rendered_font_size
                        });
                    let line_height = if heading_level.is_some() {
                        font_size * 1.25
                    } else if *pre {
                        typography.code_line_height
                    } else {
                        typography.paragraph_line_height
                    };
                    let marker_label = match list_marker {
                        Some(HtmlListMarker::Disc) => Some("•".to_string()),
                        Some(HtmlListMarker::Decimal(index)) => Some(format!("{index}.")),
                        None => None,
                    };
                    let alignment = match (align, list_marker) {
                        (HtmlAlign::Center, None) => TableAlignment::Center,
                        (HtmlAlign::End, None) => TableAlignment::Right,
                        _ => TableAlignment::Default,
                    };
                    let id = ElementId::from((
                        "preview-html-text",
                        ((block_index as u64) << 32) | part_index as u64,
                    ));
                    let run_id = PreviewTextRunId::HtmlText;
                    let metrics = (font_size, line_height);
                    let body = if alignment == TableAlignment::Default {
                        rich_text_element(app, id, text, block_index, run_id, metrics, cx)
                    } else {
                        rich_inline_fragments(app, id, text, block_index, run_id, metrics, cx)
                            .into_aligned_element(line_height, alignment)
                    };
                    let body = div().child(body);
                    let content = if let Some(marker) = marker_label {
                        div()
                            .flex()
                            .gap_2()
                            .items_start()
                            .child(div().flex_none().child(marker))
                            .child(body)
                    } else {
                        body
                    };
                    div()
                        .debug_selector(move || {
                            format!("preview-html-text-{block_index}-{part_index}")
                        })
                        .mb_2()
                        .line_height(px(line_height))
                        .text_size(px(font_size))
                        .when(heading_level.is_some(), |style| {
                            style.font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(*pre, |style| {
                            style.font(code_slot_font(&app.resolved_font_families.code))
                        })
                        .child(content)
                }
                HtmlPreviewPart::Image { align, .. } => {
                    let inline = group.len() > 1;
                    div()
                        .debug_selector(move || {
                            format!("preview-html-image-line-{block_index}-{part_index}")
                        })
                        .w_full()
                        .mb_2()
                        .when(inline, |row| {
                            let row = row.flex().flex_wrap().items_center().gap_1();
                            match align {
                                HtmlAlign::Center => row.justify_center(),
                                HtmlAlign::End => row.justify_end(),
                                HtmlAlign::Start => row,
                            }
                        })
                        .children(group.iter().enumerate().filter_map(|(offset, part)| {
                            let HtmlPreviewPart::Image {
                                url,
                                alt,
                                link,
                                width,
                                height,
                                ..
                            } = part
                            else {
                                return None;
                            };
                            let i = image_index.get();
                            image_index.set(i + 1);
                            let (src, identity) = images
                                .get(i)
                                .map(|image| (image.url.as_ref(), &image.identity))
                                .unwrap_or((url.as_str(), &ImageSourceIdentity::FromUrl));
                            let image = if inline {
                                preview_inline_image_view(
                                    app,
                                    src,
                                    identity,
                                    alt,
                                    document_dir,
                                    *width,
                                    *height,
                                )
                                .max_w_full()
                            } else {
                                preview_image_view_with_alignment(
                                    app,
                                    src,
                                    identity,
                                    document_dir,
                                    *width,
                                    *height,
                                    Some(*align),
                                )
                            };
                            let badge_index = part_index + offset;
                            Some(
                                linked_preview_image(image, link.as_deref(), cx).debug_selector(
                                    move || {
                                        format!("preview-html-image-{block_index}-{badge_index}")
                                    },
                                ),
                            )
                        }))
                }
                HtmlPreviewPart::Table { grid } => div().mb_2().child(html_table_grid_view(
                    app,
                    grid,
                    images,
                    &image_index,
                    block_index,
                    part_index,
                    document_dir,
                    &typography,
                    cx,
                )),
            }),
    )
}

/// Renders a resolved HTML table grid. Uses GPUI's CSS-grid layout so that
/// `colspan` / `rowspan` occupy exclusive start/end lines (`col_start`/`col_end`,
/// `row_start`/`row_end`). GPUI `col_span`/`row_span` must not be used here:
/// they wipe the start line and fall back to auto-placement. Column tracks
/// are weighted by cell content (browser auto-layout approximation) and
/// styling reuses the GFM pipe-table look (borders, header shading, table
/// font size) on cells that have visible content.
fn html_table_grid_view(
    app: &MarkionApp,
    grid: &HtmlTableGrid,
    images: &[HtmlImageDescriptor],
    image_index: &std::cell::Cell<usize>,
    block_index: usize,
    part_index: usize,
    document_dir: Option<&Path>,
    typography: &DocumentTypographyMetrics,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let columns = grid.columns.max(1).min(u16::MAX as usize) as u16;
    let palette = app.palette();
    let border = palette.control_border;
    let font_size = typography.table_font_size;
    let padding = 8.0f32;

    // Walk the grid to assign explicit (column, row) coordinates to each
    // non-spacer cell. The grid model already advanced past rowspan-held
    // columns with spacer slots, so accumulating each row's col offsets while
    // skipping spacers yields the correct CSS-grid column line for every cell.
    let mut cell_views = Vec::new();
    let row_count = grid.rows.len();
    for (row_index, row) in grid.rows.iter().enumerate() {
        // Header emphasis is a per-row decision: an all-empty `<th>` frame
        // (Word-exported cover tables) renders as body cells, while a header
        // row with any visible content keeps every `<th>` emphasized,
        // including an empty matrix corner.
        let row_has_header = html_table_row_has_visible_header(row);
        let mut col: i16 = 1;
        for (cell_index, cell) in row.iter().enumerate() {
            if cell.is_spacer {
                col = col.saturating_add(cell.colspan.max(1) as i16);
                continue;
            }
            let colspan = cell.colspan.max(1).min(u16::MAX as usize) as u16;
            let rowspan = cell.rowspan.max(1).min(u16::MAX as usize) as u16;
            let col_start = col;
            let col_end = html_table_grid_line_end(col_start, colspan);
            let is_header = cell.is_header && row_has_header;
            let row_start = ((row_index + 1).min(i16::MAX as usize)) as i16;
            let row_end = html_table_grid_line_end(row_start, rowspan);
            let paint_empty = cell.image.is_none() && cell.content.text.trim().is_empty();
            // Internal grid lines: right border unless the cell touches the last
            // column, bottom border unless it touches the last row. The outer
            // container border draws the top/left/bottom/right edges.
            let touches_last_col = col_end > columns as i16;
            let touches_last_row = row_end as usize > row_count;
            let mut cell_view = div()
                .col_start(col_start)
                .col_end(col_end)
                .row_start(row_start)
                .row_end(row_end);
            if paint_empty {
                cell_views.push(cell_view);
            } else {
                cell_view = cell_view
                    .min_w_0()
                    .p(px(padding))
                    .text_size(px(font_size))
                    .bg(table_cell_background(palette, is_header))
                    .when(is_header, |style| style.font_weight(FontWeight::SEMIBOLD))
                    .when(!touches_last_col, |style| {
                        style.border_r_1().border_color(border)
                    })
                    .when(!touches_last_row, |style| {
                        style.border_b_1().border_color(border)
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .min_w_0()
                            .children(cell.image.as_ref().map(|image| {
                                let i = image_index.get();
                                image_index.set(i + 1);
                                let (src, identity) = images
                                    .get(i)
                                    .map(|desc| (desc.url.as_ref(), &desc.identity))
                                    .unwrap_or((image.url.as_str(), &ImageSourceIdentity::FromUrl));
                                linked_preview_image(
                                    preview_image_view(
                                        app,
                                        src,
                                        identity,
                                        document_dir,
                                        image.width,
                                        image.height,
                                    ),
                                    image.link.as_deref(),
                                    cx,
                                )
                            }))
                            .when(!cell.content.is_empty(), |style| {
                                style.child(rich_text_element(
                                    app,
                                    ElementId::from((
                                        "preview-html-table-cell",
                                        ((block_index as u64) << 40)
                                            | ((part_index as u64) << 28)
                                            | (((row_index as u64) & 0xff) << 14)
                                            | ((cell_index as u64) & 0x3fff),
                                    )),
                                    &cell.content,
                                    block_index,
                                    PreviewTextRunId::HtmlText,
                                    (
                                        typography.table_font_size,
                                        typography.text_line_height(typography.table_font_size),
                                    ),
                                    cx,
                                ))
                            }),
                    );
                cell_views.push(cell_view);
            }
            col = col.saturating_add(colspan as i16);
        }
    }
    div()
        .debug_selector(move || format!("preview-html-table-{block_index}-{part_index}"))
        .w_full()
        .grid()
        // Content-proportional column tracks approximate browser auto table
        // layout: empty spacer columns collapse to slivers instead of taking
        // an equal fraction of the table width.
        .grid_col_weights(html_table_column_weights(grid))
        .border_1()
        .border_color(border)
        .rounded_md()
        .overflow_hidden()
        .children(cell_views)
}

fn table_cell_background(palette: ThemePalette, header: bool) -> Rgba {
    if header {
        palette.table_header_bg
    } else {
        palette.table_body_bg
    }
}

#[cfg(test)]
pub(super) fn assert_accessible_table_palette(name: &str, palette: ThemePalette, is_dark: bool) {
    let header_bg = table_cell_background(palette, true);
    let body_bg = table_cell_background(palette, false);
    assert_eq!(header_bg, palette.table_header_bg);
    assert_eq!(body_bg, palette.table_body_bg);

    for (surface_name, bg) in [
        ("header", palette.table_header_bg),
        ("body", palette.table_body_bg),
        ("selected", palette.table_selected_bg),
        ("drop_target", palette.table_drop_target_bg),
        ("control", palette.control_bg),
    ] {
        let ratio = contrast_ratio(palette.text, bg);
        assert!(
            ratio >= 4.5,
            "{name} {surface_name} text contrast {ratio:.2} < 4.5"
        );
        if is_dark {
            assert!(
                rgba_luminance(bg) < 0.45,
                "{name} dark theme {surface_name} background luminance {:.3} leaked light",
                rgba_luminance(bg)
            );
        } else {
            assert!(
                rgba_luminance(bg) > 0.45,
                "{name} light theme {surface_name} background luminance {:.3} looks dark",
                rgba_luminance(bg)
            );
        }
    }

    assert!(
        contrast_ratio(palette.control_text, palette.control_bg) >= 4.5,
        "{name} control text contrast < 4.5"
    );
    assert!(
        contrast_ratio(palette.control_hover_text, palette.control_hover_bg) >= 4.5,
        "{name} control hover text contrast < 4.5"
    );
    assert!(
        contrast_ratio(palette.destructive_text, palette.control_bg) >= 4.5,
        "{name} destructive text contrast on menu panel < 4.5"
    );
    assert!(
        contrast_ratio(palette.destructive_text, palette.table_header_bg) >= 4.5,
        "{name} destructive text contrast on header bg < 4.5"
    );
    assert!(
        contrast_ratio(palette.control_border, palette.table_body_bg) >= 1.12,
        "{name} border contrast against body < 1.12"
    );
    assert!(
        contrast_ratio(palette.control_border, palette.table_header_bg) >= 1.12,
        "{name} border contrast against header < 1.12"
    );
    assert!(
        rgb_distance(palette.table_header_bg, palette.table_body_bg) >= 0.025,
        "{name} header and body backgrounds collapsed"
    );
    assert!(
        rgb_distance(palette.table_selected_bg, palette.table_body_bg) >= 0.055,
        "{name} selection background not distinct from body"
    );
    assert!(
        rgb_distance(palette.table_selected_bg, palette.table_header_bg) >= 0.055,
        "{name} selection background not distinct from header"
    );
    assert!(
        rgb_distance(palette.table_drop_target_bg, palette.table_body_bg) >= 0.055,
        "{name} drop target background not distinct from body"
    );
    assert!(
        rgb_distance(palette.table_drop_target_bg, palette.table_selected_bg) >= 0.035,
        "{name} drop target background not distinct from selection"
    );
    assert!(
        rgb_distance(palette.control_hover_bg, palette.control_bg) >= 0.04,
        "{name} control hover background collapsed"
    );
}

#[cfg(test)]
#[test]
fn issue_27_table_text_contrasts_with_both_backgrounds_in_light_and_dark_themes() {
    let themes = markion::builtin_theme_definitions();
    for required in [
        "Ink",
        "GitHub Dark",
        "Solarized Dark",
        "One Dark",
        "Tokyo Night",
        "Paper",
        "One Light",
        "GitHub Light",
        "Solarized Light",
        "Tokyo Night Light",
    ] {
        assert!(
            themes.iter().any(|theme| theme.name == required),
            "missing required built-in theme {required}"
        );
    }

    for theme in &themes {
        let palette = theme_palette_from_definition(theme);
        assert_accessible_table_palette(&theme.name, palette, theme.is_dark);
    }
}

#[cfg(test)]
#[test]
fn issue_27_custom_full_and_sparse_themes_inherit_table_palette() {
    let custom_full_dark = markion::parse_theme_definition(
        r##"
name = "Custom Slate Dark"
is_dark = true
[colors]
app_bg = "#11161f"
panel_bg = "#19202c"
surface_bg = "#1f2736"
text = "#e2e8f0"
muted = "#94a3b8"
border = "#334155"
active_bg = "#26354a"
active_text = "#7dd3fc"
"##,
    )
    .expect("valid full custom dark theme");
    assert_accessible_table_palette(
        &custom_full_dark.name,
        theme_palette_from_definition(&custom_full_dark),
        true,
    );

    let custom_sparse_dark = markion::parse_theme_definition(
        r##"
name = "Custom Sparse Dark"
is_dark = true
[colors]
app_bg = "#0f172a"
text = "#f1f5f9"
"##,
    )
    .expect("valid sparse custom dark theme");
    assert_accessible_table_palette(
        &custom_sparse_dark.name,
        theme_palette_from_definition(&custom_sparse_dark),
        true,
    );

    let custom_light = markion::parse_theme_definition(
        r##"
name = "Custom Cream Light"
is_dark = false
[colors]
app_bg = "#fcfaf5"
panel_bg = "#f2eee4"
surface_bg = "#fffdf8"
text = "#1e293b"
muted = "#64748b"
border = "#d6d0c4"
active_bg = "#e4decb"
active_text = "#1e3a8a"
"##,
    )
    .expect("valid custom light theme");
    assert_accessible_table_palette(
        &custom_light.name,
        theme_palette_from_definition(&custom_light),
        false,
    );
}

/// Small "Copy" button rendered in the header of every code block. Clicking it
/// writes the parsed code payload to the clipboard in one step, preserving
/// intentional whitespace without requiring manual selection.
fn code_copy_button(
    app: &MarkionApp,
    code: String,
    palette: &CodePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    div()
        .flex_none()
        .px_2()
        .py(px(1.5))
        .rounded_sm()
        .bg(palette.copy_bg)
        .text_color(palette.accent)
        .text_size(px(typography.small_font_size))
        .cursor_pointer()
        .child(t(app.language, Msg::ItemCopyCode))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                app.status = t(app.language, Msg::StatusCodeCopied).into();
                cx.notify();
            }),
        )
}

fn code_format_button(
    app: &MarkionApp,
    range: Range<usize>,
    block_id: Option<VisualBlockId>,
    block_index: usize,
    debug_prefix: &'static str,
    palette: &CodePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let typography = app.typography_metrics();
    let id = ElementId::Name(SharedString::from(format!("{debug_prefix}-{block_index}")));
    div()
        .id(id)
        .debug_selector(move || format!("{debug_prefix}-{block_index}"))
        .flex_none()
        .px_2()
        .py(px(1.5))
        .rounded_sm()
        .bg(palette.copy_bg)
        .text_color(palette.accent)
        .text_size(px(typography.small_font_size))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                cx.stop_propagation();
                app.format_code_block_at_range(range.clone(), block_id, false, cx);
            }),
        )
        .child(markion::code_format_t(
            app.language,
            markion::CodeFormatMsg::FormatButton,
        ))
}

const CODE_INSET: f32 = 14.;
// Keep the controls inside the top inset even when a long command fills
// the entire first line in a narrow Split pane.
fn code_top_inset(typography: &DocumentTypographyMetrics) -> f32 {
    typography.small_font_size.ceil().max(11.) + 6.
}

// A positioned child keeps hover changes out of the measured row height.
// Paint it last so controls receive clicks ahead of the selectable payload.
fn fence_controls(palette: &CodePalette, typography: &DocumentTypographyMetrics) -> Div {
    div()
        .absolute()
        .right(px(4.))
        .top_0()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .gap_2()
        .px_1()
        .rounded_md()
        .line_height(px(code_top_inset(typography) - 3.))
        .bg(palette.bg)
}

/// How the rendered block header presents the fence's language token.
enum CodeHeaderLanguage<'a> {
    /// No label at all (Visual Edit fences the pointer is not over and whose
    /// payload does not own the caret).
    Hidden,
    /// Static reading label (Read mode / Split Preview).
    Text,
    /// Editable chip over the first info-string token, shown while the user
    /// can act on it (hovered or caret-owned Visual Edit fence).
    Field(&'a VisualEditorField, usize, VisualBlockId),
}

/// Header for a rendered code/diagram block. Read and Split Preview keep the
/// static label; Visual Edit shows either the editable language chip or no
/// label at all, per [`CodeHeaderLanguage`].
fn code_block_header_with_language(
    app: &MarkionApp,
    language: Option<&str>,
    code: String,
    palette: &CodePalette,
    label: CodeHeaderLanguage<'_>,
    format_target: Option<(Range<usize>, Option<VisualBlockId>, usize, &'static str)>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let mut header = div().flex().gap_2().items_center().justify_between();
    match label {
        CodeHeaderLanguage::Hidden => {}
        CodeHeaderLanguage::Text => {
            header = header.child(
                div()
                    .text_size(px(typography.small_font_size))
                    .text_color(palette.accent)
                    .child(language.unwrap_or_default().to_string()),
            );
        }
        CodeHeaderLanguage::Field(info, block_index, block_id) => {
            header = header.child(code_info_chip(
                app,
                info,
                block_index,
                block_id,
                palette,
                cx,
            ));
        }
    }
    let actions = div()
        .flex_none()
        .ml_auto()
        .flex()
        .items_center()
        .gap_1()
        .when_some(
            format_target,
            |row, (range, block_id, block_index, prefix)| {
                row.child(code_format_button(
                    app,
                    range,
                    block_id,
                    block_index,
                    prefix,
                    palette,
                    cx,
                ))
            },
        )
        .child(code_copy_button(app, code, palette, cx));
    header.child(actions)
}

/// The text and arrow have separate hit targets so an author can still
/// position the caret in the first info token without opening the menu.
fn code_info_chip(
    app: &MarkionApp,
    info: &VisualEditorField,
    block_index: usize,
    block_id: VisualBlockId,
    palette: &CodePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let token = &app.active_tab().document.text()[info.source_range.clone()];
    let empty = token.is_empty();
    let info_start = info.source_range.start;
    let field = div()
        .id(ElementId::from((
            "visual-code-info-chip",
            block_id.as_u64(),
        )))
        .debug_selector(move || format!("visual-code-info-chip-{block_index}"))
        .relative()
        .min_w(px(44.))
        .pl_2()
        .pr_1()
        .cursor(CursorStyle::IBeam)
        .when(empty, |chip| {
            chip.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _, window, cx| {
                    cx.stop_propagation();
                    window.focus(&app.focus_handle, cx);
                    app.file_tree_query_focused = false;
                    app.search_focus = None;
                    app.search_control_focus = None;
                    app.move_to(info_start, cx);
                }),
            )
        });
    let field = if empty {
        field.child(
            div()
                .text_color(palette.gutter)
                .child(app.tr(Msg::CodeLanguage)),
        )
    } else {
        field.child(visual_editor_field_element(
            app,
            block_index,
            info,
            ElementId::from(("visual-code-info", block_id.as_u64())),
            None,
            None,
            cx,
        ))
    };
    let target = code_language::LanguageTarget::new(app, block_id, info);
    let anchor = Rc::new(Cell::new(Bounds::default()));
    let measured = anchor.clone();
    let hover = palette.copy_bg;
    let arrow = div()
        .id(("visual-code-languages", block_id.as_u64()))
        .debug_selector(move || format!("visual-code-languages-{block_index}"))
        .role(gpui::Role::Button)
        .aria_label(app.tr(Msg::CodeLanguage))
        .w(px(18.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(crate::ui::icon::icon(
            crate::ui::icon::Icon::ChevronDown,
            12.,
            palette.accent,
        ))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |app, _, window, cx| {
            cx.stop_propagation();
            app.toggle_language_menu(target.clone(), anchor.get(), window, cx);
        }));
    div()
        .flex()
        .py(px(0.5))
        .rounded_sm()
        .border_1()
        .border_color(palette.accent)
        .text_size(px(typography.small_font_size))
        .on_children_prepainted(move |children, _, _| {
            if let Some(&bounds) = children.last() {
                measured.set(bounds);
            }
        })
        .child(field)
        .child(arrow)
}

fn code_block_view(
    app: &MarkionApp,
    language: &Option<String>,
    code: &str,
    source_range: &Range<usize>,
    block_index: usize,
    show_code_line_numbers: bool,
    code_theme: CodeTheme,
    wrap_long_lines: bool,
    format_target: Option<(Range<usize>, Option<VisualBlockId>, usize, &'static str)>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let palette = code_palette(app, code_theme);
    let highlighted = app.highlighted_code(language.as_deref(), code);
    let group = format!("preview-fence-{block_index}");
    let body = div()
        .relative()
        .group(group.clone())
        .debug_selector(move || format!("preview-code-surface-{block_index}"))
        .mb(px(10.))
        .px(px(CODE_INSET))
        .pt(px(code_top_inset(&typography)))
        .pb(px(11.))
        .rounded_md()
        .bg(palette.bg)
        .text_color(palette.text)
        .font(code_slot_font(&app.resolved_font_families.code))
        .text_size(px(typography.code_font_size))
        .line_height(px(typography.code_line_height));
    let controls = fence_controls(palette, &typography)
        .invisible()
        .group_hover(group, |style| style.visible())
        .child(code_block_header_with_language(
            app,
            language.as_deref(),
            markion::fenced_code_copy_text(app.active_tab().document.text(), source_range.clone())
                .unwrap_or_else(|| code.to_string()),
            palette,
            CodeHeaderLanguage::Text,
            format_target,
            cx,
        ));
    let surface = if show_code_line_numbers {
        let rows = highlighted
            .iter()
            .enumerate()
            .map(|(line_index, line)| {
                let (styled, plain) = code_line_text(line, palette);
                // Wrapping keeps the line flexible so it soft-wraps; with
                // wrapping off the text keeps its intrinsic width so the
                // scroll container can host it without shrinking.
                let line_container = if wrap_long_lines {
                    div().flex_1().min_w_0()
                } else {
                    div().flex_none()
                };
                div()
                    .flex()
                    .items_start()
                    .min_w_full()
                    .child(
                        div()
                            .w(px(36.))
                            .flex_none()
                            .pr_2()
                            .text_color(palette.gutter)
                            .child(format!("{:>3}", line_index + 1)),
                    )
                    .child(line_container.child(selectable_plain_text(
                        app,
                        ElementId::from((
                            "preview-code-line",
                            ((block_index as u64) << 32) | (line_index as u64),
                        )),
                        styled,
                        plain,
                        block_index,
                        PreviewTextRunId::CodeLine(line_index),
                        cx,
                    )))
            })
            .collect::<Vec<_>>();
        if wrap_long_lines {
            body.child(div().children(rows))
        } else {
            // A block child would cap at the container width, so the scroll
            // container is a flex row whose single `flex_none` child sizes to
            // its (nowrap) content — gpui derives the scroll extent from that
            // child's layout bounds.
            body.child(
                div()
                    .id(ElementId::from(("preview-code-scroll", block_index)))
                    .w_full()
                    .flex()
                    .overflow_x_scroll()
                    .child(
                        div()
                            .flex_none()
                            .min_w_full()
                            .whitespace_nowrap()
                            .flex()
                            .flex_col()
                            .children(rows),
                    ),
            )
        }
    } else {
        let styled = code_block_text(code, &highlighted, palette);
        let code_text = div().min_w_full().child(selectable_plain_text(
            app,
            ElementId::from(("preview-code", block_index)),
            styled,
            code.to_owned(),
            block_index,
            PreviewTextRunId::CodeBody,
            cx,
        ));
        if wrap_long_lines {
            body.child(code_text)
        } else {
            // Flex row + `flex_none` content, as in the gutter path above.
            body.child(
                div()
                    .id(ElementId::from(("preview-code-scroll", block_index)))
                    .w_full()
                    .flex()
                    .overflow_x_scroll()
                    .child(code_text.flex_none().whitespace_nowrap()),
            )
        }
    };
    surface.child(controls)
}

fn markdown_image_presentation_view(
    app: &MarkionApp,
    url: &str,
    identity: &ImageSourceIdentity,
    document_dir: Option<&Path>,
    presentation: Option<ImagePresentation>,
    source_offset: usize,
) -> Div {
    let presentation = presentation.unwrap_or_default();
    let image = div()
        .debug_selector(move || format!("preview-markdown-image-content-{source_offset}"))
        .relative()
        .w(gpui::relative(presentation.width_percent as f32 / 100.))
        .max_w_full()
        .child(preview_image_view(
            app,
            url,
            identity,
            document_dir,
            None,
            None,
        ));
    match presentation.alignment {
        ImageAlignment::Left => div()
            .debug_selector(move || format!("preview-markdown-image-row-{source_offset}"))
            .w_full()
            .flex()
            .justify_start()
            .child(image),
        ImageAlignment::Center => div()
            .debug_selector(move || format!("preview-markdown-image-row-{source_offset}"))
            .w_full()
            .flex()
            .justify_center()
            .child(image),
        ImageAlignment::Right => div()
            .debug_selector(move || format!("preview-markdown-image-row-{source_offset}"))
            .w_full()
            .flex()
            .justify_end()
            .child(image),
    }
}

fn table_authored_percents(source: &str, columns: usize, quoted: bool) -> Option<Vec<u8>> {
    if !quoted {
        return authored_table_column_percents(source, columns);
    }
    // The parsed table range can include an absorbed width comment.
    let comment = source.lines().next()?.trim_start_matches([' ', '\t', '>']);
    let percents = markion::parse_table_column_width_comment(comment)?;
    (percents.len() == columns).then_some(percents)
}

fn preview_table_grid(
    app: &MarkionApp,
    rows: &[Vec<RichText>],
    alignments: &[TableAlignment],
    source_range: &Range<usize>,
    block_index: usize,
    quote_child: Option<usize>,
    display_scale: f32,
    document_dir: Option<&Path>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    // Split Preview and Read mode share a read-only grid.
    let typography = app.typography_metrics();
    let column_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let authored = app
        .active_tab()
        .document
        .text()
        .get(source_range.clone())
        .and_then(|source| table_authored_percents(source, column_count, quote_child.is_some()));
    let column_weights = preview_table_column_weights(rows, &typography, authored.as_deref());
    let palette = app.palette();
    div()
        .debug_selector(move || match quote_child {
            Some(child) => format!("preview-quote-table-{block_index}-{child}"),
            None => format!("preview-table-{block_index}"),
        })
        .mb_3()
        .border_1()
        .border_color(palette.control_border)
        .rounded_md()
        .child(sticky_table_rows(rows.iter().enumerate().map(|(row_index, row)| {
            let background = table_cell_background(palette, row_index == 0);
            let is_last_row = row_index + 1 == rows.len();
            div()
                .flex()
                .bg(background)
                .when(!is_last_row, |style| {
                    style.border_b_1().border_color(palette.control_border)
                })
                .children(row.iter().enumerate().map(|(cell_index, cell)| {
                    let is_last_cell = cell_index + 1 == row.len();
                    let run_id = preview_table_run(quote_child, row_index, cell_index);
                    let cell_id = match quote_child {
                        Some(child) => ElementId::from(SharedString::from(format!(
                            "preview-quote-table-cell-{block_index}-{child}-{row_index}-{cell_index}"
                        ))),
                        None => ElementId::from((
                            "preview-table-cell",
                            ((block_index as u64) << 32)
                                | (((row_index as u64) & 0xffff) << 16)
                                | ((cell_index as u64) & 0xffff),
                        )),
                    };
                    let font_size = typography.table_font_size;
                    let line_height = typography.text_line_height(font_size);
                    let col_alignment = alignments
                        .get(cell_index)
                        .copied()
                        .unwrap_or(TableAlignment::Default);
                    // Images, formulas, and footnotes need the mixed layout;
                    // every other cell keeps one shaped text run.
                    let content = if cell.spans.iter().any(|span| {
                        span.image.is_some() || span.math.is_some() || span.footnote.is_some()
                    }) {
                        rich_text_with_math_element(
                            app,
                            "preview-table-cell",
                            cell,
                            block_index,
                            run_id,
                            display_scale,
                            font_size,
                            line_height,
                            col_alignment,
                            document_dir,
                            cx,
                        )
                    } else {
                        rich_text_element(
                            app,
                            cell_id,
                            cell,
                            block_index,
                            run_id,
                            (font_size, line_height),
                            cx,
                        )
                    };
                    apply_table_cell_alignment(
                        preview_table_cell_flex(
                            column_weights.get(cell_index).copied().unwrap_or(1.0),
                        )
                        .p_2()
                        .when(row_index == 0, |style| {
                            style.font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(!is_last_cell, |style| {
                            style.border_r_1().border_color(palette.control_border)
                        })
                        .text_size(px(font_size)),
                        col_alignment,
                    )
                    .debug_selector(move || match quote_child {
                        Some(child) => format!(
                            "preview-quote-table-{block_index}-{child}-cell-{row_index}-{cell_index}"
                        ),
                        None => format!(
                            "preview-table-cell-bounds-{block_index}-{row_index}-{cell_index}"
                        ),
                    })
                    .child(content)
                }))
        })))
}

pub(super) fn preview_block_view(
    app: &MarkionApp,
    block: &PreviewBlock,
    block_index: usize,
    document_dir: Option<&Path>,
    show_code_line_numbers: bool,
    code_theme: CodeTheme,
    code_wrap: bool,
    display_scale: f32,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let typography = app.typography_metrics();
    let view = match block {
        PreviewBlock::Heading { level, text, .. } => {
            let heading_size = typography.heading_font_size((*level).into());
            let size = px(heading_size);
            div()
                .mt_1()
                .mb_1()
                .text_size(size)
                .line_height(px(typography.text_line_height(heading_size)))
                .font_weight(gpui::FontWeight::BOLD)
                .child(rich_text_with_math_element(
                    app,
                    "preview-heading",
                    text,
                    block_index,
                    PreviewTextRunId::Body,
                    display_scale,
                    heading_size,
                    typography.text_line_height(heading_size),
                    TableAlignment::Default,
                    document_dir,
                    cx,
                ))
        }
        PreviewBlock::Paragraph { text, .. } => div()
            .mb(px(typography.paragraph_spacing))
            .line_height(px(typography.paragraph_line_height))
            .text_size(px(typography.rendered_font_size))
            .child(rich_text_with_math_element(
                app,
                "preview-paragraph",
                text,
                block_index,
                PreviewTextRunId::Body,
                display_scale,
                typography.rendered_font_size,
                typography.paragraph_line_height,
                TableAlignment::Default,
                document_dir,
                cx,
            )),
        PreviewBlock::DefinitionTerm { text, .. } => div()
            .debug_selector(move || format!("preview-definition-term-{block_index}"))
            .mb(px(DEFINITION_TERM_GAP))
            .font_weight(FontWeight::BOLD)
            .line_height(px(typography.paragraph_line_height))
            .text_size(px(typography.rendered_font_size))
            .child(rich_text_with_math_element(
                app,
                "preview-definition-term",
                text,
                block_index,
                PreviewTextRunId::Body,
                display_scale,
                typography.rendered_font_size,
                typography.paragraph_line_height,
                TableAlignment::Default,
                document_dir,
                cx,
            )),
        PreviewBlock::DefinitionDetail { text, .. } => div()
            .debug_selector(move || format!("preview-definition-detail-{block_index}"))
            .mb(px(typography.paragraph_spacing))
            .pl(px(DEFINITION_DETAIL_INDENT))
            .line_height(px(typography.paragraph_line_height))
            .text_size(px(typography.rendered_font_size))
            .child(rich_text_with_math_element(
                app,
                "preview-definition-detail",
                text,
                block_index,
                PreviewTextRunId::Body,
                display_scale,
                typography.rendered_font_size,
                typography.paragraph_line_height,
                TableAlignment::Default,
                document_dir,
                cx,
            )),
        PreviewBlock::ListItem {
            level,
            ordered,
            index,
            checked,
            text,
            ..
        } => {
            let marker = match checked {
                Some(true) => "☑".to_string(),
                Some(false) => "☐".to_string(),
                None if *ordered => format!("{}.", index.unwrap_or(1)),
                None => match level {
                    1 => "•".to_string(),
                    2 => "◦".to_string(),
                    _ => "▪".to_string(),
                },
            };
            let marker_color = match checked {
                Some(true) => rgb(0x16a34a),
                Some(false) => rgb(0x64748b),
                None => rgb(0x64748b),
            };
            div()
                .mb_1()
                .ml(px((*level as f32 - 1.).max(0.) * 18.))
                .text_size(px(typography.rendered_font_size))
                .line_height(px(typography.list_line_height))
                .flex()
                .items_start()
                .child(
                    div()
                        .flex_none()
                        .min_w(px(22.))
                        .pr_1()
                        .text_color(marker_color)
                        .child(marker),
                )
                .child(div().flex_1().min_w_0().child(rich_text_with_math_element(
                    app,
                    "preview-list-item",
                    text,
                    block_index,
                    PreviewTextRunId::Body,
                    display_scale,
                    typography.rendered_font_size,
                    typography.list_line_height,
                    TableAlignment::Default,
                    document_dir,
                    cx,
                )))
        }
        PreviewBlock::BlockQuote {
            children,
            alert,
            alert_title,
            source_range,
        } => {
            let mut container = div();
            for (child_index, child) in children.iter().enumerate() {
                match child {
                    PreviewBlock::Table {
                        rows,
                        alignments,
                        source_range,
                        ..
                    } => {
                        container = container.child(preview_table_grid(
                            app,
                            rows,
                            alignments,
                            source_range,
                            block_index,
                            Some(child_index),
                            display_scale,
                            document_dir,
                            cx,
                        ));
                    }
                    PreviewBlock::Paragraph { text, .. } => {
                        if !text.is_empty() || text.spans.iter().any(|span| span.image.is_some()) {
                            container = container.child(rich_text_with_math_element(
                                app,
                                "preview-quote",
                                text,
                                block_index,
                                PreviewTextRunId::QuoteChild(child_index),
                                display_scale,
                                typography.quote_font_size,
                                typography.quote_line_height,
                                TableAlignment::Default,
                                document_dir,
                                cx,
                            ));
                        }
                    }
                    PreviewBlock::Heading { level, text, .. } => {
                        let heading_size = typography.heading_font_size((*level).into());
                        let heading_line_height = typography.text_line_height(heading_size);
                        container = container.child(
                            div()
                                .debug_selector(move || {
                                    format!("preview-quote-heading-{block_index}-{child_index}")
                                })
                                .mt_1()
                                .mb_1()
                                .text_size(px(heading_size))
                                .line_height(px(heading_line_height))
                                .font_weight(FontWeight::BOLD)
                                .child(rich_text_with_math_element(
                                    app,
                                    "preview-quote-heading",
                                    text,
                                    block_index,
                                    PreviewTextRunId::QuoteChild(child_index),
                                    display_scale,
                                    heading_size,
                                    heading_line_height,
                                    TableAlignment::Default,
                                    document_dir,
                                    cx,
                                )),
                        );
                    }
                    PreviewBlock::DefinitionTerm { text, .. } => {
                        container = container.child(
                            div()
                                .debug_selector(move || {
                                    format!("preview-quote-def-term-{block_index}-{child_index}")
                                })
                                .mt_1()
                                .mb(px(DEFINITION_TERM_GAP))
                                .font_weight(FontWeight::BOLD)
                                .child(rich_text_with_math_element(
                                    app,
                                    "preview-quote-def-term",
                                    text,
                                    block_index,
                                    PreviewTextRunId::QuoteChild(child_index),
                                    display_scale,
                                    typography.quote_font_size,
                                    typography.quote_line_height,
                                    TableAlignment::Default,
                                    document_dir,
                                    cx,
                                )),
                        );
                    }
                    PreviewBlock::DefinitionDetail { text, .. } => {
                        container = container.child(
                            div()
                                .debug_selector(move || {
                                    format!("preview-quote-def-detail-{block_index}-{child_index}")
                                })
                                .mb_1()
                                .pl(px(DEFINITION_DETAIL_INDENT))
                                .child(rich_text_with_math_element(
                                    app,
                                    "preview-quote-def-detail",
                                    text,
                                    block_index,
                                    PreviewTextRunId::QuoteChild(child_index),
                                    display_scale,
                                    typography.quote_font_size,
                                    typography.quote_line_height,
                                    TableAlignment::Default,
                                    document_dir,
                                    cx,
                                )),
                        );
                    }
                    PreviewBlock::Image {
                        url,
                        identity,
                        presentation,
                        source_range,
                        ..
                    } => {
                        container =
                            container.child(div().my_2().child(markdown_image_presentation_view(
                                app,
                                url,
                                identity,
                                document_dir,
                                *presentation,
                                source_range.start,
                            )));
                    }
                    PreviewBlock::Rule { .. } => {
                        container = container.child(div().my_2().h(px(1.)).bg(rgb(0xcbd5e1)));
                    }
                    PreviewBlock::Html { html, images, .. } => {
                        container = container.child(html_preview_block_view(
                            app,
                            html,
                            images,
                            block_index,
                            document_dir,
                            cx,
                        ));
                    }
                    PreviewBlock::ListItem {
                        level,
                        ordered,
                        index,
                        checked,
                        text,
                        ..
                    } => {
                        let marker = match checked {
                            Some(true) => "☑".to_string(),
                            Some(false) => "☐".to_string(),
                            None if *ordered => format!("{}.", index.unwrap_or(1)),
                            None => match level {
                                1 => "•".to_string(),
                                2 => "◦".to_string(),
                                _ => "▪".to_string(),
                            },
                        };
                        let marker_color = match checked {
                            Some(true) => rgb(0x16a34a),
                            _ => rgb(0x64748b),
                        };
                        container = container.child(
                            div()
                                .mt_1()
                                .ml(px((*level as f32 - 1.).max(0.) * 18.))
                                .flex()
                                .items_start()
                                .child(
                                    div()
                                        .flex_none()
                                        .min_w(px(22.))
                                        .pr_1()
                                        .text_color(marker_color)
                                        .child(marker),
                                )
                                .child(div().flex_1().min_w_0().child(
                                    rich_text_with_math_element(
                                        app,
                                        "preview-quote-list-item",
                                        text,
                                        block_index,
                                        PreviewTextRunId::QuoteChild(child_index),
                                        display_scale,
                                        typography.quote_font_size,
                                        typography.quote_line_height,
                                        TableAlignment::Default,
                                        document_dir,
                                        cx,
                                    ),
                                )),
                        );
                    }
                    PreviewBlock::CodeBlock {
                        language,
                        code,
                        source_range,
                        ..
                    } => {
                        container = container.child(code_block_view(
                            app,
                            language,
                            code,
                            source_range,
                            block_index,
                            show_code_line_numbers,
                            code_theme,
                            code_wrap,
                            None,
                            cx,
                        ));
                    }
                    PreviewBlock::MathBlock {
                        latex,
                        authored,
                        error,
                        ..
                    } => {
                        let entry = app.math_entry(
                            latex,
                            MathLayoutStyle::Display,
                            typography.display_math_font_size,
                            1.0,
                            display_scale,
                            app.palette().text,
                        );
                        if error.is_none()
                            && let MathCacheEntry::Ready(image) = &entry
                        {
                            container = container.child(
                                div().my_2().w_full().flex().justify_center().child(
                                    preview_math_atom(
                                        app,
                                        image.clone(),
                                        block_index,
                                        PreviewTextRunId::QuoteChild(child_index),
                                        0..authored.len(),
                                        SharedString::from(authored.clone()),
                                        None,
                                        false,
                                        cx,
                                    ),
                                ),
                            );
                        } else {
                            container = container.child(
                                div()
                                    .my_2()
                                    .font(code_slot_font(&app.resolved_font_families.code))
                                    .text_size(px(typography.code_font_size))
                                    .child(authored.clone()),
                            );
                        }
                    }
                    _ => {}
                }
            }
            let quote = div()
                .mb_3()
                .text_color(app.palette().text)
                .text_size(px(typography.quote_font_size))
                .line_height(px(typography.quote_line_height));
            match alert {
                None => quote
                    .pl_3()
                    .border_l_2()
                    .border_color(quote_rule(app.palette()))
                    .child(container),
                Some(kind) => {
                    let kind = *kind;
                    let fold_key = source_range.start;
                    let folded = app.active_tab().folded_preview_alerts.contains(&fold_key);
                    quote
                        .debug_selector(move || format!("preview-callout-{block_index}"))
                        .pl_3()
                        .pr_2()
                        .py_2()
                        .border_l_2()
                        .border_color(callout_accent_color(kind))
                        .rounded_r_md()
                        .bg(callout_background(kind))
                        .child(
                            callout_title_row(
                                kind,
                                alert_title.as_deref(),
                                typography.quote_font_size,
                            )
                            .id(ElementId::from(("preview-callout-title", block_index)))
                            .debug_selector(move || format!("preview-callout-title-{block_index}"))
                            .cursor(CursorStyle::PointingHand)
                            .child(crate::ui::icon::icon(
                                if folded {
                                    crate::ui::icon::Icon::ChevronRight
                                } else {
                                    crate::ui::icon::Icon::ChevronDown
                                },
                                12.,
                                callout_accent_color(kind),
                            ))
                            .on_click(cx.listener(
                                move |app, _: &ClickEvent, _, cx| {
                                    let tab = app.active_tab_mut();
                                    if !tab.folded_preview_alerts.remove(&fold_key) {
                                        tab.folded_preview_alerts.insert(fold_key);
                                    }
                                    // The virtual list caches measured rows;
                                    // re-measure just this callout's row.
                                    if block_index < tab.preview_list.item_count() {
                                        tab.preview_list.splice(block_index..block_index + 1, 1);
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .when(!folded, |card| {
                            card.child(
                                container
                                    .debug_selector(move || {
                                        format!("preview-callout-body-{block_index}")
                                    })
                                    .mt_1(),
                            )
                        })
                }
            }
        }
        PreviewBlock::CodeBlock {
            language,
            code,
            source_range,
            fenced,
            ..
        } => {
            let split_format_target =
                (*fenced && matches!(app.rendered_view_mode(), ViewMode::Split)).then(|| {
                    (
                        source_range.clone(),
                        None,
                        block_index,
                        "preview-code-format",
                    )
                });
            let (entry, marker) = app.diagram_presentation(language.as_deref(), code).unzip();
            let block = match entry {
                Some((key, DiagramCacheEntry::Ready(image, size))) => div()
                    .mb_3()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0xcbd5e1))
                    .bg(rgb(0xffffff))
                    .child(diagram_inline_view(key, image, size, block_index, app, cx)),
                Some((_, DiagramCacheEntry::Pending)) => div()
                    .mb_3()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0xbfdbfe))
                    .bg(rgb(0xeff6ff))
                    .child(
                        div()
                            .mb_2()
                            .text_color(rgb(0x1d4ed8))
                            .child(t(app.language, Msg::DiagramLoading)),
                    )
                    .child(code_block_view(
                        app,
                        language,
                        code,
                        source_range,
                        block_index,
                        show_code_line_numbers,
                        code_theme,
                        code_wrap,
                        None,
                        cx,
                    )),
                Some((
                    _,
                    entry @ (DiagramCacheEntry::Error(_) | DiagramCacheEntry::NeedsSpace(_)),
                )) => div()
                    .mb_3()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0xfca5a5))
                    .bg(rgb(0xfef2f2))
                    .child(
                        div()
                            .mb_2()
                            .text_color(rgb(0xb91c1c))
                            .child(app.diagram_error_message(&entry)),
                    )
                    .child(code_block_view(
                        app,
                        language,
                        code,
                        source_range,
                        block_index,
                        show_code_line_numbers,
                        code_theme,
                        code_wrap,
                        None,
                        cx,
                    )),
                None => code_block_view(
                    app,
                    language,
                    code,
                    source_range,
                    block_index,
                    show_code_line_numbers,
                    code_theme,
                    code_wrap,
                    split_format_target,
                    cx,
                ),
            };
            block.when_some(marker, |block, marker| block.relative().child(marker))
        }
        PreviewBlock::MathBlock {
            latex,
            authored,
            error,
            ..
        } => {
            let entry = app.math_entry(
                latex,
                MathLayoutStyle::Display,
                typography.display_math_font_size,
                1.0,
                display_scale,
                app.palette().text,
            );
            if error.is_none()
                && let MathCacheEntry::Ready(image) = &entry
            {
                let image = image.clone();
                let width = image.size.width;
                div().child(
                    div()
                        .id(ElementId::from(("preview-math-scroll", block_index)))
                        .mb_3()
                        .w_full()
                        .overflow_x_scroll()
                        .child(
                            div()
                                .w_full()
                                .min_w(width)
                                .py_2()
                                .flex()
                                .justify_center()
                                .child(preview_math_atom(
                                    app,
                                    image,
                                    block_index,
                                    PreviewTextRunId::MathLatex,
                                    0..authored.len(),
                                    SharedString::from(authored.clone()),
                                    None,
                                    false,
                                    cx,
                                )),
                        ),
                )
            } else {
                let (label, detail) = match entry {
                    MathCacheEntry::Pending if error.is_none() => {
                        (t(app.language, Msg::MathRendering), None)
                    }
                    MathCacheEntry::Error(renderer_error) => (
                        app.math_error_message(&renderer_error),
                        Some(renderer_error.to_string()),
                    ),
                    _ => (t(app.language, Msg::MathInvalid), error.clone()),
                };
                div().child(
                    div()
                        .id(ElementId::from(("preview-math-fallback", block_index)))
                        .mb_3()
                        .p_3()
                        .max_h(px(240.))
                        .overflow_y_scroll()
                        .rounded_md()
                        .border_1()
                        .border_color(if error.is_some() {
                            rgb(0xfca5a5)
                        } else {
                            rgb(0xcbd5e1)
                        })
                        .bg(if error.is_some() {
                            rgb(0xfef2f2)
                        } else {
                            rgb(0xf8fafc)
                        })
                        .child(div().mb_2().text_size(px(12.)).child(label))
                        .when_some(detail, |panel, detail| {
                            panel.child(
                                div()
                                    .mb_2()
                                    .text_size(px(11.))
                                    .text_color(rgb(0xb91c1c))
                                    .child(detail),
                            )
                        })
                        .child(selectable_plain_text(
                            app,
                            ElementId::from(("preview-math-source", block_index)),
                            StyledText::new(SharedString::from(authored.clone())),
                            authored.clone(),
                            block_index,
                            PreviewTextRunId::MathLatex,
                            cx,
                        )),
                )
            }
        }
        PreviewBlock::Html { html, images, .. } => {
            html_preview_block_view(app, html, images, block_index, document_dir, cx)
        }
        PreviewBlock::Image {
            url,
            identity,
            presentation,
            source_range,
            ..
        } => div().mb_3().child(markdown_image_presentation_view(
            app,
            url,
            identity,
            document_dir,
            *presentation,
            source_range.start,
        )),
        PreviewBlock::Rule { .. } => div().w_full().h(px(25.)).flex().items_center().child(
            div()
                .debug_selector(move || format!("preview-thematic-break-{block_index}"))
                .w_full()
                .h(px(1.))
                .bg(rgb(0xcbd5e1)),
        ),
        PreviewBlock::TableOfContents { .. } => document_toc_view(app, "preview-toc", cx),
        PreviewBlock::FootnoteDefinition { label, text, .. } => div()
            .mb(px(typography.paragraph_spacing))
            .mt_2()
            .pt_2()
            .border_t_1()
            .border_color(rgb(0xe2e8f0))
            .flex()
            .items_start()
            .gap_2()
            .text_size(px(typography.rendered_font_size))
            .line_height(px(typography.paragraph_line_height))
            .child(
                div()
                    .flex_none()
                    .text_size(px(typography.rendered_font_size * 0.75))
                    .text_color(rgb(0x64748b))
                    .child(format!("[{label}]")),
            )
            .child(div().flex_1().min_w_0().child(rich_text_with_math_element(
                app,
                "preview-footnote",
                text,
                block_index,
                PreviewTextRunId::Body,
                display_scale,
                typography.rendered_font_size,
                typography.paragraph_line_height,
                TableAlignment::Default,
                document_dir,
                cx,
            ))),
        PreviewBlock::Table {
            rows,
            alignments,
            source_range,
            ..
        } => preview_table_grid(
            app,
            rows,
            alignments,
            source_range,
            block_index,
            None,
            display_scale,
            document_dir,
            cx,
        ),
    };
    // A block nested inside list item(s) inlines under its owning item's
    // content column instead of escaping the list at document indent.
    let list_depth = block.list_depth();
    if list_depth > 0 {
        view.ml(px(nested_list_block_indent_px(list_depth)))
    } else {
        view
    }
}

/// Left inset that aligns a list-nested block row with the content column of
/// its owning item: the list indent steps plus the marker column that list
/// rows reserve before their content.
pub(super) fn nested_list_block_indent_px(depth: usize) -> f32 {
    depth.saturating_sub(1).max(0) as f32 * 18. + 22.
}

/// Wraps a Visual Edit row whose block nests inside list item(s), shifting it
/// to the owning item's content column. The wrapper div carries the margin so
/// `w_full` rows (block chrome, source islands) narrow instead of overflowing.
fn indent_list_nested_row(block: &VisualBlock, row: Div) -> Div {
    if block.list_depth > 0 {
        div()
            .ml(px(nested_list_block_indent_px(block.list_depth)))
            .child(row)
    } else {
        row
    }
}

fn context_table_item_id(row: bool, item: VisualTableMenuItem) -> &'static str {
    use VisualTableMenuItem as Item;
    match (row, item) {
        (true, Item::InsertBefore) => "visual-context-row-insert-before",
        (true, Item::InsertAfter) => "visual-context-row-insert-after",
        (true, Item::MoveBefore) => "visual-context-row-move-before",
        (true, Item::MoveAfter) => "visual-context-row-move-after",
        (true, Item::Duplicate) => "visual-context-row-duplicate",
        (true, Item::Clear) => "visual-context-row-clear",
        (true, Item::Delete) => "visual-context-row-delete",
        (false, Item::InsertBefore) => "visual-context-column-insert-before",
        (false, Item::InsertAfter) => "visual-context-column-insert-after",
        (false, Item::MoveBefore) => "visual-context-column-move-before",
        (false, Item::MoveAfter) => "visual-context-column-move-after",
        (false, Item::Duplicate) => "visual-context-column-duplicate",
        (false, Item::Clear) => "visual-context-column-clear",
        (false, Item::Delete) => "visual-context-column-delete",
        (_, Item::Align(TableAlignment::Center)) => "visual-context-column-align-center",
        (_, Item::Align(TableAlignment::Right)) => "visual-context-column-align-right",
        (_, Item::Align(_)) => "visual-context-column-align-left",
    }
}

fn visual_table_menu_item_label(
    language: Language,
    axis: VisualTableAxis,
    item: VisualTableMenuItem,
) -> &'static str {
    use VisualTableMenuItem as Item;
    let is_row = matches!(axis, VisualTableAxis::Row(_));
    let message = match item {
        Item::InsertBefore if is_row => TableMsg::InsertAbove,
        Item::InsertBefore => TableMsg::InsertLeft,
        Item::InsertAfter if is_row => TableMsg::InsertBelow,
        Item::InsertAfter => TableMsg::InsertRight,
        Item::MoveBefore if is_row => TableMsg::MoveUp,
        Item::MoveBefore => TableMsg::MoveLeft,
        Item::MoveAfter if is_row => TableMsg::MoveDown,
        Item::MoveAfter => TableMsg::MoveRight,
        Item::Align(TableAlignment::Center) => TableMsg::AlignCenter,
        Item::Align(TableAlignment::Right) => TableMsg::AlignRight,
        Item::Align(_) => TableMsg::AlignLeft,
        Item::Duplicate => TableMsg::Duplicate,
        Item::Clear => TableMsg::ClearContents,
        Item::Delete if is_row => TableMsg::DeleteRow,
        Item::Delete => TableMsg::DeleteColumn,
    };
    table_t(language, message)
}

fn visual_table_menu_item_selector(item: VisualTableMenuItem) -> &'static str {
    match item {
        VisualTableMenuItem::InsertBefore => "visual-table-menu-insert-before",
        VisualTableMenuItem::InsertAfter => "visual-table-menu-insert-after",
        VisualTableMenuItem::MoveBefore => "visual-table-menu-move-before",
        VisualTableMenuItem::MoveAfter => "visual-table-menu-move-after",
        VisualTableMenuItem::Align(TableAlignment::Center) => "visual-table-menu-align-center",
        VisualTableMenuItem::Align(TableAlignment::Right) => "visual-table-menu-align-right",
        VisualTableMenuItem::Align(_) => "visual-table-menu-align-left",
        VisualTableMenuItem::Duplicate => "visual-table-menu-duplicate",
        VisualTableMenuItem::Clear => "visual-table-menu-clear",
        VisualTableMenuItem::Delete => "visual-table-menu-delete",
    }
}

fn visual_table_menu_item_is_followed_by_separator(item: VisualTableMenuItem) -> bool {
    matches!(
        item,
        VisualTableMenuItem::InsertAfter
            | VisualTableMenuItem::MoveAfter
            | VisualTableMenuItem::Align(TableAlignment::Right)
            | VisualTableMenuItem::Clear
    )
}

/// Row/column menu opened from a Visual Edit table grip.
pub(super) fn visual_table_menu_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let menu = app
        .visual_table_menu
        .expect("table menu overlay is rendered only while its state is present");
    let palette = app.palette();
    let language = app.language;
    let target = menu.target;
    let mut panel = div()
        .id("visual-table-menu")
        .debug_selector(|| "visual-table-menu".to_string())
        .w(px(190.))
        .occlude()
        .p(px(4.))
        .bg(palette.control_bg)
        .border_1()
        .border_color(palette.control_border)
        .rounded_lg()
        .shadow_lg()
        .flex()
        .flex_col()
        .on_mouse_down_out(cx.listener(|app, _: &MouseDownEvent, _, cx| {
            if app.visual_table_menu.take().is_some() {
                cx.notify();
            }
        }));
    for (index, item) in visual_table_menu_items(target.axis)
        .iter()
        .copied()
        .enumerate()
    {
        let enabled = visual_table_menu_item_edit(target, item, menu.alignment).is_some();
        let current =
            matches!(item, VisualTableMenuItem::Align(alignment) if alignment == menu.alignment);
        let destructive = matches!(item, VisualTableMenuItem::Delete);
        let selector = visual_table_menu_item_selector(item);
        panel = panel.child(
            div()
                .id(ElementId::from(("visual-table-menu-item", index)))
                .debug_selector(move || {
                    if enabled {
                        selector.to_string()
                    } else {
                        format!("{selector}-disabled")
                    }
                })
                .h(px(26.))
                .px_2()
                .rounded_sm()
                .text_size(px(12.))
                .text_color(if destructive && enabled {
                    palette.destructive_text
                } else {
                    palette.text
                })
                .opacity(if enabled { 1. } else { 0.42 })
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .min_w_0()
                        .when(current, |label| label.font_weight(FontWeight::SEMIBOLD))
                        .child(visual_table_menu_item_label(language, target.axis, item)),
                )
                .child(
                    div()
                        .ml_2()
                        .flex_none()
                        .text_color(palette.muted)
                        .child(if current { "✓" } else { "" }),
                )
                .when(enabled, |row| {
                    let hover_text = if destructive {
                        palette.destructive_text
                    } else {
                        palette.control_hover_text
                    };
                    row.cursor_pointer()
                        .hover(move |style| {
                            style.bg(palette.control_hover_bg).text_color(hover_text)
                        })
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                                cx.stop_propagation();
                                app.apply_visual_table_menu_item(item, cx);
                            }),
                        )
                }),
        );
        if visual_table_menu_item_is_followed_by_separator(item) {
            panel = panel.child(block_menu_separator(palette));
        }
    }
    anchored()
        .position(menu.anchor)
        .offset(point(px(4.), px(4.)))
        .child(panel)
}
pub(super) fn is_remote_resource(url: &str) -> bool {
    url.contains("://") || url.starts_with("data:")
}

/// Returns the request URL for a remote image without its client-side fragment.
/// HTTP request targets cannot contain URI fragments; GPUI otherwise treats such
/// sources as embedded assets rather than loading them over the network.
pub(super) fn remote_image_request_url(url: &str) -> &str {
    if is_http_resource(url) {
        url.split_once('#')
            .map_or(url, |(request_url, _fragment)| request_url)
    } else {
        url
    }
}

fn is_http_resource(url: &str) -> bool {
    url.get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
        || url
            .get(..8)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"))
}

/// Full color set for rendered fenced code blocks: block chrome plus one
/// color per syntax token class. The Dark values are the historical look,
/// copied verbatim; the Light token colors mirror the PDF-export light
/// palette so a light code block matches its printed form.
pub(super) struct CodePalette {
    pub(super) bg: Rgba,
    pub(super) text: Rgba,
    pub(super) gutter: Rgba,
    /// Language label and copy-button accent.
    pub(super) accent: Rgba,
    pub(super) copy_bg: Rgba,
    plain: Rgba,
    keyword: Rgba,
    string: Rgba,
    number: Rgba,
    comment: Rgba,
    r#type: Rgba,
}

pub(super) const CODE_PALETTE_DARK: CodePalette = CodePalette {
    bg: Rgba {
        r: 0.058823529,
        g: 0.090196078,
        b: 0.16470588,
        a: 1.0,
    },
    text: Rgba {
        r: 0.88627451,
        g: 0.90980392,
        b: 0.94117647,
        a: 1.0,
    },
    gutter: Rgba {
        r: 0.39215686,
        g: 0.45490196,
        b: 0.54509804,
        a: 1.0,
    },
    accent: Rgba {
        r: 0.57647059,
        g: 0.77254902,
        b: 0.99215686,
        a: 1.0,
    },
    copy_bg: Rgba {
        r: 0.11764706,
        g: 0.16078431,
        b: 0.23137255,
        a: 1.0,
    },
    plain: Rgba {
        r: 0.88627451,
        g: 0.90980392,
        b: 0.94117647,
        a: 1.0,
    },
    keyword: Rgba {
        r: 0.75294118,
        g: 0.51764706,
        b: 0.98823529,
        a: 1.0,
    },
    string: Rgba {
        r: 0.5254902,
        g: 0.9372549,
        b: 0.6745098,
        a: 1.0,
    },
    number: Rgba {
        r: 0.98431373,
        g: 0.74901961,
        b: 0.14117647,
        a: 1.0,
    },
    comment: Rgba {
        r: 0.58039216,
        g: 0.63921569,
        b: 0.72156863,
        a: 1.0,
    },
    r#type: Rgba {
        r: 0.40392157,
        g: 0.90980392,
        b: 0.97647059,
        a: 1.0,
    },
};

pub(super) const CODE_PALETTE_LIGHT: CodePalette = CodePalette {
    bg: Rgba {
        r: 0.96470588,
        g: 0.97254902,
        b: 0.98039216,
        a: 1.0,
    },
    text: Rgba {
        r: 0.14117647,
        g: 0.16078431,
        b: 0.18431373,
        a: 1.0,
    },
    gutter: Rgba {
        r: 0.54901961,
        g: 0.58431373,
        b: 0.62352941,
        a: 1.0,
    },
    accent: Rgba {
        r: 0.035294118,
        g: 0.41176471,
        b: 0.85490196,
        a: 1.0,
    },
    copy_bg: Rgba {
        r: 0.91764706,
        g: 0.93333333,
        b: 0.94901961,
        a: 1.0,
    },
    plain: Rgba {
        r: 0.14117647,
        g: 0.16078431,
        b: 0.18431373,
        a: 1.0,
    },
    keyword: Rgba {
        r: 0.81176471,
        g: 0.13333333,
        b: 0.18039216,
        a: 1.0,
    },
    string: Rgba {
        r: 0.058823529,
        g: 0.4627451,
        b: 0.16862745,
        a: 1.0,
    },
    number: Rgba {
        r: 0.035294118,
        g: 0.33333333,
        b: 0.64705882,
        a: 1.0,
    },
    comment: Rgba {
        r: 0.43137255,
        g: 0.46666667,
        b: 0.50196078,
        a: 1.0,
    },
    r#type: Rgba {
        r: 0.0,
        g: 0.43921569,
        b: 0.56470588,
        a: 1.0,
    },
};

fn code_palette(app: &MarkionApp, theme: CodeTheme) -> &'static CodePalette {
    match theme {
        CodeTheme::Follow => app_theme_code_palette(&app.active_theme_definition()),
        CodeTheme::Dark => &CODE_PALETTE_DARK,
        CodeTheme::Light => &CODE_PALETTE_LIGHT,
    }
}

/// The code palette matching the active app theme's lightness. Preview code
/// blocks draw the palette's own panel background behind the tokens, so the
/// `code_theme` preference works there; the data-document source surface
/// instead paints token colors directly on the editor background, so its
/// palette must follow the app theme — a dark palette's light-green strings
/// are unreadable on a light editor background (and vice versa).
pub(super) fn app_theme_code_palette(theme: &ThemeDefinition) -> &'static CodePalette {
    if theme.is_dark {
        &CODE_PALETTE_DARK
    } else {
        &CODE_PALETTE_LIGHT
    }
}

impl CodePalette {
    pub(super) fn token_color(&self, kind: HighlightKind) -> Rgba {
        match kind {
            HighlightKind::Plain => self.plain,
            HighlightKind::Keyword => self.keyword,
            HighlightKind::String => self.string,
            HighlightKind::Command | HighlightKind::Number => self.number,
            HighlightKind::Comment => self.comment,
            HighlightKind::Type => self.r#type,
        }
    }
}

pub(super) fn utf16_offset_to_byte_offset(text: &str, offset: usize) -> Option<usize> {
    let mut utf16_count = 0;

    for (byte_offset, ch) in text.char_indices() {
        if utf16_count == offset {
            return Some(byte_offset);
        }
        utf16_count += ch.len_utf16();
        if utf16_count > offset {
            return None;
        }
    }

    (utf16_count == offset).then_some(text.len())
}

pub(super) fn byte_offset_to_utf16_offset(text: &str, offset: usize) -> usize {
    let offset = clamp_to_text_boundary(text, offset);
    let mut utf16_offset = 0;
    let mut byte_count = 0;

    for ch in text.chars() {
        if byte_count >= offset {
            break;
        }
        byte_count += ch.len_utf8();
        utf16_offset += ch.len_utf16();
    }

    utf16_offset
}

pub(super) fn clamp_to_text_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Caret target for entering a callout title row (keyboard fallback and
/// label click): just inside the marker line's end, so the row unambiguously
/// owns the caret. A plain `line_end - 1` sits mid-character when the line
/// ends with multibyte text (e.g. a CJK title), so back off to the nearest
/// char boundary. Returns `None` when the marker line is empty.
pub(super) fn callout_body_caret_target(
    text: &str,
    blocks: &[VisualBlock],
    title_index: usize,
) -> Option<usize> {
    let group = &blocks
        .get(title_index)?
        .quote_context
        .as_ref()?
        .group_source_range;
    blocks
        .iter()
        .skip(title_index + 1)
        .take_while(|block| {
            block
                .quote_context
                .as_ref()
                .is_some_and(|quote| &quote.group_source_range == group)
        })
        .find_map(|block| {
            if matches!(block.kind, VisualBlockKind::Whitespace) {
                Some(whitespace_navigation_offset(
                    block.source_range.clone(),
                    text,
                    true,
                ))
            } else {
                block
                    .editable_runs
                    .iter()
                    .find(|run| {
                        !run.conservative_fallback && run.math.is_none() && run.html_image.is_none()
                    })
                    .map(|run| run.content_range.start)
            }
        })
}

pub(super) fn callout_marker_line_caret_target(text: &str, range: &Range<usize>) -> Option<usize> {
    let line_end = text[range.clone()]
        .find('\n')
        .map_or(range.end, |relative| range.start + relative);
    (line_end > range.start).then(|| clamp_to_text_boundary(text, line_end - 1))
}
