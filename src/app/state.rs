use super::application::AutosaveGate;
use super::*;

const BOUNDARY_SCAN_WINDOW: usize = 1024;
pub(super) const SEMANTIC_UNDO_TIMEOUT: Duration = Duration::from_millis(900);

/// Stable, session-local identity for one outline heading. Source offsets are
/// deliberately excluded: inserting body text before a heading must not unfold
/// it. The full ancestor path and duplicate ordinal distinguish equal titles.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct OutlineNodeKey(Vec<OutlineNodeSegment>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct OutlineNodeSegment {
    level: u8,
    title: String,
    same_named_sibling_ordinal: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OutlineProjectedRow {
    pub(super) outline_index: usize,
    pub(super) key: OutlineNodeKey,
    pub(super) has_children: bool,
    pub(super) collapsed: bool,
    pub(super) active: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct OutlineProjection {
    pub(super) rows: Vec<OutlineProjectedRow>,
}

struct OutlineKeyFrame {
    level: u8,
    key: OutlineNodeKey,
    child_counts: HashMap<(u8, String), usize>,
}

/// Derive semantic node keys from the cached flat outline in one forward scan.
/// A heading's parent is the nearest preceding heading at a shallower level;
/// skipped levels therefore need no synthetic nodes.
pub(super) fn outline_node_keys(headings: &[markion::Heading]) -> Vec<OutlineNodeKey> {
    let mut keys = Vec::with_capacity(headings.len());
    let mut stack: Vec<OutlineKeyFrame> = Vec::new();
    let mut root_counts: HashMap<(u8, String), usize> = HashMap::new();

    for heading in headings {
        while stack
            .last()
            .is_some_and(|ancestor| ancestor.level >= heading.level)
        {
            stack.pop();
        }

        let count_key = (heading.level, heading.title.clone());
        let ordinal = if let Some(parent) = stack.last_mut() {
            let next = parent.child_counts.entry(count_key).or_default();
            let ordinal = *next;
            *next += 1;
            ordinal
        } else {
            let next = root_counts.entry(count_key).or_default();
            let ordinal = *next;
            *next += 1;
            ordinal
        };

        let mut path = stack
            .last()
            .map(|parent| parent.key.0.clone())
            .unwrap_or_default();
        path.push(OutlineNodeSegment {
            level: heading.level,
            title: heading.title.clone(),
            same_named_sibling_ordinal: ordinal,
        });
        let key = OutlineNodeKey(path);
        keys.push(key.clone());
        stack.push(OutlineKeyFrame {
            level: heading.level,
            key,
            child_counts: HashMap::new(),
        });
    }

    keys
}

struct OutlineVisibilityFrame {
    level: u8,
    /// First collapsed ancestor. Because every later ancestor is hidden under
    /// it, this is also the nearest collapsed ancestor that is actually visible.
    hidden_by: Option<usize>,
}

fn project_outline_rows_with_keys(
    headings: &[markion::Heading],
    keys: &[OutlineNodeKey],
    collapsed: &HashSet<OutlineNodeKey>,
    current: Option<usize>,
) -> OutlineProjection {
    debug_assert_eq!(headings.len(), keys.len());
    let mut rows = Vec::with_capacity(headings.len());
    let mut ancestors: Vec<OutlineVisibilityFrame> = Vec::new();
    let mut active_representative = None;

    for (index, (heading, key)) in headings.iter().zip(keys).enumerate() {
        while ancestors
            .last()
            .is_some_and(|ancestor| ancestor.level >= heading.level)
        {
            ancestors.pop();
        }

        let hidden_by = ancestors.last().and_then(|ancestor| ancestor.hidden_by);
        let has_children = headings
            .get(index + 1)
            .is_some_and(|next| next.level > heading.level);
        let is_collapsed = has_children && collapsed.contains(key);

        if current == Some(index) {
            active_representative = Some(hidden_by.unwrap_or(index));
        }
        if hidden_by.is_none() {
            rows.push(OutlineProjectedRow {
                outline_index: index,
                key: key.clone(),
                has_children,
                collapsed: is_collapsed,
                active: false,
            });
        }

        ancestors.push(OutlineVisibilityFrame {
            level: heading.level,
            hidden_by: hidden_by.or_else(|| is_collapsed.then_some(index)),
        });
    }

    if let Some(active_index) = active_representative {
        if let Some(row) = rows
            .iter_mut()
            .find(|row| row.outline_index == active_index)
        {
            row.active = true;
        }
    }

    OutlineProjection { rows }
}

#[cfg(test)]
pub(super) fn project_outline_rows(
    headings: &[markion::Heading],
    collapsed: &HashSet<OutlineNodeKey>,
    current: Option<usize>,
) -> OutlineProjection {
    let keys = outline_node_keys(headings);
    project_outline_rows_with_keys(headings, &keys, collapsed, current)
}

fn outline_key_is_unambiguous(key: &OutlineNodeKey, keys: &[OutlineNodeKey]) -> bool {
    key.0.iter().enumerate().all(|(depth, segment)| {
        keys.iter()
            .filter(|candidate| {
                candidate.0.len() == depth + 1
                    && candidate.0[..depth] == key.0[..depth]
                    && candidate.0[depth].level == segment.level
                    && candidate.0[depth].title == segment.title
            })
            .count()
            == 1
    })
}

/// Retain folds across body-only edits and unambiguous hierarchy changes.
/// Ambiguous duplicate groups are kept when the structural key sequence is
/// unchanged, but are conservatively unfolded when an edit changes that
/// sequence so an inserted equal-title sibling cannot inherit another row's
/// fold by ordinal.
pub(super) fn reconcile_outline_collapsed_keys(
    collapsed: &mut HashSet<OutlineNodeKey>,
    previous_keys: &[OutlineNodeKey],
    current_keys: &[OutlineNodeKey],
) {
    if previous_keys == current_keys {
        return;
    }

    let live_keys: HashSet<&OutlineNodeKey> = current_keys.iter().collect();
    collapsed.retain(|key| {
        live_keys.contains(key)
            && outline_key_is_unambiguous(key, previous_keys)
            && outline_key_is_unambiguous(key, current_keys)
    });
}

#[derive(Debug, Default)]
pub(super) struct OutlineFoldingState {
    observed_document_version: Option<u64>,
    known_keys: Vec<OutlineNodeKey>,
    collapsed: HashSet<OutlineNodeKey>,
}

impl OutlineFoldingState {
    fn projection(
        &mut self,
        document_version: u64,
        headings: &[markion::Heading],
        current: Option<usize>,
    ) -> OutlineProjection {
        let keys = outline_node_keys(headings);
        if self.observed_document_version != Some(document_version) {
            reconcile_outline_collapsed_keys(&mut self.collapsed, &self.known_keys, &keys);
            self.known_keys = keys.clone();
            self.observed_document_version = Some(document_version);
        }
        project_outline_rows_with_keys(headings, &keys, &self.collapsed, current)
    }

    fn toggle(&mut self, key: OutlineNodeKey) -> Option<bool> {
        if !self.known_keys.contains(&key) {
            return None;
        }
        if self.collapsed.remove(&key) {
            Some(false)
        } else {
            self.collapsed.insert(key);
            Some(true)
        }
    }

    #[cfg(test)]
    pub(super) fn collapsed_keys(&self) -> &HashSet<OutlineNodeKey> {
        &self.collapsed
    }
}

/// Where a grapheme scan for the cluster around `offset` may safely start:
/// the current line start (segmentation restarts after every hard break), or
/// the nearest char boundary [`BOUNDARY_SCAN_WINDOW`] bytes back when the
/// line itself is longer than that.
pub(super) fn boundary_scan_start(text: &str, offset: usize) -> usize {
    // `offset` may arrive mid-character or out of range (e.g. a stale visual
    // caret); the slice below must only ever see in-range char boundaries.
    let offset = clamp_to_text_boundary(text, offset);
    let mut window_start = offset.saturating_sub(BOUNDARY_SCAN_WINDOW);
    while window_start < offset && !text.is_char_boundary(window_start) {
        window_start += 1;
    }
    text[window_start..offset]
        .rfind('\n')
        .map_or(window_start, |idx| window_start + idx + 1)
}

/// Cache key for the editor's measured wrapped height (see
/// `EditorTab::measured_height_cache`): the height only changes when one of
/// these inputs does. The font family participates so switching fonts at the
/// same size can never reuse a cached height measured in the old font.
#[derive(Clone, PartialEq)]
pub(super) struct MeasuredHeightKey {
    pub(super) version: u64,
    pub(super) wrap_width: Pixels,
    pub(super) font_size: Pixels,
    pub(super) line_height: Pixels,
    pub(super) font_family: SharedString,
}

/// One wrapped line fragment contributed by a single painted text element:
/// the display window `[start_display, end_display)` indexes into that
/// element's own projection and layout.
#[derive(Clone)]
pub(super) struct VisualNavigationWindow {
    pub(super) y_offset: Pixels,
    pub(super) projection: std::sync::Arc<VisualProjection>,
    pub(super) layout: gpui::TextLayout,
    pub(super) start_display: usize,
    pub(super) end_display: usize,
}

/// A visual line of a block, in window coordinates. Blocks painted by several
/// text elements (multiple fields or runs) merge their windows onto the same
/// line by y during registration.
#[derive(Clone)]
pub(super) struct VisualNavigationLine {
    pub(super) y: Pixels,
    pub(super) windows: Vec<VisualNavigationWindow>,
}

#[derive(Clone)]
pub(super) struct VisualNavigationSnapshot {
    pub(super) document_version: u64,
    pub(super) block_index: usize,
    pub(super) source_selection: Range<usize>,
    pub(super) marked_range: Option<Range<usize>>,
    pub(super) source_island: bool,
    pub(super) lines: Vec<VisualNavigationLine>,
}

impl VisualNavigationWindow {
    fn contains_source(&self, source: usize) -> bool {
        self.projection.segments.iter().any(|segment| {
            source >= segment.source_range.start && source <= segment.source_range.end
        })
    }

    fn sample_y(&self, line_y: Pixels) -> Pixels {
        line_y + self.y_offset + self.layout.line_height() * 0.5
    }
}

impl VisualNavigationSnapshot {
    /// Resolve a pointer through current painted text windows, including wraps
    /// and independent table-cell projections, without changing the caret.
    pub(super) fn source_for_position(&self, position: Point<Pixels>) -> Option<usize> {
        let line = self
            .lines
            .iter()
            .enumerate()
            .min_by(|(_, left), (_, right)| {
                let distance = |line: &VisualNavigationLine| {
                    line.windows
                        .iter()
                        .map(|window| (position.y - window.sample_y(line.y)).abs())
                        .min_by(|a, b| a.partial_cmp(b).unwrap())
                        .unwrap_or(px(f32::MAX))
                };
                distance(left).partial_cmp(&distance(right)).unwrap()
            })?
            .0;
        self.closest_source_on_line(line, position.x)
    }

    /// Keep only geometry belonging to one exact table cell. A table row's
    /// windows share Y coordinates, but sibling columns are not arrow or
    /// Home/End targets for the active cell.
    pub(super) fn for_source_range(&self, range: &Range<usize>) -> Self {
        let mut snapshot = self.clone();
        for line in &mut snapshot.lines {
            line.windows.retain(|window| {
                window.projection.source_anchor >= range.start
                    && window.projection.source_anchor <= range.end
                    && window.projection.segments.iter().all(|segment| {
                        segment.source_range.start >= range.start
                            && segment.source_range.end <= range.end
                    })
            });
            for window in &mut line.windows {
                // GPUI gives a wrap boundary the preceding line's trailing
                // caret position. Use the next UTF-8 boundary when that is
                // the first position that actually paints on this cell line.
                if window.start_display < window.end_display
                    && window
                        .layout
                        .position_for_index(window.start_display)
                        .is_some_and(|point| point.y < line.y + window.y_offset - gpui::px(0.5))
                    && let Some(ch) = window.projection.text[window.start_display..]
                        .chars()
                        .next()
                {
                    window.start_display =
                        (window.start_display + ch.len_utf8()).min(window.end_display);
                }
            }
        }
        snapshot.lines.retain(|line| !line.windows.is_empty());
        snapshot
    }

    /// Line whose display windows contain the display position of `source`.
    pub(super) fn line_index_for_source(&self, source: usize) -> Option<usize> {
        let mut best: Option<(usize, Pixels)> = None;
        for (index, line) in self.lines.iter().enumerate() {
            for window in &line.windows {
                if !window.contains_source(source) {
                    continue;
                }
                let Some(display) = window.projection.display_for_source(source) else {
                    continue;
                };
                if display < window.start_display || display > window.end_display {
                    continue;
                }
                let Some(position) = window.layout.position_for_index(display) else {
                    continue;
                };
                // Adjacent windows share an endpoint, but its painted caret
                // can be on the following wrapped/empty line. Use that same
                // geometry so Up does not skip back an extra source line.
                let distance = (position.y - line.y - window.y_offset).abs();
                if best.is_none_or(|(_, previous)| distance < previous) {
                    best = Some((index, distance));
                }
            }
        }
        best.map(|(index, _)| index)
    }

    pub(super) fn caret_x_for_source(&self, source: usize) -> Option<Pixels> {
        for line in &self.lines {
            for window in &line.windows {
                if !window.contains_source(source) {
                    continue;
                }
                let Some(display) = window.projection.display_for_source(source) else {
                    continue;
                };
                if let Some(point) = window.layout.position_for_index(display) {
                    return Some(point.x);
                }
            }
        }
        None
    }

    /// Source offset on `line_index` closest to `preferred_x`, resolved
    /// through each window's layout in constant work (no per-character
    /// walk). Windows from different painted fragments of the same line
    /// compete by their candidate's distance to `preferred_x`.
    pub(super) fn closest_source_on_line(
        &self,
        line_index: usize,
        preferred_x: Pixels,
    ) -> Option<usize> {
        let line = self.lines.get(line_index)?;
        let mut best: Option<(Pixels, usize)> = None;
        for window in &line.windows {
            let sample = gpui::point(preferred_x, window.sample_y(line.y));
            let display = match window.layout.index_for_position(sample) {
                Ok(index) | Err(index) => index,
            }
            .clamp(window.start_display, window.end_display);
            // Hit testing gives the containing glyph's leading edge. A
            // fractional pixel round trip can therefore move left by a
            // whole character. Compare the other edge on this line too.
            let display = window
                .projection
                .text
                .get(display..window.end_display)
                .and_then(|tail| tail.graphemes(true).next())
                .map(|glyph| display + glyph.len())
                .filter(|&next| {
                    let Some(left) = window.layout.position_for_index(display) else {
                        return false;
                    };
                    let Some(right) = window.layout.position_for_index(next) else {
                        return false;
                    };
                    left.y == right.y
                        && (preferred_x - right.x).abs() < (preferred_x - left.x).abs()
                })
                .unwrap_or(display);
            let candidates = window.projection.boundary_candidates(display);
            for source in [candidates.upstream_source, candidates.downstream_source] {
                let Some(display) = window.projection.display_for_source(source) else {
                    continue;
                };
                let Some(point) = window.layout.position_for_index(display) else {
                    continue;
                };
                let distance = (preferred_x - point.x).abs();
                if best.is_none_or(|(best_distance, _)| distance < best_distance) {
                    best = Some((distance, source));
                }
            }
        }
        best.map(|(_, source)| source)
    }

    /// First (Home) or last (End) source offset of a wrapped line, decided by
    /// the displayed x of each window's boundary candidate.
    pub(super) fn line_boundary_source(&self, line_index: usize, end: bool) -> Option<usize> {
        let line = self.lines.get(line_index)?;
        let mut best: Option<(Pixels, usize)> = None;
        for window in &line.windows {
            let mut display = if end {
                window.end_display
            } else {
                window.start_display
            };
            if end
                && window
                    .layout
                    .position_for_index(display)
                    .is_some_and(|point| point.y >= window.sample_y(line.y))
            {
                let sample = gpui::point(px(f32::MAX), window.sample_y(line.y));
                display = match window.layout.index_for_position(sample) {
                    Ok(index) | Err(index) => index,
                }
                .clamp(window.start_display, window.end_display);
            }
            let candidates = window.projection.boundary_candidates(display);
            let source = if end {
                candidates.upstream_source
            } else {
                candidates.downstream_source
            };
            let Some(display) = window.projection.display_for_source(source) else {
                continue;
            };
            let Some(point) = window.layout.position_for_index(display) else {
                continue;
            };
            if end && point.y >= window.sample_y(line.y) {
                continue;
            }
            let rank = if end { point.x } else { Pixels::ZERO - point.x };
            if best.is_none_or(|(best_rank, _)| rank > best_rank) {
                best = Some((rank, source));
            }
        }
        best.map(|(_, source)| source)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VisualNavigationDirection {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PendingVisualNavigation {
    pub(super) document_instance: DocumentInstanceId,
    pub(super) document_version: u64,
    pub(super) target_block: usize,
    pub(super) target_block_id: VisualBlockId,
    pub(super) direction: VisualNavigationDirection,
    pub(super) extend_selection: bool,
    pub(super) preferred_x: Pixels,
    pub(super) page_lines_remaining: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct VisualNavigationPosition {
    pub(super) document_version: u64,
    pub(super) block_index: usize,
    pub(super) line_index: usize,
    pub(super) source_offset: usize,
}

/// Test-only evidence for the caret geometry produced by one concrete Visual
/// Edit frame. Unlike `visual_caret_bounds`, this carries the source owner and
/// frame generation, so a regression cannot pass by observing stale geometry.
#[cfg(test)]
#[derive(Clone, Debug)]
pub(super) struct VisualCaretPaintObservation {
    pub(super) frame_generation: u64,
    pub(super) document_instance: DocumentInstanceId,
    pub(super) document_version: u64,
    pub(super) source_selection: Range<usize>,
    pub(super) source_cursor: usize,
    pub(super) block_index: usize,
    pub(super) block_id: VisualBlockId,
    pub(super) bounds: Bounds<Pixels>,
    pub(super) caret_emitted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UndoCaptureKind {
    Insert,
    Delete,
    Ime,
    Atomic,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct UndoCapture {
    pub(super) kind: UndoCaptureKind,
    pub(super) last_edit_at: Instant,
    pub(super) next_cursor: usize,
}

// History displaced by a tentative IME edit belongs to the tab until
// commit. Move it back if the marked text is cancelled without a change.
struct ImeHistory {
    redo: Vec<UndoEntry>,
    evicted: Option<Box<UndoEntry>>,
    // Separators inserted with the first preedit are outside the marked text.
    table_separator: Option<Range<usize>>,
}

#[derive(Clone)]
pub(super) struct EditorSnapshot {
    pub(super) document: MarkdownDocument,
    after_table: bool,
    pub(super) selected_range: Range<usize>,
    pub(super) selection_reversed: bool,
    pub(super) structured_selection: Option<markion::selection::SelectionBookmark>,
}

pub(super) struct DormantVisualState {
    pub(super) version: u64,
    pub(super) selection: Option<markion::selection::SelectionBookmark>,
    pub(super) folded_code: HashSet<Range<usize>>,
}

/// One entry in the undo/redo history.
///
/// Edit sites push `Full` pre-edit snapshots exactly as before, but
/// [`push_history_entry`] compacts the previously-newest full entry into a
/// `Diff` at push time — the only moment both texts are in hand. Each stack
/// therefore retains at most one whole-document copy (its newest entry) no
/// matter how long the history grows; previously a 1 MB document accumulated
/// up to `MAX_HISTORY_LEN` full clones (~200 MB) while typing.
#[allow(clippy::large_enum_variant)]
pub(super) enum UndoEntry {
    Full(EditorSnapshot),
    Diff(UndoDiff),
}

/// Compact history record. LIFO order guarantees that when this entry is
/// popped the document text is exactly the state the diff was computed
/// against, so applying it means: replace `range` of the current text with
/// `insert`, then restore the recorded selection.
pub(super) struct UndoDiff {
    after_table: bool,
    pub(super) range: Range<usize>,
    pub(super) insert: String,
    pub(super) was_clean_untitled: bool,
    pub(super) selected_range: Range<usize>,
    pub(super) selection_reversed: bool,
    pub(super) structured_selection: Option<markion::selection::SelectionBookmark>,
}

/// Push a history entry onto `stack`, compacting the previous top into a
/// [`UndoDiff`] when both it and the new entry are `Full` (a `Diff` on top is
/// already compact, and its presence means the buried full entry pops against
/// a text we cannot know yet). Caps the stack at [`MAX_HISTORY_LEN`].
pub(super) fn push_history_entry(stack: &mut Vec<UndoEntry>, entry: UndoEntry) {
    if let (UndoEntry::Full(new), Some(top)) = (&entry, stack.last_mut())
        && let UndoEntry::Full(old) = top
    {
        *top = UndoEntry::Diff(compact_history_entry(old, new.document.text()));
    }
    stack.push(entry);
    if stack.len() > MAX_HISTORY_LEN {
        stack.remove(0);
    }
}

/// Compact `older` (a full snapshot) into a diff against `newer_text`, the
/// state that will be current when the entry is popped: replacing the changed
/// byte range of `newer_text` with the bytes it replaced in `older` restores
/// the older text exactly.
pub(super) fn compact_history_entry(older: &EditorSnapshot, newer_text: &str) -> UndoDiff {
    let old_text = older.document.text();
    let old_bytes = old_text.as_bytes();
    let new_bytes = newer_text.as_bytes();
    let max_prefix = old_bytes.len().min(new_bytes.len());
    let mut prefix = 0;
    while prefix < max_prefix && old_bytes[prefix] == new_bytes[prefix] {
        prefix += 1;
    }
    let max_suffix = max_prefix - prefix;
    let mut suffix = 0;
    while suffix < max_suffix
        && old_bytes[old_bytes.len() - 1 - suffix] == new_bytes[new_bytes.len() - 1 - suffix]
    {
        suffix += 1;
    }
    // The byte-level bounds may fall inside a UTF-8 sequence when the old and
    // new text share leading/trailing bytes of different chars (e.g. 中 vs 串
    // share two of three bytes); widen to char boundaries in both strings so
    // the stored slices stay valid UTF-8.
    while prefix > 0 && (!old_text.is_char_boundary(prefix) || !newer_text.is_char_boundary(prefix))
    {
        prefix -= 1;
    }
    while suffix > 0
        && (!old_text.is_char_boundary(old_text.len() - suffix)
            || !newer_text.is_char_boundary(newer_text.len() - suffix))
    {
        suffix -= 1;
    }
    UndoDiff {
        range: prefix..newer_text.len() - suffix,
        insert: old_text[prefix..old_text.len() - suffix].to_string(),
        was_clean_untitled: older.document.path().is_none() && !older.document.is_dirty(),
        after_table: older.after_table,
        selected_range: older.selected_range.clone(),
        selection_reversed: older.selection_reversed,
        structured_selection: older.structured_selection.clone(),
    }
}

#[derive(Debug, Clone)]
pub(super) struct VisualTableColumnDrag {
    pub(super) block_id: VisualBlockId,
    pub(super) left_column: usize,
    pub(super) start_x: f32,
    pub(super) table_width: f32,
    pub(super) start_percents: Vec<u8>,
    pub(super) live_percents: Vec<u8>,
    pub(super) document_version: u64,
    pub(super) table_offset: usize,
}

#[derive(Debug, Clone)]
pub(super) struct VisualImageResizeDrag {
    pub(super) offset: usize,
    pub(super) start_x: f32,
    pub(super) start_percent: u8,
    pub(super) start_image_width: f32,
    pub(super) live_percent: u8,
    pub(super) document_version: u64,
}

/// One content tab in the workspace. Documents retain the existing editor
/// state wholesale, while image tabs carry only their read-only presentation
/// state and can therefore never acquire document dirty/undo/recovery state.
pub(super) enum WorkspaceTab {
    Document(DocumentTabState),
    Image(ImageTabState),
}

/// Presentation-only identity for the source editor geometry used by
/// source-mapped Split Preview scrolling. The shaped lines themselves remain
/// in `DocumentTabState`; this key prevents geometry from an older document or
/// wrap width from being used after an edit or reflow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SourceLayoutKey {
    pub(super) version: u64,
    pub(super) wrap_width: Pixels,
    pub(super) line_height: Pixels,
}

const TYPEWRITER_SOURCE_REFINEMENT_FRAMES: u8 = 3;
pub(super) const TYPEWRITER_VISUAL_REFINEMENT_FRAMES: u8 = 8;
const TYPEWRITER_PIXEL_EPSILON: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TypewriterSurface {
    Source,
    Visual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TypewriterRecenterRequest {
    pub(super) instance: DocumentInstanceId,
    pub(super) version: u64,
    pub(super) offset: usize,
    pub(super) surface: TypewriterSurface,
    pub(super) remaining_refinements: u8,
    /// Visual Edit typing can retain the current list anchor until the edited
    /// row repaints. Far jumps clear caret geometry before requesting and
    /// therefore still need the ordinary coarse reveal path.
    pub(super) visual_anchor_was_measured: bool,
}

pub(super) fn typewriter_center_scroll_target(
    caret_top: f32,
    caret_height: f32,
    viewport_height: f32,
    max_scroll: f32,
) -> Option<f32> {
    if !caret_top.is_finite()
        || !caret_height.is_finite()
        || !viewport_height.is_finite()
        || !max_scroll.is_finite()
        || caret_height <= 0.
        || viewport_height <= 0.
        || max_scroll < 0.
    {
        return None;
    }
    let caret_center = caret_top.max(0.) + caret_height * 0.5;
    Some((caret_center - viewport_height * 0.5).clamp(0., max_scroll))
}

pub(super) fn typewriter_center_delta(
    viewport: Bounds<Pixels>,
    caret: Bounds<Pixels>,
) -> Option<Pixels> {
    let viewport_height = f32::from(viewport.size.height);
    let caret_height = f32::from(caret.size.height);
    if viewport_height <= 0. || caret_height <= 0. {
        return None;
    }
    let viewport_center = f32::from(viewport.top()) + viewport_height * 0.5;
    let caret_center = f32::from(caret.top()) + caret_height * 0.5;
    let delta = caret_center - viewport_center;
    delta.is_finite().then(|| px(delta))
}

pub(super) fn typewriter_trailing_space(viewport_height: Pixels, caret_height: Pixels) -> Pixels {
    px((f32::from(viewport_height).max(0.) * 0.5 - f32::from(caret_height).max(0.) * 0.5).max(0.))
}

pub(super) fn typewriter_delta_requires_scroll(delta: Pixels) -> bool {
    f32::from(delta).abs() > TYPEWRITER_PIXEL_EPSILON
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct SyncPreviewPosition {
    pub(super) item_ix: usize,
    pub(super) offset_in_item: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ExpectedSyncFollower {
    Editor(f32),
    Preview(SyncPreviewPosition),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PendingPreviewRefinement {
    pub(super) version: u64,
    pub(super) item_ix: usize,
    pub(super) progress: f32,
}

/// Per-tab observation and intent state for source-mapped scroll coupling.
/// Scroll handles/list state remain independent; this only distinguishes user
/// movement from the follower writes produced by reconciliation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct SyncScrollState {
    pub(super) last_editor_offset: Option<f32>,
    pub(super) last_preview_position: Option<SyncPreviewPosition>,
    pub(super) driver_hint: Option<PaneScrollTarget>,
    pub(super) deferred_driver: Option<PaneScrollTarget>,
    pub(super) expected_follower: Option<ExpectedSyncFollower>,
    pub(super) expected_follower_retried: bool,
    pub(super) pending_preview_refinement: Option<PendingPreviewRefinement>,
}

impl SyncScrollState {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn mark_driver(&mut self, driver: PaneScrollTarget) {
        self.driver_hint = Some(driver);
        self.deferred_driver = None;
        self.expected_follower = None;
        self.expected_follower_retried = false;
        self.pending_preview_refinement = None;
    }

    pub(super) fn invalidate_geometry(&mut self) {
        let deferred = self.driver_hint.or(self.deferred_driver);
        self.last_editor_offset = None;
        self.last_preview_position = None;
        self.driver_hint = None;
        self.deferred_driver = deferred;
        self.expected_follower = None;
        self.expected_follower_retried = false;
        self.pending_preview_refinement = None;
    }
}

/// Compatibility name used throughout the existing document-oriented code.
/// The actual tab vector stores the heterogeneous [`WorkspaceTab`] sum type.
pub(super) type EditorTab = WorkspaceTab;

pub(super) struct ImageTabState {
    pub(super) path: PathBuf,
    pub(super) key: PreviewImageKey,
    pub(super) scroll: ScrollHandle,
    pub(super) claimed: bool,
}

impl ImageTabState {
    pub(super) fn presentation_memory_bytes(&self) -> usize {
        self.path.as_os_str().len()
            + std::mem::size_of::<PreviewImageKey>()
            + std::mem::size_of::<ScrollHandle>()
            + std::mem::size_of::<bool>()
    }
}

/// A multi-click selects a whole range on press. Repaint-induced move
/// events must not turn it into a drag back to the middle of that range.
enum TextSelectionGesture {
    Idle,
    MultiClick(Point<Pixels>),
    Extending,
}

/// Per-document editor state. All cursor/scroll/undo/selection and derived
/// Markdown cache state remains isolated here and is absent from image tabs.
pub(super) struct DocumentTabState {
    pub(super) document: MarkdownDocument,
    // Some open intents use a different spelling than the scanned workspace
    // (e.g. /tmp vs /private/tmp). Resolve once, never inside a row render.
    opened_alias: Option<(PathBuf, PathBuf)>,
    /// Bundled source for an unsaved example draft, separate from its save path.
    pub(super) bundled_example: Option<PathBuf>,
    /// Suggested Markdown filename for an imported draft.
    pub(super) draft_title: Option<String>,
    /// Destination divergence detected after open/save. This state never
    /// rewrites the canonical in-memory Markdown by itself.
    pub(super) external_conflict: Option<DiskState>,
    /// A failed save can discover a conflict without changing the disk identity.
    pub(super) save_conflict_generation: u64,
    /// Supersedes older native pickers and deferred saves for this tab.
    pub(super) save_request_generation: u64,
    pub(super) recovery_id: u64,
    pub(super) undo_stack: Vec<UndoEntry>,
    pub(super) redo_stack: Vec<UndoEntry>,
    pub(super) undo_capture: Option<UndoCapture>,
    ime_history: Option<ImeHistory>,
    pub(super) pending_text_edit_intent: Option<UndoCaptureKind>,
    pub(super) editor_scroll: ScrollHandle,
    /// Consumed once after shaping, so scrolling by hand can leave the caret offscreen.
    pub(super) source_caret_reveal_pending: bool,
    /// Presentation-only leading inset used while source typewriter mode is
    /// active. Source layout coordinates remain document-relative; centering
    /// adds this value when mapping them into scroll-content coordinates.
    pub(super) source_typewriter_inset: Pixels,
    /// Newest caret-centered scrolling request for the visible editable surface.
    /// It is presentation-only and validated against the document identity/version
    /// before current layout geometry is allowed to consume it.
    pub(super) typewriter_recenter: Option<TypewriterRecenterRequest>,
    /// Session-only outline tree presentation. Interior mutability lets the
    /// render path reconcile semantic keys without touching document state.
    pub(super) outline_folding: RefCell<OutlineFoldingState>,
    /// A heading near EOF may not be able to scroll all the way to the top.
    pub(super) read_outline_jump: Option<usize>,
    pub(super) prose_count: RefCell<Option<(std::sync::Weak<Vec<PreviewBlock>>, usize)>>,
    /// Virtualized preview: GPUI's `list` renders only the blocks intersecting
    /// the viewport (+overdraw), so preview cost is O(visible blocks) instead of
    /// O(document). The state is intrusive and must persist across frames.
    pub(super) preview_list: ListState,
    /// Version of the rendered rows and their anchor, without retaining the rows.
    dormant_preview_scroll: Option<(u64, gpui::ListOffset)>,
    pub(super) visual_list: ListState,
    pub(super) visual_list_blocks: std::sync::Arc<Vec<VisualBlock>>,
    pub(super) reading_checked: bool,
    pub(super) return_position: Option<markion::ReadingPosition>,
    /// Version represented by the last synchronized rows and, while dormant,
    /// their scroll position. An edit can precede the next list sync.
    visual_list_version: u64,
    dormant_visual_scroll: Option<gpui::ListOffset>,
    /// Preview-image keys currently claimed by this tab in `PreviewImageCache`.
    /// Refreshed when preview/visual lists sync; released on tab close/replace.
    pub(super) claimed_preview_images: HashSet<PreviewImageKey>,
    /// Presentation-only: block-math / diagram fences whose LaTeX/source pane
    /// the user expanded via the hover `</>` control. Not persisted; pruned when
    /// stable block ids disappear after a visual-list sync.
    pub(super) expanded_visual_source_blocks: HashSet<VisualBlockId>,
    /// Block currently under the pointer for showing the source-toggle control.
    pub(super) hovered_visual_source_block: Option<VisualBlockId>,
    /// Table currently under the pointer; shows its Visual Edit edge add strips.
    pub(super) hovered_visual_table_block: Option<VisualBlockId>,
    /// `(table, row, column)` of the Visual Edit table cell under the pointer;
    /// shows that row's and that column's overlay handles.
    pub(super) hovered_visual_table_cell: Option<(VisualBlockId, usize, usize)>,
    /// Presentation-only overlay while a Visual Edit column handle is dragged.
    pub(super) visual_table_column_drag: Option<VisualTableColumnDrag>,
    /// Presentation-only overlay while a focused inline image is resized.
    pub(super) visual_image_resize_drag: Option<VisualImageResizeDrag>,
    /// Code fence currently under the pointer for revealing its editable
    /// language label (hidden again when the pointer leaves and the fence does
    /// not own the caret).
    pub(super) hovered_visual_code_block: Option<VisualBlockId>,
    /// Split Preview / Read callouts the user folded, keyed by the alert
    /// quote's source start. View-only, never persisted.
    pub(super) folded_preview_alerts: HashSet<usize>,
    /// Set by a collapsible block's mouse-down so the Visual Edit surface can
    /// collapse other expanded blocks without collapsing the clicked one.
    pub(super) retain_visual_source_expand: Option<VisualBlockId>,
    /// One-shot request consumed by the next Visual Edit render. Keeping this
    /// separate from list state avoids snapping manual scroll back to the caret
    /// on every unrelated frame.
    pub(super) visual_cursor_reveal_pending: bool,
    /// Remaining frames that should pixel-follow `visual_caret_bounds` into
    /// the list viewport after a caret-moving edit. `scroll_to_reveal_item`
    /// only guarantees the *block* is visible and uses pre-layout heights,
    /// so a growing last row still needs a post-paint follow.
    pub(super) visual_caret_follow_frames: u8,
    /// Last applied document-end spacer height. Used to remasure the trailing
    /// list item when the Visual Edit viewport resizes.
    pub(super) visual_end_padding_height: Option<Pixels>,
    /// Current list bounds, published before its children are laid out.
    pub(super) visual_typewriter_viewport: Option<Bounds<Pixels>>,
    /// Ephemeral screen-space geometry produced by the focused visual row.
    pub(super) visual_caret_bounds: Option<Bounds<Pixels>>,
    pub(super) visual_caret_painted: bool,
    pub(super) visual_marked_range_bounds: Option<(Range<usize>, Bounds<Pixels>)>,
    /// Disambiguates a caret at a display boundary shared by the two source
    /// sides of hidden Markdown syntax. This is interaction state only.
    pub(super) visual_caret_affinity: Option<VisualCaretAffinity>,
    pub(super) visual_caret_affinity_version: Option<u64>,
    pub(super) visual_navigation_snapshots: HashMap<usize, VisualNavigationSnapshot>,
    pub(super) painted_navigation_blocks: HashSet<usize>,
    pub(super) visual_navigation_snapshot_ids: HashMap<usize, VisualBlockId>,
    pub(super) visual_preferred_x: Option<Pixels>,
    /// The empty writing position below a terminal table and its last
    /// source byte share an offset. Only the former creates a paragraph.
    pub(super) visual_table_exit_version: Option<u64>,
    pub(super) visual_navigation_position: Option<VisualNavigationPosition>,
    pub(super) pending_visual_navigation: Option<PendingVisualNavigation>,
    /// A matching pending request whose completion has already been deferred
    /// until after the current GPUI paint. This prevents multiple text
    /// fragments in one visual block from queuing duplicate callbacks.
    pub(super) visual_navigation_completion_queued: Option<PendingVisualNavigation>,
    /// Bounds of the Visual Edit input bridge, used as an IME fallback before
    /// the focused virtual row has painted.
    pub(super) visual_input_bounds: Option<Bounds<Pixels>>,
    #[cfg(test)]
    pub(super) visual_last_projection: Option<(String, Vec<Range<usize>>)>,
    #[cfg(test)]
    pub(super) visual_last_projection_styles: Option<Vec<InlineStyle>>,
    #[cfg(test)]
    pub(super) visual_projection_paint_count: usize,
    #[cfg(test)]
    pub(super) visual_caret_paint_count: usize,
    #[cfg(test)]
    pub(super) visual_frame_generation: u64,
    #[cfg(test)]
    pub(super) visual_last_caret_paint: Option<VisualCaretPaintObservation>,
    /// Opt-in observations after text painting, clipped to the active content mask.
    #[cfg(test)]
    pub(super) visual_text_paints: Option<Vec<(usize, Bounds<Pixels>)>>,
    /// Layout queries issued while building visual navigation snapshots this
    /// session; the display-bounded gate asserts this stays proportional to
    /// wrapped lines, never characters.
    #[cfg(test)]
    pub(super) visual_navigation_position_queries: usize,
    /// Snapshot of the block slice `preview_list` currently reflects. Each frame
    /// we diff the freshly-parsed blocks against this and `splice` only the
    /// changed range into `preview_list`, which preserves scroll position (a
    /// full `reset` would jump to the top on every keystroke).
    pub(super) preview_list_blocks: std::sync::Arc<Vec<PreviewBlock>>,
    /// Debounced preview parsing (Split/Read): the latest document version a
    /// render has observed, and the version the preview blocks actually
    /// reflect. When they differ the preview is stale and a parse is due once
    /// the debounce window elapses (or `PREVIEW_MAX_STALE` forces one).
    pub(super) preview_seen_version: u64,
    pub(super) preview_reflects_version: Option<u64>,
    /// When the document last changed / was last parsed for the preview, used
    /// to decide "typing has settled" and "too stale, parse anyway".
    pub(super) preview_changed_at: Option<Instant>,
    pub(super) preview_reflects_at: Option<Instant>,
    /// Generation token incremented whenever a new debounce timer is armed (or
    /// the pending one must be cancelled); a firing timer compares its captured
    /// generation against this and does nothing if it lost the race.
    pub(super) preview_debounce_generation: u64,
    /// Id of the background preview parse currently in flight for this tab
    /// (`next_preview_parse_id`), or `None`. At most one parse runs per tab;
    /// ids are globally unique so a landing result can find its owning tab by
    /// id (tab indices shift when other tabs close) and a result whose tab was
    /// replaced meanwhile (`reset_preview_list` clears the marker) is dropped.
    pub(super) preview_parse_inflight: Option<u64>,
    pub(super) selected_range: Range<usize>,
    pub(super) structured_selection: Option<markion::selection::SelectionState>,
    pub(super) cell_drag_anchor: Option<markion::selection::CellSelection>,
    pub(super) folded_visual_code_blocks: HashSet<VisualBlockId>,
    pub(super) visual_input_profile: Option<(u64, Instant, Option<Duration>)>,
    pub(super) visual_open_profile: Option<Instant>,
    pub(super) dormant_visual_state: Option<DormantVisualState>,
    pub(super) selection_reversed: bool,
    pub(super) marked_range: Option<Range<usize>>,
    pub(super) last_lines: Vec<WrappedLine>,
    pub(super) line_offsets: Vec<usize>,
    pub(super) line_heights: Vec<Pixels>,
    /// Prefix Y positions for `last_lines`, including the trailing total.
    /// Together with the shaped lines and offsets this is the versioned source
    /// layout snapshot used by semantic scroll mapping.
    pub(super) line_tops: Vec<Pixels>,
    pub(super) source_layout_key: Option<SourceLayoutKey>,
    pub(super) last_bounds: Option<Bounds<Pixels>>,
    /// Actual line height from the last layout pass, reused by hit-testing so
    /// mouse positions line up with the painted text.
    pub(super) line_height: Pixels,
    text_selection: TextSelectionGesture,
    /// The document text as a `SharedString`, cached per document version so
    /// the editor element does not copy the whole document on every frame.
    pub(super) display_text_cache: RefCell<Option<(u64, SharedString)>>,
    /// Total wrapped height from the last layout measure. The measure closure
    /// runs on every layout pass and a full-document `shape_text` — even one
    /// that hits GPUI's per-line layout cache — still walks and hashes every
    /// line; this memo makes repeat measures O(1). (`text_version` values are
    /// globally unique, so a replaced document can never alias a stale entry.)
    pub(super) measured_height_cache: RefCell<Option<(MeasuredHeightKey, Pixels)>>,
    /// Whole-file syntax-highlight spans for data/code documents, cached per
    /// `(document version, path)` so renders reuse the memoized spans, edits
    /// recompute once, and in-place renames/Save As to a new extension
    /// immediately re-highlight. Unused for Markdown-kind tabs.
    pub(super) data_highlight_cache:
        RefCell<Option<(u64, Option<PathBuf>, std::sync::Arc<Vec<HighlightedSpan>>)>>,
    /// Synthetic single-block preview cache for standalone Mermaid diagram
    /// files (`DocumentKind::Diagram`), cached per document version so Split
    /// Preview and Read reuse the same `Arc` across frames without parsing
    /// Markdown or reallocating on every repaint.
    pub(super) diagram_preview_cache: RefCell<Option<(u64, std::sync::Arc<Vec<PreviewBlock>>)>>,
    /// Byte offset of each logical line start, cached per document version:
    /// prepaint needs the table every frame and rebuilding it is an
    /// O(document) `match_indices` scan.
    pub(super) line_offsets_cache: RefCell<Option<(u64, Rc<Vec<usize>>)>>,
    pub(super) last_recovery_file: Option<PathBuf>,
    /// Generation token incremented on every autosave schedule; a pending timer
    /// compares its captured generation against this to decide whether to fire.
    pub(super) autosave_generation: u64,
    /// True while this tab's autosave disk work runs on the background
    /// executor. Timer fires during that window are skipped; the completion
    /// re-arms when the document is dirty again.
    pub(super) last_save_error: Option<String>,
    pub(super) autosave_in_flight: bool,
    /// Cancellation gate of the in-flight autosave, if any. Discard paths
    /// cancel it so a write captured before "Don't Save" cannot land after.
    pub(super) autosave_gate: Option<Arc<AutosaveGate>>,
    pub(super) sync_scroll_state: SyncScrollState,
    /// Active drag/copy selection in the rendered preview for this tab.
    /// Independent of the source editor selection; never mutates the document.
    pub(super) reflow: [std::cell::Cell<Option<desktop::ProseAnchor>>; 2],
    pub(super) preview_selection: Option<PreviewSelection>,
    /// True while the user is dragging a preview text selection.
    pub(super) preview_is_selecting: bool,
}

impl WorkspaceTab {
    pub(super) fn new(document: MarkdownDocument) -> Self {
        Self::Document(DocumentTabState::new(document))
    }

    pub(super) fn new_image(path: PathBuf, key: PreviewImageKey) -> Self {
        Self::Image(ImageTabState {
            path,
            key,
            scroll: ScrollHandle::new(),
            claimed: false,
        })
    }

    pub(super) fn path(&self) -> Option<&Path> {
        match self {
            Self::Document(tab) => tab.document.path(),
            Self::Image(image) => Some(&image.path),
        }
    }

    pub(super) fn title(&self) -> String {
        if let Some(title) = self.document_tab().and_then(|tab| tab.draft_title.as_ref()) {
            return title.clone();
        }
        let path = self.path().or_else(|| {
            self.document_tab()
                .and_then(|tab| tab.bundled_example.as_deref())
        });
        title_from_path(path).to_string()
    }

    pub(super) fn tree_path(&self) -> Option<&Path> {
        let path = self.path()?;
        if let Some((opened, resolved)) = self
            .document_tab()
            .and_then(|tab| tab.opened_alias.as_ref())
            && path == opened
        {
            return Some(resolved);
        }
        Some(path)
    }

    pub(super) fn focus_identity(&self) -> Option<PathBuf> {
        self.path().map(comparable_document_path)
    }

    pub(super) fn is_image(&self) -> bool {
        matches!(self, Self::Image(_))
    }

    pub(super) fn is_document(&self) -> bool {
        matches!(self, Self::Document(_))
    }

    pub(super) fn is_dirty(&self) -> bool {
        self.document_tab()
            .is_some_and(|tab| tab.document.is_dirty())
    }

    /// Whether replacing this tab in place discards nothing unsaved: image
    /// tabs hold no edits, and a document tab is replaceable only when it is
    /// not dirty (a pristine untitled or welcome tab is clean). A dirty tab's
    /// recovery snapshot must survive until the user explicitly discards it,
    /// so dirty tabs — named or untitled — are never silently replaced.
    pub(super) fn is_safe_to_replace(&self) -> bool {
        match self.document_tab() {
            Some(tab) => !tab.document.is_dirty(),
            None => true,
        }
    }

    pub(super) fn requires_discard_confirmation(&self) -> bool {
        self.is_dirty()
    }

    pub(super) fn document_tab(&self) -> Option<&DocumentTabState> {
        match self {
            Self::Document(tab) => Some(tab),
            Self::Image(_) => None,
        }
    }

    /// The document kind of this tab's editing pipeline, or `None` for image
    /// tabs (which carry no text pipeline at all).
    pub(super) fn document_kind(&self) -> Option<DocumentKind> {
        self.document_tab().map(DocumentTabState::kind)
    }

    pub(super) fn document_tab_mut(&mut self) -> Option<&mut DocumentTabState> {
        match self {
            Self::Document(tab) => Some(tab),
            Self::Image(_) => None,
        }
    }

    pub(super) fn image(&self) -> Option<&ImageTabState> {
        match self {
            Self::Image(image) => Some(image),
            Self::Document(_) => None,
        }
    }

    pub(super) fn image_mut(&mut self) -> Option<&mut ImageTabState> {
        match self {
            Self::Image(image) => Some(image),
            Self::Document(_) => None,
        }
    }

    pub(super) fn enter_dormant(&mut self) -> HashSet<PreviewImageKey> {
        match self {
            Self::Document(tab) => tab.enter_dormant(),
            Self::Image(image) => {
                if std::mem::take(&mut image.claimed) {
                    HashSet::from([image.key.clone()])
                } else {
                    HashSet::new()
                }
            }
        }
    }

    /// Release only decoded-image cache claims, preserving every document
    /// cache and presentation state. Used when a document is covered by an
    /// image tab so switching back is state-neutral.
    pub(super) fn take_image_claims(&mut self) -> HashSet<PreviewImageKey> {
        match self {
            Self::Document(tab) => std::mem::take(&mut tab.claimed_preview_images),
            Self::Image(image) => {
                if std::mem::take(&mut image.claimed) {
                    HashSet::from([image.key.clone()])
                } else {
                    HashSet::new()
                }
            }
        }
    }

    pub(super) fn relative_range_from_utf16(
        text: &str,
        range_utf16: &Range<usize>,
    ) -> Option<Range<usize>> {
        DocumentTabState::relative_range_from_utf16(text, range_utf16)
    }
}

impl std::ops::Deref for WorkspaceTab {
    type Target = DocumentTabState;

    fn deref(&self) -> &Self::Target {
        self.document_tab()
            .expect("document-only state accessed while an image tab is active")
    }
}

impl std::ops::DerefMut for WorkspaceTab {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.document_tab_mut()
            .expect("document-only state accessed while an image tab is active")
    }
}

impl DocumentTabState {
    pub(super) fn begin_text_selection(&mut self, event: &MouseDownEvent) {
        self.text_selection = if event.click_count >= 2 && !event.modifiers.shift {
            TextSelectionGesture::MultiClick(event.position)
        } else {
            TextSelectionGesture::Extending
        };
    }

    pub(super) fn is_selecting(&self) -> bool {
        !matches!(self.text_selection, TextSelectionGesture::Idle)
    }

    pub(super) fn should_extend_selection(&mut self, event: &MouseMoveEvent) -> bool {
        if !event.dragging() || !self.is_selecting() {
            return false;
        }
        if let TextSelectionGesture::MultiClick(origin) = self.text_selection {
            // Match GPUI's default drag threshold in logical pixels. Once
            // crossed, dragging back through the press point is deliberate.
            if (event.position - origin).magnitude() <= 2.0 {
                return false;
            }
            self.text_selection = TextSelectionGesture::Extending;
        }
        true
    }

    pub(super) fn end_text_selection(&mut self) -> bool {
        let active = self.is_selecting();
        self.text_selection = TextSelectionGesture::Idle;
        active
    }

    pub(super) fn record_save_conflict(&mut self) {
        self.external_conflict = Some(DiskState::Modified);
        self.save_conflict_generation = self.save_conflict_generation.wrapping_add(1);
    }

    /// Undo can temporarily return a conflicted document to its saved text.
    /// An implicit reload would then discard the local edits in the redo stack.
    pub(super) fn can_auto_reload(&self) -> bool {
        !self.document.is_dirty()
            && (self.external_conflict.is_none() || self.redo_stack.is_empty())
    }

    pub(super) fn resource_dir(&self) -> Option<&Path> {
        self.document
            .path()
            .or(self.bundled_example.as_deref())
            .and_then(Path::parent)
    }

    /// The editing pipeline this tab carries, derived on demand from the
    /// document's current path so it can never go stale after Save As or a
    /// rename/remap reload: data/config text gets the source-only `Data`
    /// pipeline (no Markdown derivation), everything else — including
    /// untitled documents — keeps the `Markdown` pipeline.
    pub(super) fn kind(&self) -> DocumentKind {
        document_kind_for_path(self.document.path())
    }

    /// Memoized whole-file highlight spans for data/code documents. Recomputed
    /// only when the document version or path changes (renders across one
    /// version reuse the memoized `Arc`; an edit bumps the version and
    /// recomputes once; a rename/Save As invalidates via the path key).
    /// Non-source or grammar-less documents get an empty list, which renders
    /// as plain runs.
    pub(super) fn data_highlight_spans(&self) -> std::sync::Arc<Vec<HighlightedSpan>> {
        let version = self.document.version();
        let current_path = self.document.path();
        if let Some((cached_version, cached_path, spans)) =
            self.data_highlight_cache.borrow().as_ref()
            && *cached_version == version
            && cached_path.as_deref() == current_path
        {
            return spans.clone();
        }
        let spans = current_path
            .and_then(|path| highlight_source_document(&self.document.text(), path))
            .unwrap_or_default();
        let spans = std::sync::Arc::new(spans);
        *self.data_highlight_cache.borrow_mut() =
            Some((version, current_path.map(Path::to_path_buf), spans.clone()));
        spans
    }

    /// Memoized single-block Mermaid preview for standalone `.mmd`/`.mermaid`
    /// tabs, keyed by document version. Reuses the exact `PreviewBlock::CodeBlock`
    /// path that drives Markion's async Mermaid diagram cache and zoom modal.
    pub(super) fn diagram_preview_blocks(&self) -> std::sync::Arc<Vec<PreviewBlock>> {
        let version = self.document.version();
        if let Some((cached_version, blocks)) = self.diagram_preview_cache.borrow().as_ref()
            && *cached_version == version
        {
            return blocks.clone();
        }
        let code = self.document.text().to_string();
        let len = code.len();
        let blocks = std::sync::Arc::new(vec![PreviewBlock::CodeBlock {
            language: Some("mermaid".to_string()),
            code,
            source_range: 0..len,
            list_depth: 0,
            fenced: true,
        }]);
        *self.diagram_preview_cache.borrow_mut() = Some((version, blocks.clone()));
        blocks
    }

    /// Explicit-discard cleanup: cancel any in-flight autosave (removing a
    /// recovery snapshot it already wrote) and delete the known snapshot.
    pub(super) fn discard_recovery_state(&mut self) {
        if let Some(gate) = self.autosave_gate.take() {
            gate.cancel();
        }
        self.autosave_in_flight = false;
        if let Some(recovery) = self.last_recovery_file.take() {
            let _ = delete_recovery_file(recovery);
        }
    }

    fn new(document: MarkdownDocument) -> Self {
        let version = document.version();
        let opened_alias = document.path().and_then(|path| {
            let resolved = comparable_document_path(path);
            (resolved != path).then(|| (path.to_owned(), resolved))
        });
        Self {
            document,
            opened_alias,
            bundled_example: None,
            draft_title: None,
            external_conflict: None,
            save_conflict_generation: 0,
            save_request_generation: 0,
            recovery_id: next_recovery_id(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            undo_capture: None,
            ime_history: None,
            pending_text_edit_intent: None,
            editor_scroll: ScrollHandle::new(),
            source_caret_reveal_pending: false,
            source_typewriter_inset: px(0.),
            typewriter_recenter: None,
            outline_folding: RefCell::new(OutlineFoldingState::default()),
            read_outline_jump: None,
            prose_count: RefCell::new(None),
            preview_list: ListState::new(0, ListAlignment::Top, px(PREVIEW_LIST_OVERDRAW)),
            visual_list: ListState::new(0, ListAlignment::Top, px(PREVIEW_LIST_OVERDRAW)),
            visual_list_blocks: std::sync::Arc::new(Vec::new()),
            reading_checked: false,
            return_position: None,
            visual_list_version: version,
            dormant_preview_scroll: None,
            dormant_visual_scroll: None,
            claimed_preview_images: HashSet::new(),
            expanded_visual_source_blocks: HashSet::new(),
            hovered_visual_source_block: None,
            hovered_visual_table_block: None,
            hovered_visual_table_cell: None,
            visual_table_column_drag: None,
            visual_image_resize_drag: None,
            hovered_visual_code_block: None,
            folded_preview_alerts: HashSet::new(),
            retain_visual_source_expand: None,
            visual_cursor_reveal_pending: false,
            visual_caret_follow_frames: 0,
            visual_end_padding_height: None,
            visual_typewriter_viewport: None,
            visual_caret_bounds: None,
            visual_caret_painted: false,
            visual_marked_range_bounds: None,
            visual_caret_affinity: None,
            visual_caret_affinity_version: None,
            visual_navigation_snapshots: HashMap::new(),
            painted_navigation_blocks: HashSet::new(),
            visual_navigation_snapshot_ids: HashMap::new(),
            visual_preferred_x: None,
            visual_table_exit_version: None,
            visual_navigation_position: None,
            pending_visual_navigation: None,
            visual_navigation_completion_queued: None,
            visual_input_bounds: None,
            #[cfg(test)]
            visual_last_projection: None,
            #[cfg(test)]
            visual_last_projection_styles: None,
            #[cfg(test)]
            visual_projection_paint_count: 0,
            #[cfg(test)]
            visual_caret_paint_count: 0,
            #[cfg(test)]
            visual_frame_generation: 0,
            #[cfg(test)]
            visual_last_caret_paint: None,
            #[cfg(test)]
            visual_text_paints: None,
            #[cfg(test)]
            visual_navigation_position_queries: 0,
            preview_list_blocks: std::sync::Arc::new(Vec::new()),
            // Seen = current version so the first render is not mistaken for an
            // edit; reflects = None so that same render parses immediately.
            preview_seen_version: version,
            preview_reflects_version: None,
            preview_changed_at: None,
            preview_reflects_at: None,
            preview_debounce_generation: 0,
            preview_parse_inflight: None,
            selected_range: 0..0,
            structured_selection: None,
            cell_drag_anchor: None,
            folded_visual_code_blocks: HashSet::new(),
            visual_input_profile: None,
            visual_open_profile: None,
            dormant_visual_state: None,
            selection_reversed: false,
            marked_range: None,
            last_lines: Vec::new(),
            line_offsets: Vec::new(),
            line_heights: Vec::new(),
            line_tops: Vec::new(),
            source_layout_key: None,
            last_bounds: None,
            line_height: px(EDITOR_LINE_HEIGHT),
            text_selection: TextSelectionGesture::Idle,
            display_text_cache: RefCell::new(None),
            measured_height_cache: RefCell::new(None),
            data_highlight_cache: RefCell::new(None),
            diagram_preview_cache: RefCell::new(None),
            line_offsets_cache: RefCell::new(None),
            last_recovery_file: None,
            autosave_generation: 0,
            last_save_error: None,
            autosave_in_flight: false,
            autosave_gate: None,
            sync_scroll_state: SyncScrollState::default(),
            reflow: Default::default(),
            preview_selection: None,
            preview_is_selecting: false,
        }
    }

    pub(super) fn outline_projection(
        &self,
        headings: &[markion::Heading],
        current: Option<usize>,
    ) -> OutlineProjection {
        self.outline_folding
            .borrow_mut()
            .projection(self.document.version(), headings, current)
    }

    pub(super) fn toggle_outline_node(&self, key: OutlineNodeKey) -> Option<bool> {
        self.outline_folding.borrow_mut().toggle(key)
    }

    /// Only trust geometry that belongs to the displayed document version.
    pub(super) fn reading_entry(&self, mode: ViewMode) -> Option<(usize, Pixels)> {
        match mode {
            ViewMode::VisualEdit if self.visual_list_version == self.document.version() => {
                let top = self.visual_list.logical_scroll_top();
                let block = self.visual_list_blocks.get(top.item_ix)?;
                Some((block.source_range.start, top.offset_in_item))
            }
            ViewMode::Edit => {
                let y = -self.editor_scroll.offset().y - self.source_typewriter_inset;
                Some((self.source_offset_for_content_y(f32::from(y))?, px(0.)))
            }
            // Split already uses the live preview list. Preserve its independent position.
            _ => None,
        }
    }

    /// Bring `preview_list` in line with a freshly-computed block slice.
    ///
    /// The heavy `preview_blocks_shared()` cache returns the *same* `Arc` when
    /// the document has not changed, so the pointer-equality fast path makes an
    /// unchanged frame free. When the content differs we compute the minimal
    /// changed block range (common prefix/suffix) and `splice` only that range,
    /// which keeps the list's scroll position anchored instead of snapping to
    /// the top the way `reset` would.
    pub(super) fn sync_preview_list(&mut self, blocks: &std::sync::Arc<Vec<PreviewBlock>>) {
        if std::sync::Arc::ptr_eq(&self.preview_list_blocks, blocks) {
            return;
        }
        let (range, count) = preview_block_splice(&self.preview_list_blocks, blocks);
        if !range.is_empty() || count != 0 {
            self.preview_list.splice(range, count);
        }
        if let Some((version, top)) = self.dormant_preview_scroll.take()
            && version == self.document.version()
        {
            self.preview_list.scroll_to(top);
        }
        self.preview_list_blocks = blocks.clone();
        self.sync_scroll_state.invalidate_geometry();
        self.preview_selection =
            invalidate_preview_selection_if_stale(self.preview_selection.take(), blocks.len());
        if self.preview_selection.is_none() {
            self.preview_is_selecting = false;
        }
    }

    pub(super) fn sync_visual_list(&mut self, blocks: &std::sync::Arc<Vec<VisualBlock>>) {
        if std::sync::Arc::ptr_eq(&self.visual_list_blocks, blocks) {
            return;
        }
        let previous_blocks = self.visual_list_blocks.clone();
        let (range, count) = visual_block_splice(&self.visual_list_blocks, blocks);
        if !range.is_empty() || count != 0 {
            self.visual_list.splice(range, count);
        }
        self.visual_list_blocks = blocks.clone();
        ensure_visual_list_spacer(&self.visual_list, blocks.len());
        // Restore after splicing the rows, before any pending caret reveal.
        if let Some(top) = self.dormant_visual_scroll.take()
            && self.visual_list_version == self.document.version()
        {
            self.visual_list.scroll_to(top);
        }
        self.visual_list_version = self.document.version();
        // The common case has no per-row state. Build the membership
        // index only if there is actually a row to validate.
        let live_ids = std::cell::OnceCell::<HashSet<VisualBlockId>>::new();
        let is_live = |id: &VisualBlockId| {
            live_ids
                .get_or_init(|| blocks.iter().map(|b| b.id).collect())
                .contains(id)
        };
        if let Some(dormant) = self.dormant_visual_state.take()
            && dormant.version == self.document.version()
        {
            self.structured_selection = dormant
                .selection
                .and_then(|selection| selection.restore(&self.document));
            self.folded_visual_code_blocks.extend(
                blocks
                    .iter()
                    .filter(|block| {
                        matches!(block.kind, VisualBlockKind::CodeBlock { .. })
                            && dormant.folded_code.contains(&block.source_range)
                    })
                    .map(|block| block.id),
            );
        }
        self.expanded_visual_source_blocks.retain(|id| is_live(id));
        self.folded_visual_code_blocks.retain(|id| is_live(id));
        if self
            .hovered_visual_source_block
            .is_some_and(|id| !is_live(&id))
        {
            self.hovered_visual_source_block = None;
        }
        if self
            .hovered_visual_table_block
            .is_some_and(|id| !is_live(&id))
        {
            self.hovered_visual_table_block = None;
        }
        if self
            .hovered_visual_table_cell
            .is_some_and(|(id, _, _)| !is_live(&id))
        {
            self.hovered_visual_table_cell = None;
        }
        if self.visual_table_column_drag.as_ref().is_some_and(|drag| {
            drag.document_version != self.document.version() || !is_live(&drag.block_id)
        }) {
            self.visual_table_column_drag = None;
        }
        if self
            .visual_image_resize_drag
            .as_ref()
            .is_some_and(|drag| drag.document_version != self.document.version())
        {
            self.visual_image_resize_drag = None;
        }
        if self
            .hovered_visual_code_block
            .is_some_and(|id| !is_live(&id))
        {
            self.hovered_visual_code_block = None;
        }
        if self
            .retain_visual_source_expand
            .is_some_and(|id| !is_live(&id))
        {
            self.retain_visual_source_expand = None;
        }
        let change = self.document.last_change_set();
        self.visual_navigation_snapshots.retain(|index, snapshot| {
            let same_id = self.visual_navigation_snapshot_ids.get(index)
                == blocks.get(*index).map(|block| &block.id);
            if !same_id {
                return false;
            }
            if snapshot.document_version == self.document.version() {
                return true;
            }
            let Some(change) = change else {
                return false;
            };
            let Some(old) = previous_blocks.get(*index) else {
                return false;
            };
            // Prefix geometry cannot move when a later row reflows. Suffix
            // absolute Y positions must be measured again even for stable IDs.
            if snapshot.document_version == change.before_version
                && old.source_range.end <= change.old_range.start
                && old.source_range == blocks[*index].source_range
                && (snapshot.source_selection.end <= old.source_range.start
                    || snapshot.source_selection.start >= old.source_range.end)
            {
                snapshot.document_version = self.document.version();
                snapshot.source_selection = self.selected_range.clone();
                snapshot.marked_range = None;
                true
            } else {
                false
            }
        });
        self.visual_navigation_snapshot_ids
            .retain(|index, id| blocks.get(*index).is_some_and(|block| block.id == *id));
    }

    /// Keep the trailing document-end spacer item in sync with the current
    /// Visual Edit viewport. Presentation-only: does not touch document text
    /// or derived Markdown caches.
    pub(super) fn refresh_visual_end_padding(&mut self) -> bool {
        self.refresh_visual_end_padding_for_height(self.visual_list.viewport_bounds().size.height)
    }

    pub(super) fn refresh_visual_end_padding_for_height(&mut self, height: Pixels) -> bool {
        let block_count = self.visual_list_blocks.len();
        ensure_visual_list_spacer(&self.visual_list, block_count);
        if block_count == 0 {
            let changed = self.visual_end_padding_height.take().is_some();
            return changed;
        }
        let desired = visual_end_padding_height(height);
        if self.visual_end_padding_height == Some(desired) {
            return false;
        }
        self.visual_end_padding_height = Some(desired);
        let spacer_ix = block_count;
        if self.visual_list.item_count() > spacer_ix {
            self.visual_list.splice(spacer_ix..spacer_ix + 1, 1);
        }
        true
    }

    /// A cell edit invalidates the table's measurement. Save the scroll anchor
    /// before the list splice resets the offset inside a partially visible table.
    pub(super) fn visible_table_remeasure_anchor(
        &self,
        blocks: &[VisualBlock],
    ) -> Option<gpui::ListOffset> {
        if !self.visual_cursor_reveal_pending || self.visual_list_version == self.document.version()
        {
            return None;
        }
        let index = visual_block_index_for_offset(
            blocks,
            self.cursor_offset(),
            self.document.text().len(),
        )?;
        let old = self.visual_list_blocks.get(index)?;
        let new = &blocks[index];
        let change = self.document.last_change_set()?;
        if !matches!(old.kind, VisualBlockKind::Table { .. })
            || !matches!(new.kind, VisualBlockKind::Table { .. })
            || old.source_range.start != new.source_range.start
            || change.old_range.start < old.source_range.start
            || change.old_range.end > old.source_range.end
            || change.new_range.start < new.source_range.start
            || change.new_range.end > new.source_range.end
        {
            return None;
        }
        let bounds = self.visual_list.bounds_for_item(index)?;
        let viewport = self.visual_list.viewport_bounds();
        bounds
            .intersects(&viewport)
            .then(|| self.visual_list.logical_scroll_top())
    }

    pub(super) fn take_visual_cursor_reveal_index(
        &mut self,
        blocks: &[VisualBlock],
    ) -> Option<usize> {
        if !std::mem::take(&mut self.visual_cursor_reveal_pending) {
            return None;
        }
        if self.typewriter_request_is_current(TypewriterSurface::Visual)
            && self
                .typewriter_recenter
                .is_some_and(|request| request.visual_anchor_was_measured)
        {
            return None;
        }
        visual_block_index_for_offset(blocks, self.cursor_offset(), self.document.text().len())
    }

    pub(super) fn is_visual_source_expanded(&self, block_id: VisualBlockId) -> bool {
        self.expanded_visual_source_blocks.contains(&block_id)
    }

    pub(super) fn toggle_visual_source_expanded(&mut self, block_id: VisualBlockId) {
        if !self.expanded_visual_source_blocks.remove(&block_id) {
            self.expanded_visual_source_blocks.insert(block_id);
        }
    }

    pub(super) fn set_visual_source_expanded(&mut self, block_id: VisualBlockId, expanded: bool) {
        if expanded {
            self.expanded_visual_source_blocks.insert(block_id);
        } else {
            self.expanded_visual_source_blocks.remove(&block_id);
        }
    }

    /// After a Visual Edit pointer down, keep `retain` expanded (if any) and
    /// collapse every other manually expanded source pane.
    pub(super) fn apply_visual_source_outside_click(&mut self) {
        let retain = self.retain_visual_source_expand.take();
        self.expanded_visual_source_blocks
            .retain(|id| retain == Some(*id));
    }

    /// Enter inactive-tab dormancy: drop expensive derived/layout caches while
    /// retaining text, selection, undo/redo, and scroll handles.
    ///
    /// Returns preview-image keys that were claimed by this tab so the app can
    /// release them from `PreviewImageCache` (same path as tab close).
    pub(super) fn enter_dormant(&mut self) -> HashSet<PreviewImageKey> {
        if self.dormant_visual_state.is_none()
            && (self.structured_selection.is_some() || !self.folded_visual_code_blocks.is_empty())
        {
            let blocks = self.document.visual_blocks_shared();
            self.dormant_visual_state = Some(DormantVisualState {
                version: self.document.version(),
                selection: self
                    .structured_selection
                    .as_ref()
                    .and_then(|selection| selection.bookmark(&self.document)),
                folded_code: blocks
                    .iter()
                    .filter(|block| self.folded_visual_code_blocks.contains(&block.id))
                    .map(|block| block.source_range.clone())
                    .collect(),
            });
        }
        self.structured_selection = None;
        self.folded_visual_code_blocks.clear();
        self.document.evict_derived_caches();
        self.invalidate_source_layout();
        *self.display_text_cache.borrow_mut() = None;
        *self.measured_height_cache.borrow_mut() = None;
        *self.line_offsets_cache.borrow_mut() = None;

        // A debounced preview may still show the version before the last edit.
        // Keep the saved anchor if we switch away again before the next render.
        if !self.preview_list_blocks.is_empty() {
            let version = self
                .preview_reflects_version
                .unwrap_or_else(|| self.document.version());
            self.dormant_preview_scroll = Some((version, self.preview_list.logical_scroll_top()));
        }
        self.preview_list.reset(0);
        self.preview_list_blocks = std::sync::Arc::new(Vec::new());
        self.preview_reflects_version = None;
        self.preview_changed_at = None;
        self.preview_reflects_at = None;
        self.preview_debounce_generation = self.preview_debounce_generation.wrapping_add(1);
        self.preview_parse_inflight = None;
        self.preview_seen_version = self.document.version();
        self.clear_preview_selection();

        // reset(0) clears GPUI's anchor. Switching again before the next
        // render must leave the previously captured position intact.
        if !self.visual_list_blocks.is_empty() {
            self.dormant_visual_scroll = Some(self.visual_list.logical_scroll_top());
        }
        self.visual_list.reset(0);
        self.visual_list_blocks = std::sync::Arc::new(Vec::new());
        self.expanded_visual_source_blocks.clear();
        self.hovered_visual_source_block = None;
        self.hovered_visual_table_block = None;
        self.hovered_visual_table_cell = None;
        self.visual_table_column_drag = None;
        self.visual_image_resize_drag = None;
        self.hovered_visual_code_block = None;
        self.retain_visual_source_expand = None;
        self.visual_end_padding_height = None;
        self.visual_typewriter_viewport = None;
        self.visual_caret_bounds = None;
        self.visual_marked_range_bounds = None;
        self.visual_caret_follow_frames = 0;
        self.source_caret_reveal_pending = false;
        self.typewriter_recenter = None;
        self.clear_visual_caret_affinity();
        self.clear_visual_navigation_intent();
        self.visual_navigation_snapshots.clear();
        self.visual_navigation_snapshot_ids.clear();
        self.visual_input_bounds = None;
        #[cfg(test)]
        {
            self.visual_last_projection = None;
            self.visual_last_projection_styles = None;
            self.visual_projection_paint_count = 0;
            self.visual_caret_paint_count = 0;
            self.visual_frame_generation = 0;
            self.visual_last_caret_paint = None;
        }

        // Scroll handles are retained for reactivation; observations are
        // reseeded after the source/preview geometry is rebuilt.
        std::mem::take(&mut self.claimed_preview_images)
    }

    /// Drop the preview list back to an empty, top-scrolled state. Used when the
    /// document is wholesale replaced (open/new/reload) so the next render
    /// rebuilds the list from scratch and starts at the top rather than
    /// inheriting the previous document's scroll offset.
    pub(super) fn reset_preview_list(&mut self) {
        self.dormant_preview_scroll = None;
        self.preview_list.reset(0);
        self.preview_list_blocks = std::sync::Arc::new(Vec::new());
        *self.outline_folding.borrow_mut() = OutlineFoldingState::default();
        // Reset the debounce so the replacement document parses on its next
        // render rather than waiting out a debounce window, and invalidate any
        // pending timer armed for the old document.
        self.preview_seen_version = self.document.version();
        self.preview_reflects_version = None;
        self.preview_changed_at = None;
        self.preview_reflects_at = None;
        self.preview_debounce_generation = self.preview_debounce_generation.wrapping_add(1);
        // Orphan any in-flight background parse: its result belongs to the
        // replaced document and must not be applied to this one.
        self.preview_parse_inflight = None;
        self.dormant_visual_scroll = None;
        self.visual_list.reset(0);
        self.visual_list_blocks = std::sync::Arc::new(Vec::new());
        // Claims are released by MarkionApp before reset; clear the local set
        // so a replaced tab never thinks it still owns those keys.
        self.claimed_preview_images.clear();
        self.expanded_visual_source_blocks.clear();
        self.hovered_visual_source_block = None;
        self.hovered_visual_table_block = None;
        self.hovered_visual_table_cell = None;
        self.visual_table_column_drag = None;
        self.visual_image_resize_drag = None;
        self.hovered_visual_code_block = None;
        self.retain_visual_source_expand = None;
        self.visual_end_padding_height = None;
        self.visual_typewriter_viewport = None;
        self.visual_cursor_reveal_pending = true;
        self.visual_caret_follow_frames = 2;
        self.source_caret_reveal_pending = false;
        self.typewriter_recenter = None;
        self.source_typewriter_inset = px(0.);
        self.visual_caret_bounds = None;
        self.visual_marked_range_bounds = None;
        self.clear_visual_caret_affinity();
        self.clear_visual_navigation_intent();
        self.visual_navigation_snapshots.clear();
        self.visual_navigation_snapshot_ids.clear();
        self.visual_input_bounds = None;
        #[cfg(test)]
        {
            self.visual_last_projection = None;
            self.visual_last_projection_styles = None;
            self.visual_projection_paint_count = 0;
            self.visual_caret_paint_count = 0;
            self.visual_frame_generation = 0;
            self.visual_last_caret_paint = None;
        }
        self.sync_scroll_state.reset();
        self.clear_preview_selection();
    }

    pub(super) fn invalidate_source_layout(&mut self) {
        self.last_lines.clear();
        self.line_offsets.clear();
        self.line_heights.clear();
        self.line_tops.clear();
        self.source_layout_key = None;
        self.last_bounds = None;
        self.sync_scroll_state.reset();
    }

    pub(super) fn invalidate_visual_layout(&mut self) {
        super::appearance::invalidate_list_measurements_around_scroll_anchor(&self.visual_list);
        self.visual_caret_bounds = None;
        self.visual_marked_range_bounds = None;
        self.visual_input_bounds = None;
        self.visual_navigation_snapshots.clear();
        self.visual_navigation_snapshot_ids.clear();
    }

    pub(super) fn clear_preview_selection(&mut self) {
        self.preview_selection = None;
        self.preview_is_selecting = false;
    }

    /// Cached `SharedString` copy of the document text for the current
    /// version. GPUI stores short strings inline and shares longer strings
    /// across clones.
    pub(super) fn shared_document_text(&self) -> SharedString {
        let version = self.document.version();
        if let Some((cached_version, text)) = self.display_text_cache.borrow().as_ref()
            && *cached_version == version
        {
            return text.clone();
        }
        let text = SharedString::from(self.document.text());
        *self.display_text_cache.borrow_mut() = Some((version, text.clone()));
        text
    }

    #[cfg(test)]
    pub(super) fn assert_cached_document_text(&self, expected: &SharedString) {
        // GPUI can store a short string inline, so a clone's address is not
        // an identity for the cached value.
        let cache = self.display_text_cache.borrow();
        let (version, text) = cache.as_ref().expect("document text should remain cached");
        assert_eq!(*version, self.document.version());
        assert_eq!(text, expected);
    }

    /// Byte offset at the start of each logical line, cached per document
    /// version. Cloning the returned value is an `Rc` bump.
    pub(super) fn shared_line_offsets(&self) -> Rc<Vec<usize>> {
        let version = self.document.version();
        if let Some((cached_version, offsets)) = self.line_offsets_cache.borrow().as_ref()
            && *cached_version == version
        {
            return offsets.clone();
        }
        let text = self.document.text();
        let offsets = Rc::new(
            std::iter::once(0)
                .chain(text.match_indices('\n').map(|(i, _)| i + 1))
                .collect::<Vec<usize>>(),
        );
        *self.line_offsets_cache.borrow_mut() = Some((version, offsets.clone()));
        offsets
    }

    pub(super) fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    pub(super) fn clear_visual_caret_affinity(&mut self) {
        self.visual_caret_affinity = None;
        self.visual_caret_affinity_version = None;
    }

    pub(super) fn set_visual_caret_affinity(&mut self, affinity: Option<VisualCaretAffinity>) {
        self.visual_caret_affinity = affinity;
        self.visual_caret_affinity_version = affinity.map(|_| self.document.version());
    }

    pub(super) fn current_visual_caret_affinity(&self) -> Option<VisualCaretAffinity> {
        (self.visual_caret_affinity_version == Some(self.document.version()))
            .then_some(self.visual_caret_affinity)
            .flatten()
    }

    pub(super) fn at_visual_table_exit(&self) -> bool {
        self.visual_table_exit_version == Some(self.document.version())
            && self.selected_range.is_empty()
            && self.selected_range.start == self.document.text().len()
    }

    pub(super) fn clear_visual_navigation_intent(&mut self) {
        self.visual_table_exit_version = None;
        self.reset_visual_navigation_after_edit();
    }

    pub(super) fn reset_visual_navigation_after_edit(&mut self) {
        // An undo or a cancelled composition can restore the exit on the
        // new version. A regular edit invalidates the old version.
        if !self.at_visual_table_exit() {
            self.visual_table_exit_version = None;
        }
        self.visual_preferred_x = None;
        self.visual_navigation_position = None;
        self.pending_visual_navigation = None;
        self.visual_navigation_completion_queued = None;
    }

    pub(super) fn begin_navigation_paint(&mut self) {
        // Shaped lines retain their text layouts. Keep one paint of overlap for
        // adjacent-line navigation, plus the caret and any requested target.
        // Validate once per paint, never once per inline fragment.
        let caret = self.cursor_offset();
        let version = self.document.version();
        let pending = self.pending_visual_navigation.map(|p| p.target_block);
        let position = self.visual_navigation_position.map(|p| p.block_index);
        self.visual_navigation_snapshots.retain(|index, snapshot| {
            let Some(block) = self.visual_list_blocks.get(*index) else {
                return false;
            };
            snapshot.document_version == version
                && self.visual_navigation_snapshot_ids.get(index) == Some(&block.id)
                && (self.painted_navigation_blocks.contains(index)
                    || pending == Some(*index)
                    || position == Some(*index)
                    || block.touches_offset(caret))
                // Table cells are rebuilt together on every paint.
                && !matches!(block.editor, Some(VisualBlockEditor::Table { .. }))
        });
        self.visual_navigation_snapshot_ids
            .retain(|index, _| self.visual_navigation_snapshots.contains_key(index));
        self.painted_navigation_blocks.clear();
    }

    pub(super) fn register_visual_navigation_snapshot(
        &mut self,
        mut snapshot: VisualNavigationSnapshot,
    ) {
        let Some(block_id) = self
            .visual_list_blocks
            .get(snapshot.block_index)
            .map(|block| block.id)
        else {
            return;
        };
        // Merge inline fragments within a paint only. Earlier frames may
        // have different wrap boundaries and fractional Y origins even at
        // the same source version. Keep offscreen target snapshots intact.
        if !self.painted_navigation_blocks.insert(snapshot.block_index)
            && let Some(existing) = self
                .visual_navigation_snapshots
                .get_mut(&snapshot.block_index)
            && existing.document_version == snapshot.document_version
            && self
                .visual_navigation_snapshot_ids
                .get(&snapshot.block_index)
                == Some(&block_id)
            && existing.source_selection == snapshot.source_selection
            && existing.marked_range == snapshot.marked_range
            && existing.source_island == snapshot.source_island
        {
            for line in snapshot.lines.drain(..) {
                if let Some(current) = existing
                    .lines
                    .iter_mut()
                    .find(|item| (item.y - line.y).abs() < gpui::px(0.5))
                {
                    current.windows.extend(line.windows);
                } else {
                    existing.lines.push(line);
                }
            }
            existing
                .lines
                .sort_by(|left, right| left.y.to_f64().total_cmp(&right.y.to_f64()));
            return;
        }
        self.visual_navigation_snapshot_ids
            .insert(snapshot.block_index, block_id);
        self.visual_navigation_snapshots
            .insert(snapshot.block_index, snapshot);
    }

    pub(super) fn scroll_editor_to_offset(&mut self, offset: usize) {
        let offset = clamp_to_text_boundary(self.document.text(), offset);
        let line = self.document.text()[..offset]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        let line_height = f32::from(self.line_height);
        self.editor_scroll
            .set_offset(point(px(0.), -px(line as f32 * line_height)));
        self.sync_scroll_state.mark_driver(PaneScrollTarget::Editor);
    }

    pub(super) fn request_typewriter_recenter(&mut self, surface: TypewriterSurface) {
        let offset = self.cursor_offset();
        let visual_anchor_was_measured =
            surface == TypewriterSurface::Visual && self.visual_caret_bounds.is_some();
        self.typewriter_recenter = Some(TypewriterRecenterRequest {
            instance: self.document.instance_id(),
            version: self.document.version(),
            offset,
            surface,
            remaining_refinements: match surface {
                TypewriterSurface::Source => TYPEWRITER_SOURCE_REFINEMENT_FRAMES,
                TypewriterSurface::Visual => TYPEWRITER_VISUAL_REFINEMENT_FRAMES,
            },
            visual_anchor_was_measured,
        });
        if surface == TypewriterSurface::Visual {
            self.visual_cursor_reveal_pending = true;
            self.visual_caret_follow_frames = TYPEWRITER_VISUAL_REFINEMENT_FRAMES;
            self.visual_caret_bounds = None;
        }
    }

    pub(super) fn clear_typewriter_recenter(&mut self) {
        self.typewriter_recenter = None;
    }

    pub(super) fn typewriter_request_is_current(&self, surface: TypewriterSurface) -> bool {
        self.typewriter_recenter.is_some_and(|request| {
            request.surface == surface
                && request.instance == self.document.instance_id()
                && request.version == self.document.version()
                && request.offset == self.cursor_offset()
        })
    }

    /// Use the current wrapped row in screen coordinates, including pane padding.
    /// A source byte offset can be far below its logical line after soft wraps.
    pub(super) fn reveal_source_caret(&mut self, bounds: Bounds<Pixels>) -> bool {
        let Some(y) = self.source_content_y_for_offset(self.cursor_offset()) else {
            return false;
        };
        let caret = Bounds::new(
            point(bounds.left(), bounds.top() + px(y)),
            size(px(1.), self.line_height),
        );
        let scroll = &self.editor_scroll;
        let Some(delta) = visual_caret_pixel_delta(scroll.bounds(), caret, px(PANE_INNER_PADDING))
        else {
            return false;
        };
        let current = scroll.offset();
        let target = (current.y - delta).clamp(-scroll.max_offset().y.max(px(0.)), px(0.));
        if target == current.y {
            return false;
        }
        scroll.set_offset(point(current.x, target));
        self.sync_scroll_state.mark_driver(PaneScrollTarget::Editor);
        true
    }

    /// Reconcile one source-editor request after current wrapped geometry has
    /// been published. Returns true while a bounded normalization frame remains.
    pub(super) fn reconcile_source_typewriter(&mut self) -> (bool, bool) {
        if !self.typewriter_request_is_current(TypewriterSurface::Source) {
            if self
                .typewriter_recenter
                .is_some_and(|request| request.surface == TypewriterSurface::Source)
            {
                self.typewriter_recenter = None;
            }
            return (false, false);
        }
        let Some(caret_top) = self.source_content_y_for_offset(self.cursor_offset()) else {
            return (false, false);
        };
        let caret_top = caret_top + f32::from(self.source_typewriter_inset);
        let viewport_height = f32::from(self.editor_scroll.bounds().size.height);
        let max_scroll = f32::from(self.editor_scroll.max_offset().y.max(px(0.)));
        let Some(target) = typewriter_center_scroll_target(
            caret_top,
            f32::from(self.line_height),
            viewport_height,
            max_scroll,
        ) else {
            return (false, false);
        };
        let current = f32::from(-self.editor_scroll.offset().y).clamp(0., max_scroll);
        let changed = typewriter_delta_requires_scroll(px(target - current));
        if changed {
            self.editor_scroll.set_offset(point(px(0.), px(-target)));
            self.sync_scroll_state.mark_driver(PaneScrollTarget::Editor);
        }
        let Some(request) = self.typewriter_recenter.as_mut() else {
            return (changed, false);
        };
        request.remaining_refinements = request.remaining_refinements.saturating_sub(1);
        if request.remaining_refinements == 0 {
            self.typewriter_recenter = None;
            (changed, false)
        } else {
            (changed, true)
        }
    }

    /// Reconcile a Visual Edit request from the caret bounds painted on the
    /// preceding frame. Returns true while another bounded frame is required.
    pub(super) fn reconcile_visual_typewriter(&mut self) -> bool {
        if !self.typewriter_request_is_current(TypewriterSurface::Visual) {
            if self
                .typewriter_recenter
                .is_some_and(|request| request.surface == TypewriterSurface::Visual)
            {
                self.typewriter_recenter = None;
            }
            return false;
        }
        let changed = if let Some(caret) = self.visual_caret_bounds {
            let Some(delta) = typewriter_center_delta(self.visual_list.viewport_bounds(), caret)
            else {
                return false;
            };
            if typewriter_delta_requires_scroll(delta) {
                let max_scroll = self.visual_list.max_offset_for_scrollbar().y.max(px(0.));
                let current = (-self.visual_list.scroll_px_offset_for_scrollbar().y)
                    .clamp(px(0.), max_scroll);
                let target = (current + delta).clamp(px(0.), max_scroll);
                self.visual_list
                    .set_offset_from_scrollbar(point(px(0.), -target));
                true
            } else {
                false
            }
        } else {
            false
        };
        let Some(request) = self.typewriter_recenter.as_mut() else {
            return changed;
        };
        request.remaining_refinements = request.remaining_refinements.saturating_sub(1);
        if request.remaining_refinements == 0 {
            self.typewriter_recenter = None;
            changed
        } else {
            true
        }
    }

    pub(super) fn snapshot(&self) -> EditorSnapshot {
        EditorSnapshot {
            document: self.document.clone(),
            after_table: self.at_visual_table_exit(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
            structured_selection: self
                .structured_selection
                .as_ref()
                .and_then(|selection| selection.bookmark(&self.document)),
        }
    }

    pub(super) fn push_undo_snapshot(&mut self) {
        self.finish_undo_capture();
        let snapshot = self.snapshot();
        push_history_entry(&mut self.undo_stack, UndoEntry::Full(snapshot));
        self.redo_stack.clear();
    }

    pub(super) fn commit_undo_snapshot(&mut self, snapshot: EditorSnapshot) {
        self.finish_undo_capture();
        push_history_entry(&mut self.undo_stack, UndoEntry::Full(snapshot));
        self.redo_stack.clear();
    }

    pub(super) fn remember_ime_table_separator(&mut self, separator: Range<usize>) {
        if let Some(history) = &mut self.ime_history {
            history.table_separator = Some(separator);
        }
    }

    pub(super) fn cancelled_ime_table_separator(&self, range: &Range<usize>) -> Option<usize> {
        let separator = self.ime_history.as_ref()?.table_separator.as_ref()?;
        (self.marked_range.as_ref() == Some(range) && separator.end == range.start)
            .then_some(separator.start)
    }

    pub(super) fn finish_empty_ime_update(&mut self) {
        if let Some(history) = self.ime_history.take()
            && let Some(UndoEntry::Full(before)) = self.undo_stack.last()
            && before.document.text() == self.document.text()
        {
            // Only the original bytes prove a no-op. Cancelling a preedit
            // over a selection can leave a real deletion to undo.
            let clean_draft = before.document.path().is_none() && !before.document.is_dirty();
            if history.table_separator.is_some() {
                self.selected_range = before.selected_range.clone();
                self.visual_table_exit_version =
                    before.after_table.then_some(self.document.version());
            }
            self.document.refresh_dirty_after_history(clean_draft);
            self.undo_stack.pop();
            if let Some(entry) = history.evicted {
                self.undo_stack.insert(0, *entry);
            }
            self.redo_stack = history.redo;
        }
        self.finish_undo_capture();
    }

    pub(super) fn finish_undo_capture(&mut self) {
        self.ime_history = None;
        self.undo_capture = None;
        self.pending_text_edit_intent = None;
    }

    pub(super) fn prepare_undo_capture(
        &mut self,
        kind: UndoCaptureKind,
        range: &Range<usize>,
        replacement: &str,
        now: Instant,
    ) {
        let compatible = self.undo_capture.is_some_and(|capture| {
            capture.kind == kind
                && !matches!(kind, UndoCaptureKind::Atomic)
                // Candidate selection can pause arbitrarily long. An IME
                // capture ends at commit/unmark or an explicit edit boundary,
                // rather than at the ordinary typing coalescing timeout.
                && (matches!(kind, UndoCaptureKind::Ime)
                    || now.saturating_duration_since(capture.last_edit_at)
                        <= SEMANTIC_UNDO_TIMEOUT)
                && match kind {
                    UndoCaptureKind::Insert => {
                        range.is_empty() && range.start == capture.next_cursor
                    }
                    UndoCaptureKind::Delete => {
                        replacement.is_empty()
                            && (range.start == capture.next_cursor
                                || range.end == capture.next_cursor)
                    }
                    UndoCaptureKind::Ime => true,
                    UndoCaptureKind::Atomic => false,
                }
        });
        if !compatible {
            self.finish_undo_capture();
            let snapshot = self.snapshot();
            if kind == UndoCaptureKind::Ime {
                self.ime_history = Some(ImeHistory {
                    redo: std::mem::take(&mut self.redo_stack),
                    table_separator: None,
                    evicted: (self.undo_stack.len() == MAX_HISTORY_LEN)
                        .then(|| Box::new(self.undo_stack.remove(0))),
                });
            } else {
                self.redo_stack.clear();
            }
            push_history_entry(&mut self.undo_stack, UndoEntry::Full(snapshot));
        }
        if matches!(kind, UndoCaptureKind::Atomic) {
            self.undo_capture = None;
        } else {
            self.undo_capture = Some(UndoCapture {
                kind,
                last_edit_at: now,
                next_cursor: range.start + replacement.len(),
            });
        }
    }

    /// Restore a full snapshot's document text and selection through the
    /// checked mutation boundary on the live document. A wholesale
    /// `self.document = snapshot.document` assignment would resurrect the
    /// snapshot's older `text_version`, and a version number that names two
    /// different texts poisons every tab-level per-version cache (display
    /// text, source layout, measured height) that assumes versions are
    /// globally unique. Restore only the changed UTF-8-safe range so unchanged
    /// visual rows retain their source lineage and the list's scroll anchor.
    /// A whole-document mutation would discard all row identities and splice
    /// the entire list, moving its anchor to row zero. The checked range edit
    /// keeps instance identity and monotonic versions. Returns false when the
    /// boundary rejects restoration.
    pub(super) fn restore_snapshot(
        &mut self,
        snapshot: EditorSnapshot,
        origin: MutationOrigin,
    ) -> bool {
        let diff = compact_history_entry(&snapshot, self.document.text());
        self.apply_history_diff(diff, origin).is_some()
    }

    /// Apply a compact history record and return its inverse — the record
    /// that, pushed onto the opposite stack, re-creates the state being left.
    /// Returns `None` when the record no longer matches the live text: the
    /// checked boundary rejected the splice and nothing changed.
    pub(super) fn apply_history_diff(
        &mut self,
        diff: UndoDiff,
        origin: MutationOrigin,
    ) -> Option<UndoDiff> {
        let expected = self.document.text().get(diff.range.clone())?.to_string();
        let inverse = UndoDiff {
            after_table: self.at_visual_table_exit(),
            range: diff.range.start..diff.range.start + diff.insert.len(),
            insert: expected,
            was_clean_untitled: self.document.path().is_none() && !self.document.is_dirty(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
            structured_selection: self
                .structured_selection
                .as_ref()
                .and_then(|selection| selection.bookmark(&self.document)),
        };
        let mutation = self
            .document
            .prepare_range_mutation(origin, diff.range, diff.insert);
        self.document.apply_checked_mutation(mutation).ok()?;
        self.document
            .refresh_dirty_after_history(diff.was_clean_untitled);
        self.selected_range = diff.selected_range;
        self.visual_table_exit_version = diff.after_table.then_some(self.document.version());
        self.selection_reversed = diff.selection_reversed;
        self.structured_selection = diff
            .structured_selection
            .and_then(|selection| selection.restore(&self.document));
        self.marked_range = None;
        Some(inverse)
    }

    /// Pop and apply the newest undo entry, pushing its inverse onto the redo
    /// stack. Returns false when there is nothing to undo.
    pub(super) fn apply_undo(&mut self) -> bool {
        self.finish_undo_capture();
        let Some(entry) = self.undo_stack.pop() else {
            return false;
        };
        match entry {
            UndoEntry::Full(snapshot) => {
                let current = self.snapshot();
                if self.restore_snapshot(snapshot, MutationOrigin::Undo) {
                    push_history_entry(&mut self.redo_stack, UndoEntry::Full(current));
                }
            }
            UndoEntry::Diff(diff) => {
                if let Some(inverse) = self.apply_history_diff(diff, MutationOrigin::Undo) {
                    push_history_entry(&mut self.redo_stack, UndoEntry::Diff(inverse));
                }
            }
        }
        true
    }

    /// Pop and apply the newest redo entry, pushing its inverse onto the undo
    /// stack (without clearing redo). Returns false when there is nothing to
    /// redo.
    pub(super) fn apply_redo(&mut self) -> bool {
        self.finish_undo_capture();
        let Some(entry) = self.redo_stack.pop() else {
            return false;
        };
        match entry {
            UndoEntry::Full(snapshot) => {
                let current = self.snapshot();
                if self.restore_snapshot(snapshot, MutationOrigin::Redo) {
                    push_history_entry(&mut self.undo_stack, UndoEntry::Full(current));
                }
            }
            UndoEntry::Diff(diff) => {
                if let Some(inverse) = self.apply_history_diff(diff, MutationOrigin::Redo) {
                    push_history_entry(&mut self.undo_stack, UndoEntry::Diff(inverse));
                }
            }
        }
        true
    }

    pub(super) fn source_layout_is_current(&self) -> bool {
        self.source_layout_key
            .is_some_and(|key| key.version == self.document.version())
            && !self.last_lines.is_empty()
            && self.last_lines.len() == self.line_offsets.len()
            && self.line_tops.len() == self.last_lines.len() + 1
    }

    /// Convert a source byte offset to a document-relative Y coordinate in the
    /// editor text layout. Typewriter presentation inset is deliberately
    /// excluded and added only at the scroll-content boundary.
    pub(super) fn source_content_y_for_offset(&self, offset: usize) -> Option<f32> {
        if !self.source_layout_is_current() {
            return None;
        }
        let text = self.document.text();
        let clamped = clamp_to_text_boundary(text, offset.min(text.len()));
        let line_index = self
            .line_offsets
            .partition_point(|start| *start <= clamped)
            .saturating_sub(1)
            .min(self.last_lines.len().saturating_sub(1));
        let line_start = self.line_offsets[line_index];
        let local_offset = clamped.saturating_sub(line_start);
        let line_top = f32::from(self.line_tops[line_index]);
        let line_height = f32::from(
            self.line_heights
                .get(line_index)
                .copied()
                .unwrap_or(self.line_height),
        );
        let local_y = self.last_lines[line_index]
            .position_for_index(local_offset, self.line_height)
            .map(|position| f32::from(position.y))
            .unwrap_or(line_height);
        Some((line_top + local_y).clamp(0., f32::from(*self.line_tops.last()?)))
    }

    /// Convert a document-relative Y coordinate in the editor text layout to
    /// the closest valid source byte offset at the left edge of that wrapped
    /// visual line. Callers first remove any typewriter presentation inset.
    pub(super) fn source_offset_for_content_y(&self, content_y: f32) -> Option<usize> {
        if !self.source_layout_is_current() {
            return None;
        }
        let total = f32::from(*self.line_tops.last()?);
        let y = content_y.clamp(0., total);
        if y <= 0. {
            return Some(0);
        }
        if y >= total {
            return Some(self.document.text().len());
        }
        let line_index = self
            .line_tops
            .partition_point(|top| f32::from(*top) <= y)
            .saturating_sub(1)
            .min(self.last_lines.len().saturating_sub(1));
        let local_y = y - f32::from(self.line_tops[line_index]);
        let local_point = point(px(0.), px(local_y));
        let local_offset = match self.last_lines[line_index]
            .closest_index_for_position(local_point, self.line_height)
        {
            Ok(offset) | Err(offset) => offset,
        };
        let offset = self.line_offsets[line_index]
            .saturating_add(local_offset)
            .min(self.document.text().len());
        Some(clamp_to_text_boundary(self.document.text(), offset))
    }

    pub(super) fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.document.text().is_empty() {
            return 0;
        }

        let (Some(bounds), true) = (self.last_bounds.as_ref(), !self.last_lines.is_empty()) else {
            return self.document.text().len();
        };

        let local_y = position.y - bounds.top();
        if local_y < px(0.) {
            return 0;
        }

        // Find the WrappedLine containing this y position, accounting for wrap.
        let mut line_index = 0;
        let mut cumulative_y = px(0.);
        for (i, &height) in self.line_heights.iter().enumerate() {
            let next_y = cumulative_y + height;
            if local_y >= cumulative_y && local_y < next_y {
                line_index = i;
                break;
            }
            cumulative_y = next_y;
            line_index = i;
        }

        let line = &self.last_lines[line_index];
        let local_y_in_line = local_y - cumulative_y;
        let local_point = point(position.x - bounds.left(), local_y_in_line);
        let line_byte_offset = match line.closest_index_for_position(local_point, self.line_height)
        {
            Ok(idx) | Err(idx) => idx,
        };

        let line_start = *self
            .line_offsets
            .get(line_index)
            .unwrap_or(&self.document.text().len());
        self.pointer_boundary((line_start + line_byte_offset).min(self.document.text().len()))
    }

    /// Text shaping can include the CR on the preceding row. Keep the
    /// authored line ending intact when resolving either selection endpoint.
    pub(super) fn pointer_boundary(&self, offset: usize) -> usize {
        let bytes = self.document.text().as_bytes();
        if offset > 0 && bytes.get(offset) == Some(&b'\n') && bytes[offset - 1] == b'\r' {
            offset - 1
        } else {
            offset
        }
    }

    /// Translate a document byte offset to a screen-space point within `bounds`,
    /// resolving which logical line it belongs to and asking that line's layout
    /// for the wrapped position.
    pub(super) fn layout_point_for_offset(
        &self,
        offset: usize,
        bounds: Bounds<Pixels>,
        line_height: Pixels,
    ) -> Option<Point<Pixels>> {
        if self.last_lines.is_empty() || self.line_offsets.is_empty() {
            return Some(point(bounds.left(), bounds.top()));
        }
        let text_len = self.document.text().len();
        let clamped = offset.min(text_len);
        // Find the logical line containing this offset.
        let mut line_index = self.line_offsets.len() - 1;
        for (i, &start) in self.line_offsets.iter().enumerate() {
            if clamped >= start {
                line_index = i;
            } else {
                break;
            }
        }
        let line_start = self.line_offsets[line_index];
        let local_offset = clamped - line_start;
        let line = self.last_lines.get(line_index)?;
        let local = line.position_for_index(local_offset, line_height)?;
        let mut cumulative_y = px(0.);
        for i in 0..line_index {
            cumulative_y += self.line_heights.get(i).copied().unwrap_or(line_height);
        }
        Some(point(
            bounds.left() + local.x,
            bounds.top() + cumulative_y + local.y,
        ))
    }

    /// Start of the grapheme cluster preceding `offset`.
    ///
    /// Grapheme segmentation restarts at every hard line break (the only
    /// cluster containing one is "\r\n", handled explicitly), so scanning from
    /// the current line start gives the same boundary as segmenting the whole
    /// document — the previous implementation did exactly that and cost an
    /// O(document) walk per Backspace / arrow key (~1ms on a 1 MB document).
    pub(super) fn previous_boundary(&self, offset: usize) -> usize {
        let text = self.document.text();
        let offset = clamp_to_text_boundary(text, offset);
        if offset == 0 {
            return 0;
        }
        let scan_start = boundary_scan_start(text, offset);
        if scan_start == offset {
            // The cursor sits right after a line break: the preceding cluster
            // is the break itself, and "\r\n" is a single two-byte cluster.
            return if offset >= 2 && text.as_bytes()[offset - 2] == b'\r' {
                offset - 2
            } else {
                offset - 1
            };
        }
        text[scan_start..offset]
            .grapheme_indices(true)
            .next_back()
            .map(|(idx, _)| scan_start + idx)
            .unwrap_or(scan_start)
    }

    /// Start of the grapheme cluster following `offset` (the first boundary
    /// strictly greater than it). Scans from the current line start; see
    /// [`Self::previous_boundary`].
    pub(super) fn next_boundary(&self, offset: usize) -> usize {
        let text = self.document.text();
        if offset >= text.len() {
            return text.len();
        }
        let scan_start = boundary_scan_start(text, offset);
        text[scan_start..]
            .grapheme_indices(true)
            .map(|(idx, _)| scan_start + idx)
            .find(|&idx| idx > offset)
            .unwrap_or(text.len())
    }

    pub(super) fn offset_from_utf16(&self, offset: usize) -> Option<usize> {
        utf16_offset_to_byte_offset(self.document.text(), offset)
    }

    pub(super) fn offset_to_utf16(&self, offset: usize) -> usize {
        byte_offset_to_utf16_offset(self.document.text(), offset)
    }

    pub(super) fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    pub(super) fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Option<Range<usize>> {
        if range_utf16.start > range_utf16.end {
            return None;
        }
        let start = self.offset_from_utf16(range_utf16.start)?;
        let end = self.offset_from_utf16(range_utf16.end)?;
        self.checked_source_range(&(start..end))
    }

    pub(super) fn relative_range_from_utf16(
        text: &str,
        range_utf16: &Range<usize>,
    ) -> Option<Range<usize>> {
        if range_utf16.start > range_utf16.end {
            return None;
        }
        let start = utf16_offset_to_byte_offset(text, range_utf16.start)?;
        let end = utf16_offset_to_byte_offset(text, range_utf16.end)?;
        text.get(start..end).map(|_| start..end)
    }

    pub(super) fn checked_source_range(&self, range: &Range<usize>) -> Option<Range<usize>> {
        self.document
            .text()
            .get(range.clone())
            .map(|_| range.clone())
    }

    pub(super) fn safe_selected_range(&self) -> Range<usize> {
        self.checked_source_range(&self.selected_range)
            .unwrap_or_else(|| {
                let caret = clamp_to_text_boundary(self.document.text(), self.selected_range.end);
                caret..caret
            })
    }
}

fn next_recovery_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Normal-form canonical path used as the app's single path-identity boundary
/// (tab dedupe, workspace containment) and as the path stored on workspace
/// roots, file-tree entries, sessions, and recent files. The result never
/// carries the Windows verbatim `\\?\` / `\\?\UNC\` prefix unless the path
/// genuinely requires extended-length syntax; paths that cannot be
/// canonicalized fall back to the input unchanged.
pub(super) fn comparable_document_path(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

pub(super) fn path_is_within_workspace(root: &Path, path: &Path) -> bool {
    comparable_document_path(path).starts_with(comparable_document_path(root))
}

pub(super) fn workspace_root_for_document(
    current_root: Option<&Path>,
    document_path: &Path,
) -> Option<PathBuf> {
    if let Some(root) = current_root.filter(|root| path_is_within_workspace(root, document_path)) {
        return Some(comparable_document_path(root));
    }

    document_path.parent().map(comparable_document_path)
}

pub(super) fn scan_result_matches_workspace(requested_root: &Path, current_root: &Path) -> bool {
    comparable_document_path(requested_root) == comparable_document_path(current_root)
}

/// Coalesces file-tree scans: one in flight, plus at most one follow-up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FileTreeScanGate {
    generation: u64,
    in_flight: bool,
    pending: bool,
}

impl FileTreeScanGate {
    /// Bumps the generation. Returns the generation to spawn, or `None` when a
    /// scan is already running (a single follow-up is queued instead).
    pub(super) fn request(&mut self) -> Option<u64> {
        self.generation = self.generation.saturating_add(1);
        if self.in_flight {
            self.pending = true;
            None
        } else {
            self.in_flight = true;
            Some(self.generation)
        }
    }

    /// Ends the in-flight scan. The bool is whether `generation` is still the
    /// latest request. The option is the follow-up generation to spawn.
    pub(super) fn finish(&mut self, generation: u64) -> (bool, Option<u64>) {
        self.in_flight = false;
        let apply = generation == self.generation;
        let follow_up = if self.pending {
            self.pending = false;
            self.generation = self.generation.saturating_add(1);
            self.in_flight = true;
            Some(self.generation)
        } else {
            None
        };
        (apply, follow_up)
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation
    }
}

pub(super) fn file_tree_scan_should_apply(
    generation: u64,
    latest_generation: u64,
    requested_root: &Path,
    current_root: &Path,
) -> bool {
    generation == latest_generation && scan_result_matches_workspace(requested_root, current_root)
}

pub(super) fn workspace_root_needs_reset(
    current_root: &Path,
    has_file_tree: bool,
    next_root: &Path,
) -> bool {
    !has_file_tree || !scan_result_matches_workspace(current_root, next_root)
}

pub(super) fn update_file_tree_collapse_state_from_scan(
    scanned: &io::Result<FileTree>,
    collapsed_paths: &mut HashSet<PathBuf>,
    needs_initial_collapse: &mut bool,
) {
    let Ok(tree) = scanned else {
        return;
    };

    if *needs_initial_collapse {
        *collapsed_paths = tree
            .entries
            .iter()
            .filter(|entry| entry.depth == 0 && entry.kind == FileTreeEntryKind::Directory)
            .map(|entry| entry.path.clone())
            .collect();
        *needs_initial_collapse = false;
    } else {
        collapsed_paths.retain(|path| path.exists());
    }
}

/// Toggles a file-tree folder between collapsed and expanded with strict
/// one-level semantics.
///
/// When expanding a previously-collapsed folder, every descendant directory
/// is recorded as collapsed so only the folder's immediate children become
/// visible — each click drills down exactly one further level instead of
/// opening the whole subtree. When collapsing a previously-expanded folder,
/// the folder itself is recorded as collapsed and the depth-based visibility
/// filter hides its entire subtree.
pub(super) fn toggle_tree_folder(
    folder: &Path,
    tree: &FileTree,
    collapsed_paths: &mut HashSet<PathBuf>,
) {
    if collapsed_paths.remove(folder) {
        // Was collapsed → expanding: reveal only immediate children by
        // collapsing every descendant directory.
        for entry in &tree.entries {
            if entry.kind == FileTreeEntryKind::Directory
                && entry.path != folder
                && entry.path.starts_with(folder)
            {
                collapsed_paths.insert(entry.path.clone());
            }
        }
    } else {
        // Was expanded → collapsing: the depth filter hides the subtree.
        collapsed_paths.insert(folder.to_path_buf());
    }
}

pub(super) fn open_folder_prompt_options(language: Language) -> PathPromptOptions {
    PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(t(language, Msg::PromptOpenFolder).into()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum StartupOpenIntent {
    None,
    Blank,
    File(PathBuf),
    Files(Vec<PathBuf>),
    Folder(PathBuf),
    ConfiguredFolder(PathBuf),
    ConfiguredPathUnavailable,
    Invalid {
        path: PathBuf,
        reason: StartupOpenInvalidReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StartupOpenInvalidReason {
    Missing,
    UnsupportedFile,
    UnsupportedPath,
}

impl StartupOpenInvalidReason {
    fn label(self) -> &'static str {
        match self {
            Self::Missing => "path does not exist",
            Self::UnsupportedFile => "unsupported file type",
            Self::UnsupportedPath => "path is not a file or folder",
        }
    }
}

impl StartupOpenIntent {
    pub(super) fn with_preference(self, preference: &StartupBehavior) -> Self {
        if self != Self::None {
            return self;
        }
        match preference {
            StartupBehavior::RestoreSession => Self::None,
            StartupBehavior::Blank => Self::Blank,
            StartupBehavior::OpenFile(Some(path))
                if path.is_absolute() && is_openable_text_path(path) =>
            {
                Self::File(path.clone())
            }
            StartupBehavior::OpenFolder(Some(path)) if path.is_absolute() => {
                Self::ConfiguredFolder(path.clone())
            }
            StartupBehavior::OpenFile(_) | StartupBehavior::OpenFolder(_) => {
                Self::ConfiguredPathUnavailable
            }
        }
    }

    pub(super) fn from_env_args() -> Self {
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self::from_args(env::args_os().skip(1), &cwd)
    }

    pub(super) fn from_args<I>(args: I, cwd: &Path) -> Self
    where
        I: IntoIterator<Item = OsString>,
    {
        Self::from_paths(
            args.into_iter()
                .map(|arg| resolve_startup_path(PathBuf::from(arg), cwd))
                .collect(),
        )
    }

    pub(super) fn from_paths(mut paths: Vec<PathBuf>) -> Self {
        match paths.as_slice() {
            [] => Self::None,
            [first, ..] if first.is_dir() => Self::Folder(paths.remove(0)),
            [_] => Self::from_path(paths.remove(0)),
            _ => Self::Files(paths),
        }
    }

    pub(super) fn document_paths(&self) -> &[PathBuf] {
        match self {
            Self::File(path) => std::slice::from_ref(path),
            Self::Files(paths) => paths,
            _ => &[],
        }
    }

    pub(super) fn from_path(path: PathBuf) -> Self {
        if path.is_file() {
            if is_openable_text_path(&path) {
                Self::File(path)
            } else {
                Self::Invalid {
                    path,
                    reason: StartupOpenInvalidReason::UnsupportedFile,
                }
            }
        } else if path.is_dir() {
            Self::Folder(path)
        } else if !path.exists() {
            Self::Invalid {
                path,
                reason: StartupOpenInvalidReason::Missing,
            }
        } else {
            Self::Invalid {
                path,
                reason: StartupOpenInvalidReason::UnsupportedPath,
            }
        }
    }
}

pub(super) fn should_restore_session(intent: &StartupOpenIntent) -> bool {
    matches!(intent, StartupOpenIntent::None)
}

/// Collect path-backed open tabs for the session snapshot. Untitled tabs are omitted.
#[cfg(test)]
pub(super) fn session_open_files_from_paths<'a>(
    paths: impl IntoIterator<Item = Option<&'a Path>>,
) -> Vec<PathBuf> {
    paths
        .into_iter()
        .flatten()
        .map(comparable_document_path)
        .collect()
}

pub(super) fn resolve_startup_path(path: PathBuf, cwd: &Path) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    }
}

pub(super) fn startup_open_failure_detail(path: &Path, reason: StartupOpenInvalidReason) -> String {
    format!("{} ({})", path.display(), reason.label())
}

pub(super) fn find_tab_with_document_path(tabs: &[EditorTab], path: &Path) -> Option<usize> {
    let target = comparable_document_path(path);
    tabs.iter()
        .position(|tab| tab.focus_identity().as_ref() == Some(&target))
}
