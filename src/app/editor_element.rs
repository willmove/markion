use super::*;

/// One styled segment of the editor surface's display text: a byte length
/// plus the styling decisions the paint path needs. `kind` carries the
/// theme-mapped token class for data-document highlighting (`None` uses the
/// surface's base style); `marked` marks IME composition bytes (underline
/// overlay, color preserved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RunSegment {
    pub(super) len: usize,
    pub(super) kind: Option<HighlightKind>,
    pub(super) marked: bool,
}

/// Splits `text` into styled segments for the source editor surface.
/// `spans` (whole-file data-document highlighting; their concatenated bytes
/// reproduce `text`) drive token-class boundaries, and `marked_range` (IME
/// composition) overlays an underline split on top while preserving each
/// segment's token color. Without `spans` this degrades to the plain/marked
/// split the surface has always used; focus-mode paragraph dimming is a
/// prose aid and is not composed with token spans.
pub(super) fn build_text_runs(
    text: &str,
    spans: Option<&[HighlightedSpan]>,
    marked_range: Option<&Range<usize>>,
) -> Vec<RunSegment> {
    let text_len = text.len();
    let mut cuts: Vec<usize> = vec![0, text_len];
    if let Some(marked) = marked_range {
        cuts.push(marked.start.min(text_len));
        cuts.push(marked.end.min(text_len));
    }
    // Span end boundaries (cumulative over span text lengths), clamped to the
    // text so a defensive caller can never push out-of-range cuts.
    let mut span_bounds: Vec<(usize, HighlightKind)> = Vec::new();
    if let Some(spans) = spans {
        let mut cursor = 0usize;
        for span in spans {
            cursor += span.text.len();
            span_bounds.push((cursor.min(text_len), span.kind));
        }
        cuts.extend(span_bounds.iter().map(|(end, _)| *end));
    }
    cuts.sort_unstable();
    cuts.dedup();
    // GPUI shapes runs by slicing the text at byte offsets, so every run
    // boundary must fall on a UTF-8 char boundary — DirectWrite panics on a
    // mid-character split. Span lists are reconstructed from the document and
    // should already be aligned, but snap every cut forward defensively so a
    // misaligned span (or marked range) can never split a character. Snapped
    // cuts stay within the text (its own length is a boundary), so the
    // segments still tile exactly [0, text_len].
    for cut in &mut cuts {
        while *cut < text_len && !text.is_char_boundary(*cut) {
            *cut += 1;
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    // Both `cuts` and `span_bounds` are sorted, so a walking index finds the
    // span covering each segment start in O(segments + spans).
    let mut segments: Vec<RunSegment> = Vec::new();
    let mut span_pos = 0usize;
    for pair in cuts.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        while span_pos < span_bounds.len() && span_bounds[span_pos].0 <= start {
            span_pos += 1;
        }
        let kind = span_bounds.get(span_pos).map(|(_, kind)| *kind);
        let marked = marked_range.is_some_and(|marked| start >= marked.start && start < marked.end);
        if let Some(last) = segments.last_mut()
            && last.kind == kind
            && last.marked == marked
        {
            last.len += end - start;
        } else {
            segments.push(RunSegment {
                len: end - start,
                kind,
                marked,
            });
        }
    }
    if segments.is_empty() {
        segments.push(RunSegment {
            len: text_len,
            kind: None,
            marked: false,
        });
    }
    segments
}

pub(super) fn visual_ime_bounds(
    caret: Option<Bounds<Pixels>>,
    surface: Option<Bounds<Pixels>>,
    line_height: Pixels,
) -> Option<Bounds<Pixels>> {
    caret.or_else(|| {
        surface.map(|surface| {
            Bounds::new(
                point(
                    surface.left() + px(PANE_INNER_PADDING),
                    surface.top() + px(PANE_INNER_PADDING),
                ),
                size(px(2.), line_height),
            )
        })
    })
}

pub(super) fn source_ime_bounds(
    start: Point<Pixels>,
    end: Point<Pixels>,
    line_height: Pixels,
) -> Bounds<Pixels> {
    // Wayland asks for the marked range's collapsed start so its candidate
    // window remains fixed while preedit text grows. Preserve that anchor but
    // never return the empty rectangle produced by two identical points:
    // text-input-v3 compositors may treat an empty cursor rectangle as
    // unspecified and fall back to the surface origin. For a cross-row range,
    // first-rect semantics likewise use a caret at the range start.
    let width = if start.y == end.y {
        (end.x - start.x).max(px(2.))
    } else {
        px(2.)
    };
    Bounds::new(start, size(width, line_height))
}

enum TextReplacementRange {
    /// UTF-8 bytes calculated against the current document.
    Editor(Option<Range<usize>>),
    /// UTF-16 offsets reported by the platform text service.
    Platform(Option<Range<usize>>),
}

/// A checked field edit or a text insertion into the gap after a GFM table.
/// Keep the payload distinct from structural bytes for pairs and IME updates.
struct VisualInputEdit {
    range: Range<usize>,
    replacement: String,
    inserted_range_after: Range<usize>,
    selection_after: Range<usize>,
    table_separator: Option<Range<usize>>,
}

/// A restored cursor or a jump from the outline can point at the raw
/// start of a rendered row. Insert at its payload, just as a click would.
/// Explicit edits, replacement selections and ongoing IME ranges are exact.
fn rendered_insertion_range(tab: &EditorTab, range: Range<usize>) -> Range<usize> {
    if !range.is_empty() || range != tab.selected_range || tab.marked_range.is_some() {
        return range;
    }
    let blocks = tab.document.visual_blocks_shared();
    let pos = range.start;
    let Some(index) = blocks
        .partition_point(|block| block.source_span().start <= pos)
        .checked_sub(1)
    else {
        return range;
    };
    let block = &blocks[index];
    if !block.touches_offset(pos) || block.source_island.is_some() || block.editor.is_some() {
        return range;
    }
    if matches!(block.kind, VisualBlockKind::CalloutTitle { .. }) {
        let text = tab.document.text();
        let at = callout_body_caret_target(text, &blocks, index).unwrap_or_else(|| {
            block.source_range.start
                + text[block.source_range.clone()]
                    .trim_end_matches(['\r', '\n'])
                    .len()
        });
        return at..at;
    }
    let prefix = block.block_prefix.as_ref().map(|p| &p.source_range);
    let quote = block
        .quote_context
        .as_ref()
        .and_then(|q| q.marker_ranges.iter().find(|r| r.contains(&pos)));
    if let Some(marker) = quote.or_else(|| prefix.filter(|p| p.contains(&pos))) {
        let end = prefix
            .filter(|p| p.start == marker.end)
            .unwrap_or(marker)
            .end;
        return end..end;
    }
    range
}

fn visual_input_edit(
    tab: &EditorTab,
    range: &Range<usize>,
    input: &str,
) -> Option<VisualInputEdit> {
    let doc = &tab.document;
    if input.is_empty()
        && let Some(start) = tab.cancelled_ime_table_separator(range)
    {
        return Some(VisualInputEdit {
            range: start..range.end,
            replacement: String::new(),
            inserted_range_after: start..start,
            selection_after: start..start,
            table_separator: None,
        });
    }
    if tab.at_visual_table_exit() && range == &tab.selected_range && !input.is_empty() {
        let prefix = if doc.text().contains("\r\n") {
            "\r\n\r\n"
        } else {
            "\n\n"
        };
        return Some(table_continuation_input(range.start, prefix, input));
    }
    if let Some(edit) = doc.direct_visual_block_edit(range.clone(), input) {
        return (doc.validate_visual_block_edit(&edit)
            && doc.text().get(edit.range.clone()).is_some())
        .then_some(VisualInputEdit {
            range: edit.range,
            replacement: edit.replacement,
            inserted_range_after: edit.inserted_range_after,
            selection_after: edit.selection_after,
            table_separator: None,
        });
    }
    if !range.is_empty() || input.is_empty() {
        return None;
    }

    // A table's first gap stop can be *before* its last line ending.
    // The next stop is still a GFM row. Only intervene at those two stops.
    let cursor = range.start;
    let text = doc.text();
    if cursor != text.len() && !text.get(cursor..)?.starts_with(['\r', '\n']) {
        return None;
    }
    let blocks = doc.visual_blocks_shared();
    let index = blocks
        .partition_point(|block| block.source_span().start <= cursor)
        .checked_sub(1)?;
    let gap = &blocks[index];
    let table = blocks.get(index.checked_sub(1)?)?;
    if !matches!(gap.kind, VisualBlockKind::Whitespace)
        || !matches!(table.kind, VisualBlockKind::Table { .. })
        || gap.source_range.start != table.source_range.end
        || gap.quote_context.is_some()
        || cursor > gap.source_range.end
    {
        return None;
    }
    let start = gap.source_range.start;
    let end = gap.source_range.end;
    let whitespace = text.get(start..end)?;
    let mut breaks = whitespace.match_indices('\n').map(|(i, _)| start + i + 1);
    breaks.next()?;
    let second = breaks.next();
    if second.is_some_and(|at| cursor >= at) {
        return None;
    }
    // Reuse an existing writing line. If the gap separates two blocks,
    // leave the authored separator in front of the following block.
    let (at, prefix) = match second {
        Some(at) if end == text.len() || breaks.nth(1).is_some() => (at, ""),
        _ if whitespace.starts_with("\r\n") => (start, "\r\n\r\n"),
        _ => (start, "\n\n"),
    };
    Some(table_continuation_input(at, prefix, input))
}

fn table_continuation_input(at: usize, prefix: &str, input: &str) -> VisualInputEdit {
    let payload = at + prefix.len();
    let caret = payload + input.len();
    VisualInputEdit {
        range: at..at,
        replacement: format!("{prefix}{input}"),
        inserted_range_after: payload..caret,
        selection_after: caret..caret,
        table_separator: Some(at..payload),
    }
}

impl MarkionApp {
    pub(super) fn replace_editor_text(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.replace_input_text(TextReplacementRange::Editor(range), new_text, cx)
    }

    /// Return the inserted payload in the resulting document. A Visual Edit
    /// mutation may add separators or relocate the text within a block.
    fn replace_input_text(
        &mut self,
        requested_range: TextReplacementRange,
        new_text: &str,
        cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        if self.search_focus.is_some() {
            let range_utf16 = match requested_range {
                TextReplacementRange::Platform(range) => range,
                TextReplacementRange::Editor(_) => None,
            };
            self.replace_search_text_utf16(range_utf16, new_text, false, None, cx);
            return None;
        }
        if self.has_text_input_focus() {
            self.push_text_input(new_text, cx);
            return None;
        }

        if let Some(message) = self.active_git_lock_message() {
            self.status = message.into();
            cx.notify();
            return None;
        }

        // The platform derived explicit offsets against the document state it
        // last queried (recorded in `document_input_target`). If the active
        // document's identity or version has moved on — tab switch, external
        // reload, undo, another document occupying the slot — those offsets
        // describe different text and must not be reinterpreted against the
        // current document. A callback without explicit offsets derives its
        // range from the current selection/marked state and cannot carry
        // stale offsets, so it stays on the ordinary checked path.
        let platform_input = matches!(requested_range, TextReplacementRange::Platform(_));
        let current_target = self.active_document_target();
        if matches!(requested_range, TextReplacementRange::Platform(Some(_)))
            && self
                .document_input_target
                .is_some_and(|reported| reported != current_target)
        {
            tracing::error!(
                target: "markion::mutation",
                reported_document = ?self.document_input_target.map(|(id, version)| (id.get(), version)),
                current_document = ?Some((current_target.0.get(), current_target.1)),
                "stale platform text callback rejected before any canonical mutation"
            );
            self.warn_mutation_rejected();
            cx.notify();
            return None;
        }

        let stale_composition = self
            .ime_input_target
            .is_some_and(|target| target != current_target);
        if !platform_input && stale_composition {
            // The editor command has current offsets. End the old composition
            // before choosing a replacement range or its undo group.
            let tab = self.active_tab_mut();
            if tab.marked_range.take().is_some() {
                let intent = tab.pending_text_edit_intent;
                tab.finish_undo_capture();
                tab.pending_text_edit_intent = intent;
            }
            self.ime_input_target = None;
        }

        let visual_edit = matches!(self.rendered_view_mode(), ViewMode::VisualEdit);
        self.begin_visual_input_profile();
        self.reveal_visual_code_at(self.cursor_offset());
        self.active_tab_mut().structured_selection = None;
        self.active_tab_mut().cell_drag_anchor = None;
        let (active_marked_range, committing_ime) = {
            let tab = self.active_tab();
            let active_marked_range = tab
                .marked_range
                .as_ref()
                .and_then(|range| tab.checked_source_range(range));
            let committing_ime = active_marked_range.is_some()
                && tab
                    .undo_capture
                    .as_ref()
                    .is_some_and(|capture| capture.kind == UndoCaptureKind::Ime);
            (active_marked_range, committing_ime)
        };
        // An active composition owns the exact version chain its own updates
        // produced; committing it against any other state is rejected.
        if platform_input && committing_ime && stale_composition {
            tracing::error!(
                target: "markion::mutation",
                composition_target = ?self.ime_input_target.map(|(id, version)| (id.get(), version)),
                current_document = ?Some((current_target.0.get(), current_target.1)),
                "stale IME composition commit rejected; composition reset without mutating text"
            );
            self.warn_mutation_rejected();
            cx.notify();
            return None;
        }
        let at_rendered_caret = visual_edit
            && self.stable_visual_inline
            && !new_text.is_empty()
            && matches!(requested_range, TextReplacementRange::Platform(None));
        let markdown_auto_pair = self.markdown_auto_pair;
        let suppress_typing_transforms = self.suppress_typing_transforms;
        let tab = self.active_tab_mut();
        let range = match requested_range {
            TextReplacementRange::Editor(Some(range))
                if tab.checked_source_range(&range).is_none() =>
            {
                tracing::error!(target: "markion::mutation", ?range, "invalid editor text range");
                self.warn_mutation_rejected();
                cx.notify();
                return None;
            }
            TextReplacementRange::Editor(range) => range,
            TextReplacementRange::Platform(range) => {
                range.and_then(|range| tab.range_from_utf16(&range))
            }
        };
        let mut range = range
            .or(active_marked_range.clone())
            .unwrap_or_else(|| tab.safe_selected_range());

        if at_rendered_caret {
            range = rendered_insertion_range(tab, range);
        }
        let mut paired_text: Option<String> = None;
        let mut pair_selection: Option<Range<usize>> = None;
        let skip_ime_pair =
            suppress_typing_transforms || active_marked_range.is_some() || committing_ime;
        if !skip_ime_pair && matches!(tab.kind(), DocumentKind::Markdown) {
            let text = tab.document.text();
            let action = url_auto_link_action(text, range.clone(), new_text).or_else(|| {
                if markdown_auto_pair {
                    auto_pair_action(text, range.clone(), new_text)
                } else {
                    None
                }
            });
            // The same literal fields own their source in every view. Query
            // the block cache only for a proposed rewrite or delimiter skip.
            if let Some(action) = action
                && !tab
                    .document
                    .visual_editor_field_at(&range)
                    .is_some_and(|field| is_auto_pair_restricted_field(field.kind))
            {
                match action {
                    AutoPairAction::Skip { caret } => {
                        tab.selected_range = caret..caret;
                        tab.selection_reversed = false;
                        cx.notify();
                        return None;
                    }
                    AutoPairAction::Replace {
                        range: pair_range,
                        replacement,
                        selection_after,
                    } => {
                        range = pair_range;
                        paired_text = Some(replacement);
                        pair_selection = Some(selection_after);
                    }
                }
            }
        }
        let new_text = paired_text.as_deref().unwrap_or(new_text);

        let direct_edit = visual_edit
            .then(|| visual_input_edit(tab, &range, new_text))
            .flatten();
        let edit_range = direct_edit
            .as_ref()
            .map_or_else(|| range.clone(), |edit| edit.range.clone());
        let replacement = direct_edit
            .as_ref()
            .map_or_else(|| new_text.to_string(), |edit| edit.replacement.clone());
        let origin = if committing_ime {
            MutationOrigin::ImeComposition
        } else if platform_input {
            MutationOrigin::PlatformTextInput
        } else {
            MutationOrigin::StructuralEdit
        };

        tracing::debug!(
            target: "markion::editing",
            op = "replace_input_text",
            ?origin,
            range = ?edit_range,
            replacement_len = replacement.len(),
            marked = active_marked_range.is_some(),
            "text input replacement"
        );

        let changed = tab
            .document
            .text()
            .get(edit_range.clone())
            .is_some_and(|current| current != replacement);
        let mut applied = false;
        let mut ime_commit: Option<RecentImeCommit> = None;
        if changed {
            let intent = if committing_ime {
                UndoCaptureKind::Ime
            } else {
                tab.pending_text_edit_intent.take().unwrap_or_else(|| {
                    if range.is_empty() && !new_text.is_empty() {
                        UndoCaptureKind::Insert
                    } else {
                        UndoCaptureKind::Atomic
                    }
                })
            };
            let history_range = direct_edit
                .as_ref()
                .map_or_else(|| edit_range.clone(), |_| range.clone());
            let history_replacement = if direct_edit.is_some() {
                new_text
            } else {
                &replacement
            };
            tab.prepare_undo_capture(intent, &history_range, history_replacement, Instant::now());
            if let (Some(edit), Some(capture)) = (direct_edit.as_ref(), tab.undo_capture.as_mut()) {
                capture.next_cursor = edit.selection_after.end;
            }
            let outcome = {
                let tab = self.active_tab_mut();
                let mutation =
                    tab.document
                        .prepare_range_mutation(origin, edit_range.clone(), &replacement);
                tab.document.apply_checked_mutation(mutation)
            };
            match outcome {
                Ok(receipt) => {
                    tracing::debug!(
                        target: "markion::editing",
                        op = "replace_input_text",
                        sequence = receipt.sequence,
                        before_version = receipt.before_version,
                        after_version = receipt.after_version,
                        "canonical edit accepted by checked boundary"
                    );
                    // Only a platform callback can advance its reported target.
                    if platform_input {
                        self.document_input_target =
                            Some((receipt.document, receipt.after_version));
                    }
                    if active_marked_range.is_some() {
                        ime_commit = Some(RecentImeCommit {
                            document: (receipt.document, receipt.after_version),
                            before_version: receipt.before_version,
                            at: Instant::now(),
                        });
                    }
                    applied = true;
                }
                Err(rejection) => {
                    tracing::error!(
                        target: "markion::mutation",
                        sequence = rejection.sequence,
                        reason = ?rejection.reason,
                        expected_version = rejection.expected_version,
                        current_version = rejection.current_version,
                        "text input rejected by checked boundary; document preserved"
                    );
                    self.warn_mutation_rejected();
                    cx.notify();
                    return None;
                }
            }
        }
        let tab = self.active_tab_mut();
        tab.selected_range = match (pair_selection, direct_edit.as_ref()) {
            (Some(sel), Some(edit)) => {
                let opener_len = sel.start.saturating_sub(range.start);
                let inner_len = sel.end.saturating_sub(sel.start);
                let start = edit.inserted_range_after.start + opener_len;
                start..start + inner_len
            }
            (Some(sel), None) => sel,
            (None, Some(edit)) => edit.selection_after.clone(),
            (None, None) => range.start + replacement.len()..range.start + replacement.len(),
        };
        tab.marked_range.take();
        if committing_ime {
            if new_text.is_empty() {
                tab.finish_empty_ime_update();
            } else {
                tab.finish_undo_capture();
            }
            self.ime_input_target = None;
        }
        self.status = t(
            self.language,
            if applied {
                Msg::StatusEditing
            } else {
                Msg::StatusNoEdit
            },
        )
        .into();
        if applied {
            self.after_document_changed(cx);
            if let Some(commit) = ime_commit {
                self.recent_ime_commit = Some(commit);
            }
        }
        cx.notify();
        applied.then(|| {
            direct_edit.map_or_else(
                || edit_range.start..edit_range.start + replacement.len(),
                |edit| edit.inserted_range_after,
            )
        })
    }
}

impl EntityInputHandler for MarkionApp {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        if let Some(field) = self.focused_search_field() {
            let range = field.range_from_utf16(range_utf16);
            actual_range.replace(field.byte_to_utf16(range.start)..field.byte_to_utf16(range.end));
            return field.buffer.get(range).map(ToString::to_string);
        }
        let tab = self.active_tab();
        let range = tab.range_from_utf16(&range_utf16)?;
        let text = tab.document.text().get(range.clone()).map(str::to_string)?;
        actual_range.replace(tab.range_to_utf16(&range));
        // The platform now holds text derived from this exact document
        // generation; subsequent input callbacks are validated against it.
        self.note_document_input_target();
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if let Some(field) = self.focused_search_field() {
            let range = field.selection();
            return Some(UTF16Selection {
                range: field.byte_to_utf16(range.start)..field.byte_to_utf16(range.end),
                reversed: field.cursor < field.anchor,
            });
        }
        let tab = self.active_tab();
        let selected_range = tab.safe_selected_range();
        let selection = UTF16Selection {
            range: tab.range_to_utf16(&selected_range),
            reversed: tab.selection_reversed,
        };
        self.note_document_input_target();
        Some(selection)
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        if let Some(field) = self.focused_search_field() {
            return field
                .marked_range
                .as_ref()
                .map(|range| field.byte_to_utf16(range.start)..field.byte_to_utf16(range.end));
        }
        let tab = self.active_tab();
        tab.marked_range
            .as_ref()
            .and_then(|range| tab.checked_source_range(range))
            .map(|range| tab.range_to_utf16(&range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        if let Some(field) = self.focused_search_field_mut() {
            field.marked_range = None;
            self.input_marked_len = 0;
            return;
        }
        let tab = self.active_tab_mut();
        tab.marked_range = None;
        tab.finish_undo_capture();
        self.input_marked_len = 0;
        // The composition session is over; its version chain is void.
        self.ime_input_target = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_input_text(TextReplacementRange::Platform(range_utf16), new_text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.search_focus.is_some() {
            self.replace_search_text_utf16(
                range_utf16,
                new_text,
                true,
                new_selected_range_utf16,
                cx,
            );
            return;
        }
        if self.has_text_input_focus() {
            self.insert_redirected_text(new_text, true, cx);
            return;
        }

        if let Some(message) = self.active_git_lock_message() {
            self.status = message.into();
            cx.notify();
            return;
        }

        // A live composition owns the version chain its own updates created.
        // If the document moved on underneath it (tab switch, reload, undo,
        // another edit), the pending update is stale: reset the composition
        // without mutating instead of splicing its payload elsewhere. A fresh
        // composition falls back to the same generation check as ordinary
        // input, but only when the platform supplied explicit offsets — an
        // offset-free callback derives its range from current state.
        let current_target = self.active_document_target();
        let composition_active = self.active_tab().marked_range.is_some();
        let stale = if composition_active {
            self.ime_input_target
                .is_some_and(|target| target != current_target)
        } else {
            range_utf16.is_some()
                && self
                    .document_input_target
                    .is_some_and(|reported| reported != current_target)
        };
        if stale {
            tracing::error!(
                target: "markion::mutation",
                composition = composition_active,
                composition_target = ?self.ime_input_target.map(|(id, version)| (id.get(), version)),
                reported_target = ?self.document_input_target.map(|(id, version)| (id.get(), version)),
                current_document = ?Some((current_target.0.get(), current_target.1)),
                "stale IME composition update rejected; composition reset without mutating text"
            );
            self.warn_mutation_rejected();
            cx.notify();
            return;
        }

        let visual_edit = matches!(self.rendered_view_mode(), ViewMode::VisualEdit);
        self.reveal_visual_code_at(self.cursor_offset());
        self.active_tab_mut().structured_selection = None;
        self.active_tab_mut().cell_drag_anchor = None;
        self.begin_visual_input_profile();
        let at_rendered_caret = visual_edit
            && self.stable_visual_inline
            && !new_text.is_empty()
            && range_utf16.is_none();
        let tab = self.active_tab_mut();
        let mut range = range_utf16
            .as_ref()
            .and_then(|range_utf16| tab.range_from_utf16(range_utf16))
            .or_else(|| {
                tab.marked_range
                    .as_ref()
                    .and_then(|range| tab.checked_source_range(range))
            })
            .unwrap_or_else(|| tab.safe_selected_range());
        if at_rendered_caret {
            range = rendered_insertion_range(tab, range);
        }

        let direct_edit = visual_edit
            .then(|| visual_input_edit(tab, &range, new_text))
            .flatten();
        let edit_range = direct_edit
            .as_ref()
            .map_or_else(|| range.clone(), |edit| edit.range.clone());
        let replacement = direct_edit
            .as_ref()
            .map_or_else(|| new_text.to_string(), |edit| edit.replacement.clone());

        tracing::debug!(
            target: "markion::editing",
            op = "ime_composition_mark",
            range = ?edit_range,
            replacement_len = replacement.len(),
            "IME composition update"
        );

        let changed = tab
            .document
            .text()
            .get(edit_range.clone())
            .is_some_and(|current| current != replacement);
        let mut applied = false;
        if changed {
            let history_range = direct_edit
                .as_ref()
                .map_or_else(|| edit_range.clone(), |_| range.clone());
            let history_replacement = if direct_edit.is_some() {
                new_text
            } else {
                &replacement
            };
            tab.prepare_undo_capture(
                UndoCaptureKind::Ime,
                &history_range,
                history_replacement,
                Instant::now(),
            );
            if let Some(separator) = direct_edit
                .as_ref()
                .and_then(|edit| edit.table_separator.clone())
            {
                tab.remember_ime_table_separator(separator);
            }
            if let (Some(edit), Some(capture)) = (direct_edit.as_ref(), tab.undo_capture.as_mut()) {
                capture.next_cursor = edit.selection_after.end;
            }
            let outcome = {
                let tab = self.active_tab_mut();
                let mutation = tab.document.prepare_range_mutation(
                    MutationOrigin::ImeComposition,
                    edit_range.clone(),
                    &replacement,
                );
                tab.document.apply_checked_mutation(mutation)
            };
            match outcome {
                Ok(receipt) => {
                    tracing::debug!(
                        target: "markion::editing",
                        op = "ime_composition_mark",
                        sequence = receipt.sequence,
                        before_version = receipt.before_version,
                        after_version = receipt.after_version,
                        "IME composition edit accepted by checked boundary"
                    );
                    applied = true;
                }
                Err(rejection) => {
                    tracing::error!(
                        target: "markion::mutation",
                        sequence = rejection.sequence,
                        reason = ?rejection.reason,
                        expected_version = rejection.expected_version,
                        current_version = rejection.current_version,
                        "IME composition update rejected by checked boundary; document preserved"
                    );
                    self.warn_mutation_rejected();
                    cx.notify();
                    return;
                }
            }
        }
        let tab = self.active_tab_mut();
        let marked_after = direct_edit.as_ref().map_or_else(
            || {
                (!replacement.is_empty())
                    .then_some(edit_range.start..edit_range.start + replacement.len())
            },
            |edit| {
                (!edit.inserted_range_after.is_empty()).then_some(edit.inserted_range_after.clone())
            },
        );
        tab.marked_range = marked_after;
        tab.selected_range = if let Some(edit) = direct_edit.as_ref() {
            edit.selection_after.clone()
        } else {
            new_selected_range_utf16
                .as_ref()
                .and_then(|range_utf16| EditorTab::relative_range_from_utf16(new_text, range_utf16))
                .map(|new_range| new_range.start + range.start..new_range.end + range.start)
                .unwrap_or_else(|| range.start + replacement.len()..range.start + replacement.len())
        };
        // The composition (if any remains) now owns the chain through the
        // current version; a commit or later update is validated against it.
        let composition_continues = tab.marked_range.is_some();
        if !composition_continues {
            tab.finish_empty_ime_update();
        }
        let target = self.active_document_target();
        self.ime_input_target = composition_continues.then_some(target);
        self.document_input_target = Some(target);
        self.status = if composition_continues {
            t(self.language, Msg::StatusComposing).into()
        } else {
            SharedString::default()
        };
        if applied {
            self.after_document_changed(cx);
        }
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if let Some(field) = self.focused_search_field() {
            let field_index = match self.search_focus {
                Some(SearchField::Find) => 0,
                Some(SearchField::Replace) => 1,
                Some(SearchField::Git(index)) => index + 2,
                Some(SearchField::GitSetup(index)) => index + 8,
                Some(SearchField::GitCommit) => 7,
                None => return None,
            };
            let field_bounds = self.search_field_bounds[field_index]?;
            let range = field.range_from_utf16(range_utf16);
            let text_width = |end: usize| {
                field.buffer[..clamp_search_boundary(&field.buffer, end)]
                    .chars()
                    .map(|ch| if ch.is_ascii() { 7. } else { 12. })
                    .sum::<f32>()
            };
            let left = field_bounds.left() + px(8. + text_width(range.start));
            let right = field_bounds.left() + px(8. + text_width(range.end));
            return Some(Bounds::from_corners(
                point(left, field_bounds.top() + px(4.)),
                point(right.max(left + px(2.)), field_bounds.bottom() - px(4.)),
            ));
        }
        self.note_document_input_target();
        let tab = self.active_tab();
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            if let Some(source_range) = tab.range_from_utf16(&range_utf16)
                && let Some((marked_range, marked_bounds)) = &tab.visual_marked_range_bounds
                && source_range.start <= marked_range.end
                && source_range.end >= marked_range.start
            {
                return Some(*marked_bounds);
            }
            return visual_ime_bounds(
                tab.visual_caret_bounds,
                tab.visual_input_bounds,
                px(self.typography_metrics().preview_row_line_height),
            );
        }
        if tab.last_lines.is_empty() {
            return None;
        }
        let range = tab.range_from_utf16(&range_utf16)?;
        let line_height = tab.line_height;
        // AppKit may ask for a first rect before the new preedit has
        // been painted. The old line still maps the insertion point, but
        // it cannot map glyphs beyond its previous end. Anchor queries
        // within the active mark to that insertion point across frames.
        if let Some(marked) = &tab.marked_range
            && range.start >= marked.start
            && range.end <= marked.end
        {
            let anchor = tab.layout_point_for_offset(marked.start, bounds, line_height)?;
            return Some(source_ime_bounds(anchor, anchor, line_height));
        }
        let start = tab.layout_point_for_offset(range.start, bounds, line_height)?;
        let end = tab.layout_point_for_offset(range.end, bounds, line_height)?;
        Some(source_ime_bounds(start, end, line_height))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        if let Some(field) = self.focused_search_field() {
            let field_index = match self.search_focus {
                Some(SearchField::Find) => 0,
                Some(SearchField::Replace) => 1,
                Some(SearchField::Git(index)) => index + 2,
                Some(SearchField::GitSetup(index)) => index + 8,
                Some(SearchField::GitCommit) => 7,
                None => return None,
            };
            let bounds = self.search_field_bounds[field_index]?;
            let mut width = 0f32;
            let relative = f32::from(point.x - bounds.left() - px(8.)).max(0.);
            let mut byte = 0;
            for ch in field.buffer.chars() {
                let next = width + if ch.is_ascii() { 7. } else { 12. };
                if relative < (width + next) / 2. {
                    break;
                }
                width = next;
                byte += ch.len_utf8();
            }
            return Some(field.byte_to_utf16(byte));
        }
        let tab = self.active_tab();
        if tab.last_lines.is_empty() {
            return None;
        }
        let utf8_index = tab.index_for_mouse_position(point);
        Some(tab.offset_to_utf16(utf8_index))
    }
}

pub(super) struct EditorElement {
    pub(super) app: gpui::Entity<MarkionApp>,
    pub(super) typewriter_boundary_space: Pixels,
}

pub(super) struct PrepaintState {
    lines: Vec<WrappedLine>,
    line_offsets: Vec<usize>,
    line_heights: Vec<Pixels>,
    line_tops: Vec<Pixels>,
    cursors: Vec<PaintQuad>,
    search_highlights: Vec<PaintQuad>,
    selections: Vec<PaintQuad>,
}

// The final prefix is the bottom of the last row. Keep rows touching either
// clip edge, matching the glyph paint pass even for partially wrapped lines.
fn source_clip_lines(tops: &[Pixels], top: Pixels, bottom: Pixels) -> Range<usize> {
    if tops.len() < 2 || bottom <= top {
        return 0..0;
    }
    let start = tops[1..].partition_point(|y| *y < top);
    let end = tops[..tops.len() - 1].partition_point(|y| *y <= bottom);
    start..end
}

struct SourcePaintRows<'a> {
    lines: &'a [WrappedLine],
    offsets: &'a [usize],
    tops: &'a [Pixels],
    visible: Range<usize>,
}

fn editor_range_paint_quads(
    range: Range<usize>,
    color: Rgba,
    rows: &SourcePaintRows<'_>,
    bounds: Bounds<Pixels>,
    line_height: Pixels,
    text_len: usize,
) -> Vec<PaintQuad> {
    let mut quads = Vec::new();
    let start = range.start.min(text_len);
    let end = range.end.min(text_len);
    let line_offsets = rows.offsets;
    for line_index in rows.visible.clone() {
        let line = &rows.lines[line_index];
        let line_start = line_offsets.get(line_index).copied().unwrap_or(end);
        let line_end = line_offsets
            .get(line_index + 1)
            .map(|&next| next.saturating_sub(1))
            .unwrap_or(text_len);
        if line_start > end || line_end < start {
            continue;
        }
        let line_len = line_end.saturating_sub(line_start);
        let local_start = start
            .max(line_start)
            .saturating_sub(line_start)
            .min(line_len);
        let local_end = end.min(line_end).saturating_sub(line_start).min(line_len);
        let start_pos = line
            .position_for_index(local_start, line_height)
            .unwrap_or_default();
        let end_pos = line
            .position_for_index(local_end, line_height)
            .unwrap_or(start_pos);
        let y = bounds.top() + rows.tops[line_index];
        if start_pos.y == end_pos.y {
            let width = (end_pos.x - start_pos.x).max(px(2.));
            quads.push(fill(
                Bounds::new(
                    point(bounds.left() + start_pos.x, y + start_pos.y),
                    size(width, line_height),
                ),
                color,
            ));
        } else {
            quads.push(fill(
                Bounds::from_corners(
                    point(bounds.left() + start_pos.x, y + start_pos.y),
                    point(bounds.right(), y + start_pos.y + line_height),
                ),
                color,
            ));
            quads.push(fill(
                Bounds::from_corners(
                    point(bounds.left(), y + end_pos.y),
                    point(
                        bounds.left() + end_pos.x.max(px(2.)),
                        y + end_pos.y + line_height,
                    ),
                ),
                color,
            ));
        }
    }
    quads
}

impl Element for EditorElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        // Measure the editor's height from the wrapped text layout so soft
        // wrapped lines are fully scrollable. A plain `line_count *
        // line_height` reservation undercounts wrapped lines and clips the
        // bottom of the document. Wrap boundaries only depend on the font, so
        // a single plain run measures identically to the styled paint runs and
        // hits the same per-line layout cache.
        let text_style = window.text_style();
        let line_height = window.line_height();
        let app_entity = self.app.clone();
        let layout_id =
            window.request_measured_layout(style, move |known, available, window, cx| {
                let width = known.width.unwrap_or(match available.width {
                    gpui::AvailableSpace::Definite(width) => width,
                    _ => px(0.),
                });
                let app = app_entity.read(cx);
                let line_count = app.active_tab().document.line_count();
                let fallback = size(width, line_height * line_count as f32);
                if app.active_tab().document.text().is_empty() || width <= px(0.) {
                    return size(width, line_height);
                }
                let font_size = text_style.font_size.to_pixels(window.rem_size());
                // Skip the whole-document measure when nothing that affects the
                // wrapped height has changed since the last pass. The family
                // follows the active tab's kind: data documents render in the
                // code font slot, prose in the editor slot.
                let measured_font_family = if app.active_document_kind().uses_code_font() {
                    app.resolved_font_families.code.clone()
                } else {
                    app.resolved_font_families.editor.clone()
                };
                let cache_key = MeasuredHeightKey {
                    version: app.active_tab().document.version(),
                    wrap_width: width,
                    font_size,
                    line_height,
                    font_family: measured_font_family,
                };
                if let Some((key, height)) = app.active_tab().measured_height_cache.borrow().clone()
                    && key == cache_key
                {
                    return size(width, height);
                }
                let text = app.shared_document_text();
                let run = TextRun {
                    len: text.len(),
                    font: text_style.font(),
                    color: text_style.color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let height = window
                    .text_system()
                    .shape_text(text, font_size, &[run], Some(width), None)
                    .map(|lines| {
                        lines
                            .iter()
                            .map(|line| line.size(line_height).height)
                            .fold(px(0.), |total, height| total + height)
                    });
                match height {
                    Ok(height) => {
                        let height = height.max(line_height);
                        *app.active_tab().measured_height_cache.borrow_mut() =
                            Some((cache_key, height));
                        size(width, height)
                    }
                    Err(_) => fallback,
                }
            });
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let app = self.app.read(cx);
        let tab = app.active_tab();
        let is_empty = tab.document.text().is_empty();
        let marked_range = tab.marked_range.clone();
        let cursor_offset = tab.cursor_offset();
        let selected_range = tab.selected_range.clone();
        let text: SharedString = if is_empty {
            if tab
                .document_kind()
                .is_some_and(DocumentKind::bypasses_markdown_pipeline)
            {
                SharedString::from(t(app.language, Msg::EditorPlaceholderSource))
            } else {
                SharedString::from("Type Markdown here...")
            }
        } else {
            // Cached per document version; avoids copying the whole document
            // text on every frame.
            tab.shared_document_text()
        };
        let text_len = tab.document.text().len();
        let display_text = text;
        let style = window.text_style();
        let text_color = if is_empty {
            gpui::hsla(0., 0., 0.47, 0.67)
        } else {
            style.color
        };
        let run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        // Whole-file token spans for data documents (memoized per version by
        // the tab). Empty/absent for Markdown-kind tabs, which keep the
        // plain / marked-range / focus-mode runs below.
        let data_spans: Option<std::sync::Arc<Vec<HighlightedSpan>>> = if is_empty {
            None
        } else {
            match tab.document_tab().map(DocumentTabState::kind) {
                Some(kind) if kind.uses_whole_file_highlight() => {
                    let spans = tab.document_tab().map(|tab| tab.data_highlight_spans());
                    spans.filter(|spans| !spans.is_empty())
                }
                _ => None,
            }
        };
        // Token colors follow the active app theme's lightness (the tokens
        // paint straight onto the editor background), not the code-theme
        // preference reserved for preview code blocks with their own panel.
        let code_colors = app_theme_code_palette(&app.active_theme_definition());
        let runs = if let Some(spans) = data_spans.as_deref() {
            // Token-colored runs with the IME marked range overlaid as an
            // underline split (the composition keeps its token color). Colors
            // come from the same code-palette token classes as fenced code
            // blocks — no second color table.
            build_text_runs(&display_text, Some(spans), marked_range.as_ref())
                .into_iter()
                .filter(|segment| segment.len > 0)
                .map(|segment| {
                    let color = match segment.kind {
                        Some(kind) => code_colors.token_color(kind).into(),
                        None => text_color,
                    };
                    TextRun {
                        len: segment.len,
                        font: style.font(),
                        color,
                        background_color: None,
                        underline: if segment.marked {
                            Some(UnderlineStyle {
                                color: Some(color),
                                thickness: px(1.0),
                                wavy: false,
                            })
                        } else {
                            None
                        },
                        strikethrough: None,
                    }
                })
                .collect()
        } else if let Some(marked_range) = marked_range.as_ref() {
            vec![
                TextRun {
                    len: marked_range.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked_range.end - marked_range.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: display_text.len().saturating_sub(marked_range.end),
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect()
        } else if app.focus_mode && !is_empty {
            let focus_range = tab.document.paragraph_range_at(cursor_offset);
            let muted_color = if app.theme == AppTheme::Ink {
                gpui::hsla(218., 0.18, 0.72, 0.42)
            } else {
                gpui::hsla(215., 0.16, 0.42, 0.38)
            };
            vec![
                TextRun {
                    len: focus_range.start,
                    color: muted_color,
                    ..run.clone()
                },
                TextRun {
                    len: focus_range.end.saturating_sub(focus_range.start),
                    ..run.clone()
                },
                TextRun {
                    len: display_text.len().saturating_sub(focus_range.end),
                    color: muted_color,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect()
        } else {
            vec![run]
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        // shape_text splits on `\n` and wraps each logical line to the editor
        // width, giving us one WrappedLine per source line.
        let wrap_width = bounds.size.width;
        let lines = window
            .text_system()
            .shape_text(
                display_text.clone(),
                font_size,
                &runs,
                Some(wrap_width),
                None,
            )
            .map(|lines| lines.into_iter().collect::<Vec<_>>())
            .unwrap_or_default();

        // Byte offset at the start of each logical line in the document,
        // cached per document version — rebuilding it is an O(document) scan.
        let line_offsets: Vec<usize> = if is_empty {
            Vec::new()
        } else {
            tab.shared_line_offsets().as_ref().clone()
        };

        let line_heights: Vec<Pixels> = lines
            .iter()
            .map(|line| line.size(line_height).height)
            .collect();

        // Compute wrapped line positions once. A full selection used to sum
        // every preceding height again for each highlighted line.
        let mut line_tops = Vec::with_capacity(line_heights.len() + 1);
        let mut top = px(0.);
        line_tops.push(top);
        for height in &line_heights {
            top += *height;
            line_tops.push(top);
        }
        let clip = window.content_mask().bounds;
        let visible = source_clip_lines(
            &line_tops,
            clip.top() - bounds.top(),
            clip.bottom() - bounds.top(),
        );

        let mut cursors = Vec::new();
        let mut search_highlights = Vec::new();
        let mut selections = Vec::new();

        // Convert a document byte offset into a screen-space point by finding
        // the logical line that contains it and asking its layout for the
        // wrapped position within that line.
        let offset_to_point = |offset: usize| -> Option<(usize, Point<Pixels>)> {
            if is_empty || lines.is_empty() {
                return None;
            }
            let clamped = offset.min(text_len);
            let line_index = line_offsets
                .partition_point(|start| *start <= clamped)
                .saturating_sub(1);
            let line = lines.get(line_index)?;
            let local_offset = clamped - line_offsets.get(line_index)?;
            let local = line.position_for_index(local_offset, line_height)?;
            Some((
                line_index,
                point(
                    bounds.left() + local.x,
                    bounds.top() + line_tops[line_index] + local.y,
                ),
            ))
        };

        if selected_range.is_empty() {
            if let Some((_line_index, pos)) = offset_to_point(cursor_offset) {
                cursors.push(fill(
                    Bounds::new(pos, size(px(2.), line_height)),
                    rgb(0x2563eb),
                ));
            } else if is_empty {
                cursors.push(fill(
                    Bounds::new(
                        point(bounds.left(), bounds.top()),
                        size(px(2.), line_height),
                    ),
                    rgb(0x2563eb),
                ));
            }
        } else {
            // Build a selection quad for each logical line that the selection
            // range intersects.
            let start = selected_range.start;
            let end = selected_range.end;
            for line_index in visible.clone() {
                let line = &lines[line_index];
                let line_start = line_offsets.get(line_index).copied().unwrap_or(end);
                let line_end = line_offsets
                    .get(line_index + 1)
                    .map(|&next| next.saturating_sub(1))
                    .unwrap_or(text_len);
                if line_start >= end || line_end < start {
                    continue;
                }
                let line_len = line_end - line_start;
                let sel_start = start.max(line_start) - line_start;
                // The selection may cover this line's trailing newline; clamp
                // to the line text (position_for_index(len + 1) has no glyph)
                // and widen the final quad instead.
                let includes_newline = end > line_end && line_end < text_len;
                let sel_end = (end.min(line_end + 1) - line_start).min(line_len);

                let start_pos = line
                    .position_for_index(sel_start, line_height)
                    .unwrap_or_default();
                let mut end_pos = line
                    .position_for_index(sel_end, line_height)
                    .unwrap_or(start_pos);
                if includes_newline {
                    end_pos.x += px(5.);
                }

                let line_top = bounds.top() + line_tops[line_index];
                let selection_color = rgba(0x2563eb30);
                if start_pos.y == end_pos.y {
                    // Selection stays on one wrap row: a single quad from the
                    // start to the end position.
                    let top = line_top + start_pos.y;
                    selections.push(fill(
                        Bounds::from_corners(
                            point(bounds.left() + start_pos.x, top),
                            point(bounds.left() + end_pos.x, top + line_height),
                        ),
                        selection_color,
                    ));
                } else {
                    // Selection crosses wrap rows: highlight to the right edge
                    // on the first row, every full row in between, and up to
                    // the end position on the last row.
                    let start_top = line_top + start_pos.y;
                    selections.push(fill(
                        Bounds::from_corners(
                            point(bounds.left() + start_pos.x, start_top),
                            point(bounds.right(), start_top + line_height),
                        ),
                        selection_color,
                    ));
                    let end_top = line_top + end_pos.y;
                    if end_top > start_top + line_height {
                        selections.push(fill(
                            Bounds::from_corners(
                                point(bounds.left(), start_top + line_height),
                                point(bounds.right(), end_top),
                            ),
                            selection_color,
                        ));
                    }
                    selections.push(fill(
                        Bounds::from_corners(
                            point(bounds.left(), end_top),
                            point(bounds.left() + end_pos.x, end_top + line_height),
                        ),
                        selection_color,
                    ));
                }
            }
        }

        if app.search_visible && !matches!(app.rendered_view_mode(), ViewMode::Read) {
            let palette = app.palette();
            let rows = SourcePaintRows {
                lines: &lines,
                offsets: &line_offsets,
                tops: &line_tops,
                visible,
            };
            for (index, target) in app.search_matches.iter().enumerate() {
                let SearchTarget::Source(found) = target else {
                    continue;
                };
                let color = if app.current_search_index == Some(index) {
                    palette.search_current
                } else {
                    palette.search_match
                };
                search_highlights.extend(editor_range_paint_quads(
                    found.range.clone(),
                    color,
                    &rows,
                    bounds,
                    line_height,
                    text_len,
                ));
            }
        }

        PrepaintState {
            lines,
            line_offsets,
            line_heights,
            line_tops,
            cursors,
            search_highlights,
            selections,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.app.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.app.clone()),
            cx,
        );
        let line_height = window.line_height();
        // Only paint lines that intersect the visible clip region (the scroll
        // container's content mask). `WrappedLine::paint` walks every glyph on
        // the CPU even when the glyphs are ultimately masked out, so painting
        // the off-screen lines of a large document costs a full walk of the
        // whole text every frame; skipping them makes paint O(visible lines).
        let visible = window.content_mask().bounds;
        let indices = source_clip_lines(
            &prepaint.line_tops,
            visible.top() - bounds.top(),
            visible.bottom() - bounds.top(),
        );
        for index in indices {
            let top = bounds.top() + prepaint.line_tops[index];
            prepaint.lines[index]
                .paint(
                    point(bounds.left(), top),
                    line_height,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
        }
        for highlight in prepaint.search_highlights.drain(..) {
            window.paint_quad(highlight);
        }
        for selection in prepaint.selections.drain(..) {
            window.paint_quad(selection);
        }
        if focus_handle.is_focused(window) {
            for cursor in prepaint.cursors.drain(..) {
                window.paint_quad(cursor);
            }
        }
        let lines = std::mem::take(&mut prepaint.lines);
        let line_offsets = std::mem::take(&mut prepaint.line_offsets);
        let line_heights = std::mem::take(&mut prepaint.line_heights);
        let line_tops = std::mem::take(&mut prepaint.line_tops);
        let typewriter_boundary_space = self.typewriter_boundary_space;
        self.app.update(cx, |app, cx| {
            let typewriter_source_active = app.typewriter_mode
                && matches!(app.rendered_view_mode(), ViewMode::Edit | ViewMode::Split);
            let completion_open = app.emoji_completer.is_some();
            let tab = app.active_tab_mut();
            let source_layout_key = SourceLayoutKey {
                version: tab.document.version(),
                wrap_width: bounds.size.width,
                line_height,
            };
            let layout_changed = tab.source_layout_key != Some(source_layout_key);
            tab.last_lines = lines;
            tab.line_offsets = line_offsets;
            tab.line_heights = line_heights;
            tab.line_tops = line_tops;
            tab.source_layout_key = Some(source_layout_key);
            let bounds_changed = tab.last_bounds != Some(bounds);
            tab.last_bounds = Some(bounds);
            tab.line_height = line_height;
            let boundary_space_changed = tab.source_typewriter_inset != typewriter_boundary_space;
            tab.source_typewriter_inset = typewriter_boundary_space;
            if typewriter_source_active && (layout_changed || boundary_space_changed) {
                tab.request_typewriter_recenter(TypewriterSurface::Source);
            }
            let reveal = std::mem::take(&mut tab.source_caret_reveal_pending);
            let (scrolled, typewriter_following) = if typewriter_source_active {
                tab.reconcile_source_typewriter()
            } else {
                (reveal && tab.reveal_source_caret(bounds), false)
            };
            if layout_changed {
                tab.sync_scroll_state.invalidate_geometry();
            }
            // The scroll handle changed after this frame's bounds were computed.
            // Invalidate after paint so the next frame uses the new origin.
            if scrolled || (completion_open && bounds_changed) {
                cx.defer_in(window, |_, _, cx| cx.notify());
            }
            if layout_changed || typewriter_following {
                cx.notify();
            }
            if scrolled && sync_scroll_is_active(app.rendered_view_mode(), app.sync_scroll) {
                app.reconcile_sync_scroll(cx);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_clip_lines_keeps_partial_wraps_and_clip_edges() {
        let tops = [0., 20., 100., 120., 140.].map(px);
        assert_eq!(source_clip_lines(&tops, px(32.), px(78.)), 1..2);
        assert_eq!(source_clip_lines(&tops, px(20.), px(100.)), 0..3);
        assert_eq!(source_clip_lines(&tops, px(101.), px(123.)), 2..4);
        assert!(source_clip_lines(&tops, px(150.), px(200.)).is_empty());
        assert!(source_clip_lines(&tops, px(-30.), px(-1.)).is_empty());
        assert!(source_clip_lines(&[], px(0.), px(40.)).is_empty());
        assert!(source_clip_lines(&[px(0.)], px(0.), px(40.)).is_empty());
    }

    #[test]
    fn source_clip_lines_bounds_a_large_selection_near_the_document_end() {
        let tops: Vec<_> = (0..=100_000).map(|i| px(i as f32 * 20.)).collect();
        assert_eq!(
            source_clip_lines(&tops, px(1_999_601.), px(2_000_000.)),
            99_980..100_000
        );
    }

    fn span(text: &str, kind: HighlightKind) -> HighlightedSpan {
        HighlightedSpan {
            text: text.to_string(),
            kind,
        }
    }

    fn total_len(segments: &[RunSegment]) -> usize {
        segments.iter().map(|segment| segment.len).sum()
    }

    #[test]
    fn text_runs_without_spans_match_the_plain_and_marked_split() {
        let text = "hello world";
        let segments = build_text_runs(text, None, None);
        assert_eq!(
            segments,
            vec![RunSegment {
                len: 11,
                kind: None,
                marked: false
            }]
        );

        // IME marked range splits plain/marked/plain, exactly like the
        // run-splitting the surface has always applied.
        let marked = 2..7;
        let segments = build_text_runs(text, None, Some(&marked));
        assert_eq!(
            segments,
            vec![
                RunSegment {
                    len: 2,
                    kind: None,
                    marked: false
                },
                RunSegment {
                    len: 5,
                    kind: None,
                    marked: true
                },
                RunSegment {
                    len: 4,
                    kind: None,
                    marked: false
                },
            ]
        );
    }

    #[test]
    fn text_runs_split_at_span_boundaries_and_keep_total_length() {
        let text = "# note\nkey = 1\n";
        let spans = [
            span("# note", HighlightKind::Comment),
            span("\n", HighlightKind::Plain),
            span("key = ", HighlightKind::Plain),
            span("1", HighlightKind::Number),
            span("\n", HighlightKind::Plain),
        ];
        let segments = build_text_runs(text, Some(&spans), None);
        assert_eq!(total_len(&segments), text.len());
        assert_eq!(
            segments,
            vec![
                RunSegment {
                    len: 6,
                    kind: Some(HighlightKind::Comment),
                    marked: false
                },
                // Adjacent Plain spans merge into one segment.
                RunSegment {
                    len: 7,
                    kind: Some(HighlightKind::Plain),
                    marked: false
                },
                RunSegment {
                    len: 1,
                    kind: Some(HighlightKind::Number),
                    marked: false
                },
                RunSegment {
                    len: 1,
                    kind: Some(HighlightKind::Plain),
                    marked: false
                },
            ]
        );
    }

    #[test]
    fn text_runs_overlay_the_marked_range_on_top_of_span_colors() {
        let text = "key = \"value\"";
        let spans = [
            span("key = ", HighlightKind::Plain),
            span("\"value\"", HighlightKind::String),
        ];
        // The composition range starts inside the plain run and ends inside
        // the string run: both split at the marked edges, and marked segments
        // keep their token color.
        let marked = 4..11;
        let segments = build_text_runs(text, Some(&spans), Some(&marked));
        assert_eq!(total_len(&segments), text.len());
        assert_eq!(
            segments,
            vec![
                RunSegment {
                    len: 4,
                    kind: Some(HighlightKind::Plain),
                    marked: false
                },
                RunSegment {
                    len: 2,
                    kind: Some(HighlightKind::Plain),
                    marked: true
                },
                RunSegment {
                    len: 5,
                    kind: Some(HighlightKind::String),
                    marked: true
                },
                RunSegment {
                    len: 2,
                    kind: Some(HighlightKind::String),
                    marked: false
                },
            ]
        );
    }

    #[test]
    fn text_runs_clamp_out_of_range_marked_ranges_and_cover_empty_text() {
        let text = "ab";
        let spans = [span("ab", HighlightKind::Keyword)];
        // A defensively out-of-range marked range clamps instead of
        // panicking; the full keyword span stays covered.
        let marked = 1..99;
        let segments = build_text_runs(text, Some(&spans), Some(&marked));
        assert_eq!(total_len(&segments), 2);
        assert_eq!(
            segments,
            vec![
                RunSegment {
                    len: 1,
                    kind: Some(HighlightKind::Keyword),
                    marked: false
                },
                RunSegment {
                    len: 1,
                    kind: Some(HighlightKind::Keyword),
                    marked: true
                },
            ]
        );

        // Empty text yields a single zero-length plain segment (the caller's
        // placeholder path never reaches here, but the invariant holds).
        let segments = build_text_runs("", None, None);
        assert_eq!(
            segments,
            vec![RunSegment {
                len: 0,
                kind: None,
                marked: false
            }]
        );
    }

    /// Even a misaligned span list — whose cumulative byte ends drift inside
    /// a multi-byte character, as the CRLF reconstruction bug produced — must
    /// never split a run mid-character: cuts snap forward to char boundaries
    /// and the segments still tile the whole text (GPUI's DirectWrite shaping
    /// panics otherwise).
    #[test]
    fn text_runs_snap_misaligned_span_cuts_to_char_boundaries() {
        // Source has CRLF; the span list is what the buggy CRLF-less
        // reconstruction used to emit (missing the `\r` bytes), so its
        // cumulative end at 5 lands inside `置` (bytes 3..6).
        let text = "a\r\n置b";
        assert!(!text.is_char_boundary(5));
        let drifted = [
            span("a", HighlightKind::Plain),
            span("\n", HighlightKind::Plain),
            span("置", HighlightKind::String),
            span("b", HighlightKind::String),
        ];
        let segments = build_text_runs(text, Some(&drifted), None);
        assert_eq!(
            total_len(&segments),
            text.len(),
            "segments still tile the text"
        );
        let mut offset = 0usize;
        for segment in &segments {
            assert!(
                text.is_char_boundary(offset),
                "segment boundary {offset} must be a char boundary"
            );
            offset += segment.len;
        }
        assert!(offset == text.len() && text.is_char_boundary(offset));
    }
}
