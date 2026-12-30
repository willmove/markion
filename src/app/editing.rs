use std::ops::Range;

use gpui::PathBuilder;

use super::*;
use crate::ui::icon::{Icon, icon};

/// Only local, document-relative Markdown destinations belong to the tab
/// loader. Check the decoded reference before joining it to a saved path.
fn relative_markdown_link(url: &str) -> Option<PathBuf> {
    let path = url.split(['?', '#']).next()?;
    if path.is_empty() || path.contains(':') || path.starts_with(['/', '\\']) {
        return None;
    }
    let relative = markion::resolve_local_reference(Path::new(""), path)?;
    if relative.has_root()
        || relative.to_str()?.contains(':')
        || !markion::is_markdown_path(&relative)
    {
        return None;
    }
    Some(relative)
}

#[cfg(test)]
#[test]
fn relative_markdown_link_decodes_once_and_ignores_external_destinations() {
    assert_eq!(
        relative_markdown_link("guides/Hello%20%2520.MD?view=1#chapter"),
        Some(PathBuf::from("guides").join("Hello %20.MD"))
    );
    assert_eq!(
        relative_markdown_link("../中文.markdown#目录"),
        Some(PathBuf::from("../中文.markdown"))
    );
    for url in [
        "#title.md",
        "https://example.org/a.md",
        "//host/a.md",
        "file:///a.md",
        "C:/a.md",
        "%2Fabs.md",
        "C%3A/file.md",
        "picture.png",
    ] {
        assert!(relative_markdown_link(url).is_none(), "{url}");
    }
}

fn non_simple_anchor_range(
    text: &str,
    document: &MarkdownDocument,
    cursor: usize,
) -> Option<Range<usize>> {
    let blocks = document.visual_blocks_shared();
    let range = blocks
        .iter()
        .filter(|b| b.touches_offset(cursor))
        .find_map(|block| {
            block.reveal_groups.iter().find_map(|group| {
                if group.kind != markion::VisualRevealKind::InlineHtml {
                    return None;
                }
                let contains =
                    group.source_range.contains(&cursor) || cursor == group.source_range.end;
                contains.then(|| group.source_range.clone())
            })
        })?;
    let slice = text.get(range.clone())?;
    let trimmed = slice.trim_start();
    if trimmed.len() < 2 || !trimmed[..2].eq_ignore_ascii_case("<a") {
        return None;
    }
    if simple_html_anchor_at(slice, 0).is_some() {
        return None;
    }
    Some(range)
}

fn inline_math_payload(authored: &str) -> String {
    let mut body = authored.trim();
    if let Some(stripped) = body.strip_prefix("$$") {
        body = stripped;
    } else if let Some(stripped) = body.strip_prefix('$') {
        body = stripped;
    }
    if let Some(stripped) = body.strip_suffix("$$") {
        body = stripped;
    } else if let Some(stripped) = body.strip_suffix('$') {
        body = stripped;
    }
    body.to_string()
}

fn wrap_inline_math_payload(authored: &str, payload: &str) -> String {
    let trimmed = authored.trim();
    if trimmed.starts_with("$$") && trimmed.ends_with("$$") {
        format!("$${payload}$$")
    } else {
        format!("${payload}$")
    }
}

fn overlay_selection(text: &str, cursor: usize, anchor: usize) -> Range<usize> {
    let len = text.len();
    let cursor = cursor.min(len);
    let anchor = anchor.min(len);
    cursor.min(anchor)..cursor.max(anchor)
}

fn place_overlay_caret(
    text: &str,
    cursor: &mut usize,
    anchor: &mut usize,
    offset: usize,
    extend: bool,
    click_count: usize,
) {
    let offset = clamp_search_boundary(text, offset);
    if click_count >= 3 {
        *anchor = 0;
        *cursor = text.len();
    } else if click_count == 2 {
        let word = search_word_range(text, offset);
        *anchor = word.start;
        *cursor = word.end;
    } else {
        *cursor = offset;
        if !extend {
            *anchor = offset;
        }
    }
}

fn move_overlay_buffer(
    text: &mut String,
    cursor: &mut usize,
    anchor: &mut usize,
    movement: SearchCaretMove,
) {
    *cursor = clamp_search_boundary(text, *cursor);
    *anchor = clamp_search_boundary(text, *anchor);
    let selection = overlay_selection(text, *cursor, *anchor);
    match movement {
        SearchCaretMove::Left => {
            *cursor = if selection.is_empty() {
                previous_search_boundary(text, *cursor)
            } else {
                selection.start
            };
            *anchor = *cursor;
        }
        SearchCaretMove::Right => {
            *cursor = if selection.is_empty() {
                next_search_boundary(text, *cursor)
            } else {
                selection.end
            };
            *anchor = *cursor;
        }
        SearchCaretMove::Home => {
            *cursor = 0;
            *anchor = 0;
        }
        SearchCaretMove::End => {
            *cursor = text.len();
            *anchor = *cursor;
        }
        SearchCaretMove::SelectLeft => {
            *cursor = previous_search_boundary(text, *cursor);
        }
        SearchCaretMove::SelectRight => {
            *cursor = next_search_boundary(text, *cursor);
        }
        SearchCaretMove::SelectAll => {
            *anchor = 0;
            *cursor = text.len();
        }
    }
}

fn insert_overlay_buffer(
    text: &mut String,
    cursor: &mut usize,
    anchor: &mut usize,
    marked: usize,
    inserted: &str,
) {
    *cursor = clamp_search_boundary(text, *cursor);
    *anchor = clamp_search_boundary(text, *anchor);
    let selection = overlay_selection(text, *cursor, *anchor);
    let composition_start = cursor.saturating_sub(marked.min(*cursor));
    let start = composition_start.min(selection.start);
    let end = (*cursor).max(selection.end);
    let start = clamp_search_boundary(text, start);
    let end = clamp_search_boundary(text, end.max(start));
    text.replace_range(start..end, inserted);
    *cursor = start + inserted.len();
    *anchor = *cursor;
}

fn backspace_overlay_buffer(
    text: &mut String,
    cursor: &mut usize,
    anchor: &mut usize,
    marked: usize,
) {
    *cursor = clamp_search_boundary(text, *cursor);
    *anchor = clamp_search_boundary(text, *anchor);
    if marked > 0 {
        let start = cursor.saturating_sub(marked.min(*cursor));
        text.replace_range(start..*cursor, "");
        *cursor = start;
        *anchor = start;
        return;
    }
    let selection = overlay_selection(text, *cursor, *anchor);
    let range = if selection.is_empty() {
        previous_search_boundary(text, *cursor)..*cursor
    } else {
        selection
    };
    text.replace_range(range.clone(), "");
    *cursor = range.start;
    *anchor = *cursor;
}

fn delete_overlay_buffer(text: &mut String, cursor: &mut usize, anchor: &mut usize) {
    *cursor = clamp_search_boundary(text, *cursor);
    *anchor = clamp_search_boundary(text, *anchor);
    let selection = overlay_selection(text, *cursor, *anchor);
    let range = if selection.is_empty() {
        *cursor..next_search_boundary(text, *cursor)
    } else {
        selection
    };
    text.replace_range(range.clone(), "");
    *cursor = range.start;
    *anchor = *cursor;
}

fn extend_overlay_caret(text: &str, cursor: &mut usize, offset: usize) {
    *cursor = clamp_search_boundary(text, offset);
}

fn stable_opaque_token_range(
    document: &MarkdownDocument,
    cursor: usize,
    forward: bool,
) -> Option<Range<usize>> {
    let blocks = document.visual_blocks_shared();
    for block in blocks.iter().filter(|b| b.touches_offset(cursor)) {
        for group in &block.reveal_groups {
            let opaque = match group.kind {
                markion::VisualRevealKind::Escape
                | markion::VisualRevealKind::Entity
                | markion::VisualRevealKind::Emoji => true,
                markion::VisualRevealKind::InlineHtml => {
                    let slice = document
                        .text()
                        .get(group.source_range.clone())
                        .unwrap_or("");
                    let compact: String = slice.chars().filter(|ch| !ch.is_whitespace()).collect();
                    compact.eq_ignore_ascii_case("<br>")
                        || compact.eq_ignore_ascii_case("<br/>")
                        || compact.eq_ignore_ascii_case("<br />")
                }
                _ => false,
            };
            if !opaque {
                continue;
            }
            let range = &group.source_range;
            let hit = if forward {
                cursor >= range.start && cursor < range.end
            } else {
                cursor > range.start && cursor <= range.end
            };
            if hit {
                return Some(range.clone());
            }
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResolvedVisualNavigation {
    source_offset: usize,
    line_index: Option<usize>,
}

pub(super) fn visual_block_transform(block: &VisualBlock) -> Option<BlockTransform> {
    match &block.kind {
        VisualBlockKind::Heading { level } => Some(BlockTransform::Heading(*level)),
        VisualBlockKind::Paragraph | VisualBlockKind::Whitespace => Some(BlockTransform::Text),
        VisualBlockKind::ListItem {
            ordered, checked, ..
        } => Some(if checked.is_some() {
            BlockTransform::TaskList
        } else if *ordered {
            BlockTransform::NumberedList
        } else {
            BlockTransform::BulletedList
        }),
        VisualBlockKind::BlockQuote => Some(BlockTransform::Quote),
        VisualBlockKind::CodeBlock { .. } => Some(BlockTransform::CodeBlock),
        VisualBlockKind::Rule => Some(BlockTransform::Divider),
        VisualBlockKind::Table { .. } => Some(BlockTransform::Table),
        _ => None,
    }
}

fn table_equalize_target(tab: &EditorTab, block: &VisualBlock) -> Option<(usize, Vec<u8>)> {
    if block.quote_context.is_some()
        || !matches!(block.editor, Some(VisualBlockEditor::Table { .. }))
    {
        return None;
    }
    let VisualBlockKind::Table { rows, .. } = &block.kind else {
        return None;
    };
    let column_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let percents = equal_column_percents(column_count)?;
    let block_source = tab.document.text().get(block.source_range.clone())?;
    let table_offset = block.source_range.start + table_column_width_prefix_len(block_source);
    tab.document
        .can_set_table_column_widths_at(table_offset, column_count)
        .then_some((table_offset, percents))
}

fn block_menu_insertion_range(
    tab: &EditorTab,
    blocks: &[VisualBlock],
    target: &BlockTarget,
) -> Option<Range<usize>> {
    let (_, block) = validate_block_target(tab.document.version(), blocks, target).ok()?;
    if matches!(block.kind, VisualBlockKind::Whitespace) {
        let caret = tab.cursor_offset();
        return markion::block_edit::empty_paragraph_range(tab.document.text(), block, caret)
            .map(|_| caret..caret);
    }
    if block.source_island.is_some()
        || block.editor.is_some()
        || !matches!(
            block.kind,
            VisualBlockKind::Paragraph
                | VisualBlockKind::Heading { .. }
                | VisualBlockKind::ListItem { .. }
                | VisualBlockKind::BlockQuote
                | VisualBlockKind::DefinitionTerm
                | VisualBlockKind::DefinitionDetail
                | VisualBlockKind::FootnoteDefinition { .. }
        )
    {
        return None;
    }
    if let Some(selection) = visual_selection_format_target_for_block(tab, blocks, target) {
        return Some(selection.range);
    }
    let caret = tab.cursor_offset();
    if tab.selected_range.is_empty()
        && block.editable_runs.iter().any(|run| {
            !run.conservative_fallback
                && run.math.is_none()
                && run.html_image.is_none()
                && run.content_range.start <= caret
                && caret <= run.content_range.end
        })
    {
        return Some(caret..caret);
    }
    let authored = tab.document.text().get(block.source_range.clone())?;
    let end = block.source_range.start + authored.trim_end_matches(['\r', '\n']).len();
    Some(end..end)
}

pub(super) fn visual_selection_format_target_for_block(
    tab: &EditorTab,
    blocks: &[VisualBlock],
    target: &BlockTarget,
) -> Option<VisualSelectionFormatTarget> {
    let selection = &tab.selected_range;
    if selection.is_empty() {
        return None;
    }
    let (_, block) = validate_block_target(tab.document.version(), blocks, target).ok()?;
    visual_inline_format_target(tab, block, selection)
}

fn visual_inline_format_target(
    tab: &EditorTab,
    block: &VisualBlock,
    selection: &Range<usize>,
) -> Option<VisualSelectionFormatTarget> {
    if selection.start > selection.end
        || !tab.document.text().is_char_boundary(selection.start)
        || !tab.document.text().is_char_boundary(selection.end)
    {
        return None;
    }
    if selection.is_empty()
        && markion::block_edit::empty_paragraph_range(tab.document.text(), block, selection.start)
            .is_some()
    {
        return Some(VisualSelectionFormatTarget {
            document_instance: tab.document.instance_id(),
            document_version: tab.document.version(),
            range: selection.clone(),
            block_id: block.id,
        });
    }
    if let Some(VisualBlockEditor::Table { cells }) = block.editor.as_ref() {
        let inside_cell = cells.iter().any(|cell| {
            cell.field.source_range.start <= selection.start
                && cell.field.source_range.end >= selection.end
        });
        if block.source_island.is_none() && inside_cell {
            return Some(VisualSelectionFormatTarget {
                document_instance: tab.document.instance_id(),
                document_version: tab.document.version(),
                range: selection.clone(),
                block_id: block.id,
            });
        }
        return None;
    }
    if block.source_island.is_some()
        || !block.editable_runs.iter().any(|run| {
            !run.conservative_fallback
                && run.math.is_none()
                && run.html_image.is_none()
                && run.content_range.start <= selection.start
                && run.content_range.end >= selection.end
        })
    {
        return None;
    }
    Some(VisualSelectionFormatTarget {
        document_instance: tab.document.instance_id(),
        document_version: tab.document.version(),
        range: selection.clone(),
        block_id: block.id,
    })
}

fn visual_link_source_range(
    text: &str,
    block: &VisualBlock,
    offset: usize,
) -> Option<Range<usize>> {
    if !block.editable_runs.iter().any(|run| {
        run.content_range.contains(&offset)
            && matches!(
                run.navigation,
                Some(VisualNavigationTarget::Url(_) | VisualNavigationTarget::Heading { .. })
            )
    }) {
        return None;
    }
    block
        .reveal_groups
        .iter()
        .filter(|group| {
            group
                .content_ranges
                .iter()
                .any(|range| range.contains(&offset))
        })
        .find(|group| match group.kind {
            markion::VisualRevealKind::Link => true,
            markion::VisualRevealKind::InlineHtml => text
                .get(group.source_range.clone())
                .and_then(|authored| authored.as_bytes().get(..3))
                .is_some_and(|prefix| {
                    prefix[..2].eq_ignore_ascii_case(b"<a")
                        && (prefix[2].is_ascii_whitespace() || prefix[2] == b'>')
                }),
            _ => false,
        })
        .map(|group| group.source_range.clone())
}

fn converted_clipboard_markdown(html: Option<&str>, text: &str) -> String {
    let tsv = markion_html_import::tsv_to_markdown(text);
    if let Some(html) = html {
        let markdown = markion_html_import::html_to_markdown(html);
        // A rectangular tab grid in the plain-text flavor is a spreadsheet
        // copy; if the HTML flavor lost the grid (an unfamiliar dialect),
        // the TSV table is the faithful conversion.
        if !markdown.is_empty() && (tsv.is_none() || contains_gfm_table(&markdown)) {
            return markdown;
        }
    }
    tsv.unwrap_or_else(|| text.to_owned())
}

fn is_gfm_delimiter_row(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('|')
        && line.contains('-')
        && line.chars().all(|ch| matches!(ch, '|' | '-' | ':' | ' '))
}

fn contains_gfm_table(markdown: &str) -> bool {
    markdown.lines().any(is_gfm_delimiter_row)
}

/// A pasted Markdown fragment that starts (or ends) with a GFM table only
/// parses as a table when the table owns whole lines, so text sharing the
/// caret's line is pushed into its own paragraph with a blank line.
fn separate_pasted_tables(insertion: &str, line_before: &str, line_after: &str) -> String {
    let mut lines = insertion.lines();
    let starts_with_table = lines
        .next()
        .is_some_and(|line| line.trim_start().starts_with('|'))
        && lines.next().is_some_and(is_gfm_delimiter_row);
    let ends_with_table = insertion
        .lines()
        .last()
        .is_some_and(|line| line.trim_start().starts_with('|'))
        && contains_gfm_table(insertion);
    let mut result = String::with_capacity(insertion.len() + 4);
    if starts_with_table && !line_before.trim().is_empty() {
        result.push_str("\n\n");
    }
    result.push_str(insertion);
    if ends_with_table && !line_after.trim().is_empty() {
        result.push_str("\n\n");
    }
    result
}

impl MarkionApp {
    pub(super) fn document_overlay_anchor(&self, block_index: Option<usize>) -> Point<Pixels> {
        let tab = self.active_tab();
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            return tab
                .last_bounds
                .and_then(|bounds| {
                    tab.layout_point_for_offset(tab.cursor_offset(), bounds, tab.line_height)
                })
                .map(|position| position + point(px(0.), tab.line_height))
                .unwrap_or_else(|| point(px(24.), px(62.)));
        }
        let block = block_index.and_then(|index| tab.visual_list.bounds_for_item(index));
        // A context action can belong to a different block than the preserved caret.
        let caret = tab.visual_caret_bounds.filter(|_| {
            block_index.is_none_or(|index| {
                visual_block_index_for_offset(
                    &tab.document.visual_blocks_shared(),
                    tab.cursor_offset(),
                    tab.document.text().len(),
                ) == Some(index)
            })
        });
        overlay::overlay_anchor(caret, block, tab.visual_input_bounds)
            .unwrap_or_else(|| point(px(24.), px(62.)))
    }

    pub(super) fn selection_toolbar_target(&self) -> Option<(usize, VisualSelectionFormatTarget)> {
        let tab = self.active_tab();
        if !self.selection_toolbar_enabled
            || self.selection_toolbar_suppressed
            || !matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            || tab.is_image()
            || tab.is_selecting()
            || tab.structured_selection.is_some()
            || tab.marked_range.is_some()
            || self.block_menu.is_some()
            || self.slash_commands.is_some()
            || self.emoji_completer.is_some()
            || self.link_editor.is_some()
            || self.token_editor.is_some()
            || self.active_menu.is_some()
            || self.file_tree_context_menu.is_some()
            || self.editor_context_menu.is_some()
            || self.preview_context_menu.is_some()
            || self.tab_context_menu.is_some()
            || self.visual_table_menu.is_some()
            || self.code_language_menu.is_some()
            || self.recovery_manager.is_some()
            || self.preferences_panel_open
            || self.ai_ui.open
            || self.workspace_switcher_open
            || self.search_visible
            || self.about_dialog_open
            || self.diagram_zoom.is_some()
            || self.markdown_reference_open
            || self.examples_gallery.is_some()
            || self.git_ui.center_open
            || self.git_ui.settings.is_some()
            || self.git_ui.onboarding.is_some()
            || self.git_ui.inspection.is_some()
            || (self.git_ui.conflict.is_some() && self.git_ui.conflict_surface_open)
        {
            return None;
        }
        let selected = tab.safe_selected_range();
        if selected.is_empty() {
            return None;
        }
        let blocks = tab.document.visual_blocks_shared();
        let index =
            visual_block_index_for_offset(&blocks, selected.start, tab.document.text().len())?;
        let target = BlockTarget::from_block(tab.document.version(), &blocks[index]);
        let selection = visual_selection_format_target_for_block(tab, &blocks, &target)?;
        Some((index, selection))
    }

    pub(super) fn activate_selection_toolbar_action(
        &mut self,
        action: SelectionFormatAction,
        captured: VisualSelectionFormatTarget,
        cx: &mut Context<Self>,
    ) {
        let Some((_, current)) = self.selection_toolbar_target() else {
            cx.notify();
            return;
        };
        if current != captured {
            cx.notify();
            return;
        }
        match action {
            SelectionFormatAction::Bold => self.apply_markdown_format(
                MarkdownFormat::Bold,
                self.tr(Msg::StatusFmtBold).into(),
                cx,
            ),
            SelectionFormatAction::Italic => self.apply_markdown_format(
                MarkdownFormat::Italic,
                self.tr(Msg::StatusFmtItalic).into(),
                cx,
            ),
            SelectionFormatAction::InlineCode => self.apply_markdown_format(
                MarkdownFormat::InlineCode,
                self.tr(Msg::StatusFmtInlineCode).into(),
                cx,
            ),
            SelectionFormatAction::Strikethrough => self.apply_markdown_format(
                MarkdownFormat::Strikethrough,
                self.tr(Msg::ItemStrikethrough).into(),
                cx,
            ),
            SelectionFormatAction::Link => self.open_link_editor(cx),
        }
    }

    pub(super) fn sync_slash_command_state(&mut self, cx: &mut Context<Self>) {
        let query = if self.slash_commands_enabled
            && !self.active_tab().is_image()
            && self.block_menu.is_none()
            && self.recovery_manager.is_none()
            && self.link_editor.is_none()
            && self.token_editor.is_none()
            && matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().selected_range.is_empty()
            && self.active_tab().marked_range.is_none()
        {
            slash_query_at(
                self.active_tab().document.text(),
                self.active_tab().cursor_offset(),
                self.active_tab().document.version(),
            )
            .filter(|query| {
                // The marker is inside its owning block even when the caret
                // sits exactly on a payload boundary. Reuse the versioned
                // derivation rather than parsing Markdown for the popup.
                self.active_tab()
                    .document
                    .visual_blocks_shared()
                    .iter()
                    .find(|block| block.source_span().contains(&query.source_range.start))
                    .is_some_and(|block| {
                        block.source_island.is_none()
                            && block.editor.is_none()
                            && matches!(
                                block.kind,
                                VisualBlockKind::Paragraph
                                    | VisualBlockKind::Heading { .. }
                                    | VisualBlockKind::ListItem { .. }
                                    | VisualBlockKind::BlockQuote
                                    | VisualBlockKind::DefinitionTerm
                                    | VisualBlockKind::DefinitionDetail
                                    | VisualBlockKind::FootnoteDefinition { .. }
                                    | VisualBlockKind::Whitespace
                            )
                    })
            })
        } else {
            None
        };
        let Some(query) = query else {
            if self.slash_commands.take().is_some() {
                cx.notify();
            }
            return;
        };
        if self.dismissed_slash_query.as_ref() == Some(&query) {
            if self.slash_commands.take().is_some() {
                cx.notify();
            }
            return;
        }
        self.dismissed_slash_query = None;
        if let Some(state) = &mut self.slash_commands
            && state.query == query
        {
            let count = localized_slash_commands(self.language, &query.query).len();
            state.selected = state.selected.min(count.saturating_sub(1));
            return;
        }
        self.slash_commands = Some(SlashCommandState { query, selected: 0 });
        cx.notify();
    }

    pub(super) fn move_slash_selection(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let Some(state) = &mut self.slash_commands else {
            return false;
        };
        let count = localized_slash_commands(self.language, &state.query.query).len();
        if count == 0 {
            return false;
        }
        state.selected = if forward {
            (state.selected + 1) % count
        } else if state.selected == 0 {
            count - 1
        } else {
            state.selected - 1
        };
        cx.notify();
        true
    }

    pub(super) fn confirm_selected_slash_command(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(state) = self.slash_commands.clone() else {
            return false;
        };
        let commands = localized_slash_commands(self.language, &state.query.query);
        let Some(command) = commands.get(state.selected).copied() else {
            return false;
        };
        self.execute_slash_command(state.query, command, cx);
        true
    }

    pub(super) fn execute_slash_command(
        &mut self,
        query: SlashQuery,
        command: SlashPaletteCommand,
        cx: &mut Context<Self>,
    ) {
        if !self.slash_commands_enabled || !self.supports_markdown_editing() {
            self.slash_commands = None;
            cx.notify();
            return;
        }
        let block_command = match command {
            SlashPaletteCommand::Block(command) => command,
            _ => SlashCommand::Text,
        };
        let edit = match slash_command_edit(
            self.active_tab().document.text(),
            self.active_tab().document.version(),
            &query,
            block_command,
        ) {
            Ok(edit) => edit,
            Err(error) => {
                self.report_block_edit_error(error, cx);
                return;
            }
        };
        if matches!(command, SlashPaletteCommand::Block(_)) {
            self.apply_exact_block_edit(edit, p1_t(self.language, P1Msg::SlashCommands).into(), cx);
            return;
        }

        self.dismissed_slash_query = Some(query.clone());
        self.open_palette_insertion_editor(query.source_range, command, None, cx);
    }

    fn open_palette_insertion_editor(
        &mut self,
        source_range: Range<usize>,
        command: SlashPaletteCommand,
        selected_text: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_palette_insertion_editor_with_target(
            source_range,
            command,
            selected_text,
            None,
            cx,
        );
    }

    fn open_palette_insertion_editor_with_target(
        &mut self,
        source_range: Range<usize>,
        command: SlashPaletteCommand,
        selected_text: Option<String>,
        block_below: Option<BlockTarget>,
        cx: &mut Context<Self>,
    ) {
        let document_version = self.active_tab().document.version();
        self.slash_commands = None;
        self.emoji_completer = None;
        self.input_marked_len = 0;
        match command {
            SlashPaletteCommand::Link | SlashPaletteCommand::Image => {
                self.token_editor = None;
                self.link_editor = Some(LinkEditorState {
                    kind: if command == SlashPaletteCommand::Image {
                        LinkEditorKind::Image
                    } else {
                        LinkEditorKind::Link
                    },
                    source_range,
                    document_version,
                    label: selected_text
                        .unwrap_or_else(|| slash_command_label(self.language, command)),
                    url: String::new(),
                    title: String::new(),
                    field: LinkEditorField::Url,
                    html_anchor: false,
                    cursor: 0,
                    anchor: 0,
                    block_below,
                });
            }
            SlashPaletteCommand::Formula => {
                self.link_editor = None;
                let draft = selected_text.unwrap_or_default();
                let cursor = draft.len();
                self.token_editor = Some(TokenEditorState {
                    kind: TokenEditorKind::MathPayload,
                    source_range,
                    document_version,
                    draft,
                    cursor,
                    anchor: 0,
                    block_below,
                });
            }
            SlashPaletteCommand::Block(_) => unreachable!(),
        }
        cx.notify();
    }

    pub(super) fn sync_emoji_completer_state(&mut self, cx: &mut Context<Self>) {
        if self.slash_commands.is_some() {
            if self.emoji_completer.take().is_some() {
                cx.notify();
            }
            return;
        }
        let query = if self.supports_markdown_editing()
            && self.link_editor.is_none()
            && self.token_editor.is_none()
            && matches!(
                self.rendered_view_mode(),
                ViewMode::Edit | ViewMode::VisualEdit
            )
            && self.active_tab().selected_range.is_empty()
            && self.active_tab().marked_range.is_none()
        {
            let tab = self.active_tab();
            let caret = tab.cursor_offset();
            emoji_query_at(tab.document.text(), caret, tab.document.version()).filter(|_| {
                !tab.document
                    .visual_editor_field_at(&(caret..caret))
                    .is_some_and(|field| is_auto_pair_restricted_field(field.kind))
            })
        } else {
            None
        };
        let Some(query) = query else {
            if self.emoji_completer.take().is_some() {
                cx.notify();
            }
            return;
        };
        if self.dismissed_emoji_query.as_ref() == Some(&query) {
            if self.emoji_completer.take().is_some() {
                cx.notify();
            }
            return;
        }
        self.dismissed_emoji_query = None;
        let count = emoji_shortcodes_matching(&query.query).len();
        if let Some(state) = &mut self.emoji_completer
            && state.query == query
        {
            state.selected = state.selected.min(count.saturating_sub(1));
            return;
        }
        self.emoji_completer = Some(EmojiCompleterState { query, selected: 0 });
        cx.notify();
    }

    pub(super) fn move_emoji_selection(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let Some(state) = &mut self.emoji_completer else {
            return false;
        };
        let count = emoji_shortcodes_matching(&state.query.query).len();
        if count == 0 {
            return false;
        }
        state.selected = if forward {
            (state.selected + 1) % count
        } else if state.selected == 0 {
            count - 1
        } else {
            state.selected - 1
        };
        cx.notify();
        true
    }

    pub(super) fn page_emoji_selection(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(state) = &mut self.emoji_completer else {
            return;
        };
        let pages = emoji_shortcodes_matching(&state.query.query)
            .len()
            .div_ceil(EMOJI_PALETTE_LIMIT);
        if pages <= 1 {
            return;
        }
        let current = state.selected / EMOJI_PALETTE_LIMIT;
        let next = if forward {
            (current + 1) % pages
        } else {
            (current + pages - 1) % pages
        };
        state.selected = next * EMOJI_PALETTE_LIMIT;
        cx.notify();
    }

    pub(super) fn confirm_selected_emoji(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(state) = self.emoji_completer.clone() else {
            return false;
        };
        let matches = emoji_shortcodes_matching(&state.query.query);
        let Some((name, _)) = matches.get(state.selected).copied() else {
            return false;
        };
        self.execute_emoji_completion(state.query, name, cx);
        true
    }

    pub(super) fn execute_emoji_completion(
        &mut self,
        query: EmojiQuery,
        name: &str,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() {
            return;
        }
        let Some(replacement) = emoji_confirm_replacement(name) else {
            return;
        };
        let end = query.source_range.start + replacement.len();
        self.apply_exact_block_edit(
            BlockEdit {
                document_version: query.document_version,
                range: query.source_range,
                replacement,
                selection_after: end..end,
            },
            p1_t(self.language, P1Msg::EmojiShortcodes).into(),
            cx,
        );
    }

    pub(super) fn toggle_visual_task_checkbox(
        &mut self,
        block_index: usize,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            return;
        }
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let Some(block) = blocks.get(block_index) else {
            return;
        };
        let Some(prefix) = block.block_prefix.clone() else {
            return;
        };
        let cursor = tab.cursor_offset();
        let prefix_revealed = prefix.source_range.contains(&cursor)
            || cursor == prefix.source_range.end
            || (block.editable_runs.is_empty()
                && (block.source_range.contains(&cursor) || cursor == block.source_range.end));
        if !self.stable_visual_inline && prefix_revealed {
            return;
        }
        let Some((range, replacement)) = task_checkbox_toggle(tab.document.text(), &prefix) else {
            return;
        };
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let mutation = {
            let tab = self.active_tab_mut();
            tab.document
                .prepare_range_mutation(MutationOrigin::StructuralEdit, range, &replacement)
        };
        if self
            .apply_document_mutation("toggle_task_checkbox", mutation)
            .is_none()
        {
            cx.notify();
            return;
        }
        self.commit_undo_snapshot(snapshot);
        let tab = self.active_tab_mut();
        tab.marked_range = None;
        self.status = t(self.language, Msg::StatusEditing).into();
        self.after_document_changed(cx);
        cx.notify();
    }

    pub(super) fn open_visual_block_menu(
        &mut self,
        target: BlockTarget,
        anchor: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(presentation) = self.block_menu_presentation_for_target(&target) else {
            if self.dismiss_visual_block_menu() {
                cx.notify();
            }
            return;
        };
        let selected = self.active_tab().safe_selected_range();
        let selection_copy = (!selected.is_empty()).then_some(selected);
        let selection_format = {
            let tab = self.active_tab();
            let blocks = tab.document.visual_blocks_shared();
            visual_selection_format_target_for_block(tab, &blocks, &target)
        };
        let insertion_range = block_menu_insertion_range(
            self.active_tab(),
            &self.active_tab().document.visual_blocks_shared(),
            &target,
        );
        self.visual_table_menu = None;
        self.visual_menu_scroll_dismiss_accum = 0.0;
        let (context, is_fenced_code, can_wrap_table, quoted_table) = self
            .active_tab()
            .document
            .visual_blocks_shared()
            .iter()
            .find(|block| block.id == target.block_id)
            .map(|block| {
                let context = match block.kind {
                    VisualBlockKind::Table { .. } => BlockMenuContext::Table,
                    VisualBlockKind::Image { .. } => BlockMenuContext::Image,
                    VisualBlockKind::Heading { level } => BlockMenuContext::Heading(level),
                    VisualBlockKind::Paragraph => BlockMenuContext::Paragraph,
                    VisualBlockKind::MathBlock { .. } => BlockMenuContext::Math,
                    VisualBlockKind::CodeBlock {
                        diagram_source: Some(_),
                        ..
                    } => BlockMenuContext::Diagram,
                    VisualBlockKind::CodeBlock { .. } => BlockMenuContext::Code,
                    _ => BlockMenuContext::Block,
                };
                let fenced_code = matches!(block.kind, VisualBlockKind::CodeBlock { .. })
                    && block.quote_context.is_none()
                    && matches!(
                        &block.editor,
                        Some(VisualBlockEditor::Code { payload, .. })
                            if payload.kind == VisualEditorFieldKind::CodePayload
                    );
                let can_wrap_table = presentation.current == Some(BlockTransform::Table)
                    && block.quote_context.is_none()
                    && block.list_depth == 0;
                (
                    context,
                    fenced_code,
                    can_wrap_table,
                    context == BlockMenuContext::Table && block.quote_context.is_some(),
                )
            })
            .unwrap_or((BlockMenuContext::Block, false, false, false));
        let is_table = context == BlockMenuContext::Table;
        let empty_paragraph_offset = self
            .active_tab()
            .document
            .visual_blocks_shared()
            .iter()
            .find(|block| block.id == target.block_id)
            .and_then(|block| {
                let tab = self.active_tab();
                [
                    tab.cursor_offset(),
                    whitespace_navigation_offset(
                        block.source_range.clone(),
                        tab.document.text(),
                        true,
                    ),
                ]
                .into_iter()
                .find(|offset| {
                    markion::block_edit::empty_paragraph_range(tab.document.text(), block, *offset)
                        .is_some()
                })
            });
        self.block_menu = Some(BlockMenuState {
            owner: self.active_document_target(),
            source_expanded: self.active_tab().is_visual_source_expanded(target.block_id),
            quoted_table,
            order: Default::default(),
            target,
            from_grip: false,
            editing_context: None,
            scroll: ScrollHandle::new(),
            selection_copy,
            selection_format,
            is_image: presentation.is_image,
            is_table,
            can_equalize_table_columns: presentation.can_equalize_table_columns,
            can_wrap_table,
            is_fenced_code,
            image_object_selected: false,
            anchor,
            root_selected: 0,
            submenu_selected: 0,
            submenu_focused: false,
            suppressed_hover: None,
            keyboard_navigation: false,
            pointer_position: None,
            submenu_scroll: ScrollHandle::new(),
            geometry: Rc::new(RefCell::new(BlockMenuGeometry::default())),
            context,
            insertion_range,
            empty_paragraph_offset,
            table_context: None,
            submenu: None,
        });
        if let Some(menu) = &mut self.block_menu {
            menu.root_selected = menu.root_items().iter().position(|item| {
                matches!(item, BlockMenuItem::Transform(transform) if Some(*transform) == presentation.current)
            }).unwrap_or(0);
        }
        self.slash_commands = None;
        self.emoji_completer = None;
        self.preview_context_menu = None;
        self.editor_context_menu = None;
        self.file_tree_context_menu = None;
        self.tab_context_menu = None;
        self.active_menu = None;
        self.link_editor = None;
        self.token_editor = None;
        cx.notify();
    }

    pub(super) fn open_visual_edit_context_menu(
        &mut self,
        target: BlockTarget,
        anchor: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let range = self.active_tab().safe_selected_range();
        self.open_visual_edit_context_menu_at(target, anchor, Some(range), None, None, cx);
    }

    pub(super) fn open_visual_pointer_context_menu(
        &mut self,
        target: BlockTarget,
        position: Point<Pixels>,
        cell: Option<(usize, usize)>,
        cx: &mut Context<Self>,
    ) {
        self.open_visual_pointer_context_menu_with_source(target, position, cell, None, cx);
    }

    pub(super) fn open_visual_whitespace_context_menu(
        &mut self,
        target: BlockTarget,
        position: Point<Pixels>,
        source: usize,
        cx: &mut Context<Self>,
    ) {
        self.open_visual_pointer_context_menu_with_source(target, position, None, Some(source), cx);
    }

    pub(super) fn open_visual_link_context_menu(
        &mut self,
        target: BlockTarget,
        position: Point<Pixels>,
        source: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.stable_visual_inline {
            return false;
        }
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let Ok((_, block)) = validate_block_target(tab.document.version(), &blocks, &target) else {
            return false;
        };
        let Some(link_range) = visual_link_source_range(tab.document.text(), block, source) else {
            return false;
        };
        let selection = tab.safe_selected_range();
        let edit_range = if selection.is_empty() && tab.structured_selection.is_none() {
            source..source
        } else {
            selection
        };
        self.open_visual_edit_context_menu_at(
            target,
            position,
            Some(edit_range),
            None,
            Some(link_range),
            cx,
        );
        self.block_menu.is_some()
    }

    fn open_visual_pointer_context_menu_with_source(
        &mut self,
        target: BlockTarget,
        position: Point<Pixels>,
        cell: Option<(usize, usize)>,
        source_override: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let Ok((index, block)) = validate_block_target(tab.document.version(), &blocks, &target)
        else {
            self.close_visual_block_menu(cx);
            return;
        };
        let field = match (&block.editor, cell) {
            (Some(VisualBlockEditor::Table { cells }), Some((row, column))) => cells
                .iter()
                .find(|cell| cell.row == row && cell.column == column)
                .map(|cell| &cell.field),
            _ => None,
        };
        let snapshot = tab
            .visual_navigation_snapshots
            .get(&index)
            .filter(|snapshot| {
                snapshot.document_version == tab.document.version()
                    && tab.visual_navigation_snapshot_ids.get(&index) == Some(&block.id)
            });
        let source = if let Some(source) = source_override.filter(|source| {
            *source >= block.source_range.start
                && *source <= block.source_range.end
                && tab.document.text().is_char_boundary(*source)
        }) {
            Some(source)
        } else if let Some(field) = field {
            snapshot
                .and_then(|snapshot| {
                    snapshot
                        .for_source_range(&field.source_range)
                        .source_for_position(position)
                })
                .or(Some(field.source_range.start))
        } else if matches!(block.kind, VisualBlockKind::Whitespace) {
            let metrics = self.typography_metrics();
            let range = visual_whitespace_range(&blocks, index, tab.document.text());
            tab.visual_list
                .bounds_for_item(index)
                .filter(|_| {
                    tab.visual_list_blocks
                        .get(index)
                        .is_some_and(|row| row.id == block.id)
                })
                .map(|bounds| {
                    whitespace_source_at_y(
                        range.clone(),
                        position.y - bounds.top(),
                        tab.document.text(),
                        metrics.paragraph_line_height,
                        metrics.paragraph_spacing,
                    )
                })
                .or_else(|| {
                    Some(whitespace_navigation_offset(
                        range,
                        tab.document.text(),
                        true,
                    ))
                })
        } else {
            snapshot
                .and_then(|snapshot| snapshot.source_for_position(position))
                .or_else(|| {
                    block
                        .editable_runs
                        .first()
                        .map(|run| run.content_range.start)
                })
        };
        let cell = cell.or_else(|| match &block.editor {
            Some(VisualBlockEditor::Table { cells }) => cells
                .iter()
                .find(|cell| {
                    source.is_some_and(|source| {
                        cell.field.source_range.start <= source
                            && source <= cell.field.source_range.end
                    })
                })
                .map(|cell| (cell.row, cell.column)),
            _ => None,
        });
        let selected = tab.safe_selected_range();
        let range = if !selected.is_empty() || tab.structured_selection.is_some() {
            Some(selected)
        } else {
            source
                .filter(|source| tab.document.text().is_char_boundary(*source))
                .map(|source| source..source)
        };
        let empty_paragraph_offset = source.filter(|offset| {
            markion::block_edit::empty_paragraph_range(tab.document.text(), block, *offset)
                .is_some()
        });
        self.open_visual_edit_context_menu_at(target, position, range, cell, None, cx);
        if let Some(offset) = empty_paragraph_offset
            && let Some(menu) = &mut self.block_menu
        {
            menu.empty_paragraph_offset = Some(offset);
        }
    }

    fn open_visual_edit_context_menu_at(
        &mut self,
        target: BlockTarget,
        anchor: Point<Pixels>,
        edit_range: Option<Range<usize>>,
        cell: Option<(usize, usize)>,
        link_range: Option<Range<usize>>,
        cx: &mut Context<Self>,
    ) {
        self.open_visual_block_menu(target, anchor, cx);
        if self.block_menu.is_none() {
            return;
        }
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let context = EditorContextTarget {
            document: self.active_document_target(),
            selection: tab.safe_selected_range(),
            structured: tab.structured_selection.clone(),
            edit_range,
            link_range,
        };
        let selection_format = if context.structured.is_none() {
            context.edit_range.as_ref().and_then(|range| {
                blocks
                    .iter()
                    .find_map(|block| visual_inline_format_target(tab, block, range))
            })
        } else {
            None
        };
        let insertion_range = selection_format.as_ref().map(|target| target.range.clone());
        let table_context = self.block_menu.as_ref().and_then(|menu| {
            let block = blocks
                .iter()
                .find(|block| block.id == menu.target.block_id)?;
            let cell = cell.or_else(|| {
                if let Some(markion::selection::SelectionState::Cells(selection)) =
                    &context.structured
                    && selection.target.block_id == block.id
                {
                    return Some(selection.head);
                }
                let VisualBlockEditor::Table { cells } = block.editor.as_ref()? else {
                    return None;
                };
                cells
                    .iter()
                    .find(|cell| {
                        cell.field.source_range.start <= tab.cursor_offset()
                            && tab.cursor_offset() <= cell.field.source_range.end
                    })
                    .map(|cell| (cell.row, cell.column))
            })?;
            let row = VisualTableAxisTarget::for_block(
                tab.document.version(),
                block,
                VisualTableAxis::Row(cell.0),
            )?;
            let column = VisualTableAxisTarget::for_block(
                tab.document.version(),
                block,
                VisualTableAxis::Column(cell.1),
            )?;
            let alignment = match &block.kind {
                VisualBlockKind::Table { alignments, .. } => alignments
                    .get(cell.1)
                    .copied()
                    .unwrap_or(TableAlignment::Default),
                _ => TableAlignment::Default,
            };
            Some(VisualTableContext {
                row,
                column,
                alignment,
            })
        });
        let clicked_id = self.block_menu.as_ref().unwrap().target.block_id;
        let image_object_selected = self.block_menu.as_ref().is_some_and(|menu| menu.is_image)
            && blocks.iter().find(|block| block.id == clicked_id).is_some_and(|block| {
                let range = match &block.editor { Some(VisualBlockEditor::Image { payload, .. }) => &payload.source_range, _ => &block.source_range };
                (context.structured.is_none() && context.selection == *range)
                    || matches!(&context.structured, Some(markion::selection::SelectionState::Blocks(selection))
                        if selection.anchor == selection.head && selection.head == clicked_id
                            && selection.indices(&tab.document, &blocks).is_ok())
            });
        let menu = self.block_menu.as_mut().unwrap();
        menu.order.take();
        menu.editing_context = Some(context);
        menu.image_object_selected = image_object_selected;
        menu.selection_format = selection_format;
        menu.insertion_range = insertion_range;
        menu.table_context = table_context;
        menu.root_selected = 0;
        cx.notify();
    }

    pub(super) fn show_visual_block_context_menu(
        &mut self,
        _: &ShowVisualBlockContextMenu,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.rendered_view_mode() == ViewMode::Read && !self.active_tab().is_image() {
            let tab = self.active_tab();
            let head = tab.preview_selection.as_ref().map(|s| s.head);
            let anchor = head
                .and_then(|c| tab.preview_list.bounds_for_item(c.block_index))
                .map(|b| b.origin + point(px(16.), px(16.)))
                .unwrap_or(point(px(96.), px(96.)));
            self.show_preview_context_menu(anchor, None, cx);
            if let Some(head) = head {
                self.set_read_edit_target(head);
            }
            return;
        }
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            return;
        }
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let Some(index) =
            visual_block_index_for_offset(&blocks, tab.cursor_offset(), tab.document.text().len())
        else {
            return;
        };
        let target = BlockTarget::from_block(tab.document.version(), &blocks[index]);
        let anchor = tab
            .visual_caret_bounds
            .map(|bounds| point(bounds.left(), bounds.bottom()))
            .or_else(|| {
                tab.visual_input_bounds
                    .map(|bounds| point(bounds.left() + px(12.), bounds.top() + px(12.)))
            });
        if let Some(anchor) = anchor {
            self.open_visual_edit_context_menu(target, anchor, cx);
        }
    }

    pub(super) fn open_visual_block_grip_menu(
        &mut self,
        target: BlockTarget,
        anchor: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if !self.select_visual_block_grip(&target, false, false, cx) {
            return;
        }
        if !self.block_handle_menu {
            self.dismiss_visual_block_menu();
            return;
        }
        self.open_visual_block_menu(target, anchor, cx);
        if let Some(menu) = &mut self.block_menu {
            menu.order.take();
            menu.from_grip = true;
            menu.selection_copy = None;
            menu.selection_format = None;
            let current = self.block_menu_presentation().and_then(|p| p.current);
            let menu = self.block_menu.as_mut().unwrap();
            menu.root_selected = menu.root_items().iter().position(|item| {
                matches!(item, BlockMenuItem::Transform(transform) if Some(*transform) == current)
            }).unwrap_or(0);
        }
    }

    pub(super) fn block_menu_presentation(&self) -> Option<BlockMenuPresentation> {
        let menu = self.block_menu.as_ref()?;
        if self.active_tab().is_image() || menu.owner != self.active_document_target() {
            return None;
        }
        if let Some(context) = &menu.editing_context
            && context.document != self.active_document_target()
        {
            return None;
        }
        let mut presentation = self.block_menu_presentation_for_target(&menu.target)?;
        if menu.is_table_block_menu() {
            presentation.can_insert_inline = presentation.can_insert_block;
        }
        if menu.editing_context.is_some() {
            presentation.editing_context = true;
            presentation.can_insert_inline = menu.insertion_range.is_some();
            presentation.can_paste = menu
                .editing_context
                .as_ref()
                .is_some_and(|target| target.edit_range.is_some() || target.structured.is_some());
            presentation.table_context = menu.table_context;
            presentation.can_edit_selection = menu
                .editing_context
                .as_ref()
                .is_some_and(|target| !target.selection.is_empty() || target.structured.is_some());
        }
        Some(presentation)
    }

    fn block_menu_presentation_for_target(
        &self,
        target: &BlockTarget,
    ) -> Option<BlockMenuPresentation> {
        if self.active_tab().is_image() {
            return None;
        }
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let (index, block) = validate_block_target(tab.document.version(), &blocks, target).ok()?;
        let is_image = matches!(block.kind, VisualBlockKind::Image { .. });
        let can_transform = block_can_transform_at(&blocks, index);
        let can_reformat_list = markion::block_edit::block_can_reformat_list_marker(block);
        let can_duplicate_or_delete = block_can_reorder_at(&blocks, index);
        if !is_image && !can_transform && !can_reformat_list && !can_duplicate_or_delete {
            return None;
        }
        let current = (can_transform || can_reformat_list)
            .then(|| visual_block_transform(block))
            .flatten();
        let image = if is_image {
            inline_image_at(tab.document.text(), target.source_range.start)
                .map(|image| image.presentation.unwrap_or_default())
        } else {
            None
        };
        let can_format_code = !matches!(self.rendered_view_mode(), ViewMode::Read)
            && matches!(block.kind, VisualBlockKind::CodeBlock { .. })
            && block.quote_context.is_none()
            && matches!(
                &block.editor,
                Some(VisualBlockEditor::Code { payload, .. })
                    if payload.kind == VisualEditorFieldKind::CodePayload
            );
        let can_equalize_table_columns = !matches!(self.rendered_view_mode(), ViewMode::Read)
            && table_equalize_target(tab, block).is_some();
        let is_empty_paragraph = matches!(block.kind, VisualBlockKind::Whitespace)
            && block.quote_context.is_none()
            && block.list_depth == 0
            && tab.document.text()[block.source_range.clone()]
                .trim()
                .is_empty();
        Some(BlockMenuPresentation {
            current,
            list_styles_only: can_reformat_list && !can_transform,
            is_image,
            image,
            can_insert_inline: block_menu_insertion_range(tab, &blocks, target).is_some(),
            can_insert_block: can_duplicate_or_delete || is_empty_paragraph,
            is_empty_paragraph,
            can_paste: block_menu_insertion_range(tab, &blocks, target).is_some(),
            can_format_code,
            can_equalize_table_columns,
            table_context: None,
            editing_context: false,
            // The block catalog only includes Copy Selection after capture;
            // its handler revalidates the range before copying.
            can_edit_selection: true,
            can_duplicate_or_delete,
            can_move_up: can_duplicate_or_delete
                && adjacent_reorder_target(
                    tab.document.text(),
                    tab.document.version(),
                    &blocks,
                    target,
                    false,
                )
                .is_ok(),
            can_move_down: can_duplicate_or_delete
                && adjacent_reorder_target(
                    tab.document.text(),
                    tab.document.version(),
                    &blocks,
                    target,
                    true,
                )
                .is_ok(),
        })
    }

    pub(super) fn open_visual_context_submenu(
        &mut self,
        page: BlockContextSubmenu,
        focus: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(presentation) = self.block_menu_presentation() else {
            return;
        };
        let Some(menu) = &mut self.block_menu else {
            return;
        };
        if !menu.root_items().contains(&BlockMenuItem::Submenu(page))
            || !presentation.item_enabled(BlockMenuItem::Submenu(page))
        {
            return;
        }
        if !focus && menu.suppressed_hover == Some(page) {
            return;
        }
        menu.suppressed_hover = None;
        if focus {
            menu.keyboard_navigation = true;
        }
        let changed = menu.submenu != Some(page) || menu.submenu_focused != focus;
        if menu.submenu != Some(page) {
            menu.submenu = Some(page);
            menu.geometry.borrow_mut().child = None;
            menu.submenu_selected = menu
                .submenu_items(page)
                .iter()
                .position(|item| presentation.item_enabled(*item))
                .unwrap_or(0);
            menu.submenu_scroll.set_offset(point(px(0.), px(0.)));
        }
        menu.submenu_focused = focus;
        if focus {
            menu.scroll_selection_into_view();
        }
        if changed {
            cx.notify();
        }
    }

    pub(super) fn hover_visual_context_item(
        &mut self,
        index: usize,
        page: Option<BlockContextSubmenu>,
        position: Point<Pixels>,
        moved: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = &mut self.block_menu else {
            return;
        };
        if page.is_some() && page != menu.submenu {
            return;
        }
        if menu.keyboard_navigation
            && (menu.pointer_position == Some(position)
                || (!moved && menu.pointer_position.is_none()))
        {
            return;
        }
        if page.is_none()
            && !menu.keyboard_navigation
            && index != menu.root_selected
            && let Some(old) = menu.pointer_position
            && let Some((_, child)) = menu.geometry.borrow().child
        {
            let edge = if child.left() > old.x {
                child.left()
            } else {
                child.right()
            };
            if markion_ui::menu::towards_child(
                (old.x.into(), old.y.into()),
                (position.x.into(), position.y.into()),
                edge.into(),
                f32::from(child.top()) - 6. ..f32::from(child.bottom()) + 6.,
            ) {
                return;
            }
        }
        if menu.pointer_position != Some(position) {
            menu.suppressed_hover = None;
        }
        menu.pointer_position = Some(position);
        menu.keyboard_navigation = false;
        self.select_visual_block_menu_root(index, page, cx);
    }

    pub(super) fn select_visual_block_menu_root(
        &mut self,
        index: usize,
        page: Option<BlockContextSubmenu>,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = &mut self.block_menu else {
            return;
        };
        if let Some(page) = page {
            if menu.submenu != Some(page) {
                return;
            }
            let index = index.min(menu.submenu_items(page).len().saturating_sub(1));
            let changed = menu.submenu_selected != index || !menu.submenu_focused;
            menu.submenu_selected = index;
            menu.submenu_focused = true;
            if changed {
                cx.notify();
            }
            return;
        }
        let items = menu.root_items();
        let index = index.min(items.len().saturating_sub(1));
        let changed = menu.root_selected != index || menu.submenu_focused;
        menu.root_selected = index;
        menu.submenu_focused = false;
        if let Some(BlockMenuItem::Submenu(page)) = items.get(index) {
            self.open_visual_context_submenu(*page, false, cx);
        } else {
            let menu = self.block_menu.as_mut().unwrap();
            menu.suppressed_hover = None;
            let closed = menu.submenu.take().is_some();
            menu.geometry.borrow_mut().child = None;
            if closed {
                cx.notify();
            }
        }
        if changed {
            cx.notify();
        }
    }

    pub(super) fn move_visual_block_menu_selection(
        &mut self,
        forward: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(presentation) = self.block_menu_presentation() else {
            return false;
        };
        let Some(menu) = &mut self.block_menu else {
            return false;
        };
        menu.keyboard_navigation = true;
        let items = menu.visible_items();
        if items.is_empty() {
            return true;
        }
        let Some(selected) =
            markion_ui::menu::next(&items, menu.selected_index(), forward, |item| {
                presentation.item_enabled(*item)
            })
        else {
            return true;
        };
        if menu.submenu_focused {
            menu.submenu_selected = selected;
        } else {
            menu.root_selected = selected;
        }
        menu.scroll_selection_into_view();
        if !menu.submenu_focused {
            let page = match items[selected] {
                BlockMenuItem::Submenu(page) => Some(page),
                _ => None,
            };
            if let Some(page) = page {
                self.open_visual_context_submenu(page, false, cx);
            } else {
                let menu = self.block_menu.as_mut().unwrap();
                menu.submenu = None;
                menu.geometry.borrow_mut().child = None;
            }
        }
        cx.notify();
        true
    }

    pub(super) fn next_visual_block_menu_control(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(BlockMenuItem::Submenu(page)) = self
            .block_menu
            .as_ref()
            .filter(|menu| !menu.submenu_focused)
            .and_then(|menu| menu.root_items().get(menu.root_selected).copied())
        {
            self.open_visual_context_submenu(page, true, cx);
            return true;
        }
        self.move_visual_block_menu_selection(true, cx)
    }

    pub(super) fn previous_visual_block_menu_control(&mut self, cx: &mut Context<Self>) -> bool {
        if self.back_visual_context_submenu(cx) {
            return true;
        }
        self.move_visual_block_menu_selection(false, cx)
    }

    pub(super) fn back_visual_context_submenu(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(menu) = &mut self.block_menu else {
            return false;
        };
        if markion_ui::menu::back(menu.submenu.is_some()) == markion_ui::menu::Back::Dismiss {
            return false;
        }
        let page = menu.submenu.take().unwrap();
        menu.suppressed_hover = Some(page);
        menu.keyboard_navigation = true;
        menu.submenu_focused = false;
        menu.geometry.borrow_mut().child = None;
        menu.root_selected = menu
            .root_items()
            .iter()
            .position(|item| *item == BlockMenuItem::Submenu(page))
            .unwrap_or(0);
        menu.scroll_selection_into_view();
        cx.notify();
        true
    }

    pub(super) fn confirm_visual_block_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(menu) = &self.block_menu else {
            return false;
        };
        if let Some(item) = menu.visible_items().get(menu.selected_index()).copied() {
            self.activate_visual_block_menu_item(item, Some(window), cx);
        }
        true
    }

    pub(super) fn activate_visual_block_menu_item(
        &mut self,
        item: BlockMenuItem,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.block_menu.as_ref() else {
            return;
        };
        if let Some(captured) = &menu.editing_context {
            let tab = self.active_tab();
            if self.active_document_target() != captured.document
                || tab.safe_selected_range() != captured.selection
                || tab.structured_selection != captured.structured
            {
                self.close_visual_block_menu(cx);
                return;
            }
        }
        if !menu.offers(item) {
            return;
        }
        if item == BlockMenuItem::Paste && window.is_none() {
            return;
        }
        let Some(presentation) = self.block_menu_presentation() else {
            self.close_visual_block_menu(cx);
            return;
        };
        if !presentation.item_enabled(item) {
            return;
        }
        let Some(target) = self.block_menu.as_ref().map(|menu| menu.target.clone()) else {
            return;
        };
        if presentation.editing_context {
            let editing_action = match item {
                BlockMenuItem::CopySelection => Some(EditorContextAction::Copy),
                BlockMenuItem::CutSelection => Some(EditorContextAction::Cut),
                BlockMenuItem::Paste => Some(EditorContextAction::Paste),
                BlockMenuItem::SelectAll => Some(EditorContextAction::SelectAll),
                _ => None,
            };
            if editing_action.is_some() || item == BlockMenuItem::DeleteSelection {
                if item == BlockMenuItem::CopySelection {
                    self.dismiss_visual_block_menu();
                    self.copy_editor_selection(cx);
                    cx.notify();
                    return;
                }
                let Some(window) = window else { return };
                let edit_range = self
                    .block_menu
                    .as_ref()
                    .and_then(|menu| menu.editing_context.as_ref())
                    .and_then(|context| {
                        context
                            .structured
                            .is_none()
                            .then(|| context.edit_range.clone())
                            .flatten()
                    });
                self.dismiss_visual_block_menu();
                if matches!(item, BlockMenuItem::Paste | BlockMenuItem::SelectAll)
                    && let Some(range) = edit_range
                {
                    self.active_tab_mut().selected_range = range;
                    self.active_tab_mut().selection_reversed = false;
                }
                // Menu commands own the document selection, independently of
                // input focus retained by search, rename or tree controls.
                let search_focus = self.search_focus.take();
                let control_focus = self.search_control_focus.take();
                let tree_focus = std::mem::take(&mut self.file_tree_query_focused);
                let pending_name = self.pending_name_input.take();
                match editing_action {
                    Some(EditorContextAction::Cut) => {
                        self.active_tab_mut().pending_text_edit_intent =
                            Some(UndoCaptureKind::Atomic);
                        self.cut(&Cut, window, cx);
                        self.active_tab_mut().finish_undo_capture();
                    }
                    Some(EditorContextAction::Paste) => self.paste(&Paste, window, cx),
                    Some(EditorContextAction::SelectAll) => self.select_all(&SelectAll, window, cx),
                    _ => {
                        self.active_tab_mut().pending_text_edit_intent =
                            Some(UndoCaptureKind::Atomic);
                        self.delete(&Delete, window, cx);
                        self.active_tab_mut().finish_undo_capture();
                    }
                }
                self.search_focus = search_focus;
                self.search_control_focus = control_focus;
                self.file_tree_query_focused = tree_focus;
                self.pending_name_input = pending_name;
                cx.notify();
                return;
            }
        }
        match item {
            BlockMenuItem::Submenu(page) => self.open_visual_context_submenu(page, true, cx),
            BlockMenuItem::Insert(SlashPaletteCommand::Block(_))
            | BlockMenuItem::InsertDisplayMath
            | BlockMenuItem::InsertCallout(_)
            | BlockMenuItem::AddDividerBelow
            | BlockMenuItem::AddTableBelow => {
                let tab = self.active_tab();
                let blocks = tab.document.visual_blocks_shared();
                let empty_offset = self
                    .block_menu
                    .as_ref()
                    .and_then(|menu| menu.empty_paragraph_offset);
                let edit = match item {
                    BlockMenuItem::Insert(SlashPaletteCommand::Block(_))
                    | BlockMenuItem::AddDividerBelow
                    | BlockMenuItem::AddTableBelow => {
                        let command = match item {
                            BlockMenuItem::AddDividerBelow => SlashCommand::Divider,
                            BlockMenuItem::AddTableBelow => SlashCommand::Table,
                            BlockMenuItem::Insert(SlashPaletteCommand::Block(command)) => command,
                            _ => unreachable!(),
                        };
                        if let Some(offset) = empty_offset {
                            markion::block_edit::insert_block_at_empty_paragraph(
                                tab.document.text(),
                                tab.document.version(),
                                &blocks,
                                &target,
                                offset,
                                command,
                            )
                        } else {
                            markion::block_edit::insert_block_below(
                                tab.document.text(),
                                tab.document.version(),
                                &blocks,
                                &target,
                                command,
                            )
                        }
                    }
                    BlockMenuItem::InsertDisplayMath => markion::block_edit::insert_display_math(
                        tab.document.text(),
                        tab.document.version(),
                        &blocks,
                        &target,
                        empty_offset,
                    ),
                    BlockMenuItem::InsertCallout(kind) => {
                        if let Some(offset) = empty_offset {
                            markion::block_edit::insert_callout_at_empty_paragraph(
                                tab.document.text(),
                                tab.document.version(),
                                &blocks,
                                &target,
                                offset,
                                kind,
                            )
                        } else {
                            markion::block_edit::insert_callout_below(
                                tab.document.text(),
                                tab.document.version(),
                                &blocks,
                                &target,
                                kind,
                            )
                        }
                    }
                    _ => unreachable!(),
                };
                match edit {
                    Ok(edit) => self.apply_exact_block_edit(
                        edit,
                        t(self.language, Msg::StatusEditing).into(),
                        cx,
                    ),
                    Err(error) => self.report_block_edit_error(error, cx),
                }
            }
            table_item @ (BlockMenuItem::TableRow(item) | BlockMenuItem::TableColumn(item)) => {
                let Some(table) = presentation.table_context else {
                    return;
                };
                let axis = if matches!(table_item, BlockMenuItem::TableColumn(_)) {
                    table.column
                } else {
                    table.row
                };
                if let Some(edit) = visual_table_menu_item_edit(axis, item, table.alignment) {
                    self.apply_visual_table_structure_edit(axis, edit, cx);
                }
            }
            BlockMenuItem::CutSelection
            | BlockMenuItem::DeleteSelection
            | BlockMenuItem::SelectAll => {}
            BlockMenuItem::CopyBlock | BlockMenuItem::CutBlock => {
                self.copy_visual_block(target, item == BlockMenuItem::CutBlock, cx);
            }
            BlockMenuItem::AddBelow => {
                let tab = self.active_tab();
                let blocks = tab.document.visual_blocks_shared();
                match markion::block_edit::add_paragraph_below(
                    tab.document.text(),
                    tab.document.version(),
                    &blocks,
                    &target,
                ) {
                    Ok(edit) => self.apply_exact_block_edit(
                        edit,
                        t(self.language, Msg::StatusEditing).into(),
                        cx,
                    ),
                    Err(error) => self.report_block_edit_error(error, cx),
                }
            }
            BlockMenuItem::CopySelection => {
                let selected = self.active_tab().safe_selected_range();
                let current = self.block_menu.as_ref().is_some_and(|menu| {
                    menu.selection_copy.as_ref() == Some(&selected) && !selected.is_empty()
                });
                self.dismiss_visual_block_menu();
                if current {
                    self.copy_editor_selection(cx);
                }
                cx.notify();
            }
            BlockMenuItem::SelectionFormat(action) => {
                if action == SelectionFormatAction::Link
                    && let Some(range) = self
                        .block_menu
                        .as_ref()
                        .and_then(|menu| menu.editing_context.as_ref())
                        .and_then(|context| context.link_range.clone())
                {
                    self.open_existing_link_editor(range, cx);
                    return;
                }
                let selection_format = self
                    .block_menu
                    .as_ref()
                    .and_then(|menu| menu.selection_format.clone());
                let selection_is_current = selection_format.as_ref().is_some_and(|captured| {
                    let tab = self.active_tab();
                    if !presentation.editing_context && tab.safe_selected_range() != captured.range
                    {
                        return false;
                    }
                    let blocks = tab.document.visual_blocks_shared();
                    let format_target = blocks
                        .iter()
                        .find(|block| block.id == captured.block_id)
                        .map(|block| BlockTarget::from_block(tab.document.version(), block));
                    format_target
                        .and_then(|target| {
                            let (_, block) =
                                validate_block_target(tab.document.version(), &blocks, &target)
                                    .ok()?;
                            visual_inline_format_target(tab, block, &captured.range)
                        })
                        .as_ref()
                        == Some(captured)
                });
                if !selection_is_current {
                    self.close_visual_block_menu(cx);
                    return;
                }
                self.dismiss_visual_block_menu();
                let range = selection_format.unwrap().range;
                if presentation.editing_context {
                    if action == SelectionFormatAction::Link {
                        let label = (!range.is_empty())
                            .then(|| self.active_tab().document.text()[range.clone()].to_string());
                        self.open_palette_insertion_editor(
                            range,
                            SlashPaletteCommand::Link,
                            label,
                            cx,
                        );
                    } else {
                        let (format, label) = match action {
                            SelectionFormatAction::Bold => {
                                (MarkdownFormat::Bold, Msg::StatusFmtBold)
                            }
                            SelectionFormatAction::Italic => {
                                (MarkdownFormat::Italic, Msg::StatusFmtItalic)
                            }
                            SelectionFormatAction::InlineCode => {
                                (MarkdownFormat::InlineCode, Msg::StatusFmtInlineCode)
                            }
                            SelectionFormatAction::Strikethrough => {
                                (MarkdownFormat::Strikethrough, Msg::ItemStrikethrough)
                            }
                            SelectionFormatAction::Link => unreachable!(),
                        };
                        self.apply_markdown_format_at(range, format, self.tr(label).into(), cx);
                    }
                    return;
                }
                match action {
                    SelectionFormatAction::Bold => self.apply_markdown_format(
                        MarkdownFormat::Bold,
                        self.tr(Msg::StatusFmtBold).into(),
                        cx,
                    ),
                    SelectionFormatAction::Italic => self.apply_markdown_format(
                        MarkdownFormat::Italic,
                        self.tr(Msg::StatusFmtItalic).into(),
                        cx,
                    ),
                    SelectionFormatAction::InlineCode => self.apply_markdown_format(
                        MarkdownFormat::InlineCode,
                        self.tr(Msg::StatusFmtInlineCode).into(),
                        cx,
                    ),
                    SelectionFormatAction::Strikethrough => self.apply_markdown_format(
                        MarkdownFormat::Strikethrough,
                        self.tr(Msg::ItemStrikethrough).into(),
                        cx,
                    ),
                    SelectionFormatAction::Link => self.open_link_editor(cx),
                }
            }
            BlockMenuItem::Insert(command)
                if self
                    .block_menu
                    .as_ref()
                    .is_some_and(BlockMenuState::is_table_block_menu) =>
            {
                let tab = self.active_tab();
                let blocks = tab.document.visual_blocks_shared();
                match markion::block_edit::add_paragraph_below(
                    tab.document.text(),
                    tab.document.version(),
                    &blocks,
                    &target,
                ) {
                    Ok(edit) => {
                        self.dismiss_visual_block_menu();
                        self.open_palette_insertion_editor_with_target(
                            edit.range,
                            command,
                            None,
                            Some(target),
                            cx,
                        );
                    }
                    Err(error) => self.report_block_edit_error(error, cx),
                }
            }
            BlockMenuItem::Insert(_) | BlockMenuItem::Paste => {
                let tab = self.active_tab();
                let blocks = tab.document.visual_blocks_shared();
                let range = if presentation.editing_context {
                    self.block_menu
                        .as_ref()
                        .and_then(|menu| menu.editing_context.as_ref())
                        .and_then(|context| {
                            let range = context.edit_range.as_ref()?;
                            blocks
                                .iter()
                                .find_map(|block| visual_inline_format_target(tab, block, range))
                                .map(|target| target.range)
                        })
                } else {
                    block_menu_insertion_range(tab, &blocks, &target)
                };
                let captured = self
                    .block_menu
                    .as_ref()
                    .and_then(|menu| menu.insertion_range.clone());
                let Some(range) = range.filter(|range| Some(range) == captured.as_ref()) else {
                    self.close_visual_block_menu(cx);
                    return;
                };
                let label =
                    (!range.is_empty()).then(|| tab.document.text()[range.clone()].to_string());
                self.dismiss_visual_block_menu();
                if item == BlockMenuItem::Paste {
                    let tab = self.active_tab_mut();
                    tab.selected_range = range;
                    tab.selection_reversed = false;
                    tab.structured_selection = None;
                    // Contextual Paste owns a document range even if a search
                    // or rename field retains its separate input focus.
                    let search_focus = self.search_focus.take();
                    let control_focus = self.search_control_focus.take();
                    let tree_focus = std::mem::take(&mut self.file_tree_query_focused);
                    let pending_name = self.pending_name_input.take();
                    self.paste(&Paste, window.unwrap(), cx);
                    self.search_focus = search_focus;
                    self.search_control_focus = control_focus;
                    self.file_tree_query_focused = tree_focus;
                    self.pending_name_input = pending_name;
                } else if let BlockMenuItem::Insert(command) = item {
                    self.open_palette_insertion_editor(range, command, label, cx);
                }
            }
            BlockMenuItem::EqualizeTableColumns => {
                self.equalize_visual_table_columns(target, cx);
            }
            BlockMenuItem::ToggleSource => {
                self.dismiss_visual_block_menu();
                self.active_tab_mut()
                    .toggle_visual_source_expanded(target.block_id);
                cx.notify();
            }
            BlockMenuItem::CodeBlockFormat => {
                self.dismiss_visual_block_menu();
                self.format_code_block_at_range(
                    target.source_range.clone(),
                    Some(target.block_id),
                    false,
                    cx,
                );
            }
            BlockMenuItem::Transform(transform) => {
                self.transform_visual_block(target, transform, cx)
            }
            BlockMenuItem::ImageWidth(width) => {
                self.dismiss_visual_block_menu();
                let Some(image) = presentation.image else {
                    return;
                };
                self.set_image_presentation_at(
                    target.source_range.start,
                    ImagePresentation {
                        width_percent: width,
                        ..image
                    },
                    cx,
                );
            }
            BlockMenuItem::ImageAlignment(alignment) => {
                self.dismiss_visual_block_menu();
                let Some(image) = presentation.image else {
                    return;
                };
                self.set_image_presentation_at(
                    target.source_range.start,
                    ImagePresentation { alignment, ..image },
                    cx,
                );
            }
            BlockMenuItem::ImageProperties => {
                self.open_image_properties_at(target.source_range.start, cx);
            }
            BlockMenuItem::ImageReplace => {
                self.dismiss_visual_block_menu();
                self.replace_image_resource_at(target.source_range.start, cx);
            }
            BlockMenuItem::ImageSaveLocal => {
                self.dismiss_visual_block_menu();
                self.start_image_operation_at_offset(
                    target.source_range.start,
                    markion::ImageOperationKind::SaveToResources,
                    cx,
                );
            }
            BlockMenuItem::ImageUpload => {
                self.dismiss_visual_block_menu();
                self.start_image_operation_at_offset(
                    target.source_range.start,
                    markion::ImageOperationKind::Upload,
                    cx,
                );
            }
            BlockMenuItem::Duplicate => self.duplicate_visual_block(target, cx),
            BlockMenuItem::MoveUp => self.move_visual_block(target, false, cx),
            BlockMenuItem::MoveDown => self.move_visual_block(target, true, cx),
            BlockMenuItem::Delete => self.delete_visual_block(target, cx),
        }
    }

    /// Dismisses the block menu and the table row/column menu; every
    /// block-menu dismissal site (caret moves, mode switches, scrolling)
    /// therefore also covers the table menu.
    pub(super) fn dismiss_visual_block_menu(&mut self) -> bool {
        let block_menu = self.block_menu.take().is_some();
        let table_menu = self.visual_table_menu.take().is_some();
        self.visual_menu_scroll_dismiss_accum = 0.0;
        block_menu || table_menu
    }

    pub(super) fn handle_visual_block_menu_scroll(
        &mut self,
        event: &gpui::ScrollEvent,
        cx: &mut Context<Self>,
    ) {
        if self.block_menu.is_none() && self.visual_table_menu.is_none() {
            return;
        }
        let pixel_delta = event.delta.pixel_delta(px(20.));
        let magnitude = f32::from(pixel_delta.x)
            .abs()
            .max(f32::from(pixel_delta.y).abs());
        if magnitude <= f32::EPSILON {
            return;
        }
        self.visual_menu_scroll_dismiss_accum += magnitude;
        if self.visual_menu_scroll_dismiss_accum >= VISUAL_BLOCK_MENU_SCROLL_DISMISS_THRESHOLD {
            self.close_visual_block_menu(cx);
        }
    }

    /// A tab/document transition ends every overlay bound to the old source.
    pub(super) fn dismiss_document_editing_overlays(&mut self) {
        self.dismiss_visual_block_menu();
        self.pending_block_grip = None;
        self.recent_ime_commit = None;
        self.preview_context_menu = None;
        self.editor_context_menu = None;
        self.tab_context_menu = None;
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.link_editor = None;
        self.token_editor = None;
        self.selection_toolbar_suppressed = true;
    }

    /// Stored UI targets may outlive their document even when an unusual
    /// transition bypasses normal dismissal. Never render them speculatively.
    pub(super) fn discard_stale_visual_menus(&mut self) {
        // Save As can reclassify a document without switching tabs.
        if !self.supports_markdown_editing() {
            self.token_editor = None;
            if self
                .link_editor
                .as_ref()
                .is_some_and(|editor| !editor.kind.is_preference())
            {
                self.link_editor = None;
            }
        }
        let editable = !self.active_tab().is_image()
            && matches!(self.rendered_view_mode(), ViewMode::VisualEdit);
        if self.block_menu.is_some() && (!editable || self.block_menu_presentation().is_none()) {
            self.block_menu = None;
        }
        if self.visual_table_menu.is_some_and(|menu| {
            !editable
                || revalidate_visual_table_axis_target(
                    menu.target,
                    self.active_tab().document.version(),
                    &self.active_tab().document.visual_blocks_shared(),
                )
                .is_none()
        }) {
            self.visual_table_menu = None;
            self.visual_menu_scroll_dismiss_accum = 0.0;
        }
    }

    pub(super) fn open_visual_table_menu(
        &mut self,
        target: VisualTableAxisTarget,
        anchor: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_visual_block_menu();
        let alignment = {
            let tab = self.active_tab();
            let blocks = tab.document.visual_blocks_shared();
            if revalidate_visual_table_axis_target(target, tab.document.version(), &blocks)
                .is_none()
            {
                cx.notify();
                return;
            }
            match (
                target.axis,
                blocks.iter().find(|block| block.id == target.block_id),
            ) {
                (VisualTableAxis::Column(column), Some(block)) => match &block.kind {
                    VisualBlockKind::Table { alignments, .. } => alignments
                        .get(column)
                        .copied()
                        .unwrap_or(TableAlignment::Default),
                    _ => TableAlignment::Default,
                },
                _ => TableAlignment::Default,
            }
        };
        self.preview_context_menu = None;
        self.editor_context_menu = None;
        self.active_menu = None;
        self.visual_table_menu = Some(VisualTableMenuState {
            target,
            anchor,
            alignment,
        });
        cx.notify();
    }

    pub(super) fn apply_visual_table_menu_item(
        &mut self,
        item: VisualTableMenuItem,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.visual_table_menu.take() else {
            return;
        };
        match visual_table_menu_item_edit(menu.target, item, menu.alignment) {
            Some(edit) => self.apply_visual_table_structure_edit(menu.target, edit, cx),
            None => cx.notify(),
        }
    }

    pub(super) fn drop_visual_table_axis(
        &mut self,
        dragged: VisualTableAxisTarget,
        block_id: VisualBlockId,
        drop_axis: VisualTableAxis,
        cx: &mut Context<Self>,
    ) {
        match visual_table_drop_edit(dragged, block_id, drop_axis) {
            Some(edit) => self.apply_visual_table_structure_edit(dragged, edit, cx),
            None => cx.notify(),
        }
    }

    /// Applies one index-addressed structural edit from a Visual Edit table
    /// grip, menu, drop, or edge strip as a single undoable mutation, after
    /// revalidating that `target` still names the same table and shape.
    pub(super) fn apply_visual_table_structure_edit(
        &mut self,
        target: VisualTableAxisTarget,
        edit: TableStructureEdit,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_visual_block_menu();
        let offset = {
            let tab = self.active_tab();
            revalidate_visual_table_axis_target(
                target,
                tab.document.version(),
                &tab.document.visual_blocks_shared(),
            )
        };
        let Some(offset) = offset else {
            cx.notify();
            return;
        };
        tracing::debug!(
            target: "markion::editing",
            op = "table_structure_edit",
            offset,
            ?edit,
            "table handle, menu, drop, or edge strip"
        );
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let tab = self.active_tab_mut();
        let result = tab.document.edit_table_structure_at(offset, edit);
        if let Some(result) = result
            && tab.document.text() != snapshot.document.text()
        {
            self.commit_undo_snapshot(snapshot);
            let tab = self.active_tab_mut();
            tab.selected_range = result.selected_range;
            tab.selection_reversed = false;
            tab.marked_range = None;
            self.status = table_t(self.language, TableMsg::TableUpdated).into();
            self.after_document_changed(cx);
        }
        cx.notify();
    }

    pub(super) fn close_visual_block_menu(&mut self, cx: &mut Context<Self>) {
        if self.dismiss_visual_block_menu() {
            cx.notify();
        }
    }

    pub(super) fn transform_visual_block(
        &mut self,
        target: BlockTarget,
        transform: BlockTransform,
        cx: &mut Context<Self>,
    ) {
        let blocks = self.active_tab().document.visual_blocks_shared();
        match transform_block(
            self.active_tab().document.text(),
            self.active_tab().document.version(),
            &blocks,
            &target,
            transform,
        ) {
            Ok(edit) => {
                self.apply_exact_block_edit(edit, p1_t(self.language, P1Msg::TurnInto).into(), cx)
            }
            Err(error) => self.report_block_edit_error(error, cx),
        }
    }

    pub(super) fn duplicate_visual_block(&mut self, target: BlockTarget, cx: &mut Context<Self>) {
        let blocks = self.active_tab().document.visual_blocks_shared();
        match duplicate_block(
            self.active_tab().document.text(),
            self.active_tab().document.version(),
            &blocks,
            &target,
        ) {
            Ok(edit) => self.apply_exact_block_edit(
                edit,
                p1_t(self.language, P1Msg::BlockDuplicated).into(),
                cx,
            ),
            Err(error) => self.report_block_edit_error(error, cx),
        }
    }

    fn copy_visual_block(&mut self, target: BlockTarget, cut: bool, cx: &mut Context<Self>) {
        let result = (|| {
            let doc = &self.active_tab().document;
            let blocks = doc.visual_blocks_shared();
            validate_block_target(doc.version(), &blocks, &target)?;
            let selection =
                markion::selection::BlockSelection::new(doc, target.block_id, target.block_id);
            let copy = selection.clipboard(doc)?;
            let edit = if cut {
                Some(selection.delete(doc)?)
            } else {
                None
            };
            Ok::<_, BlockEditError>((copy, edit))
        })();
        match result {
            Ok((copy, edit)) => {
                cx.write_to_clipboard(ClipboardItem::new_html(copy.plain, copy.html));
                if let Some(edit) = edit {
                    self.apply_exact_block_edit(
                        edit,
                        p1_t(self.language, P1Msg::BlockDeleted).into(),
                        cx,
                    );
                } else {
                    self.dismiss_visual_block_menu();
                    self.status = t(self.language, Msg::StatusCopiedSelection).into();
                    cx.notify();
                }
            }
            Err(error) => self.report_block_edit_error(error, cx),
        }
    }

    pub(super) fn delete_visual_block(&mut self, target: BlockTarget, cx: &mut Context<Self>) {
        let blocks = self.active_tab().document.visual_blocks_shared();
        match delete_block(
            self.active_tab().document.text(),
            self.active_tab().document.version(),
            &blocks,
            &target,
        ) {
            Ok(edit) => self.apply_exact_block_edit(
                edit,
                p1_t(self.language, P1Msg::BlockDeleted).into(),
                cx,
            ),
            Err(error) => self.report_block_edit_error(error, cx),
        }
    }

    pub(super) fn move_visual_block(
        &mut self,
        target: BlockTarget,
        forward: bool,
        cx: &mut Context<Self>,
    ) {
        let blocks = self.active_tab().document.visual_blocks_shared();
        let destination = match adjacent_reorder_target(
            self.active_tab().document.text(),
            self.active_tab().document.version(),
            &blocks,
            &target,
            forward,
        ) {
            Ok(destination) => destination,
            Err(error) => {
                self.report_block_edit_error(error, cx);
                return;
            }
        };
        let placement = if forward {
            BlockPlacement::After
        } else {
            BlockPlacement::Before
        };
        self.reorder_visual_block(target, destination, placement, cx);
    }

    pub(super) fn reorder_visual_block(
        &mut self,
        moving: BlockTarget,
        destination: BlockTarget,
        placement: BlockPlacement,
        cx: &mut Context<Self>,
    ) {
        self.visual_drag_scroll = None;
        let blocks = self.active_tab().document.visual_blocks_shared();
        if let Some(markion::selection::SelectionState::Blocks(selection)) =
            self.active_tab().structured_selection.as_ref()
            && selection
                .indices(&self.active_tab().document, &blocks)
                .ok()
                .is_some_and(|indices| {
                    blocks[indices]
                        .iter()
                        .any(|block| block.id == moving.block_id)
                })
        {
            let moving_len = selection
                .indices(&self.active_tab().document, &blocks)
                .ok()
                .filter(|_| selection.anchor != selection.head)
                .and_then(|_| {
                    selection
                        .range(&self.active_tab().document)
                        .ok()
                        .map(|range| range.len())
                });
            match selection.move_to(
                &self.active_tab().document,
                &destination,
                placement == BlockPlacement::After,
            ) {
                Ok(edit) => {
                    let previous_version = self.active_tab().document.version();
                    self.apply_exact_block_edit(
                        edit,
                        p1_t(self.language, P1Msg::BlockMoved).into(),
                        cx,
                    );
                    if self.active_tab().document.version() != previous_version {
                        if let Some(moving_len) = moving_len {
                            let start = self.active_tab().selected_range.start;
                            self.active_tab_mut().selected_range = start..start + moving_len;
                        }
                        let selected_range = self.active_tab().selected_range.clone();
                        let blocks = self.active_tab().document.visual_blocks_shared();
                        let mut moved = blocks.iter().filter(|block| {
                            selected_range.start <= block.source_range.start
                                && block.source_range.end <= selected_range.end
                        });
                        if let Some(first) = moved.next() {
                            let last = moved.last().unwrap_or(first);
                            let selection = markion::selection::BlockSelection::new(
                                &self.active_tab().document,
                                first.id,
                                last.id,
                            );
                            self.active_tab_mut().structured_selection =
                                Some(markion::selection::SelectionState::Blocks(selection));
                        }
                    }
                }
                Err(error) => self.report_block_edit_error(error, cx),
            }
            return;
        }
        match reorder_block(
            self.active_tab().document.text(),
            self.active_tab().document.version(),
            &blocks,
            &moving,
            &destination,
            placement,
        ) {
            Ok(edit) => {
                self.apply_exact_block_edit(edit, p1_t(self.language, P1Msg::BlockMoved).into(), cx)
            }
            Err(error) => self.report_block_edit_error(error, cx),
        }
    }

    pub(super) fn apply_exact_block_edit(
        &mut self,
        edit: BlockEdit,
        status: SharedString,
        cx: &mut Context<Self>,
    ) {
        tracing::debug!(
            target: "markion::editing",
            op = "exact_block_edit",
            range = ?edit.range,
            replacement_len = edit.replacement.len(),
            document_version = edit.document_version,
            "block menu edit"
        );
        let transaction =
            match markion::selection::EditTransaction::from_edit(&self.active_tab().document, edit)
            {
                Ok(transaction) => transaction,
                Err(error) => {
                    self.report_block_edit_error(error, cx);
                    return;
                }
            };
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        // The edit is bound to the version it was computed against; the
        // checked boundary rejects a block command that outlived an edit.
        let Some(receipt) = self.apply_document_mutation("exact_block_edit", transaction.mutation)
        else {
            cx.notify();
            return;
        };
        if !receipt.changed {
            return;
        }
        self.commit_undo_snapshot(snapshot);
        let tab = self.active_tab_mut();
        tab.selected_range = transaction.selection_after;
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.dismiss_visual_block_menu();
        self.status = status;
        self.after_document_changed(cx);
        cx.notify();
    }

    fn report_block_edit_error(&mut self, error: BlockEditError, cx: &mut Context<Self>) {
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.dismiss_visual_block_menu();
        self.status = p1_t(
            self.language,
            match error {
                BlockEditError::Stale => P1Msg::BlockStale,
                BlockEditError::Unsupported | BlockEditError::Ambiguous => P1Msg::BlockUnsupported,
            },
        )
        .into();
        cx.notify();
    }

    pub(super) fn request_image_import(
        &mut self,
        inputs: Vec<PendingImageInput>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if inputs.is_empty() {
            return;
        }
        let batch = PendingImageBatch {
            document: self.active_tab().document.instance_id(),
            selection: self.active_tab().selected_range.clone(),
            inputs,
            block_below: None,
        };
        self.request_image_batch(batch, window, cx);
    }

    fn request_image_batch(
        &mut self,
        batch: PendingImageBatch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let requires_document_base = batch.inputs.iter().any(|input| match input.source_kind {
            PendingImageSourceKind::Clipboard => matches!(
                self.image_preferences.clipboard_policy,
                markion::ClipboardImagePolicy::Save
            ),
            PendingImageSourceKind::Local => matches!(
                self.image_preferences.local_policy,
                markion::LocalImagePolicy::Copy
            ),
            PendingImageSourceKind::Remote => matches!(
                self.image_preferences.remote_policy,
                markion::RemoteImagePolicy::Download
            ),
        });
        let Some(tab_index) = self
            .tabs
            .iter()
            .position(|tab| tab.is_document() && tab.document.instance_id() == batch.document)
        else {
            return;
        };
        if requires_document_base && self.tabs[tab_index].document.path().is_none() {
            self.pending_image_import = Some(batch);
            self.status = p0_t(self.language, P0Msg::SaveBeforeImage).into();
            if tab_index == self.active_tab {
                self.save_document_as(&SaveDocumentAs, window, cx);
            } else {
                cx.notify();
            }
            return;
        }
        self.start_image_insertion(batch, cx);
    }

    pub(super) fn flush_pending_image_import(&mut self, cx: &mut Context<Self>) {
        let Some(batch) = self.pending_image_import.take() else {
            return;
        };
        if self.tabs.iter().any(|tab| {
            tab.is_document()
                && tab.document.instance_id() == batch.document
                && tab.document.path().is_some()
        }) {
            self.start_image_insertion(batch, cx);
        }
    }

    pub(super) fn set_image_presentation_at(
        &mut self,
        offset: usize,
        presentation: ImagePresentation,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = inline_image_at(self.active_tab().document.text(), offset) else {
            return;
        };
        let replacement = serialize_inline_image_with_authored_label(
            &target.authored_label,
            &target.url,
            target.title.as_deref(),
            Some(ImagePresentation {
                width_percent: clamp_image_width_percent(presentation.width_percent),
                alignment: presentation.alignment,
            }),
        );
        self.replace_exact_inline_target(target.source_range, replacement, cx);
    }

    fn equalize_visual_table_columns(&mut self, target: BlockTarget, cx: &mut Context<Self>) {
        let resolved = {
            let tab = self.active_tab();
            let blocks = tab.document.visual_blocks_shared();
            validate_block_target(tab.document.version(), &blocks, &target)
                .ok()
                .and_then(|(_, block)| table_equalize_target(tab, block))
        };
        self.dismiss_visual_block_menu();
        let Some((table_offset, percents)) = resolved else {
            cx.notify();
            return;
        };
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let Some(comment_range) = self
            .active_tab_mut()
            .document
            .set_table_column_widths_at(table_offset, &percents)
        else {
            cx.notify();
            return;
        };
        if self.active_tab().document.text() != snapshot.document.text() {
            self.commit_undo_snapshot(snapshot);
            let tab = self.active_tab_mut();
            tab.selected_range = comment_range.end..comment_range.end;
            tab.selection_reversed = false;
            tab.marked_range = None;
            self.after_document_changed(cx);
        }
        cx.notify();
    }

    pub(super) fn set_table_column_widths_at(
        &mut self,
        offset: usize,
        percents: Vec<u8>,
        cx: &mut Context<Self>,
    ) {
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let tab = self.active_tab_mut();
        if tab
            .document
            .set_table_column_widths_at(offset, &percents)
            .is_none()
        {
            return;
        }
        if tab.document.text() != snapshot.document.text() {
            self.commit_undo_snapshot(snapshot);
            self.after_document_changed(cx);
        }
        cx.notify();
    }

    pub(super) fn on_visual_table_column_drag_move(
        &mut self,
        event: &DragMoveEvent<DraggedTableColumnHandle>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let handle = event.drag(cx).clone();
        let table_width = f32::from(event.bounds.size.width);
        self.update_visual_table_column_drag(
            &handle,
            f32::from(event.event.position.x),
            table_width,
            cx,
        );
    }

    pub(super) fn on_visual_table_column_drag_drop(
        &mut self,
        _: &DraggedTableColumnHandle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_visual_table_column_drag(cx);
    }

    pub(super) fn on_visual_image_resize_drag_move(
        &mut self,
        event: &DragMoveEvent<DraggedImageResizeHandle>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let handle = event.drag(cx).clone();
        let image_width = f32::from(event.bounds.size.width);
        self.update_visual_image_resize_drag(
            &handle,
            f32::from(event.event.position.x),
            image_width,
            cx,
        );
    }

    pub(super) fn on_visual_image_resize_drag_drop(
        &mut self,
        _: &DraggedImageResizeHandle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_visual_image_resize_drag(cx);
    }

    fn update_visual_table_column_drag(
        &mut self,
        handle: &DraggedTableColumnHandle,
        mouse_x: f32,
        table_width: f32,
        cx: &mut Context<Self>,
    ) {
        let font_size = self.typography_metrics().table_font_size;
        let tab = self.active_tab_mut();
        if tab.document.version() != handle.document_version {
            tab.visual_table_column_drag = None;
            return;
        }
        if let Some(drag) = tab.visual_table_column_drag.as_mut() {
            if drag.block_id != handle.block_id || drag.left_column != handle.left_column {
                return;
            }
            if table_width > 1.0 {
                drag.table_width = table_width;
            }
            let width = drag.table_width.max(1.0);
            let delta = ((mouse_x - drag.start_x) / width * 100.0).round() as i16;
            let start_left = i16::from(
                drag.start_percents
                    .get(drag.left_column)
                    .copied()
                    .unwrap_or(50),
            );
            let new_left = (start_left + delta).clamp(0, 100) as u8;
            if let Some(next) = redistribute_adjacent_column_percents(
                &drag.start_percents,
                drag.left_column,
                new_left,
            ) {
                if drag.live_percents != next {
                    drag.live_percents = next;
                    cx.notify();
                }
            }
            return;
        }
        let Some(block) = tab
            .document
            .visual_blocks_shared()
            .iter()
            .find(|block| block.id == handle.block_id)
            .cloned()
        else {
            return;
        };
        let VisualBlockKind::Table { rows, .. } = &block.kind else {
            return;
        };
        let column_count = rows.iter().map(Vec::len).max().unwrap_or(0);
        if handle.left_column + 1 >= column_count {
            return;
        }
        let source = tab
            .document
            .text()
            .get(block.source_range.clone())
            .unwrap_or("");
        let percents = authored_table_column_percents(source, column_count)
            .or_else(|| percents_from_flex_weights(&table_column_flex_weights(rows, font_size)));
        let Some(percents) = percents else {
            return;
        };
        let tab = self.active_tab_mut();
        tab.visual_table_column_drag = Some(VisualTableColumnDrag {
            block_id: handle.block_id,
            left_column: handle.left_column,
            start_x: mouse_x,
            table_width: table_width.max(1.0),
            live_percents: percents.clone(),
            start_percents: percents,
            document_version: handle.document_version,
            table_offset: handle.table_offset,
        });
        cx.notify();
    }

    fn commit_visual_table_column_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.active_tab_mut().visual_table_column_drag.take() else {
            return;
        };
        if drag.live_percents == drag.start_percents {
            cx.notify();
            return;
        }
        self.set_table_column_widths_at(drag.table_offset, drag.live_percents, cx);
    }

    fn update_visual_image_resize_drag(
        &mut self,
        handle: &DraggedImageResizeHandle,
        mouse_x: f32,
        image_width: f32,
        cx: &mut Context<Self>,
    ) {
        let tab = self.active_tab_mut();
        if tab.document.version() != handle.document_version {
            tab.visual_image_resize_drag = None;
            return;
        }
        if let Some(drag) = tab.visual_image_resize_drag.as_mut() {
            if drag.offset != handle.offset {
                return;
            }
            if image_width > 1.0 && drag.start_image_width <= 1.0 {
                drag.start_image_width = image_width;
            }
            let start_width = drag.start_image_width.max(1.0);
            let full_width = start_width / (f32::from(drag.start_percent).max(1.0) / 100.0);
            let new_percent = ((start_width + (mouse_x - drag.start_x)) / full_width * 100.0)
                .round()
                .clamp(10.0, 100.0) as u8;
            let snapped = snap_image_width_percent(new_percent);
            if drag.live_percent != snapped {
                drag.live_percent = snapped;
                cx.notify();
            }
            return;
        }
        let Some(target) = inline_image_at(tab.document.text(), handle.offset) else {
            return;
        };
        let start_percent = target
            .presentation
            .map(|presentation| clamp_image_width_percent(presentation.width_percent))
            .unwrap_or(100);
        tab.visual_image_resize_drag = Some(VisualImageResizeDrag {
            offset: handle.offset,
            start_x: mouse_x,
            start_percent,
            start_image_width: image_width.max(1.0),
            live_percent: start_percent,
            document_version: handle.document_version,
        });
        cx.notify();
    }

    pub(super) fn commit_visual_image_resize_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.active_tab_mut().visual_image_resize_drag.take() else {
            return;
        };
        let Some(target) = inline_image_at(self.active_tab().document.text(), drag.offset) else {
            cx.notify();
            return;
        };
        let alignment = target
            .presentation
            .map(|presentation| presentation.alignment)
            .unwrap_or_default();
        if target
            .presentation
            .is_some_and(|presentation| presentation.width_percent == drag.live_percent)
            && drag.live_percent == drag.start_percent
        {
            cx.notify();
            return;
        }
        self.set_image_presentation_at(
            drag.offset,
            ImagePresentation {
                width_percent: drag.live_percent,
                alignment,
            },
            cx,
        );
    }

    pub(super) fn replace_image_resource_at(&mut self, offset: usize, cx: &mut Context<Self>) {
        let scan = self.active_tab().document.image_occurrence_scan();
        let Some(occurrence) = scan.occurrences.iter().find(|occurrence| {
            occurrence.full_range.start <= offset && offset <= occurrence.full_range.end
        }) else {
            self.status = p0_t(self.language, P0Msg::ImageSourceAmbiguous).into();
            cx.notify();
            return;
        };
        let document = self.active_tab().document.instance_id();
        let occurrence = occurrence.id;
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(p0_t(self.language, P0Msg::ChooseReplacementImage).into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(source_path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |app, cx| {
                if !image_extension_supported(&source_path) {
                    app.status = p0_t(app.language, P0Msg::UnsupportedImage).into();
                    cx.notify();
                    return;
                }
                app.start_image_replacement(
                    document,
                    occurrence,
                    markion::ImageInput::Local(source_path),
                    cx,
                );
            });
        })
        .detach();
    }

    fn replace_exact_inline_target(
        &mut self,
        source_range: Range<usize>,
        replacement: String,
        cx: &mut Context<Self>,
    ) {
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let start = source_range.start;
        let mutation = {
            let tab = self.active_tab_mut();
            tab.document.prepare_range_mutation(
                MutationOrigin::MarkdownFormat,
                source_range,
                &replacement,
            )
        };
        if self
            .apply_document_mutation("replace_exact_inline_target", mutation)
            .is_none()
        {
            cx.notify();
            return;
        }
        self.commit_undo_snapshot(snapshot);
        let tab = self.active_tab_mut();
        tab.selected_range = start..start + replacement.len();
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.status = t(self.language, Msg::StatusFmtImage).into();
        self.after_document_changed(cx);
        cx.notify();
    }

    pub(super) fn snapshot(&self) -> EditorSnapshot {
        self.active_tab().snapshot()
    }

    pub(super) fn push_undo_snapshot(&mut self) {
        self.active_tab_mut().push_undo_snapshot();
    }

    pub(super) fn commit_undo_snapshot(&mut self, snapshot: EditorSnapshot) {
        self.active_tab_mut().commit_undo_snapshot(snapshot);
    }

    pub(super) fn undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        tracing::debug!(target: "markion::editing", op = "undo", "undo invoked");
        if self.pending_name_input.is_some() {
            self.status = t(self.language, Msg::StatusNothingToUndo).into();
            cx.notify();
            return;
        }
        if let Some(message) = self.active_git_lock_message() {
            self.status = message.into();
            cx.notify();
            return;
        }
        if self.active_tab_mut().apply_undo() {
            self.active_menu = None;
            self.after_document_changed(cx);
            self.status = t(self.language, Msg::StatusUndo).into();
        } else {
            self.status = t(self.language, Msg::StatusNothingToUndo).into();
        }
        cx.notify();
    }

    pub(super) fn redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        tracing::debug!(target: "markion::editing", op = "redo", "redo invoked");
        if self.pending_name_input.is_some() {
            self.status = t(self.language, Msg::StatusNothingToRedo).into();
            cx.notify();
            return;
        }
        if let Some(message) = self.active_git_lock_message() {
            self.status = message.into();
            cx.notify();
            return;
        }
        if self.active_tab_mut().apply_redo() {
            self.active_menu = None;
            self.after_document_changed(cx);
            self.status = t(self.language, Msg::StatusRedo).into();
        } else {
            self.status = t(self.language, Msg::StatusNothingToRedo).into();
        }
        cx.notify();
    }

    fn read_only_document_action(&self) -> bool {
        matches!(self.rendered_view_mode(), ViewMode::Read) && !self.has_text_input_focus()
    }

    pub(super) fn apply_markdown_format(
        &mut self,
        format: MarkdownFormat,
        status: SharedString,
        cx: &mut Context<Self>,
    ) {
        let range = self.active_tab().selected_range.clone();
        self.apply_markdown_format_at(range, format, status, cx);
    }

    fn apply_markdown_format_at(
        &mut self,
        range: Range<usize>,
        format: MarkdownFormat,
        status: SharedString,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() || matches!(self.rendered_view_mode(), ViewMode::Read)
        {
            self.status = t(self.language, Msg::StatusNoFormattingChange).into();
            cx.notify();
            return;
        }
        tracing::debug!(
            target: "markion::editing",
            op = "apply_markdown_format",
            selection = ?self.active_tab().selected_range,
            "format action"
        );
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let tab = self.active_tab_mut();
        let new_range = tab.document.apply_markdown_format(range, format);
        let changed = tab.document.text() != snapshot.document.text();
        if changed {
            self.commit_undo_snapshot(snapshot);
            let tab = self.active_tab_mut();
            tab.selected_range = new_range;
            tab.selection_reversed = false;
            tab.marked_range = None;
            self.active_menu = None;
            self.status = status;
            self.after_document_changed(cx);
        } else {
            self.status = t(self.language, Msg::StatusNoFormattingChange).into();
        }
        cx.notify();
    }

    pub(super) fn apply_table_edit(
        &mut self,
        edit: TableEdit,
        status: SharedString,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit_at(self.cursor_offset(), edit, status, cx);
    }

    pub(super) fn apply_table_edit_at(
        &mut self,
        offset: usize,
        edit: TableEdit,
        status: SharedString,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() {
            return;
        }
        tracing::debug!(
            target: "markion::editing",
            op = "table_edit",
            offset,
            "table toolbar or source command"
        );
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let tab = self.active_tab_mut();
        let result = tab.document.edit_table_at(offset, edit);
        let changed = tab.document.text() != snapshot.document.text();
        let new_range = result.as_ref().map(|r| r.selected_range.clone());
        if changed {
            self.commit_undo_snapshot(snapshot);
            let tab = self.active_tab_mut();
            if let Some(range) = new_range {
                tab.selected_range = range;
            }
            tab.selection_reversed = false;
            tab.marked_range = None;
            self.active_menu = None;
            self.status = status;
            self.after_document_changed(cx);
        } else if result.is_some() {
            self.active_menu = None;
            self.status = t(self.language, Msg::StatusTableAlreadyFormatted).into();
        } else {
            self.active_menu = None;
            self.status = t(self.language, Msg::StatusNoTableAtCursor).into();
        }
        cx.notify();
    }

    pub(super) fn bold(&mut self, _: &Bold, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(MarkdownFormat::Bold, self.tr(Msg::StatusFmtBold).into(), cx);
    }

    pub(super) fn italic(&mut self, _: &Italic, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Italic,
            self.tr(Msg::StatusFmtItalic).into(),
            cx,
        );
    }

    pub(super) fn inline_code(&mut self, _: &InlineCode, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::InlineCode,
            self.tr(Msg::StatusFmtInlineCode).into(),
            cx,
        );
    }

    pub(super) fn underline(&mut self, _: &Underline, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Underline,
            self.tr(Msg::ItemUnderline).into(),
            cx,
        );
    }

    pub(super) fn strikethrough(
        &mut self,
        _: &Strikethrough,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_markdown_format(
            MarkdownFormat::Strikethrough,
            self.tr(Msg::ItemStrikethrough).into(),
            cx,
        );
    }

    pub(super) fn inline_math(&mut self, _: &InlineMath, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::InlineMath,
            self.tr(Msg::ItemInlineMath).into(),
            cx,
        );
    }

    pub(super) fn superscript(&mut self, _: &Superscript, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Superscript,
            self.tr(Msg::ItemSuperscript).into(),
            cx,
        );
    }

    pub(super) fn subscript(&mut self, _: &Subscript, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Subscript,
            self.tr(Msg::ItemSubscript).into(),
            cx,
        );
    }

    pub(super) fn clear_formatting(
        &mut self,
        _: &ClearFormatting,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_markdown_format(
            MarkdownFormat::ClearFormatting,
            self.tr(Msg::ItemClearFormatting).into(),
            cx,
        );
    }

    pub(super) fn insert_link(&mut self, _: &InsertLink, _: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            self.open_link_editor(cx);
        } else {
            self.apply_markdown_format(
                MarkdownFormat::Link,
                self.tr(Msg::StatusFmtLink).into(),
                cx,
            );
        }
    }

    pub(super) fn open_link_editor(&mut self, cx: &mut Context<Self>) {
        let cursor = self.active_tab().cursor_offset();
        self.open_link_editor_at(cursor, cx);
    }

    pub(super) fn open_link_editor_at(&mut self, cursor: usize, cx: &mut Context<Self>) {
        if !self.supports_markdown_editing() {
            return;
        }
        let document = &self.active_tab().document;
        let text = document.text();
        if let Some(anchor) = simple_html_anchor_at(text, cursor) {
            self.show_link_editor(
                anchor.source_range,
                anchor.label,
                anchor.url,
                anchor.title,
                true,
                cx,
            );
            return;
        }
        if self.stable_visual_inline
            && let Some(range) = non_simple_anchor_range(text, document, cursor)
        {
            self.dismiss_visual_block_menu();
            self.open_token_editor(TokenEditorKind::Raw, range, cx);
            return;
        }
        let selected = self.active_tab().safe_selected_range();
        if let Some(link) = inline_link_at(text, cursor) {
            self.show_link_editor(
                link.source_range,
                link.label,
                link.url,
                link.title,
                false,
                cx,
            );
            return;
        }
        let label = if selected.is_empty() {
            "link text".into()
        } else {
            text.get(selected.clone()).unwrap_or("").to_string()
        };
        self.show_link_editor(selected, label, String::new(), None, false, cx);
    }

    fn open_existing_link_editor(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        let Some(authored) = self.active_tab().document.text().get(range.clone()) else {
            self.close_visual_block_menu(cx);
            return;
        };
        // Parse only the rendered link's proven source span. A reference link
        // or autolink must keep its authored form in the exact-token editor.
        if let Some(link) =
            inline_link_at(authored, 0).filter(|link| link.source_range == (0..authored.len()))
        {
            self.show_link_editor(range, link.label, link.url, link.title, false, cx);
        } else if let Some(anchor) = simple_html_anchor_at(authored, 0)
            .filter(|anchor| anchor.source_range == (0..authored.len()))
        {
            self.show_link_editor(range, anchor.label, anchor.url, anchor.title, true, cx);
        } else {
            self.dismiss_visual_block_menu();
            self.open_token_editor(TokenEditorKind::Raw, range, cx);
        }
    }

    fn show_link_editor(
        &mut self,
        source_range: Range<usize>,
        label: String,
        url: String,
        title: Option<String>,
        html_anchor: bool,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_visual_block_menu();
        self.token_editor = None;
        let cursor = url.len();
        self.link_editor = Some(LinkEditorState {
            kind: LinkEditorKind::Link,
            source_range,
            document_version: self.active_tab().document.version(),
            label,
            url,
            title: title.unwrap_or_default(),
            field: LinkEditorField::Url,
            html_anchor,
            cursor,
            anchor: cursor,
            block_below: None,
        });
        self.input_marked_len = 0;
        self.status = p0_t(self.language, P0Msg::EditingLink).into();
        cx.notify();
    }

    pub(super) fn open_stable_token_at(&mut self, cursor: usize, cx: &mut Context<Self>) {
        if !self.stable_visual_inline || !self.supports_markdown_editing() {
            return;
        }
        let document = &self.active_tab().document;
        let range = stable_opaque_token_range(document, cursor, true)
            .or_else(|| stable_opaque_token_range(document, cursor, false));
        let Some(range) = range else {
            return;
        };
        self.open_token_editor(TokenEditorKind::Raw, range, cx);
    }

    pub(super) fn open_inline_math_editor(
        &mut self,
        source_range: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if !self.stable_visual_inline {
            return;
        }
        let text = self.active_tab().document.text();
        let Some(authored) = text.get(source_range.clone()) else {
            return;
        };
        let draft = inline_math_payload(authored);
        let caret = draft.len();
        self.link_editor = None;
        self.token_editor = Some(TokenEditorState {
            kind: TokenEditorKind::MathPayload,
            source_range,
            document_version: self.active_tab().document.version(),
            draft,
            cursor: caret,
            anchor: caret,
            block_below: None,
        });
        self.input_marked_len = 0;
        self.status = t(self.language, Msg::VisualInlineEditFormula).into();
        cx.notify();
    }

    fn open_token_editor(
        &mut self,
        kind: TokenEditorKind,
        source_range: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() {
            return;
        }
        let Some(draft) = self.active_tab().document.text().get(source_range.clone()) else {
            return;
        };
        let draft = draft.to_string();
        let caret = draft.len();
        self.link_editor = None;
        self.token_editor = Some(TokenEditorState {
            kind,
            source_range,
            document_version: self.active_tab().document.version(),
            draft,
            cursor: caret,
            anchor: caret,
            block_below: None,
        });
        self.input_marked_len = 0;
        self.status = t(
            self.language,
            match kind {
                TokenEditorKind::MathPayload => Msg::VisualInlineEditFormula,
                TokenEditorKind::Raw => Msg::VisualInlineEditSource,
            },
        )
        .into();
        cx.notify();
    }

    pub(super) fn cancel_token_editor(&mut self, cx: &mut Context<Self>) {
        self.token_editor = None;
        self.input_marked_len = 0;
        self.status = t(self.language, Msg::StatusCanceled).into();
        cx.notify();
    }

    pub(super) fn confirm_token_editor(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.token_editor.take() else {
            return;
        };
        self.input_marked_len = 0;
        if !self.supports_markdown_editing()
            || self.active_tab().document.version() != editor.document_version
        {
            self.status = p0_t(self.language, P0Msg::LinkStale).into();
            cx.notify();
            return;
        }
        let current = self
            .active_tab()
            .document
            .text()
            .get(editor.source_range.clone())
            .unwrap_or("")
            .to_string();
        if editor.kind == TokenEditorKind::MathPayload
            && !current.trim().starts_with('$')
            && editor.draft.trim().is_empty()
        {
            self.token_editor = Some(editor);
            cx.notify();
            return;
        }
        let replacement = match editor.kind {
            TokenEditorKind::Raw => editor.draft,
            TokenEditorKind::MathPayload => wrap_inline_math_payload(&current, &editor.draft),
        };
        if replacement == current {
            self.status = t(self.language, Msg::StatusCanceled).into();
            cx.notify();
            return;
        }
        if let Some(block_target) = editor.block_below {
            let tab = self.active_tab();
            let blocks = tab.document.visual_blocks_shared();
            match markion::block_edit::insert_content_below(
                tab.document.text(),
                tab.document.version(),
                &blocks,
                &block_target,
                &replacement,
            ) {
                Ok(edit) => self.apply_exact_block_edit(
                    edit,
                    t(self.language, Msg::StatusEditing).into(),
                    cx,
                ),
                Err(_) => {
                    self.status = p0_t(self.language, P0Msg::LinkStale).into();
                    cx.notify();
                }
            }
            return;
        }
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let start = editor.source_range.start;
        let mutation = {
            let tab = self.active_tab_mut();
            CheckedMutation::range(
                tab.document.instance_id(),
                editor.document_version,
                MutationOrigin::MarkdownFormat,
                editor.source_range.clone(),
                current,
                &replacement,
            )
        };
        if self
            .apply_document_mutation("confirm_token_editor", mutation)
            .is_none()
        {
            cx.notify();
            return;
        }
        self.commit_undo_snapshot(snapshot);
        let tab = self.active_tab_mut();
        tab.selected_range = start..start + replacement.len();
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.status = t(self.language, Msg::StatusEditing).into();
        self.after_document_changed(cx);
        cx.notify();
    }

    pub(super) fn focus_link_editor_field(
        &mut self,
        field: LinkEditorField,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.link_editor.as_mut() else {
            return;
        };
        if editor.field == field {
            cx.notify();
            return;
        }
        editor.field = field;
        let end = match field {
            LinkEditorField::Label => editor.label.len(),
            LinkEditorField::Url => editor.url.len(),
            LinkEditorField::Title => editor.title.len(),
        };
        editor.cursor = end;
        editor.anchor = end;
        self.input_marked_len = 0;
        cx.notify();
    }

    pub(super) fn drag_overlay_caret(
        &mut self,
        drag: OverlayTextDrag,
        offset: usize,
        cx: &mut Context<Self>,
    ) {
        if self.overlay_text_drag != Some(drag) {
            return;
        }
        match drag {
            OverlayTextDrag::Token => {
                let Some(editor) = self.token_editor.as_mut() else {
                    return;
                };
                extend_overlay_caret(&editor.draft, &mut editor.cursor, offset);
            }
            OverlayTextDrag::Link(field) => {
                let Some(editor) = self.link_editor.as_mut() else {
                    return;
                };
                if editor.field != field {
                    return;
                }
                let LinkEditorState {
                    field,
                    label,
                    url,
                    title,
                    cursor,
                    ..
                } = editor;
                let text = match *field {
                    LinkEditorField::Label => label.as_str(),
                    LinkEditorField::Url => url.as_str(),
                    LinkEditorField::Title => title.as_str(),
                };
                extend_overlay_caret(text, cursor, offset);
            }
        }
        cx.notify();
    }

    pub(super) fn place_link_editor_caret(
        &mut self,
        field: LinkEditorField,
        offset: usize,
        extend: bool,
        click_count: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.link_editor.as_mut() else {
            return;
        };
        editor.field = field;
        let LinkEditorState {
            field,
            label,
            url,
            title,
            cursor,
            anchor,
            ..
        } = editor;
        let text = match *field {
            LinkEditorField::Label => label.as_str(),
            LinkEditorField::Url => url.as_str(),
            LinkEditorField::Title => title.as_str(),
        };
        place_overlay_caret(text, cursor, anchor, offset, extend, click_count);
        self.input_marked_len = 0;
        cx.notify();
    }

    pub(super) fn place_token_editor_caret(
        &mut self,
        offset: usize,
        extend: bool,
        click_count: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.token_editor.as_mut() else {
            return;
        };
        place_overlay_caret(
            &editor.draft,
            &mut editor.cursor,
            &mut editor.anchor,
            offset,
            extend,
            click_count,
        );
        self.input_marked_len = 0;
        cx.notify();
    }

    pub(super) fn move_overlay_caret(
        &mut self,
        movement: SearchCaretMove,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(editor) = self.token_editor.as_mut() {
            move_overlay_buffer(
                &mut editor.draft,
                &mut editor.cursor,
                &mut editor.anchor,
                movement,
            );
            self.input_marked_len = 0;
            cx.notify();
            return true;
        }
        let Some(editor) = self.link_editor.as_mut() else {
            return false;
        };
        let LinkEditorState {
            field,
            label,
            url,
            title,
            cursor,
            anchor,
            ..
        } = editor;
        let text = match *field {
            LinkEditorField::Label => label,
            LinkEditorField::Url => url,
            LinkEditorField::Title => title,
        };
        move_overlay_buffer(text, cursor, anchor, movement);
        self.input_marked_len = 0;
        cx.notify();
        true
    }

    pub(super) fn insert_overlay_text(
        &mut self,
        text: &str,
        keep_marked: bool,
        cx: &mut Context<Self>,
    ) {
        let marked = self.input_marked_len;
        if let Some(editor) = self.token_editor.as_mut() {
            insert_overlay_buffer(
                &mut editor.draft,
                &mut editor.cursor,
                &mut editor.anchor,
                marked,
                text,
            );
        } else if let Some(editor) = self.link_editor.as_mut() {
            let LinkEditorState {
                field,
                label,
                url,
                title,
                cursor,
                anchor,
                ..
            } = editor;
            let buffer = match *field {
                LinkEditorField::Label => label,
                LinkEditorField::Url => url,
                LinkEditorField::Title => title,
            };
            insert_overlay_buffer(buffer, cursor, anchor, marked, text);
        } else {
            return;
        }
        self.input_marked_len = if keep_marked { text.len() } else { 0 };
        self.after_input_changed(cx);
    }

    pub(super) fn backspace_overlay_text(&mut self, cx: &mut Context<Self>) -> bool {
        let marked = self.input_marked_len;
        if let Some(editor) = self.token_editor.as_mut() {
            backspace_overlay_buffer(
                &mut editor.draft,
                &mut editor.cursor,
                &mut editor.anchor,
                marked,
            );
        } else if let Some(editor) = self.link_editor.as_mut() {
            let LinkEditorState {
                field,
                label,
                url,
                title,
                cursor,
                anchor,
                ..
            } = editor;
            let buffer = match *field {
                LinkEditorField::Label => label,
                LinkEditorField::Url => url,
                LinkEditorField::Title => title,
            };
            backspace_overlay_buffer(buffer, cursor, anchor, marked);
        } else {
            return false;
        }
        self.input_marked_len = 0;
        self.after_input_changed(cx);
        true
    }

    pub(super) fn delete_overlay_text_forward(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(editor) = self.token_editor.as_mut() {
            delete_overlay_buffer(&mut editor.draft, &mut editor.cursor, &mut editor.anchor);
        } else if let Some(editor) = self.link_editor.as_mut() {
            let LinkEditorState {
                field,
                label,
                url,
                title,
                cursor,
                anchor,
                ..
            } = editor;
            let buffer = match *field {
                LinkEditorField::Label => label,
                LinkEditorField::Url => url,
                LinkEditorField::Title => title,
            };
            delete_overlay_buffer(buffer, cursor, anchor);
        } else {
            return false;
        }
        self.input_marked_len = 0;
        self.after_input_changed(cx);
        true
    }

    pub(super) fn cancel_link_editor(&mut self, cx: &mut Context<Self>) {
        self.link_editor = None;
        self.input_marked_len = 0;
        self.overlay_text_drag = None;
        self.status = t(self.language, Msg::StatusCanceled).into();
        cx.notify();
    }

    pub(super) fn confirm_link_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.link_editor.take() else {
            return;
        };
        self.input_marked_len = 0;
        if !editor.kind.is_preference() && !self.supports_markdown_editing() {
            cx.notify();
            return;
        }
        if editor.url.trim().is_empty() {
            self.link_editor = Some(editor);
            self.status = p0_t(self.language, P0Msg::LinkUrlRequired).into();
            cx.notify();
            return;
        }
        match editor.kind {
            LinkEditorKind::ImageDirectory => {
                let document = self
                    .active_tab()
                    .document
                    .path()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from("untitled.md"));
                if let Err(error) =
                    markion::resolve_resource_directory(&document, editor.url.trim())
                {
                    self.link_editor = Some(editor);
                    self.status = error.to_string().into();
                    cx.notify();
                    return;
                }
                self.image_preferences.directory = editor.url.trim().to_owned();
                self.persist_preferences();
                cx.notify();
                return;
            }
            LinkEditorKind::PicGoEndpoint => {
                self.image_preferences.picgo_http.endpoint = editor.url.trim().to_owned();
                self.persist_preferences();
                cx.notify();
                return;
            }
            LinkEditorKind::PicGoCoreArguments => {
                self.image_preferences.picgo_core.launcher_args = editor
                    .url
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .collect();
                self.persist_preferences();
                cx.notify();
                return;
            }
            LinkEditorKind::ImageCommandArguments => {
                self.image_preferences.command.args = editor
                    .url
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .collect();
                self.persist_preferences();
                cx.notify();
                return;
            }
            LinkEditorKind::Link | LinkEditorKind::Image | LinkEditorKind::ImageProperties => {}
        }
        if self.active_tab().document.version() != editor.document_version
            || editor.source_range.end > self.active_tab().document.text().len()
        {
            self.status = p0_t(self.language, P0Msg::LinkStale).into();
            cx.notify();
            return;
        }
        if editor.kind == LinkEditorKind::ImageProperties {
            let occurrence = self
                .active_tab()
                .document
                .image_occurrence_scan()
                .occurrences
                .into_iter()
                .find(|image| image.full_range == editor.source_range);
            let Some(image) = occurrence else {
                cx.notify();
                return;
            };
            let original_label = self.image_property_label(&image);
            let original_title = self.image_property_title(&image);
            if original_label == editor.label
                && image.semantic_url == editor.url
                && original_title == editor.title
            {
                cx.notify();
                return;
            }
            if original_label == editor.label && original_title == editor.title {
                let edit = image.replacement(editor.url.trim());
                self.replace_exact_inline_target(edit.range, edit.replacement, cx);
                self.move_to(image.full_range.start, cx);
                return;
            }
            let target =
                inline_image_at(self.active_tab().document.text(), editor.source_range.start);
            let presentation = target.as_ref().and_then(|image| image.presentation);
            let replacement =
                if let Some(target) = target.filter(|target| target.label == editor.label) {
                    serialize_inline_image_with_authored_label(
                        &target.authored_label,
                        editor.url.trim(),
                        (!editor.title.trim().is_empty()).then_some(editor.title.trim()),
                        presentation,
                    )
                } else {
                    serialize_inline_image(
                        &editor.label,
                        editor.url.trim(),
                        (!editor.title.trim().is_empty()).then_some(editor.title.trim()),
                        presentation,
                    )
                };
            let start = editor.source_range.start;
            self.replace_exact_inline_target(editor.source_range, replacement, cx);
            self.move_to(start, cx);
            return;
        }
        if editor.kind == LinkEditorKind::Image {
            let document = self.active_tab().document.instance_id();
            self.request_image_batch(
                PendingImageBatch {
                    document,
                    selection: editor.source_range,
                    inputs: vec![PendingImageInput {
                        label: editor.label,
                        title: (!editor.title.trim().is_empty())
                            .then(|| editor.title.trim().into()),
                        input: markion::ImageInput::Remote(editor.url.trim().to_owned()),
                        source_kind: PendingImageSourceKind::Remote,
                    }],
                    block_below: editor.block_below,
                },
                window,
                cx,
            );
            return;
        }
        let current = self
            .active_tab()
            .document
            .text()
            .get(editor.source_range.clone())
            .unwrap_or("")
            .to_string();
        let replacement = if editor.html_anchor {
            let unchanged = simple_html_anchor_at(&current, 0).is_some_and(|parsed| {
                parsed.label == editor.label
                    && parsed.url == editor.url.trim()
                    && parsed.title.unwrap_or_default() == editor.title.trim()
            });
            if unchanged {
                current.clone()
            } else {
                serialize_html_anchor(
                    &editor.label,
                    editor.url.trim(),
                    (!editor.title.trim().is_empty()).then_some(editor.title.trim()),
                )
            }
        } else if let Some(target) =
            inline_link_at(&current, 0).filter(|target| target.label == editor.label)
        {
            serialize_inline_link_with_authored_label(
                &target.authored_label,
                editor.url.trim(),
                (!editor.title.trim().is_empty()).then_some(editor.title.trim()),
            )
        } else {
            serialize_inline_link(
                &editor.label,
                editor.url.trim(),
                (!editor.title.trim().is_empty()).then_some(editor.title.trim()),
            )
        };
        if replacement == current {
            self.status = t(self.language, Msg::StatusFmtLink).into();
            cx.notify();
            return;
        }
        if let Some(block_target) = editor.block_below {
            let tab = self.active_tab();
            let blocks = tab.document.visual_blocks_shared();
            match markion::block_edit::insert_content_below(
                tab.document.text(),
                tab.document.version(),
                &blocks,
                &block_target,
                &replacement,
            ) {
                Ok(edit) => self.apply_exact_block_edit(
                    edit,
                    t(self.language, Msg::StatusFmtLink).into(),
                    cx,
                ),
                Err(_) => {
                    self.status = p0_t(self.language, P0Msg::LinkStale).into();
                    cx.notify();
                }
            }
            return;
        }
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let start = editor.source_range.start;
        // The link editor captured its source range at `document_version`;
        // the checked boundary enforces exactly that generation.
        let mutation = {
            let tab = self.active_tab_mut();
            CheckedMutation::range(
                tab.document.instance_id(),
                editor.document_version,
                MutationOrigin::MarkdownFormat,
                editor.source_range.clone(),
                tab.document
                    .text()
                    .get(editor.source_range.clone())
                    .map(str::to_string)
                    .unwrap_or_default(),
                &replacement,
            )
        };
        if self
            .apply_document_mutation("confirm_link_editor", mutation)
            .is_none()
        {
            cx.notify();
            return;
        }
        self.commit_undo_snapshot(snapshot);
        let tab = self.active_tab_mut();
        tab.selected_range = start..start + replacement.len();
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.status = t(self.language, Msg::StatusFmtLink).into();
        self.after_document_changed(cx);
        cx.notify();
    }

    pub(super) fn insert_image(&mut self, _: &InsertImage, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Image,
            self.tr(Msg::StatusFmtImage).into(),
            cx,
        );
    }

    pub(super) fn insert_image_file(
        &mut self,
        _: &InsertImageFile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() {
            return;
        }
        let document = self.active_tab().document.instance_id();
        let selection = self.active_tab().selected_range.clone();
        self.choose_image_files_at(document, selection, None, None, window, cx);
    }

    pub(super) fn choose_image_from_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self
            .link_editor
            .as_ref()
            .filter(|editor| editor.kind == LinkEditorKind::Image)
        else {
            return;
        };
        if editor.document_version != self.active_tab().document.version() {
            self.link_editor = None;
            self.status = p0_t(self.language, P0Msg::LinkStale).into();
            cx.notify();
            return;
        }
        let selection = editor.source_range.clone();
        let metadata = Some((
            editor.label.clone(),
            (!editor.title.trim().is_empty()).then(|| editor.title.trim().to_owned()),
        ));
        let block_below = editor.block_below.clone();
        let document = self.active_tab().document.instance_id();
        self.link_editor = None;
        self.input_marked_len = 0;
        self.choose_image_files_at(document, selection, metadata, block_below, window, cx);
        cx.notify();
    }

    fn choose_image_files_at(
        &mut self,
        document: DocumentInstanceId,
        selection: Range<usize>,
        metadata: Option<(String, Option<String>)>,
        block_below: Option<BlockTarget>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let document_version = self.active_tab().document.version();
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(image_t(self.language, ImageMsg::ChooseFile).into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let inputs = paths
                .into_iter()
                .filter(|path| image_extension_supported(path))
                .map(|path| PendingImageInput {
                    label: metadata
                        .as_ref()
                        .map(|(label, _)| label.clone())
                        .filter(|label| !label.trim().is_empty())
                        .unwrap_or_else(|| {
                            path.file_stem()
                                .and_then(|stem| stem.to_str())
                                .unwrap_or("image")
                                .to_owned()
                        }),
                    title: metadata.as_ref().and_then(|(_, title)| title.clone()),
                    input: markion::ImageInput::Local(path),
                    source_kind: PendingImageSourceKind::Local,
                })
                .collect::<Vec<_>>();
            if inputs.is_empty() {
                return;
            }
            let _ = this.update_in(cx, |app, window, cx| {
                if !app.tabs.iter().any(|tab| {
                    tab.is_document()
                        && tab.document.instance_id() == document
                        && tab.document.version() == document_version
                }) {
                    app.status = p0_t(app.language, P0Msg::LinkStale).into();
                    cx.notify();
                    return;
                }
                app.request_image_batch(
                    PendingImageBatch {
                        document,
                        selection,
                        inputs,
                        block_below,
                    },
                    window,
                    cx,
                );
            });
        })
        .detach();
    }

    fn image_property_label(&self, image: &markion::ImageOccurrence) -> String {
        self.active_tab()
            .document
            .visual_blocks_shared()
            .iter()
            .find_map(|block| {
                if let VisualBlockKind::Image { alt, .. } = &block.kind
                    && block.source_range.contains(&image.full_range.start)
                {
                    Some(alt.clone())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| image.authored_alt.clone())
    }

    fn image_property_title(&self, image: &markion::ImageOccurrence) -> String {
        inline_image_at(self.active_tab().document.text(), image.full_range.start)
            .map(|target| target.title.unwrap_or_default())
            .unwrap_or_else(|| image.resolved_title.clone().unwrap_or_default())
    }

    pub(super) fn open_image_properties_at(&mut self, offset: usize, cx: &mut Context<Self>) {
        if !self.supports_markdown_editing() {
            return;
        }
        let scan = self.active_tab().document.image_occurrence_scan();
        let image = scan
            .occurrences
            .iter()
            .find(|image| image.full_range.start <= offset && offset < image.full_range.end);
        let image = image
            .or_else(|| {
                let blocks = self.active_tab().document.visual_blocks_shared();
                let block = blocks.iter().find(|block| {
                    block.source_span().contains(&offset)
                        && matches!(block.kind, VisualBlockKind::Image { .. })
                })?;
                let mut images = scan.occurrences.iter().filter(|image| {
                    image.full_range.start >= block.source_range.start
                        && image.full_range.end <= block.source_range.end
                });
                let image = images.next()?;
                images.next().is_none().then_some(image)
            })
            .cloned();
        let Some(image) = image else {
            self.close_visual_block_menu(cx);
            return;
        };
        self.dismiss_visual_block_menu();
        self.token_editor = None;
        self.input_marked_len = 0;
        let cursor = image.semantic_url.len();
        let label = self.image_property_label(&image);
        let title = self.image_property_title(&image);
        self.link_editor = Some(LinkEditorState {
            kind: LinkEditorKind::ImageProperties,
            source_range: image.full_range,
            document_version: self.active_tab().document.version(),
            label,
            url: image.semantic_url,
            title,
            field: LinkEditorField::Url,
            html_anchor: false,
            cursor,
            anchor: cursor,
            block_below: None,
        });
        cx.notify();
    }

    pub(super) fn insert_image_url(
        &mut self,
        _: &InsertImageUrl,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() {
            return;
        }
        let selected = self.active_tab().safe_selected_range();
        let label = if selected.is_empty() {
            "image".to_owned()
        } else {
            self.active_tab().document.text()[selected.clone()].to_owned()
        };
        self.link_editor = Some(LinkEditorState {
            kind: LinkEditorKind::Image,
            source_range: selected,
            document_version: self.active_tab().document.version(),
            label,
            url: String::new(),
            title: String::new(),
            field: LinkEditorField::Url,
            html_anchor: false,
            cursor: 0,
            anchor: 0,
            block_below: None,
        });
        self.input_marked_len = 0;
        cx.notify();
    }

    pub(super) fn open_image_preference_editor(
        &mut self,
        kind: LinkEditorKind,
        cx: &mut Context<Self>,
    ) {
        let value = match kind {
            LinkEditorKind::ImageDirectory => self.image_preferences.directory.clone(),
            LinkEditorKind::PicGoEndpoint => self.image_preferences.picgo_http.endpoint.clone(),
            LinkEditorKind::PicGoCoreArguments => {
                self.image_preferences.picgo_core.launcher_args.join("\n")
            }
            LinkEditorKind::ImageCommandArguments => self.image_preferences.command.args.join("\n"),
            LinkEditorKind::Link | LinkEditorKind::Image | LinkEditorKind::ImageProperties => {
                return;
            }
        };
        self.link_editor = Some(LinkEditorState {
            kind,
            source_range: 0..0,
            document_version: self.active_tab().document.version(),
            label: String::new(),
            url: value.clone(),
            title: String::new(),
            field: LinkEditorField::Url,
            html_anchor: false,
            cursor: value.len(),
            anchor: value.len(),
            block_below: None,
        });
        self.input_marked_len = 0;
        cx.notify();
    }

    pub(super) fn apply_heading_level(&mut self, level: u8, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Heading(level),
            self.trf(Msg::StatusFmtHeading, &[&level.to_string()]),
            cx,
        );
    }

    pub(super) fn paragraph(&mut self, _: &Paragraph, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::Paragraph,
            self.tr(Msg::StatusFmtParagraph).into(),
            cx,
        );
    }

    pub(super) fn heading1(&mut self, _: &Heading1, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_heading_level(1, cx);
    }

    pub(super) fn heading2(&mut self, _: &Heading2, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_heading_level(2, cx);
    }

    pub(super) fn heading3(&mut self, _: &Heading3, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_heading_level(3, cx);
    }

    pub(super) fn heading4(&mut self, _: &Heading4, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_heading_level(4, cx);
    }

    pub(super) fn heading5(&mut self, _: &Heading5, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_heading_level(5, cx);
    }

    pub(super) fn heading6(&mut self, _: &Heading6, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_heading_level(6, cx);
    }

    pub(super) fn set_heading_menu_max_level(&mut self, max_level: u8, cx: &mut Context<Self>) {
        let max_level = normalize_heading_menu_max_level(max_level);
        if self.heading_menu_max_level == max_level {
            return;
        }
        self.heading_menu_max_level = max_level;
        self.persist_preferences();
        install_menus(self.language, self.heading_menu_max_level, cx);
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn unordered_list(
        &mut self,
        _: &UnorderedList,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_markdown_format(
            MarkdownFormat::UnorderedList,
            self.tr(Msg::StatusFmtBulletedList).into(),
            cx,
        );
    }

    pub(super) fn ordered_list(&mut self, _: &OrderedList, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::OrderedList,
            self.tr(Msg::StatusFmtNumberedList).into(),
            cx,
        );
    }

    pub(super) fn task_list(&mut self, _: &TaskList, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::TaskList,
            self.tr(Msg::StatusFmtTaskList).into(),
            cx,
        );
    }

    pub(super) fn block_quote(&mut self, _: &BlockQuote, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::BlockQuote,
            self.tr(Msg::StatusFmtBlockQuote).into(),
            cx,
        );
    }

    pub(super) fn code_fence(&mut self, _: &CodeFence, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_format(
            MarkdownFormat::CodeFence,
            self.tr(Msg::StatusFmtCodeBlock).into(),
            cx,
        );
    }

    pub(super) fn format_code_block(
        &mut self,
        _: &FormatCodeBlock,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() || matches!(self.rendered_view_mode(), ViewMode::Read)
        {
            self.status =
                markion::code_format_t(self.language, markion::CodeFormatMsg::StatusReadOnly)
                    .into();
            cx.notify();
            return;
        }
        let selection = self.active_tab().safe_selected_range();
        self.format_code_block_at_range(selection, None, false, cx);
    }

    pub(super) fn format_code_block_at_range(
        &mut self,
        range: Range<usize>,
        block_id: Option<VisualBlockId>,
        auto_triggered: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.supports_markdown_editing() || matches!(self.rendered_view_mode(), ViewMode::Read)
        {
            if !auto_triggered {
                self.status =
                    markion::code_format_t(self.language, markion::CodeFormatMsg::StatusReadOnly)
                        .into();
                cx.notify();
            }
            return;
        }

        let target = {
            let doc = &self.active_tab().document;
            block_id
                .and_then(|id| markion::code_format::fenced_code_block_by_id(doc, id))
                .or_else(|| {
                    markion::code_format::fenced_code_block_for_range(doc, range, auto_triggered)
                })
        };
        let Some(target) = target else {
            if !auto_triggered {
                self.status = markion::code_format_t(
                    self.language,
                    markion::CodeFormatMsg::StatusNoCodeBlock,
                )
                .into();
                cx.notify();
            }
            return;
        };

        let raw_token = target
            .language_token
            .as_deref()
            .map(str::trim)
            .unwrap_or("");
        if raw_token.is_empty() {
            if !auto_triggered {
                self.status = markion::code_format_t(
                    self.language,
                    markion::CodeFormatMsg::StatusMissingLanguage,
                )
                .into();
                cx.notify();
            }
            return;
        }
        let Some(code_language) = target.language else {
            if !auto_triggered {
                self.status = markion::code_format_tf(
                    self.language,
                    markion::CodeFormatMsg::StatusUnsupportedLanguage,
                    &[raw_token],
                )
                .into();
                cx.notify();
            }
            return;
        };

        if target.expected_payload.trim().is_empty() {
            if !auto_triggered {
                self.status = markion::code_format_t(
                    self.language,
                    markion::CodeFormatMsg::StatusAlreadyFormatted,
                )
                .into();
                cx.notify();
            }
            return;
        }

        self.code_format_generation = self.code_format_generation.wrapping_add(1);
        let generation = self.code_format_generation;
        if let Some(previous) = self.code_format_cancellation.take() {
            previous.cancel();
        }
        let cancellation = markion::external_command::CommandCancellation::default();
        self.code_format_cancellation = Some(cancellation.clone());
        let lang_label = code_language_label(self.language, code_language);
        if !auto_triggered {
            self.status = markion::code_format_tf(
                self.language,
                markion::CodeFormatMsg::StatusFormatting,
                &[lang_label],
            )
            .into();
            cx.notify();
        }

        let input = markion::code_format::prepare_code_input(&target);
        let registry = self.code_formatter_registry.clone();
        let prefs = self.code_block_preferences.clone();
        let options = markion::code_format::CodeFormatOptions::default();
        let language_token = target.language_token.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    registry.format_snippet(
                        code_language,
                        language_token.as_deref(),
                        &input,
                        &prefs,
                        &options,
                        &cancellation,
                    )
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.apply_async_code_format_result(
                    generation,
                    code_language,
                    &target,
                    result,
                    auto_triggered,
                    cx,
                );
            });
        })
        .detach();
    }

    fn apply_async_code_format_result(
        &mut self,
        generation: u64,
        code_language: markion::code_format::CodeLanguage,
        target: &markion::code_format::FencedCodeBlockTarget,
        result: Result<String, markion::code_format::CodeFormatError>,
        auto_triggered: bool,
        cx: &mut Context<Self>,
    ) {
        if self.code_format_generation != generation {
            return;
        }
        self.code_format_cancellation = None;
        let lang_label = code_language_label(self.language, code_language);

        let formatted = match result {
            Ok(formatted) => formatted,
            Err(markion::code_format::CodeFormatError::Cancelled { .. }) => return,
            Err(markion::code_format::CodeFormatError::FormatterUnavailable { detail, .. }) => {
                self.status = markion::code_format_tf(
                    self.language,
                    markion::CodeFormatMsg::StatusFormatterUnavailable,
                    &[lang_label, &detail],
                )
                .into();
                cx.notify();
                return;
            }
            Err(markion::code_format::CodeFormatError::TimedOut { .. }) => {
                self.status = markion::code_format_tf(
                    self.language,
                    markion::CodeFormatMsg::StatusFormatTimedOut,
                    &[lang_label],
                )
                .into();
                cx.notify();
                return;
            }
            Err(
                markion::code_format::CodeFormatError::ExecutionFailed { detail, .. }
                | markion::code_format::CodeFormatError::InvalidOutput { detail, .. },
            ) => {
                self.status = markion::code_format_tf(
                    self.language,
                    markion::CodeFormatMsg::StatusFormatFailed,
                    &[lang_label, &detail],
                )
                .into();
                cx.notify();
                return;
            }
            Err(err) => {
                let detail = err.to_string();
                self.status = markion::code_format_tf(
                    self.language,
                    markion::CodeFormatMsg::StatusFormatFailed,
                    &[lang_label, &detail],
                )
                .into();
                cx.notify();
                return;
            }
        };

        let is_read_only =
            self.active_tab().is_image() || matches!(self.rendered_view_mode(), ViewMode::Read);
        let tab = self.active_tab();
        let still_matches = !is_read_only
            && tab.document.instance_id() == target.document_id
            && tab.document.version() == target.document_version
            && tab.document.text().get(target.payload_range.clone())
                == Some(target.expected_payload.as_str());
        if !still_matches {
            if !auto_triggered {
                self.status = markion::code_format_t(
                    self.language,
                    markion::CodeFormatMsg::StatusFormatStale,
                )
                .into();
                cx.notify();
            }
            return;
        }

        let replacement =
            markion::code_format::build_formatted_payload_replacement(target, &formatted);
        if replacement == target.expected_payload {
            if !auto_triggered {
                self.status = markion::code_format_t(
                    self.language,
                    markion::CodeFormatMsg::StatusAlreadyFormatted,
                )
                .into();
                cx.notify();
            }
            return;
        }

        let prev_selection = self.active_tab().safe_selected_range();
        self.active_tab_mut().finish_undo_capture();
        let snapshot = self.snapshot();
        let mutation = self.active_tab_mut().document.prepare_range_mutation(
            MutationOrigin::StructuralEdit,
            target.payload_range.clone(),
            &replacement,
        );
        let Some(receipt) = self.apply_document_mutation("format_code_block", mutation) else {
            cx.notify();
            return;
        };
        if !receipt.changed {
            return;
        }
        self.commit_undo_snapshot(snapshot);
        let new_selection =
            markion::code_format::clamped_cursor_after_format(prev_selection, target, &replacement);
        let doc_len = self.active_tab().document.text().len();
        let clamped_start = new_selection.start.min(doc_len);
        let clamped_end = new_selection.end.clamp(clamped_start, doc_len);
        let tab = self.active_tab_mut();
        tab.selected_range = clamped_start..clamped_end;
        tab.selection_reversed = false;
        tab.marked_range = None;
        tab.clear_visual_caret_affinity();
        tab.clear_visual_navigation_intent();
        self.status = markion::code_format_tf(
            self.language,
            markion::CodeFormatMsg::StatusFormatted,
            &[lang_label],
        )
        .into();
        self.after_document_changed(cx);
        cx.notify();
    }

    pub(super) fn format_table(&mut self, _: &FormatTable, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_table_edit(
            TableEdit::Format,
            self.tr(Msg::StatusFmtFormatTable).into(),
            cx,
        );
    }

    pub(super) fn table_add_row(
        &mut self,
        _: &TableAddRow,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit(TableEdit::AddRow, self.tr(Msg::StatusFmtAddRow).into(), cx);
    }

    pub(super) fn table_delete_row(
        &mut self,
        _: &TableDeleteRow,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit(
            TableEdit::DeleteRow,
            self.tr(Msg::StatusFmtDeleteRow).into(),
            cx,
        );
    }

    pub(super) fn table_move_row_up(
        &mut self,
        _: &TableMoveRowUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit(
            TableEdit::MoveRowUp,
            self.tr(Msg::StatusFmtMoveRowUp).into(),
            cx,
        );
    }

    pub(super) fn table_move_row_down(
        &mut self,
        _: &TableMoveRowDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit(
            TableEdit::MoveRowDown,
            self.tr(Msg::StatusFmtMoveRowDown).into(),
            cx,
        );
    }

    pub(super) fn table_add_column(
        &mut self,
        _: &TableAddColumn,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit(
            TableEdit::AddColumn,
            self.tr(Msg::StatusFmtAddColumn).into(),
            cx,
        );
    }

    pub(super) fn table_delete_column(
        &mut self,
        _: &TableDeleteColumn,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_table_edit(
            TableEdit::DeleteColumn,
            self.tr(Msg::StatusFmtDeleteColumn).into(),
            cx,
        );
    }

    pub(super) fn confirm_discard_then(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        message: Msg,
        detail: Msg,
        on_confirm: fn(&mut Self, &mut Context<Self>),
    ) {
        if !self.active_tab().requires_discard_confirmation() {
            on_confirm(self, cx);
            return;
        }

        let answer = window.prompt(
            PromptLevel::Warning,
            self.tr(message),
            Some(self.tr(detail)),
            &[
                PromptButton::ok(self.tr(Msg::DialogButtonDiscard)),
                PromptButton::cancel(self.tr(Msg::DialogButtonCancel)),
            ],
            cx,
        );

        self.active_menu = None;
        self.status = t(self.language, Msg::StatusWaitingConfirm).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let confirmed = matches!(answer.await, Ok(0));
            let _ = this.update(cx, |app, cx| {
                if confirmed {
                    on_confirm(app, cx);
                } else {
                    app.active_menu = None;
                    app.status = t(app.language, Msg::StatusCanceled).into();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn abort_unsaved_prompt(&mut self, canceled: bool, cx: &mut Context<Self>) {
        self.confirming_close = false;
        self.active_menu = None;
        self.status = t(
            self.language,
            if canceled {
                Msg::StatusCanceled
            } else {
                Msg::StatusExitCanceled
            },
        )
        .into();
        cx.notify();
    }

    pub(super) fn finish_unsaved_exit(
        &mut self,
        window_handle: gpui::AnyWindowHandle,
        kind: UnsavedExitKind,
        cx: &mut Context<Self>,
    ) {
        self.confirming_close = false;
        self.allow_close = true;
        self.status = t(self.language, Msg::StatusExitingMarkion).into();
        cx.notify();
        if let Ok(bounds) = window_handle.update(cx, |_, window, _| window.window_bounds()) {
            self.apply_window_bounds(bounds);
        }
        self.remember_reading();
        self.flush_layout();
        match kind {
            UnsavedExitKind::MenuQuit => {
                let _ = window_handle.update(cx, |_, window, _| window.remove_window());
                cx.quit();
            }
            UnsavedExitKind::WindowClose => {
                cx.quit();
            }
        }
    }

    pub(super) fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.begin_unsaved_exit(window, cx, UnsavedExitKind::MenuQuit);
    }

    pub(super) fn begin_unsaved_exit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        kind: UnsavedExitKind,
    ) {
        if let Some((_, _, token)) = &self.git_ui.running {
            token.cancel();
            self.git_ui.pending_exit = Some((window.window_handle(), kind));
            self.status = self.git_label(GitMsg::Busy).into();
            cx.notify();
            return;
        }
        if self.confirming_close {
            return;
        }

        self.active_menu = None;
        if !self.tabs.iter().any(EditorTab::is_dirty) {
            self.finish_unsaved_exit(window.window_handle(), kind, cx);
            return;
        }

        let count = self
            .tabs
            .iter()
            .filter(|tab| tab.is_dirty())
            .count()
            .to_string();
        let title = t(self.language, Msg::DialogExitTitle);
        let detail = tf(self.language, Msg::DialogExitDetail, &[&count]);
        let waiting = match kind {
            UnsavedExitKind::MenuQuit => Msg::StatusWaitingExitConfirm,
            UnsavedExitKind::WindowClose => Msg::StatusWaitingQuitConfirm,
        };
        let answer = self.show_unsaved_changes_prompt(title.into(), detail.into(), window, cx);
        self.status = t(self.language, waiting).into();
        self.confirming_close = true;
        cx.notify();
        let window_handle = window.window_handle();
        let targets: Vec<TabContextTarget> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, tab)| tab.is_dirty())
            .map(|(index, tab)| TabContextTarget::capture(index, tab))
            .collect();

        cx.spawn(async move |this, cx| {
            let choice = answer.await;
            match choice {
                UnsavedChoice::Save => {
                    Self::save_dirty_tabs_then_exit(this, cx, window_handle, kind, targets).await;
                }
                UnsavedChoice::Discard => {
                    let _ = this.update(cx, |app, cx| {
                        app.discard_all_tab_recovery_files();
                        app.finish_unsaved_exit(window_handle, kind, cx);
                    });
                }
                UnsavedChoice::Cancel => {
                    let _ = this.update(cx, |app, cx| {
                        app.abort_unsaved_prompt(false, cx);
                    });
                }
            }
        })
        .detach();
    }

    pub(super) fn dismiss_application_menu(&mut self) -> bool {
        self.menu_navigation.reset();
        self.open_recent_submenu_open = false;
        self.format_images_submenu_open = false;
        self.backup_sync_submenu_open = false;
        self.advanced_git_submenu_open = false;
        self.active_menu.take().is_some()
    }

    pub(super) fn toggle_menu(&mut self, menu: AppMenu, cx: &mut Context<Self>) {
        self.close_mode_panel();
        self.file_tree_context_menu = None;
        self.pending_name_input = None;
        self.dismiss_visual_block_menu();
        self.tab_context_menu = None;
        let next_menu = (self.active_menu != Some(menu)).then_some(menu);
        self.dismiss_application_menu();
        self.active_menu = next_menu;
        self.close_workspace_switcher();
        cx.notify();
    }

    pub(super) fn hover_menu(&mut self, menu: AppMenu, cx: &mut Context<Self>) {
        let next_menu = menu_after_hover(self.active_menu, menu);
        if next_menu != self.active_menu {
            self.dismiss_application_menu();
            self.active_menu = next_menu;
            self.close_workspace_switcher();
            cx.notify();
        }
    }

    /// Re-measure the dropdown offset table when the interface language has
    /// changed since it was last computed. Called at render entry so every
    /// dropdown and flyout anchor follows the freshly rendered labels without
    /// any language-mutation site needing to know about it.
    pub(super) fn ensure_menu_dropdown_offsets(&mut self, window: &Window) {
        if self.menu_dropdown_offsets_language != Some(self.language) {
            self.menu_dropdown_offsets = measure_menu_dropdown_offsets(self.language, window);
            self.menu_dropdown_offsets_language = Some(self.language);
        }
    }

    pub(super) fn open_open_recent_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu == Some(AppMenu::File) && !self.open_recent_submenu_open {
            self.open_recent_submenu_open = true;
            self.backup_sync_submenu_open = false;
            self.advanced_git_submenu_open = false;
            cx.notify();
        }
    }

    pub(super) fn toggle_open_recent_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu != Some(AppMenu::File) {
            return;
        }
        self.open_recent_submenu_open = !self.open_recent_submenu_open;
        if self.open_recent_submenu_open {
            self.backup_sync_submenu_open = false;
            self.advanced_git_submenu_open = false;
        }
        cx.notify();
    }

    pub(super) fn open_format_images_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu == Some(AppMenu::Format) && !self.format_images_submenu_open {
            self.format_images_submenu_open = true;
            cx.notify();
        }
    }

    pub(super) fn toggle_format_images_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu != Some(AppMenu::Format) {
            return;
        }
        self.format_images_submenu_open = !self.format_images_submenu_open;
        cx.notify();
    }

    pub(super) fn open_advanced_git_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu == Some(AppMenu::File) && !self.advanced_git_submenu_open {
            self.advanced_git_submenu_open = true;
            self.open_recent_submenu_open = false;
            self.backup_sync_submenu_open = false;
            cx.notify();
        }
    }

    pub(super) fn toggle_advanced_git_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu != Some(AppMenu::File) {
            return;
        }
        self.advanced_git_submenu_open = !self.advanced_git_submenu_open;
        if self.advanced_git_submenu_open {
            self.open_recent_submenu_open = false;
            self.backup_sync_submenu_open = false;
        }
        cx.notify();
    }

    pub(super) fn open_backup_sync_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu == Some(AppMenu::File) && !self.backup_sync_submenu_open {
            self.backup_sync_submenu_open = true;
            self.open_recent_submenu_open = false;
            self.advanced_git_submenu_open = false;
            cx.notify();
        }
    }

    pub(super) fn toggle_backup_sync_submenu(&mut self, cx: &mut Context<Self>) {
        if self.active_menu != Some(AppMenu::File) {
            return;
        }
        self.backup_sync_submenu_open = !self.backup_sync_submenu_open;
        if self.backup_sync_submenu_open {
            self.open_recent_submenu_open = false;
            self.advanced_git_submenu_open = false;
        }
        cx.notify();
    }

    /// Hovering a plain File-menu row closes every nested flyout so only the
    /// parent row reopens its own.
    pub(super) fn close_file_submenus(&mut self, cx: &mut Context<Self>) {
        if self.open_recent_submenu_open
            || self.backup_sync_submenu_open
            || self.advanced_git_submenu_open
        {
            self.open_recent_submenu_open = false;
            self.backup_sync_submenu_open = false;
            self.advanced_git_submenu_open = false;
            cx.notify();
        }
    }

    pub(super) fn close_menu(
        &mut self,
        _: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Each mouse-down starts a fresh click: clear the click-away flag left
        // over from the previous click before deciding what this click does.
        self.name_editor_click_away = false;
        self.pending_block_grip = None;
        let had_transient_ui = self.mode_panel
            || self.active_menu.is_some()
            || self.file_tree_context_menu.is_some()
            || self.preview_context_menu.is_some()
            || self.editor_context_menu.is_some()
            || self.tab_context_menu.is_some()
            || self.block_menu.is_some()
            || self.workspace_switcher_open;
        if had_transient_ui {
            self.close_mode_panel();
            self.dismiss_application_menu();
            self.file_tree_context_menu = None;
            self.preview_context_menu = None;
            self.editor_context_menu = None;
            self.tab_context_menu = None;
            self.dismiss_visual_block_menu();
            self.close_workspace_switcher();
        }
        // A left mouse-down anywhere below the menu bar is a click-away for
        // the inline name editor: commit through the same pipeline as Enter
        // (Explorer semantics) instead of silently discarding the typed name.
        // The editor's own row stops propagation, so clicks inside the field
        // position the caret rather than landing here. The flag lets the
        // subsequent mouse-up (tree-row open, tab switch) consume this click.
        if self.pending_name_input.is_some() {
            self.confirm_pending_name(&ConfirmPendingName, window, cx);
            self.name_editor_click_away = true;
        }
        if had_transient_ui || self.name_editor_click_away {
            cx.notify();
        }
    }

    pub(super) fn show_editor_context_menu(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        self.file_tree_context_menu = None;
        self.tab_context_menu = None;
        self.preview_context_menu = None;
        self.editor_context_menu = None;
        self.dismiss_visual_block_menu();
        self.editor_context_menu = Some(EditorContextMenu {
            owner: self.active_document_target(),
            mode: self.rendered_view_mode(),
            position,
            selection: self.active_tab().safe_selected_range(),
        });
        cx.notify();
    }

    pub(super) fn handle_editor_context_action(
        &mut self,
        action: EditorContextAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.editor_context_menu.take() else {
            return;
        };
        if self.active_tab().is_image()
            || menu.owner != self.active_document_target()
            || menu.mode != self.rendered_view_mode()
            || matches!(menu.mode, ViewMode::Read)
            || self.active_tab().marked_range.is_some()
            || self.active_tab().safe_selected_range() != menu.selection
        {
            self.status = t(self.language, Msg::StatusCanceled).into();
            cx.notify();
            return;
        }
        match action {
            EditorContextAction::Cut => self.cut(&Cut, window, cx),
            EditorContextAction::Copy => self.copy(&Copy, window, cx),
            EditorContextAction::Paste => self.paste(&Paste, window, cx),
            EditorContextAction::SelectAll => self.select_all(&SelectAll, window, cx),
            EditorContextAction::FormatCodeBlock => {
                self.format_code_block_at_range(menu.selection, None, false, cx);
            }
        }
    }

    pub(super) fn show_preview_context_menu(
        &mut self,
        position: Point<Pixels>,
        link_url: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        self.file_tree_context_menu = None;
        self.tab_context_menu = None;
        self.dismiss_visual_block_menu();
        // Pane chrome and selectable runs may both handle the same right-click.
        // Prefer a resolved link over a later `None` from the pane surface.
        let owner = self.active_document_target();
        let selection = self.active_tab().preview_selection.clone();
        let mode = self.rendered_view_mode();
        if let Some(existing) = &mut self.preview_context_menu
            && existing.position == position
            && existing.owner == owner
            && existing.selection == selection
            && existing.mode == mode
        {
            if link_url.is_some() {
                existing.link_url = link_url;
            }
        } else {
            self.preview_context_menu = Some(PreviewContextMenu {
                owner,
                selection,
                mode,
                here: None,
                position,
                link_url,
            });
        }
        cx.notify();
    }

    /// Open the tab-bar context menu for the tab at `index`. The tab's
    /// identity is captured alongside the index so a dispatch after the tab
    /// vector mutated cancels instead of acting on the wrong tab.
    pub(super) fn show_tab_context_menu(
        &mut self,
        index: usize,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(index) else {
            return;
        };
        let target = TabContextTarget::capture(index, tab);
        self.active_menu = None;
        self.file_tree_context_menu = None;
        self.preview_context_menu = None;
        self.editor_context_menu = None;
        self.dismiss_visual_block_menu();
        self.pending_name_input = None;
        self.tab_context_menu = Some(TabContextMenu { target, position });
        cx.notify();
    }

    /// Dispatch a tab context-menu action. Switch-then-operate: the clicked
    /// tab becomes active before the action runs (the `×` button idiom). The
    /// captured target identity is re-validated first — the menu can stay
    /// open across tab mutations, and a stale index must cancel instead of
    /// acting on whatever tab now sits at that position.
    pub(super) fn handle_tab_context_action(
        &mut self,
        action: TabContextAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.tab_context_menu.take() else {
            return;
        };
        let target = menu.target;
        if !self
            .tabs
            .get(target.index)
            .is_some_and(|tab| target.matches(tab))
        {
            self.active_menu = None;
            self.status = t(self.language, Msg::StatusCanceled).into();
            cx.notify();
            return;
        }
        let index = target.index;
        match action {
            TabContextAction::CloseTab => {
                self.switch_active_tab(index, cx);
                self.close_tab(&CloseTab, window, cx);
            }
            TabContextAction::CloseOthers => {
                self.switch_active_tab(index, cx);
                self.close_other_tabs(index, window, cx);
            }
            TabContextAction::CloseToTheRight => {
                self.switch_active_tab(index, cx);
                self.close_tabs_to_the_right(index, window, cx);
            }
            TabContextAction::Rename => {
                let Some(path) = target.path.clone() else {
                    return;
                };
                self.switch_active_tab(index, cx);
                // Same rule as the file-tree rename: refuse while dirty so
                // unsaved edits cannot be lost to a reopen from the new path.
                if self.active_tab().is_dirty() {
                    self.status = t(self.language, Msg::StatusSaveBeforeRename).into();
                    cx.notify();
                    return;
                }
                let parent = path
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| self.workspace_root.clone());
                let file_name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")
                    .to_string();
                self.selected_tree_path = Some(path.clone());
                self.open_name_prompt(PendingNameKind::Rename, parent, Some(path), &file_name, cx);
            }
            TabContextAction::CopyPath => {
                let Some(path) = target.path.clone() else {
                    return;
                };
                let display = path.display().to_string();
                cx.write_to_clipboard(ClipboardItem::new_string(display.clone()));
                self.status = self.trf(Msg::StatusCopiedPath, &[&display]);
                cx.notify();
            }
            TabContextAction::RevealInFileManager => {
                let Some(path) = target.path.clone() else {
                    return;
                };
                match reveal_in_system_file_manager(&path, true) {
                    Ok(()) => {
                        self.status = self.trf(
                            Msg::StatusShownInFileManager,
                            &[&path.display().to_string()],
                        );
                    }
                    Err(err) => {
                        self.status =
                            self.trf(Msg::StatusShowInFileManagerFailed, &[&err.to_string()]);
                    }
                }
                cx.notify();
            }
            TabContextAction::VersionHistory => {
                let Some(path) = target.path.clone() else {
                    return;
                };
                self.switch_active_tab(index, cx);
                self.open_file_version_history(path, cx);
            }
        }
    }

    pub(super) fn select_all_preview_text(&mut self, cx: &mut Context<Self>) {
        let blocks = self.active_tab().preview_list_blocks.clone();
        let mut first: Option<PreviewCaret> = None;
        let mut last: Option<PreviewCaret> = None;
        for (block_index, block) in blocks.iter().enumerate() {
            for run_id in preview_block_runs(block) {
                let Some(text) = preview_run_plain_text(block, run_id) else {
                    continue;
                };
                if text.is_empty() {
                    continue;
                }
                let start = PreviewCaret {
                    block_index,
                    run_id,
                    offset: 0,
                };
                let end = PreviewCaret {
                    block_index,
                    run_id,
                    offset: text.len(),
                };
                if first.is_none() {
                    first = Some(start);
                }
                last = Some(end);
            }
        }
        if let (Some(anchor), Some(head)) = (first, last) {
            let tab = self.active_tab_mut();
            tab.preview_selection = Some(PreviewSelection { anchor, head });
            tab.preview_is_selecting = false;
            self.status = t(self.language, Msg::StatusPreviewSelectedAll).into();
        }
        cx.notify();
    }

    pub(super) fn handle_preview_context_action(
        &mut self,
        action: PreviewContextAction,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.preview_context_menu.take() else {
            return;
        };
        self.editor_context_menu = None;
        if self.active_tab().is_image()
            || menu.owner != self.active_document_target()
            || self.rendered_view_mode() != menu.mode
            || menu.selection != self.active_tab().preview_selection
        {
            cx.notify();
            return;
        }
        let link_url = menu.link_url;
        match action {
            PreviewContextAction::SelectAll => {
                self.select_all_preview_text(cx);
            }
            PreviewContextAction::CopyPlain => {
                let blocks = self.active_tab().preview_list_blocks.clone();
                if let Some(text) = self
                    .active_tab()
                    .preview_selection
                    .as_ref()
                    .and_then(|sel| preview_selection_plain_text(sel, &blocks))
                {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    self.status = t(self.language, Msg::StatusCopiedPreviewPlain).into();
                } else {
                    self.status = t(self.language, Msg::StatusNothingToCopy).into();
                }
                cx.notify();
            }
            PreviewContextAction::CopyMarkdown => {
                let blocks = self.active_tab().preview_list_blocks.clone();
                let document = self.active_tab().document.text().to_string();
                if let Some(md) = self
                    .active_tab()
                    .preview_selection
                    .as_ref()
                    .and_then(|sel| preview_selection_markdown(sel, &blocks, &document))
                {
                    cx.write_to_clipboard(ClipboardItem::new_string(md));
                    self.status = t(self.language, Msg::StatusCopiedPreviewMarkdown).into();
                } else {
                    self.status = t(self.language, Msg::StatusNothingToCopy).into();
                }
                cx.notify();
            }
            PreviewContextAction::CopyHtml => {
                let blocks = self.active_tab().preview_list_blocks.clone();
                let document = self.active_tab().document.text().to_string();
                if let Some(md) = self
                    .active_tab()
                    .preview_selection
                    .as_ref()
                    .and_then(|sel| preview_selection_markdown(sel, &blocks, &document))
                {
                    let html = self
                        .active_tab()
                        .document
                        .render_html_fragment_from_selection(&md);
                    cx.write_to_clipboard(ClipboardItem::new_string(html));
                    self.status = t(self.language, Msg::StatusCopiedPreviewHtml).into();
                } else {
                    self.status = t(self.language, Msg::StatusNothingToCopy).into();
                }
                cx.notify();
            }
            PreviewContextAction::CopyLinkAddress => {
                if let Some(url) = link_url {
                    cx.write_to_clipboard(ClipboardItem::new_string(url));
                    self.status = t(self.language, Msg::StatusCopiedLinkAddress).into();
                } else {
                    self.status = t(self.language, Msg::StatusNothingToCopy).into();
                }
                cx.notify();
            }
        }
    }

    pub(super) fn click_find_next(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::Next);
        self.find_next(&FindNext, window, cx);
    }

    pub(super) fn click_find_previous(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::Previous);
        self.find_previous(&FindPrevious, window, cx);
    }

    pub(super) fn click_replace_current(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::ReplaceCurrent);
        self.replace_current_match(&ReplaceCurrentMatch, window, cx);
    }

    pub(super) fn click_replace_all(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::ReplaceAll);
        self.replace_all_matches(&ReplaceAllMatches, window, cx);
    }

    pub(super) fn click_close_search(
        &mut self,
        _: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::Close);
        self.close_search_overlay(cx);
    }

    pub(super) fn click_toggle_case(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::MatchCase);
        self.toggle_find_case_sensitive(&ToggleFindCaseSensitive, window, cx);
    }

    pub(super) fn click_toggle_regex(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_control_focus = Some(SearchOverlayControl::Regex);
        self.toggle_find_regex(&ToggleFindRegex, window, cx);
    }

    pub(super) fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if matches!(
            self.active_tab().structured_selection,
            Some(markion::selection::SelectionState::Cells(_))
        ) && self.navigate_source_selection(false, false, true, cx)
        {
            return;
        }
        if self.move_search_caret(SearchCaretMove::Left, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::Left, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::Left, cx);
            return;
        }
        if self.previous_visual_block_menu_control(cx) {
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().at_visual_table_exit()
        {
            self.move_visual_vertical(VisualNavigationDirection::Up, false, cx);
            return;
        }
        let (is_empty, start) = {
            let tab = self.active_tab();
            (tab.selected_range.is_empty(), tab.selected_range.start)
        };
        if is_empty {
            if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
                && let Some(target) = self
                    .active_tab()
                    .document
                    .visual_editor_edge_target(start, false)
            {
                self.move_to(target, cx);
                return;
            }
            let boundary = self
                .visual_affinity_horizontal_target(VisualCaretAffinity::Upstream)
                .unwrap_or_else(|| self.visual_horizontal_stop(false));
            self.move_to(boundary, cx);
        } else {
            self.move_to(start, cx);
        }
    }

    pub(super) fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if matches!(
            self.active_tab().structured_selection,
            Some(markion::selection::SelectionState::Cells(_))
        ) && self.navigate_source_selection(true, false, true, cx)
        {
            return;
        }
        if self.move_search_caret(SearchCaretMove::Right, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::Right, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::Right, cx);
            return;
        }
        if self.next_visual_block_menu_control(cx) {
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().at_visual_table_exit()
        {
            return;
        }
        let (is_empty, end) = {
            let tab = self.active_tab();
            (tab.selected_range.is_empty(), tab.selected_range.end)
        };
        if is_empty {
            if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
                && let Some(target) = self
                    .active_tab()
                    .document
                    .visual_editor_edge_target(end, true)
            {
                self.move_to(target, cx);
                return;
            }
            let boundary = self
                .visual_affinity_horizontal_target(VisualCaretAffinity::Downstream)
                .unwrap_or_else(|| self.visual_horizontal_stop(true));
            self.move_to(boundary, cx);
        } else {
            self.move_to(end, cx);
        }
    }

    fn move_by_word(&mut self, forward: bool, extend: bool, cx: &mut Context<Self>) {
        let offset = self.cursor_offset();
        let text = self.active_tab().document.text();
        let target = if forward {
            next_word_boundary(text, offset)
        } else {
            previous_word_boundary(text, offset)
        };
        if extend {
            self.select_to(target, cx);
        } else {
            self.move_to(target, cx);
        }
    }

    pub(super) fn word_left(&mut self, _: &WordLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.move_by_word(false, false, cx);
    }

    pub(super) fn word_right(&mut self, _: &WordRight, _: &mut Window, cx: &mut Context<Self>) {
        self.move_by_word(true, false, cx);
    }

    pub(super) fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_by_word(false, true, cx);
    }

    pub(super) fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_by_word(true, true, cx);
    }

    fn delete_by_word(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.active_tab().selected_range.is_empty() {
            self.move_by_word(forward, true, cx);
        }
        self.active_tab_mut().pending_text_edit_intent = Some(UndoCaptureKind::Delete);
        self.replace_editor_text(None, "", cx);
    }

    pub(super) fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_by_word(false, cx);
    }

    pub(super) fn delete_word_right(
        &mut self,
        _: &DeleteWordRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_by_word(true, cx);
    }

    pub(super) fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        if self.navigate_source_selection(false, true, true, cx) {
            return;
        }
        if self.move_search_caret(SearchCaretMove::SelectLeft, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::SelectLeft, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::SelectLeft, cx);
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(target) = self
                .active_tab()
                .document
                .visual_editor_edge_target(self.cursor_offset(), false)
        {
            self.move_to(target, cx);
            return;
        }
        let boundary = self.visual_horizontal_stop(false);
        self.select_to(boundary, cx);
    }

    pub(super) fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        if self.navigate_source_selection(true, true, true, cx) {
            return;
        }
        if self.move_search_caret(SearchCaretMove::SelectRight, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::SelectRight, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::SelectRight, cx);
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(target) = self
                .active_tab()
                .document
                .visual_editor_edge_target(self.cursor_offset(), true)
        {
            self.move_to(target, cx);
            return;
        }
        let boundary = self.visual_horizontal_stop(true);
        self.select_to(boundary, cx);
    }

    pub(super) fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        if self.move_visual_block_menu_selection(false, cx) {
            return;
        }
        self.sync_slash_command_state(cx);
        if self.move_slash_selection(false, cx) {
            return;
        }
        if self.move_emoji_selection(false, cx) {
            return;
        }
        if self.navigate_source_selection(false, false, false, cx) {
            return;
        }
        if self.move_visual_vertical(VisualNavigationDirection::Up, false, cx) {
            return;
        }
        let (is_empty, boundary_start, cursor) = {
            let tab = self.active_tab();
            (
                tab.selected_range.is_empty(),
                tab.selected_range.start,
                tab.cursor_offset(),
            )
        };
        let offset = if is_empty { cursor } else { boundary_start };
        let target = self.active_tab().document.previous_line_offset(offset);
        self.move_to(target, cx);
    }

    pub(super) fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        if self.move_visual_block_menu_selection(true, cx) {
            return;
        }
        self.sync_slash_command_state(cx);
        if self.move_slash_selection(true, cx) {
            return;
        }
        if self.move_emoji_selection(true, cx) {
            return;
        }
        if self.navigate_source_selection(true, false, false, cx) {
            return;
        }
        if self.move_visual_vertical(VisualNavigationDirection::Down, false, cx) {
            return;
        }
        let (is_empty, boundary_end, cursor) = {
            let tab = self.active_tab();
            (
                tab.selected_range.is_empty(),
                tab.selected_range.end,
                tab.cursor_offset(),
            )
        };
        let offset = if is_empty { cursor } else { boundary_end };
        let target = self.active_tab().document.next_line_offset(offset);
        self.move_to(target, cx);
    }

    pub(super) fn select_up(&mut self, _: &SelectUp, _: &mut Window, cx: &mut Context<Self>) {
        if self.navigate_source_selection(false, true, false, cx) {
            return;
        }
        if self.move_visual_vertical(VisualNavigationDirection::Up, true, cx) {
            return;
        }
        let cursor = self.cursor_offset();
        let target = self.active_tab().document.previous_line_offset(cursor);
        self.select_to(target, cx);
    }

    pub(super) fn select_down(&mut self, _: &SelectDown, _: &mut Window, cx: &mut Context<Self>) {
        if self.navigate_source_selection(true, true, false, cx) {
            return;
        }
        if self.move_visual_vertical(VisualNavigationDirection::Down, true, cx) {
            return;
        }
        let cursor = self.cursor_offset();
        let target = self.active_tab().document.next_line_offset(cursor);
        self.select_to(target, cx);
    }

    pub(super) fn visual_block_text_range_at(
        &self,
        block_index: usize,
        offset: usize,
    ) -> Option<Range<usize>> {
        let blocks = self.active_tab().document.visual_blocks_shared();
        let block = blocks.get(block_index)?;
        if let Some(editor) = &block.editor {
            for field in editor.fields() {
                if field.source_range.contains(&offset) || offset == field.source_range.end {
                    return Some(field.source_range.clone());
                }
            }
        }
        let start = block
            .editable_runs
            .iter()
            .map(|run| run.content_range.start)
            .min();
        let end = block
            .editable_runs
            .iter()
            .map(|run| run.content_range.end)
            .max();
        if start.is_some() || end.is_some() {
            let source = &self.active_tab().document.text()[block.source_range.clone()];
            let content_end =
                block.source_range.start + source.trim_end_matches(['\r', '\n']).len();
            let content_start = block.block_prefix.as_ref().map_or_else(
                || {
                    block
                        .quote_context
                        .as_ref()
                        .and_then(|quote| quote.marker_ranges.first())
                        .map_or(block.source_range.start, |range| range.end)
                },
                |prefix| prefix.source_range.end,
            );
            return Some(content_start.min(content_end)..content_end);
        }
        Some(block.source_range.clone())
    }

    fn current_text_block_range(&self) -> Range<usize> {
        let offset = self.cursor_offset();
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            let blocks = self.active_tab().document.visual_blocks_shared();
            if let Some(index) = visual_block_index_for_offset(
                &blocks,
                offset,
                self.active_tab().document.text().len(),
            ) {
                if let Some(range) = self.visual_block_text_range_at(index, offset) {
                    return range;
                }
            }
        }
        self.active_tab().document.paragraph_range_at(offset)
    }

    pub(super) fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        if self.move_search_caret(SearchCaretMove::SelectAll, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::SelectAll, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::SelectAll, cx);
            return;
        }
        let local = self.current_text_block_range();
        let selected = self.active_tab().safe_selected_range();
        let target = if selected == local {
            0..self.active_tab().document.text().len()
        } else {
            local
        };
        self.move_to(target.start, cx);
        self.select_to(target.end, cx);
    }

    pub(super) fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        if self.move_search_caret(SearchCaretMove::Home, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::Home, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::Home, cx);
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().at_visual_table_exit()
        {
            return;
        }
        if let Some(target) = self.visual_painted_line_boundary(false) {
            self.move_to(target, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let target = self.active_tab().document.line_start_at(cursor);
        self.move_to(target, cx);
    }

    pub(super) fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        if self.move_search_caret(SearchCaretMove::End, cx) {
            return;
        }
        if self.move_overlay_caret(SearchCaretMove::End, cx) {
            return;
        }
        if self.pending_name_input.is_some() {
            self.move_name_caret(NameCaretMove::End, cx);
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().at_visual_table_exit()
        {
            return;
        }
        if let Some(target) = self.visual_painted_line_boundary(true) {
            self.move_to(target, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let target = self.active_tab().document.line_end_at(cursor);
        self.move_to(target, cx);
    }

    pub(super) fn select_home(&mut self, _: &SelectHome, _: &mut Window, cx: &mut Context<Self>) {
        let target = self.visual_painted_line_boundary(false).unwrap_or_else(|| {
            self.active_tab()
                .document
                .line_start_at(self.cursor_offset())
        });
        self.select_to(target, cx);
    }

    pub(super) fn select_end(&mut self, _: &SelectEnd, _: &mut Window, cx: &mut Context<Self>) {
        let target = self
            .visual_painted_line_boundary(true)
            .unwrap_or_else(|| self.active_tab().document.line_end_at(self.cursor_offset()));
        self.select_to(target, cx);
    }

    fn move_by_page(&mut self, forward: bool, extend: bool, cx: &mut Context<Self>) {
        let visual = matches!(self.rendered_view_mode(), ViewMode::VisualEdit);
        let viewport_height = if visual {
            self.active_tab().visual_list.viewport_bounds().size.height
        } else {
            self.active_tab().editor_scroll.bounds().size.height
        };
        let line_height = if visual {
            px(self.typography_metrics().preview_row_line_height)
        } else {
            self.active_tab().line_height
        };
        let count = if line_height > Pixels::ZERO {
            (f32::from(viewport_height / line_height).floor() as usize).clamp(1, 50)
        } else {
            1
        };
        if visual {
            self.move_visual_page_lines(
                if forward {
                    VisualNavigationDirection::Down
                } else {
                    VisualNavigationDirection::Up
                },
                count,
                extend,
                cx,
            );
            return;
        }
        for _ in 0..count {
            let cursor = self.cursor_offset();
            let target = if forward {
                self.active_tab().document.next_line_offset(cursor)
            } else {
                self.active_tab().document.previous_line_offset(cursor)
            };
            if extend {
                self.select_to(target, cx);
            } else {
                self.move_to(target, cx);
            }
        }
        if !self.typewriter_mode {
            self.scroll_editor_to_offset(self.cursor_offset());
        }
    }

    fn move_visual_page_lines(
        &mut self,
        direction: VisualNavigationDirection,
        count: usize,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        for step in 0..count {
            if !self.move_visual_vertical(direction, extend, cx) {
                let cursor = self.cursor_offset();
                let target = if direction == VisualNavigationDirection::Down {
                    self.active_tab().document.next_line_offset(cursor)
                } else {
                    self.active_tab().document.previous_line_offset(cursor)
                };
                if extend {
                    self.select_to(target, cx);
                } else {
                    self.move_to(target, cx);
                }
            }
            if let Some(pending) = self.active_tab_mut().pending_visual_navigation.as_mut() {
                pending.page_lines_remaining = count - step - 1;
                break;
            }
        }
    }

    pub(super) fn page_up(&mut self, _: &PageUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_by_page(false, false, cx);
    }

    pub(super) fn page_down(&mut self, _: &PageDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_by_page(true, false, cx);
    }

    pub(super) fn select_page_up(
        &mut self,
        _: &SelectPageUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_by_page(false, true, cx);
    }

    pub(super) fn select_page_down(
        &mut self,
        _: &SelectPageDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_by_page(true, true, cx);
    }

    fn add_paragraph_after_terminal_table(&mut self, cx: &mut Context<Self>) -> bool {
        let tab = self.active_tab();
        let blocks = tab.document.visual_blocks_shared();
        let Some(block) = blocks.last().filter(|block| {
            matches!(block.kind, VisualBlockKind::Table { .. })
                && block.source_range.start <= tab.selected_range.start
                && tab.selected_range.end <= block.source_range.end
        }) else {
            return false;
        };
        let target = BlockTarget::from_block(tab.document.version(), block);
        match markion::block_edit::add_paragraph_below(
            tab.document.text(),
            tab.document.version(),
            &blocks,
            &target,
        ) {
            Ok(edit) => {
                self.apply_exact_block_edit(edit, t(self.language, Msg::StatusEditing).into(), cx)
            }
            Err(error) => self.report_block_edit_error(error, cx),
        }
        true
    }

    pub(super) fn insert_newline(
        &mut self,
        _: &InsertNewline,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.search_focus {
            Some(SearchField::Git(_)) => {
                self.save_git_settings(cx);
                return;
            }
            Some(SearchField::GitSetup(_)) => {
                self.submit_git_onboarding(cx);
                return;
            }
            Some(SearchField::GitCommit) => {
                self.create_local_version(_window, cx);
                return;
            }
            _ => {}
        }
        if self.search_visible
            && let Some(control) = self.search_control_focus
        {
            match control {
                SearchOverlayControl::FindField | SearchOverlayControl::ReplaceField => {
                    self.find_next(&FindNext, _window, cx);
                }
                SearchOverlayControl::Previous => self.find_previous(&FindPrevious, _window, cx),
                SearchOverlayControl::Next => self.find_next(&FindNext, _window, cx),
                SearchOverlayControl::MatchCase => {
                    self.toggle_find_case_sensitive(&ToggleFindCaseSensitive, _window, cx);
                }
                SearchOverlayControl::Regex => {
                    self.toggle_find_regex(&ToggleFindRegex, _window, cx);
                }
                SearchOverlayControl::ReplaceCurrent => {
                    self.replace_current_match(&ReplaceCurrentMatch, _window, cx);
                }
                SearchOverlayControl::ReplaceAll => {
                    self.replace_all_matches(&ReplaceAllMatches, _window, cx);
                }
                SearchOverlayControl::Close => self.close_search_overlay(cx),
            }
            return;
        }
        if self.confirm_visual_block_menu(_window, cx) {
            return;
        }
        // When the inline name prompt is open, Enter commits the name instead
        // of inserting a newline into the document.
        if self.pending_name_input.is_some() {
            self.confirm_pending_name(&ConfirmPendingName, _window, cx);
            return;
        }
        if self.link_editor.is_some() {
            self.confirm_link_editor(_window, cx);
            return;
        }
        if self.active_document_kind().is_source_only() {
            let newline = if self.active_tab().document.text().contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            };
            let _ = self.insert_literal_source_text(newline, cx);
            return;
        }
        self.sync_slash_command_state(cx);
        if self.confirm_selected_slash_command(cx) {
            return;
        }
        self.sync_emoji_completer_state(cx);
        if self.confirm_selected_emoji(cx) {
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(markion::selection::SelectionState::Blocks(selection)) =
                self.active_tab().structured_selection.as_ref()
        {
            let tab = self.active_tab();
            let blocks = tab.document.visual_blocks_shared();
            if let Ok(_indices) = selection.indices(&tab.document, &blocks)
                && selection.anchor == selection.head
                && let Some(block) = blocks.iter().find(|block| block.id == selection.head)
                && matches!(block.kind, VisualBlockKind::Image { .. })
            {
                let target = BlockTarget::from_block(tab.document.version(), block);
                match markion::block_edit::add_paragraph_below(
                    tab.document.text(),
                    tab.document.version(),
                    &blocks,
                    &target,
                ) {
                    Ok(edit) => self.apply_exact_block_edit(
                        edit,
                        t(self.language, Msg::StatusEditing).into(),
                        cx,
                    ),
                    Err(error) => self.report_block_edit_error(error, cx),
                }
                return;
            }
        }
        let selected = self.active_tab().selected_range.clone();
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().at_visual_table_exit()
            && self.add_paragraph_after_terminal_table(cx)
        {
            return;
        }
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(field) = self.active_tab().document.visual_editor_field_at(&selected)
        {
            match field.kind {
                VisualEditorFieldKind::TableCell { .. } => {
                    let tab = self.active_tab();
                    if let Some(next) = tab.document.visual_editor_tab_target(&selected, true) {
                        let field_end = field.source_range.end;
                        // At the final cell of a terminal table the traversal
                        // target is that cell's own end, not a place to write.
                        // Enter is an explicit edit; arrows remain read-only.
                        if next == (field_end..field_end)
                            && tab.marked_range.is_none()
                            && self.input_marked_len == 0
                        {
                            // Without a closing pipe the field and the next
                            // gap share an offset. Cross the entire line ending
                            // so subsequent input no longer belongs to the cell.
                            let tail = &tab.document.text()[field_end..];
                            if tail.starts_with("\r\n") || tail.starts_with('\n') {
                                let at = field_end + if tail.starts_with('\r') { 2 } else { 1 };
                                self.move_to_visual_editor_target(at..at, cx);
                                return;
                            }
                            if self.add_paragraph_after_terminal_table(cx) {
                                return;
                            }
                        }
                        self.move_to_visual_editor_target(next, cx);
                    }
                    return;
                }
                VisualEditorFieldKind::ImageSource => {
                    let blocks = self.active_tab().document.visual_blocks_shared();
                    if let Some(block) = blocks.iter().find(|block| {
                        matches!(block.kind, VisualBlockKind::Image { .. })
                            && block.source_range.start <= selected.start
                            && selected.end <= block.source_range.end
                    }) {
                        let target =
                            BlockTarget::from_block(self.active_tab().document.version(), block);
                        match markion::block_edit::add_paragraph_below(
                            self.active_tab().document.text(),
                            self.active_tab().document.version(),
                            &blocks,
                            &target,
                        ) {
                            Ok(edit) => self.apply_exact_block_edit(
                                edit,
                                t(self.language, Msg::StatusEditing).into(),
                                cx,
                            ),
                            Err(error) => self.report_block_edit_error(error, cx),
                        }
                    }
                    return;
                }
                // Indented code gets its line indentation from the field's
                // replacement sanitizer, like a pasted line break.
                VisualEditorFieldKind::CodePayload
                | VisualEditorFieldKind::IndentedCodePayload
                | VisualEditorFieldKind::QuotedCodePayload { .. }
                | VisualEditorFieldKind::MathPayload
                | VisualEditorFieldKind::HtmlSource
                | VisualEditorFieldKind::FrontMatterSource => {
                    self.active_tab_mut().pending_text_edit_intent = Some(UndoCaptureKind::Atomic);
                    self.replace_editor_text(None, "\n", cx);
                    self.active_tab_mut().finish_undo_capture();
                    return;
                }
                // Image field kinds are retained on the enum but no longer
                // produced by any visual editor, so they are unreachable here.
                VisualEditorFieldKind::ImageAlt
                | VisualEditorFieldKind::ImageDestination
                | VisualEditorFieldKind::ImageTitle => {}
                // Enter in the language field commits the token instead of
                // inserting a newline into the fence's info string.
                VisualEditorFieldKind::CodeInfo => return,
            }
        }
        let cursor = self.active_tab().selected_range.start;
        let structural_edit = (matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && selected.is_empty())
        .then(|| self.active_tab().document.visual_enter_edit(cursor))
        .flatten();
        tracing::debug!(
            target: "markion::editing",
            op = "insert_newline",
            cursor,
            selection_len = selected.len(),
            structural = structural_edit.is_some(),
            "enter pressed"
        );
        self.push_undo_snapshot();
        if let Some(edit) = structural_edit {
            let mutation = {
                let tab = self.active_tab_mut();
                tab.document.prepare_range_mutation(
                    MutationOrigin::StructuralEdit,
                    edit.range.clone(),
                    &edit.replacement,
                )
            };
            if self
                .apply_document_mutation("insert_newline_structural", mutation)
                .is_none()
            {
                cx.notify();
                return;
            }
            let tab = self.active_tab_mut();
            tab.selected_range = edit.selection_after;
        } else {
            if !selected.is_empty() {
                let mutation = {
                    let tab = self.active_tab_mut();
                    tab.document.prepare_range_mutation(
                        MutationOrigin::StructuralEdit,
                        selected,
                        "",
                    )
                };
                if self
                    .apply_document_mutation("insert_newline_replace_selection", mutation)
                    .is_none()
                {
                    cx.notify();
                    return;
                }
            }
            let tab = self.active_tab_mut();
            let new_cursor = tab.document.insert_markdown_newline(cursor);
            tab.selected_range = new_cursor..new_cursor;
        }
        let tab = self.active_tab_mut();
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.status = t(self.language, Msg::StatusEditing).into();
        self.after_document_changed(cx);
        cx.notify();
    }

    pub(super) fn search_previous_or_newline(
        &mut self,
        _: &SearchPreviousOrNewline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.search_visible && self.search_control_focus.is_some() {
            self.find_previous(&FindPrevious, window, cx);
        } else if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && !self.has_text_input_focus()
            && self.slash_commands.is_none()
            && self.emoji_completer.is_none()
            && self.block_menu.is_none()
            && self.active_tab().structured_selection.is_none()
            && self
                .active_tab()
                .document
                .visual_editor_field_at(&self.active_tab().safe_selected_range())
                .is_some_and(|field| matches!(field.kind, VisualEditorFieldKind::TableCell { .. }))
        {
            self.active_tab_mut().pending_text_edit_intent = Some(UndoCaptureKind::Atomic);
            self.replace_editor_text(None, "<br>", cx);
            self.active_tab_mut().finish_undo_capture();
        } else {
            self.insert_newline(&InsertNewline, window, cx);
        }
    }

    pub(super) fn visual_list_indent_allowed(&self, forward: bool) -> Option<bool> {
        let blocks = self.active_tab().document.visual_blocks_shared();
        let index = visual_block_index_for_offset(
            &blocks,
            self.cursor_offset(),
            self.active_tab().document.text().len(),
        )?;
        let block = blocks.get(index)?;
        let VisualBlockKind::ListItem { level, .. } = block.kind else {
            return None;
        };
        let has_nested_children = blocks
            .iter()
            .skip(index + 1)
            .find_map(|candidate| match candidate.kind {
                VisualBlockKind::Whitespace => None,
                VisualBlockKind::ListItem {
                    level: candidate_level,
                    ..
                } => Some(candidate_level > level),
                _ => Some(false),
            })
            .unwrap_or(false);
        if has_nested_children {
            return Some(false);
        }
        if forward {
            let has_list_predecessor = blocks[..index]
                .iter()
                .rev()
                .find_map(|candidate| {
                    (!matches!(candidate.kind, VisualBlockKind::Whitespace))
                        .then_some(matches!(candidate.kind, VisualBlockKind::ListItem { .. }))
                })
                .unwrap_or(false);
            Some(has_list_predecessor)
        } else {
            Some(
                block
                    .block_prefix
                    .as_ref()
                    .is_some_and(|prefix| !prefix.indentation_range.is_empty()),
            )
        }
    }

    fn apply_line_indentation(
        &mut self,
        selected: Range<usize>,
        outdent: bool,
        cx: &mut Context<Self>,
    ) {
        let snapshot = self.snapshot();
        let tab = self.active_tab_mut();
        tab.selected_range = if outdent {
            tab.document.outdent_lines(selected)
        } else {
            tab.document.indent_lines(selected)
        };
        let changed = tab.document.text() != snapshot.document.text();
        if changed {
            self.commit_undo_snapshot(snapshot);
        }
        let tab = self.active_tab_mut();
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.status = t(
            self.language,
            match (outdent, changed) {
                (false, true) => Msg::StatusIndentedSelection,
                (false, false) => Msg::StatusNoEdit,
                (true, true) => Msg::StatusOutdentedSelection,
                (true, false) => Msg::StatusNothingToOutdent,
            },
        )
        .into();
        if changed {
            self.after_document_changed(cx);
        }
        cx.notify();
    }

    pub(super) fn indent(&mut self, _: &Indent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(SearchField::Git(index)) = self.search_focus {
            self.search_focus = Some(SearchField::Git(
                (index + 1) % super::git_panel::GIT_SETTINGS_FIELDS,
            ));
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        if let Some(SearchField::GitSetup(index)) = self.search_focus {
            self.search_focus = Some(SearchField::GitSetup((index + 1) % 5));
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        if self.search_focus == Some(SearchField::GitCommit) {
            return;
        }
        if self.search_focus.is_some() {
            self.cycle_search_overlay_focus(true, cx);
            return;
        }
        if self.search_visible && self.search_control_focus.is_some() {
            self.cycle_search_overlay_focus(true, cx);
            return;
        }
        self.sync_emoji_completer_state(cx);
        if self.confirm_selected_emoji(cx) {
            return;
        }
        if self.append_final_table_row(cx) {
            return;
        }
        if self.indent_visual_subtree(false, cx) {
            return;
        }
        let selected = self.active_tab().selected_range.clone();
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(target) = self
                .active_tab()
                .document
                .visual_editor_tab_target(&selected, true)
        {
            self.move_to_visual_editor_target(target, cx);
            return;
        }
        if self.has_text_input_focus() {
            self.push_text_input("    ", cx);
            return;
        }

        if selected.is_empty() {
            if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
                match self.visual_list_indent_allowed(true) {
                    Some(true) => self.apply_line_indentation(selected, false, cx),
                    Some(false) => {
                        self.status = t(self.language, Msg::StatusNoEdit).into();
                        cx.notify();
                    }
                    None => {
                        self.replace_editor_text(None, "    ", cx);
                    }
                }
            } else {
                self.replace_editor_text(None, "    ", cx);
            }
        } else {
            self.apply_line_indentation(selected, false, cx);
        }
    }

    pub(super) fn outdent(&mut self, _: &Outdent, _: &mut Window, cx: &mut Context<Self>) {
        if self.indent_visual_subtree(true, cx) {
            return;
        }
        if let Some(SearchField::Git(index)) = self.search_focus {
            self.search_focus = Some(SearchField::Git(
                (index + super::git_panel::GIT_SETTINGS_FIELDS - 1)
                    % super::git_panel::GIT_SETTINGS_FIELDS,
            ));
            cx.notify();
            return;
        }
        if let Some(SearchField::GitSetup(index)) = self.search_focus {
            self.search_focus = Some(SearchField::GitSetup((index + 4) % 5));
            cx.notify();
            return;
        }
        if self.search_focus == Some(SearchField::GitCommit) {
            return;
        }
        if self.search_visible && self.search_control_focus.is_some() {
            self.cycle_search_overlay_focus(false, cx);
            return;
        }
        let selected = self.active_tab().selected_range.clone();
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(target) = self
                .active_tab()
                .document
                .visual_editor_tab_target(&selected, false)
        {
            self.move_to_visual_editor_target(target, cx);
            return;
        }
        if selected.is_empty()
            && matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.visual_list_indent_allowed(false) == Some(false)
        {
            self.status = t(self.language, Msg::StatusNothingToOutdent).into();
            cx.notify();
            return;
        }
        self.apply_line_indentation(selected, true, cx);
    }

    pub(super) fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {
        if self.read_only_document_action() {
            return;
        }
        if !self.has_text_input_focus() && self.delete_source_selection(cx) {
            return;
        }
        if self.pop_text_input(cx) {
            return;
        }

        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().at_visual_table_exit()
        {
            self.move_visual_vertical(VisualNavigationDirection::Up, false, cx);
            return;
        }

        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().selected_range.is_empty()
            && let Some(target) = self
                .active_tab()
                .document
                .visual_editor_edge_target(self.cursor_offset(), false)
        {
            self.move_to(target, cx);
            return;
        }

        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().selected_range.is_empty()
            && let Some(edit) = self
                .active_tab()
                .document
                .visual_backspace_edit(self.cursor_offset())
                .or_else(|| {
                    self.active_tab()
                        .document
                        .visual_atomic_token_edit(self.cursor_offset(), false)
                })
        {
            self.push_undo_snapshot();
            let mutation = {
                let tab = self.active_tab_mut();
                tab.document.prepare_range_mutation(
                    MutationOrigin::StructuralEdit,
                    edit.range.clone(),
                    &edit.replacement,
                )
            };
            if self
                .apply_document_mutation("backspace_visual_edit", mutation)
                .is_none()
            {
                cx.notify();
                return;
            }
            let tab = self.active_tab_mut();
            tab.selected_range = edit.selection_after;
            tab.selection_reversed = false;
            tab.marked_range = None;
            self.status = t(self.language, Msg::StatusEditing).into();
            self.after_document_changed(cx);
            cx.notify();
            return;
        }

        if self.delete_stable_opaque_token(false, cx) {
            return;
        }
        if self.active_tab().selected_range.is_empty() {
            let cursor = self.active_tab().safe_selected_range().start;
            let boundary = self.previous_boundary(cursor);
            self.active_tab_mut().pending_text_edit_intent = Some(UndoCaptureKind::Delete);
            self.replace_editor_text(Some(boundary..cursor), "", cx);
            return;
        }
        self.replace_text_without_typing_transforms("", cx);
    }

    pub(super) fn delete(&mut self, _: &Delete, _: &mut Window, cx: &mut Context<Self>) {
        if self.read_only_document_action() {
            return;
        }
        if !self.has_text_input_focus() && self.delete_source_selection(cx) {
            return;
        }
        if self.delete_text_input_forward(cx) {
            return;
        }
        if self.pop_text_input(cx) {
            return;
        }

        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().selected_range.is_empty()
            && let Some(target) = self
                .active_tab()
                .document
                .visual_editor_edge_target(self.cursor_offset(), true)
        {
            self.move_to(target, cx);
            return;
        }

        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().selected_range.is_empty()
            && let Some(edit) = self
                .active_tab()
                .document
                .visual_atomic_token_edit(self.cursor_offset(), true)
        {
            self.push_undo_snapshot();
            let mutation = {
                let tab = self.active_tab_mut();
                tab.document.prepare_range_mutation(
                    MutationOrigin::StructuralEdit,
                    edit.range.clone(),
                    &edit.replacement,
                )
            };
            if self
                .apply_document_mutation("delete_visual_atomic_token", mutation)
                .is_none()
            {
                cx.notify();
                return;
            }
            let tab = self.active_tab_mut();
            tab.selected_range = edit.selection_after;
            tab.selection_reversed = false;
            tab.marked_range = None;
            self.status = t(self.language, Msg::StatusEditing).into();
            self.after_document_changed(cx);
            cx.notify();
            return;
        }

        if self.delete_stable_opaque_token(true, cx) {
            return;
        }
        if self.active_tab().selected_range.is_empty() {
            let cursor = self.active_tab().safe_selected_range().start;
            let boundary = self.next_boundary(cursor);
            self.active_tab_mut().pending_text_edit_intent = Some(UndoCaptureKind::Delete);
            self.replace_editor_text(Some(cursor..boundary), "", cx);
            return;
        }
        self.replace_text_without_typing_transforms("", cx);
    }

    fn delete_stable_opaque_token(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        if !self.stable_visual_inline || !matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
        {
            return false;
        }
        if !self.active_tab().selected_range.is_empty() {
            return false;
        }
        let Some(range) =
            stable_opaque_token_range(&self.active_tab().document, self.cursor_offset(), forward)
        else {
            return false;
        };
        self.push_undo_snapshot();
        let start = range.start;
        let mutation = {
            let tab = self.active_tab_mut();
            tab.document
                .prepare_range_mutation(MutationOrigin::StructuralEdit, range, "")
        };
        if self
            .apply_document_mutation("stable_opaque_token", mutation)
            .is_none()
        {
            cx.notify();
            return true;
        }
        let tab = self.active_tab_mut();
        tab.selected_range = start..start;
        tab.selection_reversed = false;
        tab.marked_range = None;
        self.status = t(self.language, Msg::StatusEditing).into();
        self.after_document_changed(cx);
        cx.notify();
        true
    }

    pub(super) fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        self.paste_from_clipboard(false, window, cx);
    }

    pub(super) fn paste_plain_text(
        &mut self,
        _: &PastePlainText,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.paste_from_clipboard(true, window, cx);
    }

    fn paste_from_clipboard(&mut self, plain: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only_document_action() {
            return;
        }
        let Some(item) = cx.read_from_clipboard() else {
            self.status = t(self.language, Msg::StatusClipboardEmpty).into();
            cx.notify();
            return;
        };
        if self.active_document_kind().is_source_only() && !self.has_text_input_focus() {
            if let Some(text) = item.text() {
                let _ = self.insert_literal_source_text(&text, cx);
            }
            return;
        }
        // GPUI 0.3 can return a bitmap preview alongside a spreadsheet or
        // rich text. Only a real string represents the text flavor here:
        // ClipboardItem::text also synthesizes text from copied file paths.
        let has_text = item.entries().iter().any(
            |entry| matches!(entry, ClipboardEntry::String(string) if !string.text.is_empty()),
        );
        if !has_text
            && !self.has_text_input_focus()
            && let Some(image) = item.entries().iter().find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image),
                ClipboardEntry::String(_) | ClipboardEntry::ExternalPaths(_) => None,
            })
        {
            if !plain
                && let Some(markdown) = item
                    .html()
                    .and_then(markion_html_import::html_to_markdown_if_text)
            {
                self.insert_pasted_document_text(&markdown, cx);
                return;
            }
            let extension = match image.format {
                ImageFormat::Png => "png",
                ImageFormat::Jpeg => "jpg",
                ImageFormat::Webp => "webp",
                ImageFormat::Gif => "gif",
                ImageFormat::Svg => "svg",
                ImageFormat::Bmp => "bmp",
                ImageFormat::Tiff => "tiff",
                ImageFormat::Ico => "ico",
                ImageFormat::Pnm => "pnm",
            };
            self.request_image_import(
                vec![PendingImageInput {
                    label: "pasted-image".into(),
                    title: None,
                    input: markion::ImageInput::Bytes {
                        stem: "pasted-image".into(),
                        extension: extension.into(),
                        bytes: image.bytes.clone(),
                    },
                    source_kind: PendingImageSourceKind::Clipboard,
                }],
                window,
                cx,
            );
        } else if let Some(text) = item.text() {
            if self.has_text_input_focus() {
                self.push_text_input(&text, cx);
                return;
            }
            let inside_fenced_code = !self.active_tab().is_image()
                && !matches!(self.rendered_view_mode(), ViewMode::Read)
                && markion::code_format::fenced_code_block_for_range(
                    &self.active_tab().document,
                    self.active_tab().safe_selected_range(),
                    true,
                )
                .is_some();
            if inside_fenced_code {
                let _ = self.insert_literal_source_text(&text, cx);
                if self.code_block_preferences.format_on_paste {
                    let updated_range = self.active_tab().safe_selected_range();
                    self.format_code_block_at_range(updated_range, None, true, cx);
                }
                return;
            }
            if !plain && self.paste_table_matrix(&text, cx) {
                return;
            }
            let insertion = if plain {
                text
            } else {
                let markdown = converted_clipboard_markdown(item.html(), &text);
                let tab = self.active_tab();
                let source = tab.document.text();
                let range = tab.safe_selected_range();
                let line_start = source[..range.start].rfind('\n').map_or(0, |at| at + 1);
                let line_end = source[range.end..]
                    .find('\n')
                    .map_or(source.len(), |at| range.end + at);
                separate_pasted_tables(
                    &markdown,
                    &source[line_start..range.start],
                    &source[range.end..line_end],
                )
            };
            self.insert_pasted_document_text(&insertion, cx);
        } else if !plain
            && !self.has_text_input_focus()
            && let Some(markdown) = item.html().map(markion_html_import::html_to_markdown)
            && !markdown.is_empty()
        {
            // The clipboard offered HTML without a plain-text flavor.
            self.insert_pasted_document_text(&markdown, cx);
        } else {
            self.status = t(self.language, Msg::StatusClipboardEmpty).into();
            cx.notify();
        }
    }

    fn replace_text_without_typing_transforms(
        &mut self,
        insertion: &str,
        cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        let previous = self.suppress_typing_transforms;
        self.suppress_typing_transforms = true;
        let inserted = self.replace_editor_text(None, insertion, cx);
        self.suppress_typing_transforms = previous;
        inserted
    }

    fn insert_literal_source_text(
        &mut self,
        insertion: &str,
        cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.active_tab_mut().pending_text_edit_intent = Some(UndoCaptureKind::Atomic);
        let inserted = self.replace_text_without_typing_transforms(insertion, cx);
        self.active_tab_mut().finish_undo_capture();
        inserted
    }

    fn insert_pasted_document_text(&mut self, insertion: &str, cx: &mut Context<Self>) {
        if let Some(range) = self.insert_literal_source_text(insertion, cx) {
            self.start_inserted_fragment_image_policies(range, cx);
        }
    }

    pub(super) fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.pending_name_input.as_ref().and_then(|pending| {
            let range = pending.selection();
            (!range.is_empty()).then(|| pending.buffer[range].to_string())
        }) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.status = t(self.language, Msg::StatusCopiedSelection).into();
            cx.notify();
            return;
        }
        if self.pending_name_input.is_some() {
            self.status = t(self.language, Msg::StatusNothingToCopy).into();
            cx.notify();
            return;
        }
        if let Some(text) = self
            .focused_search_field()
            .and_then(SearchFieldState::selected_text)
            .map(ToString::to_string)
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.status = t(self.language, Msg::StatusCopiedSelection).into();
            cx.notify();
            return;
        }
        let blocks = self.active_tab().preview_list_blocks.clone();
        if preview_selection_takes_copy_precedence(
            self.active_tab().preview_selection.as_ref(),
            &blocks,
        ) && let Some(text) = self
            .active_tab()
            .preview_selection
            .as_ref()
            .and_then(|sel| preview_selection_plain_text(sel, &blocks))
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.status = t(self.language, Msg::StatusCopiedSelection).into();
            cx.notify();
            return;
        }
        self.copy_editor_selection(cx);
        cx.notify();
    }

    fn copy_editor_selection(&mut self, cx: &mut Context<Self>) {
        if self.copy_source_selection(cx) {
            return;
        }
        let selected = self.active_tab().safe_selected_range();
        if !selected.is_empty() {
            let text = self.active_tab().document.text()[selected].to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.status = t(self.language, Msg::StatusCopiedSelection).into();
        } else {
            self.status = t(self.language, Msg::StatusNothingToCopy).into();
        }
    }

    pub(super) fn cut(&mut self, _: &Cut, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.pending_name_input.as_ref().and_then(|pending| {
            let range = pending.selection();
            (!range.is_empty()).then(|| pending.buffer[range].to_string())
        }) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.pop_name_text(cx);
            self.status = t(self.language, Msg::StatusCutSelection).into();
            cx.notify();
            return;
        }
        if self.pending_name_input.is_some() {
            self.status = t(self.language, Msg::StatusNothingToCut).into();
            cx.notify();
            return;
        }
        if self.read_only_document_action() {
            self.status = t(self.language, Msg::StatusNothingToCut).into();
            cx.notify();
            return;
        }
        if !self.has_text_input_focus() && self.active_tab().structured_selection.is_some() {
            self.copy_source_selection(cx);
            self.delete_source_selection(cx);
            return;
        }
        if self.search_focus.is_some() {
            if let Some(text) = self
                .focused_search_field()
                .and_then(SearchFieldState::selected_text)
                .map(ToString::to_string)
            {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                if let Some(field) = self.focused_search_field_mut() {
                    field.replace_selection("", false);
                }
                self.search_generation = None;
                self.after_input_changed(cx);
            } else {
                self.status = t(self.language, Msg::StatusNothingToCut).into();
                cx.notify();
            }
            return;
        }
        let selected = self.active_tab().safe_selected_range();
        if !selected.is_empty() {
            let text = self.active_tab().document.text()[selected].to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.replace_text_without_typing_transforms("", cx);
            self.status = t(self.language, Msg::StatusCutSelection).into();
            cx.notify();
        } else {
            self.status = t(self.language, Msg::StatusNothingToCut).into();
            cx.notify();
        }
    }

    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // While the inline name editor is open, a click in the editor pane is
        // a click-away: do NOT move the document caret or start a selection.
        // The ancestor workspace-row handler (close_menu) commits the name on
        // the same mouse-down; this guard only needs to keep the editor inert.
        if self.pending_name_input.is_some() {
            return;
        }
        // Clicking into the editor returns text-input focus to the document,
        // otherwise typed characters keep flowing into the file-tree filter
        // or search fields that last held focus.
        self.file_tree_query_focused = false;
        self.search_focus = None;
        self.search_control_focus = None;
        self.input_marked_len = 0;
        // Source-editor selection clears any preview selection so Copy routes
        // back to the editor.
        self.active_tab_mut().clear_preview_selection();
        self.active_tab_mut().begin_text_selection(event);
        let offset = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.select_to(offset, cx);
        } else if event.click_count >= 3 {
            self.move_to(offset, cx);
            let range = self.current_text_block_range();
            self.move_to_visual_editor_target(range, cx);
        } else if event.click_count == 2 {
            let range = search_word_range(self.active_tab().document.text(), offset);
            self.move_to_visual_editor_target(range, cx);
        } else {
            self.move_to(offset, cx);
        }
    }

    pub(super) fn on_mouse_up(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.active_tab_mut().end_text_selection();
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_tab_mut().should_extend_selection(event) {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    /// Scrollable document tabs shared by the Compact row and Standard band.
    pub(super) fn tab_bar_view(&self, window_drag: bool, cx: &mut Context<Self>) -> Div {
        let palette = self.palette();
        let item_palette = self.chrome_item_palette(palette);
        if !self.compact_interface && !document_tab_band_visible(self.tabs.len()) {
            // Single-tab case: render nothing (tab bar hidden).
            return div();
        }
        let active = self.active_tab;
        // The strip scrolls horizontally instead of clipping, so tabs beyond
        // the available width stay reachable. A plain vertical wheel over an
        // x-only scroll container scrolls it (GPUI routes the delta for us).
        let document_bar = div()
            .id("tab-bar-scroll")
            .role(gpui::Role::TabList)
            .debug_selector(|| "document-tab-scroll-strip".to_string())
            .h_full()
            .flex_1()
            .min_w_0()
            .px_2()
            .flex()
            .items_end()
            .overflow_x_scroll()
            .track_scroll(&self.tab_bar_scroll);
        let document_bar =
            document_bar.children(self.tabs.iter().enumerate().map(|(index, tab)| {
                let is_active = index == active;
                let name = tab.title();
                let dirty = tab.is_dirty();
                let label: SharedString = name.clone().into();
                let id = match tab {
                    WorkspaceTab::Document(tab) => ElementId::NamedInteger(
                        "document-tab".into(),
                        tab.document.instance_id().get(),
                    ),
                    WorkspaceTab::Image(tab) => ElementId::Path(Arc::from(tab.path.as_path())),
                };
                let select = move |app: &mut MarkionApp, cx: &mut Context<Self>| {
                    // A click that committed the inline name editor, or one made
                    // after a refused commit, must leave the active tab alone.
                    if app.pending_name_input.is_some() || app.name_editor_click_away {
                        app.name_editor_click_away = false;
                        cx.notify();
                        return;
                    }
                    if index < app.tabs.len() {
                        app.switch_active_tab(index, cx);
                    }
                };
                let close =
                    move |app: &mut MarkionApp, window: &mut Window, cx: &mut Context<Self>| {
                        if index < app.tabs.len() {
                            app.switch_active_tab(index, cx);
                            app.close_tab(&CloseTab, window, cx);
                        }
                    };
                // Tooltip data must be captured separately from the truncated
                // label: it restores the full title (and path) on hover.
                let tooltip_title: SharedString = name.into();
                let tooltip_path: Option<SharedString> =
                    tab.path().map(|path| path.display().to_string().into());
                let tooltip_palette = palette;
                div()
                    .id(id)
                    .role(gpui::Role::Tab)
                    .aria_label(label.clone())
                    .aria_selected(is_active)
                    .on_a11y_action(gpui::AccessibleAction::Click, {
                        let listener = cx.listener(move |app, _, _, cx| select(app, cx));
                        move |_, window, cx| listener(&(), window, cx)
                    })
                    .tooltip(move |_, cx| {
                        cx.new(|_| TabTooltip {
                            palette: tooltip_palette,
                            title: tooltip_title.clone(),
                            path: tooltip_path.clone(),
                        })
                        .into()
                    })
                    .max_w(px(DOCUMENT_TAB_MAX_WIDTH))
                    .min_w(px(DOCUMENT_TAB_MIN_WIDTH))
                    .h(px(if self.compact_interface { 33. } else { 27. }))
                    .flex_shrink(1.)
                    .px_3()
                    .relative()
                    .when(is_active, |tab_view| {
                        tab_view
                            .text_color(palette.text)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(active_document_tab_background(
                                item_palette.surface_bg,
                                palette.border,
                            ))
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_3()
                                    .right_3()
                                    .h(px(2.))
                                    .rounded_full()
                                    .bg(palette.active_text),
                            )
                    })
                    .when(!is_active, |tab_view| {
                        tab_view
                            .rounded(px(7.))
                            .text_color(palette.muted)
                            .hover(move |style| {
                                style.bg(item_palette.active_bg).text_color(palette.text)
                            })
                    })
                    .text_size(px(markion_ui::LABEL))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap_1()
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |app, _: &MouseUpEvent, _, cx| select(app, cx)),
                    )
                    .on_mouse_up(
                        MouseButton::Right,
                        cx.listener(move |app, event: &MouseUpEvent, _window, cx| {
                            if index < app.tabs.len() {
                                app.show_tab_context_menu(index, event.position, cx);
                            }
                        }),
                    )
                    .on_mouse_up(
                        // Middle-click closes, mirroring the browser/editor
                        // convention: switch-then-close, exactly like `×`.
                        MouseButton::Middle,
                        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                            close(app, window, cx);
                        }),
                    )
                    .child(
                        // Truncating wrapper bounds long titles to the tab's
                        // maximum width; the close control and dirty marker
                        // below are flex-shrink-0 so they survive it.
                        div().min_w_0().truncate().child(label.clone()),
                    )
                    .when(dirty, |tab_view| {
                        // Unsaved state gets its own non-shrinking element so
                        // label truncation can never hide it.
                        tab_view.child(div().flex_shrink_0().text_size(px(10.)).child("•"))
                    })
                    .child(
                        div()
                            .id("close")
                            .role(gpui::Role::Button)
                            .aria_label(self.tr(Msg::ItemCloseTab))
                            .aria_description(label)
                            .on_a11y_action(gpui::AccessibleAction::Click, {
                                let listener =
                                    cx.listener(move |app, _, window, cx| close(app, window, cx));
                                move |_, window, cx| listener(&(), window, cx)
                            })
                            .ml_1()
                            .size(px(markion_ui::MIN_TARGET))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(move |style| style.bg(palette.border))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                                    close(app, window, cx);
                                }),
                            )
                            .child(icon(Icon::Close, 12., palette.muted)),
                    )
            }));
        let document_bar = document_bar.child(
            div()
                .id("document-tab-empty-space")
                .debug_selector(|| "document-tab-empty-space".to_string())
                .h_full()
                .flex_1()
                .min_w_0()
                .when(window_drag, |space| {
                    space.on_mouse_down(MouseButton::Left, cx.listener(Self::on_csd_drag_down))
                })
                .on_click(cx.listener(move |app, event: &ClickEvent, window, cx| {
                    let stayed_click = !window_drag || app.csd_drag.take().is_some();
                    if stayed_click && event.click_count() == 2 && event.standard_click() {
                        app.new_tab(&NewTab, window, cx);
                    }
                })),
        );

        div()
            .when(self.compact_interface, |strip| {
                strip.h_full().flex_1().min_w_0()
            })
            .when(!self.compact_interface, |strip| {
                strip
                    .h(px(document_tab_band_height(self.tabs.len())))
                    .relative()
                    .bg(palette.panel_bg)
            })
            .flex()
            .child(document_bar)
            // Pinned action region outside the scroll container: the "+" must
            // stay reachable no matter how far the strip is scrolled.
            .child(
                div()
                    .flex_shrink_0()
                    .h_full()
                    .flex()
                    .when(self.compact_interface, |actions| actions.items_center())
                    .when(!self.compact_interface, |actions| actions.items_end())
                    .pr_2()
                    .child(
                        div()
                            .w(px(1.))
                            .h(px(16.))
                            .mr_2()
                            .bg(palette.border)
                            .when(!self.compact_interface, |divider| divider.mb_2()),
                    )
                    .child(
                        // Trailing "+" opens a fresh empty tab (mirrors File → New Tab).
                        div()
                            .id("new-tab-button")
                            .role(gpui::Role::Button)
                            .aria_label(self.tr(Msg::ItemNewTab))
                            .on_a11y_action(gpui::AccessibleAction::Click, {
                                let listener = cx.listener(move |app, _, window, cx| {
                                    app.new_tab(&NewTab, window, cx);
                                });
                                move |_, window, cx| listener(&(), window, cx)
                            })
                            .debug_selector(|| "new-tab-button".to_string())
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .text_size(px(15.))
                            .text_color(palette.muted)
                            .cursor_pointer()
                            .hover(move |style| style.bg(palette.active_bg))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                                    app.new_tab(&NewTab, window, cx);
                                }),
                            )
                            .when(self.compact_interface, |button| {
                                button.child(icon(Icon::Plus, 16., palette.text))
                            })
                            .when(!self.compact_interface, |button| button.child("+")),
                    ),
            )
            .when(!self.compact_interface, |strip| {
                strip.child(self.document_tab_divider(palette.border))
            })
    }

    pub(super) fn document_tab_divider(&self, color: Rgba) -> impl IntoElement {
        let scroll = self.tab_bar_scroll.clone();
        let active = self.active_tab;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                if let Some(tab) = scroll.bounds_for_item(active) {
                    // Item bounds precede the scroll offset. Keep the opening
                    // inside the viewport so it never reaches pinned controls.
                    let viewport = scroll.bounds();
                    let offset = scroll.offset().x;
                    let left = (tab.left() + offset - DOCUMENT_TAB_SHOULDER)
                        .max(viewport.left())
                        .max(bounds.left());
                    let right = (tab.right() + offset + DOCUMENT_TAB_SHOULDER)
                        .min(viewport.right())
                        .min(bounds.right());
                    if left < right {
                        let before =
                            Bounds::from_corners(bounds.origin, point(left, bounds.bottom()));
                        let after =
                            Bounds::from_corners(point(right, bounds.top()), bounds.bottom_right());
                        window.paint_quad(fill(before, color));
                        window.paint_quad(fill(after, color));
                        return;
                    }
                }
                window.paint_quad(fill(bounds, color));
            },
        )
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(1.))
    }

    pub(super) fn cursor_offset(&self) -> usize {
        self.active_tab().cursor_offset()
    }

    fn current_visual_navigation_snapshot(&self) -> Option<(usize, VisualNavigationSnapshot)> {
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            return None;
        }
        let tab = self.active_tab();
        let cursor = tab.cursor_offset();
        let block_index = visual_block_index_for_offset(
            &tab.visual_list_blocks,
            cursor,
            tab.document.text().len(),
        )?;
        let snapshot = tab.visual_navigation_snapshots.get(&block_index)?;
        if snapshot.document_version != tab.document.version()
            || snapshot.source_island
            || tab.visual_navigation_snapshot_ids.get(&block_index)
                != tab
                    .visual_list_blocks
                    .get(block_index)
                    .map(|block| &block.id)
        {
            return None;
        }
        let snapshot = if let Some(VisualBlockEditor::Table { cells }) =
            tab.visual_list_blocks[block_index].editor.as_ref()
        {
            let cell = cells.iter().find(|cell| {
                cursor >= cell.field.source_range.start && cursor <= cell.field.source_range.end
            })?;
            snapshot.for_source_range(&cell.field.source_range)
        } else {
            snapshot.clone()
        };
        Some((block_index, snapshot))
    }

    fn move_visual_vertical(
        &mut self,
        direction: VisualNavigationDirection,
        extend_selection: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        // A tab can retain visual whitespace blocks after switching to Source
        // or Split. Let the source editor handle those logical lines.
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            return false;
        }
        let tab = self.active_tab();
        if tab.at_visual_table_exit() {
            if matches!(direction, VisualNavigationDirection::Up) {
                return self.navigate_to_visual_block(
                    tab.visual_list_blocks.len().saturating_sub(1),
                    direction,
                    extend_selection,
                    tab.visual_preferred_x.unwrap_or(Pixels::ZERO),
                    cx,
                );
            }
            return true;
        }
        // Standalone images have a selection instead of a shaped caret.
        // Its head can already point to the start of the following gap.
        if !tab.selected_range.is_empty()
            && let Some(index) = visual_block_index_for_offset(
                &tab.visual_list_blocks,
                tab.selected_range.start,
                tab.document.text().len(),
            )
            && let block = &tab.visual_list_blocks[index]
            && matches!(block.kind, VisualBlockKind::Image { .. })
            && tab.selected_range.start == block.source_range.start
            && tab.selected_range.end <= block.source_range.end
        {
            return self.move_to_adjacent_visual_block(
                index,
                direction,
                extend_selection,
                tab.visual_preferred_x.unwrap_or(Pixels::ZERO),
                cx,
            );
        }
        let Some((block_index, snapshot)) = self.current_visual_navigation_snapshot() else {
            return self.move_visual_vertical_from_whitespace(direction, extend_selection, cx);
        };
        let cursor = self.cursor_offset();
        let line_index = self
            .active_tab()
            .visual_navigation_position
            .filter(|position| {
                position.document_version == snapshot.document_version
                    && position.block_index == block_index
                    && position.source_offset == cursor
                    && position.line_index < snapshot.lines.len()
            })
            .map(|position| position.line_index)
            .or_else(|| snapshot.line_index_for_source(cursor));
        let Some(line_index) = line_index else {
            return false;
        };
        let preferred_x = self
            .active_tab()
            .visual_preferred_x
            .or_else(|| snapshot.caret_x_for_source(cursor))
            .unwrap_or(Pixels::ZERO);
        let adjacent_line = match direction {
            VisualNavigationDirection::Up => line_index.checked_sub(1),
            VisualNavigationDirection::Down => {
                (line_index + 1 < snapshot.lines.len()).then_some(line_index + 1)
            }
        };
        if let Some(line_index) = adjacent_line
            && let Some(target) = snapshot.closest_source_on_line(line_index, preferred_x)
        {
            if extend_selection {
                self.select_to(target, cx);
            } else {
                self.move_to(target, cx);
            }
            let tab = self.active_tab_mut();
            tab.visual_preferred_x = Some(preferred_x);
            tab.visual_navigation_position = Some(VisualNavigationPosition {
                document_version: snapshot.document_version,
                block_index,
                line_index,
                source_offset: target,
            });
            return true;
        }

        // Leaving a cell's last/first painted line enters the same column in
        // the adjacent logical row, not the block following the whole table.
        let next_cell = {
            let tab = self.active_tab();
            tab.visual_list_blocks[block_index]
                .editor
                .as_ref()
                .and_then(|editor| {
                    let VisualBlockEditor::Table { cells } = editor else {
                        return None;
                    };
                    let current = cells.iter().find(|cell| {
                        cursor >= cell.field.source_range.start
                            && cursor <= cell.field.source_range.end
                    })?;
                    let row = match direction {
                        VisualNavigationDirection::Up => current.row.checked_sub(1)?,
                        VisualNavigationDirection::Down => current.row + 1,
                    };
                    cells
                        .iter()
                        .find(|cell| cell.row == row && cell.column == current.column)
                        .map(|cell| cell.field.source_range.clone())
                })
        };
        if let Some(range) = next_cell {
            let target_snapshot = self.active_tab().visual_navigation_snapshots[&block_index]
                .for_source_range(&range);
            let target_line = match direction {
                VisualNavigationDirection::Down => 0,
                VisualNavigationDirection::Up => target_snapshot.lines.len().saturating_sub(1),
            };
            let target = target_snapshot
                .closest_source_on_line(target_line, preferred_x)
                .unwrap_or(range.start)
                .clamp(range.start, range.end);
            if extend_selection {
                self.select_to(target, cx);
            } else {
                self.move_to(target, cx);
            }
            self.active_tab_mut().visual_preferred_x = Some(preferred_x);
            return true;
        }

        if matches!(direction, VisualNavigationDirection::Down)
            && !extend_selection
            && block_index + 1 == self.active_tab().visual_list_blocks.len()
            && self.move_below_terminal_table(preferred_x, cx)
        {
            return true;
        }
        self.move_to_adjacent_visual_block(
            block_index,
            direction,
            extend_selection,
            preferred_x,
            cx,
        )
    }

    pub(super) fn move_below_terminal_table(
        &mut self,
        preferred_x: Pixels,
        cx: &mut Context<Self>,
    ) -> bool {
        let tab = self.active_tab();
        if !tab.visual_list_blocks.last().is_some_and(|block| {
            matches!(block.editor, Some(VisualBlockEditor::Table { .. }))
                && block.quote_context.is_none()
                && block.source_range.end == tab.document.text().len()
        }) {
            return false;
        }
        self.move_to(tab.document.text().len(), cx);
        let tab = self.active_tab_mut();
        tab.visual_table_exit_version = Some(tab.document.version());
        tab.visual_preferred_x = Some(preferred_x);
        true
    }

    /// Blank rows have no layout snapshot. An explicit click can put the
    /// caret on the separator itself, but arrows only visit writing lines.
    fn move_visual_vertical_from_whitespace(
        &mut self,
        direction: VisualNavigationDirection,
        extend_selection: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let tab = self.active_tab();
        let cursor = tab.cursor_offset();
        let text = tab.document.text();
        let blocks = &tab.visual_list_blocks;
        let preferred_x = tab.visual_preferred_x.unwrap_or(Pixels::ZERO);
        let Some(index) = visual_block_index_for_offset(blocks, cursor, text.len()) else {
            return false;
        };
        if !matches!(blocks[index].kind, VisualBlockKind::Whitespace) {
            return false;
        }
        let range = visual_whitespace_range(blocks, index, text);
        let line = whitespace_caret_line(range.clone(), cursor, text);
        let stops = whitespace_arrow_lines(range.clone(), text);
        let adjacent = match direction {
            VisualNavigationDirection::Up => line.checked_sub(1),
            VisualNavigationDirection::Down => Some(line + 1),
        };
        if let Some(line) = adjacent.filter(|line| stops.contains(line)) {
            let target = whitespace_source_at_line(range, line, text);
            if extend_selection {
                self.select_to(target, cx);
            } else {
                self.move_to(target, cx);
            }
            self.active_tab_mut().visual_preferred_x = Some(preferred_x);
            return true;
        }
        self.move_to_adjacent_visual_block(index, direction, extend_selection, preferred_x, cx)
    }

    fn move_to_adjacent_visual_block(
        &mut self,
        mut index: usize,
        direction: VisualNavigationDirection,
        extend_selection: bool,
        preferred_x: Pixels,
        cx: &mut Context<Self>,
    ) -> bool {
        let tab = self.active_tab();
        let blocks = &tab.visual_list_blocks;
        loop {
            index = match direction {
                VisualNavigationDirection::Up if index > 0 => index - 1,
                VisualNavigationDirection::Down if index + 1 < blocks.len() => index + 1,
                _ => return true,
            };
            if matches!(blocks[index].kind, VisualBlockKind::Rule) {
                continue;
            }
            if !matches!(blocks[index].kind, VisualBlockKind::Whitespace) {
                break;
            }
            let text = tab.document.text();
            let range = visual_whitespace_range(blocks, index, text);
            let mut stops = whitespace_arrow_lines(range.clone(), text);
            let Some(line) = (match direction {
                VisualNavigationDirection::Up => stops.next_back(),
                VisualNavigationDirection::Down => stops.next(),
            }) else {
                continue;
            };
            let target = whitespace_source_at_line(range, line, text);
            if extend_selection {
                self.select_to(target, cx);
            } else {
                self.move_to(target, cx);
            }
            let tab = self.active_tab_mut();
            tab.visual_preferred_x = Some(preferred_x);
            tab.visual_list.scroll_to_reveal_item(index);
            return true;
        }
        self.navigate_to_visual_block(index, direction, extend_selection, preferred_x, cx)
    }

    fn navigate_to_visual_block(
        &mut self,
        index: usize,
        direction: VisualNavigationDirection,
        extend_selection: bool,
        preferred_x: Pixels,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pending) =
            self.visual_navigation_request(index, direction, extend_selection, preferred_x)
        else {
            return true;
        };
        if let Some(resolved) = self.resolve_pending_visual_navigation(pending) {
            self.apply_resolved_visual_navigation(pending, resolved, cx);
        } else {
            let tab = self.active_tab_mut();
            tab.visual_preferred_x = Some(preferred_x);
            tab.pending_visual_navigation = Some(pending);
            tab.visual_navigation_completion_queued = None;
            cx.notify();
        }
        self.active_tab_mut()
            .visual_list
            .scroll_to_reveal_item(index);
        true
    }

    fn visual_painted_line_boundary(&self, end: bool) -> Option<usize> {
        let (_, snapshot) = self.current_visual_navigation_snapshot()?;
        let line_index = snapshot.line_index_for_source(self.cursor_offset())?;
        snapshot.line_boundary_source(line_index, end)
    }

    /// Fallback navigation target for a callout title row: its marker line
    /// end, just inside the line. Title rows render no text runs, so the
    /// layout snapshot other blocks rely on never exists for them.
    fn callout_title_navigation_target(&self, block_index: usize) -> Option<usize> {
        let tab = self.active_tab();
        let block = tab.visual_list_blocks.get(block_index)?;
        if !matches!(block.kind, VisualBlockKind::CalloutTitle { .. }) {
            return None;
        }
        let range = &block.source_range;
        callout_marker_line_caret_target(tab.document.text(), range)
    }

    pub(super) fn visual_navigation_request(
        &self,
        target_block: usize,
        direction: VisualNavigationDirection,
        extend_selection: bool,
        preferred_x: Pixels,
    ) -> Option<PendingVisualNavigation> {
        let tab = self.active_tab();
        Some(PendingVisualNavigation {
            document_instance: tab.document.instance_id(),
            document_version: tab.document.version(),
            target_block,
            target_block_id: tab.visual_list_blocks.get(target_block)?.id,
            direction,
            extend_selection,
            preferred_x,
            page_lines_remaining: 0,
        })
    }

    fn resolve_pending_visual_navigation(
        &self,
        pending: PendingVisualNavigation,
    ) -> Option<ResolvedVisualNavigation> {
        let tab = self.active_tab();
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            || tab.document.instance_id() != pending.document_instance
            || tab.document.version() != pending.document_version
        {
            return None;
        }
        let block = tab.visual_list_blocks.get(pending.target_block)?;
        if block.id != pending.target_block_id {
            return None;
        }
        if matches!(block.kind, VisualBlockKind::Whitespace) {
            let from_above = matches!(pending.direction, VisualNavigationDirection::Down);
            return Some(ResolvedVisualNavigation {
                source_offset: whitespace_navigation_offset(
                    block.source_range.clone(),
                    tab.document.text(),
                    from_above,
                ),
                line_index: None,
            });
        }
        if matches!(block.kind, VisualBlockKind::Image { .. }) {
            return Some(ResolvedVisualNavigation {
                source_offset: block.source_range.start,
                line_index: None,
            });
        }
        if let Some(source_offset) = self.callout_title_navigation_target(pending.target_block) {
            return Some(ResolvedVisualNavigation {
                source_offset,
                line_index: None,
            });
        }
        let snapshot = tab
            .visual_navigation_snapshots
            .get(&pending.target_block)
            .filter(|snapshot| {
                snapshot.document_version == pending.document_version
                    && snapshot.block_index == pending.target_block
            })?;
        if tab
            .visual_navigation_snapshot_ids
            .get(&pending.target_block)
            != Some(&pending.target_block_id)
        {
            return None;
        }
        let line_index = match pending.direction {
            VisualNavigationDirection::Up => snapshot.lines.len().checked_sub(1),
            VisualNavigationDirection::Down => (!snapshot.lines.is_empty()).then_some(0),
        }?;
        Some(ResolvedVisualNavigation {
            source_offset: snapshot.closest_source_on_line(line_index, pending.preferred_x)?,
            line_index: Some(line_index),
        })
    }

    fn apply_resolved_visual_navigation(
        &mut self,
        pending: PendingVisualNavigation,
        resolved: ResolvedVisualNavigation,
        cx: &mut Context<Self>,
    ) {
        if pending.extend_selection {
            self.select_to(resolved.source_offset, cx);
        } else {
            self.move_to(resolved.source_offset, cx);
        }
        let tab = self.active_tab_mut();
        tab.visual_preferred_x = Some(pending.preferred_x);
        if let Some(line_index) = resolved.line_index {
            tab.visual_navigation_position = Some(VisualNavigationPosition {
                document_version: pending.document_version,
                block_index: pending.target_block,
                line_index,
                source_offset: resolved.source_offset,
            });
        }
    }

    pub(super) fn complete_pending_visual_navigation(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.active_tab().pending_visual_navigation else {
            return;
        };
        let Some(resolved) = self.resolve_pending_visual_navigation(pending) else {
            if self.active_tab().document.instance_id() != pending.document_instance
                || self.active_tab().document.version() != pending.document_version
            {
                self.active_tab_mut().clear_visual_navigation_intent();
            }
            return;
        };
        self.apply_resolved_visual_navigation(pending, resolved, cx);
        if pending.page_lines_remaining > 0 {
            self.move_visual_page_lines(
                pending.direction,
                pending.page_lines_remaining,
                pending.extend_selection,
                cx,
            );
        }
    }

    pub(super) fn queue_pending_visual_navigation_completion(
        &mut self,
        painted_block: usize,
    ) -> Option<PendingVisualNavigation> {
        let pending = self.active_tab().pending_visual_navigation?;
        if pending.target_block != painted_block
            || self.active_tab().visual_navigation_completion_queued == Some(pending)
            || self.resolve_pending_visual_navigation(pending).is_none()
        {
            return None;
        }
        self.active_tab_mut().visual_navigation_completion_queued = Some(pending);
        Some(pending)
    }

    pub(super) fn complete_deferred_visual_navigation(
        &mut self,
        expected: PendingVisualNavigation,
        cx: &mut Context<Self>,
    ) {
        if self.active_tab().visual_navigation_completion_queued != Some(expected) {
            return;
        }
        self.active_tab_mut().visual_navigation_completion_queued = None;
        if self.active_tab().pending_visual_navigation != Some(expected) {
            return;
        }
        self.complete_pending_visual_navigation(cx);
    }

    /// Arrow keys traverse rendered graphemes. Keep this separate from
    /// deletion so a skipped delimiter never joins a deletion range.
    fn visual_horizontal_stop(&self, forward: bool) -> usize {
        let tab = self.active_tab();
        let cursor = tab.cursor_offset();
        let raw = |at| {
            if forward {
                self.next_boundary(at)
            } else {
                self.previous_boundary(at)
            }
        };
        if !self.stable_visual_inline
            || !matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            || tab.marked_range.is_some()
        {
            return raw(cursor);
        }
        let blocks = tab.document.visual_blocks_shared();
        let text = tab.document.text();
        let Some(index) = visual_block_index_for_offset(&blocks, cursor, text.len()) else {
            return raw(cursor);
        };
        let block = &blocks[index];
        let prose = |b: &VisualBlock| {
            b.source_island.is_none()
                && b.editor.is_none()
                && matches!(
                    b.kind,
                    VisualBlockKind::Heading { .. }
                        | VisualBlockKind::ListItem { .. }
                        | VisualBlockKind::BlockQuote
                        | VisualBlockKind::Paragraph
                )
        };
        let project = |b: &VisualBlock, at| {
            build_visual_projection_with_marked_range(text, b, at..at, at, None, false)
        };
        let target = if prose(block)
            && (block.block_prefix.is_some()
                || block.quote_context.is_some()
                || !block.reveal_groups.is_empty())
        {
            let view = project(block, cursor);
            let display = view.display_for_source(cursor).unwrap_or(0);
            if forward {
                if let Some(cluster) = view.text[display..].graphemes(true).next() {
                    return view.source_for_display(display + cluster.len());
                }
                let end = block.source_range.end;
                if end == text.len() && !text.ends_with('\n') {
                    return view.source_for_display(display);
                }
                end.max(raw(cursor))
            } else if let Some(cluster) = view.text[..display].graphemes(true).next_back() {
                return view.source_for_display_with_affinity(
                    display - cluster.len(),
                    VisualCaretAffinity::Downstream,
                );
            } else if block.source_range.start == 0 {
                return view.source_for_display(0);
            } else {
                raw(block.source_range.start)
            }
        } else {
            raw(cursor)
        };
        if !block.source_span().contains(&target)
            && let Some(other) = visual_block_index_for_offset(&blocks, target, text.len())
            && other != index
            && prose(&blocks[other])
        {
            let view = project(&blocks[other], target);
            return view.source_for_display(if forward { 0 } else { view.text.len() });
        }
        target
    }

    fn visual_affinity_horizontal_target(&self, direction: VisualCaretAffinity) -> Option<usize> {
        if !matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            return None;
        }
        let tab = self.active_tab();
        let affinity = tab.current_visual_caret_affinity()?;
        if affinity == direction {
            return None;
        }
        let cursor = tab.cursor_offset();
        let block_index = visual_block_index_for_offset(
            &tab.visual_list_blocks,
            cursor,
            tab.document.text().len(),
        )?;
        let block = tab.visual_list_blocks.get(block_index)?;
        let projection = build_visual_projection_with_marked_range(
            tab.document.text(),
            block,
            tab.selected_range.clone(),
            cursor,
            tab.marked_range.clone(),
            !self.stable_visual_inline,
        );
        let display = projection.display_for_source(cursor)?;
        let candidates = projection.boundary_candidates(display);
        candidates
            .is_ambiguous()
            .then(|| candidates.resolve(direction))
    }

    fn center_caret_after_navigation(&mut self) {
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && self.active_tab().is_selecting()
        {
            // A text drag starts at mouse-down. Keep the row under the pointer
            // on the first press as well as during each selection update.
            self.active_tab_mut().clear_typewriter_recenter();
            return;
        }
        self.follow_caret_after_input();
    }

    pub(super) fn follow_caret_after_input(&mut self) {
        let reveal = !self.typewriter_mode
            && matches!(self.rendered_view_mode(), ViewMode::Edit | ViewMode::Split)
            && !self.active_tab().is_selecting();
        self.active_tab_mut().source_caret_reveal_pending = reveal;
        self.center_cursor_if_typewriter();
    }

    pub(super) fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            let image = self
                .active_tab()
                .document
                .visual_blocks_shared()
                .iter()
                .find(|block| {
                    block.source_span().contains(&offset)
                        && matches!(block.kind, VisualBlockKind::Image { .. })
                })
                .map(|block| BlockTarget::from_block(self.active_tab().document.version(), block));
            if let Some(target) = image {
                let blocks = self.active_tab().document.visual_blocks_shared();
                let Some(block) = blocks.iter().find(|block| block.id == target.block_id) else {
                    return;
                };
                let range = match &block.editor {
                    Some(VisualBlockEditor::Image { payload, .. }) => payload.source_range.clone(),
                    _ => block.source_range.clone(),
                };
                let tab = self.active_tab_mut();
                tab.finish_undo_capture();
                tab.selected_range = range;
                tab.structured_selection = None;
                tab.selection_reversed = false;
                tab.marked_range = None;
                tab.clear_visual_caret_affinity();
                tab.clear_visual_navigation_intent();
                self.selection_toolbar_suppressed = true;
                cx.notify();
                return;
            }
        }
        self.reveal_visual_code_at(offset);
        let tab = self.active_tab_mut();
        tab.structured_selection = None;
        tab.selected_range = offset..offset;
        tab.selection_reversed = false;
        tab.clear_visual_caret_affinity();
        tab.clear_visual_navigation_intent();
        tab.finish_undo_capture();
        tab.marked_range = None;
        tab.visual_cursor_reveal_pending = true;
        tab.visual_caret_bounds = None;
        self.center_caret_after_navigation();
        cx.notify();
    }

    /// Resolves in-document anchors, bundled drafts and saved Markdown links
    /// before delegating other destinations to the system.
    pub(super) fn activate_document_or_external_link(&mut self, url: &str, cx: &mut Context<Self>) {
        if let Some(anchor) = markion::document_heading_fragment(url)
            && let Some(offset) = self
                .active_tab()
                .document
                .heading_offset_for_anchor(&anchor)
        {
            self.navigate_to_outline_heading(offset, cx);
            return;
        }
        if self.open_bundled_example_link(url, cx) {
            return;
        }
        if let Some(directory) = self.active_tab().path().and_then(Path::parent)
            && let Some(relative) = relative_markdown_link(url)
        {
            let target = directory.join(relative);
            let origin = self.return_place();
            match self.open_supported_path(target, OpenPathIntent::OpenInNewTab, cx) {
                Ok(()) => {
                    self.follow_link_fragment(url, cx);
                    if let Some(origin) = origin {
                        self.push_return_place(origin);
                    }
                }
                Err(error) => {
                    self.status = self.trf(Msg::StatusOpenFailed, &[&error]);
                    cx.notify();
                }
            }
            return;
        }
        if !url.trim().is_empty() {
            cx.open_url(url);
        }
    }

    pub(super) fn follow_link_fragment(&mut self, url: &str, cx: &mut Context<Self>) {
        if let Some(start) = url.find('#')
            && let Some(anchor) = markion::document_heading_fragment(&url[start..])
            && let Some(offset) = self
                .active_tab()
                .document
                .heading_offset_for_anchor(&anchor)
        {
            self.navigate_to_outline_heading(offset, cx);
        }
    }

    /// Opens the navigation target under `offset`, if the run has one.
    pub(super) fn activate_visual_navigation_at(
        &mut self,
        offset: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(target) = self.visual_navigation_target_at(offset) else {
            return false;
        };
        self.activate_visual_navigation(&target, cx);
        true
    }

    fn visual_navigation_target_at(&self, offset: usize) -> Option<VisualNavigationTarget> {
        let blocks = self.active_tab().document.visual_blocks_shared();
        let mut at_end = None;
        for block in blocks.iter() {
            for run in &block.editable_runs {
                let Some(nav) = &run.navigation else {
                    continue;
                };
                if matches!(nav, VisualNavigationTarget::Url(url) if url.trim().is_empty()) {
                    continue;
                }
                if run.content_range.contains(&offset) {
                    return Some(nav.clone());
                }
                if offset == run.content_range.end {
                    at_end = Some(nav.clone());
                }
            }
        }
        at_end
    }

    /// Opens a URL or jumps to a footnote definition from a Visual Edit icon.
    pub(super) fn activate_visual_navigation(
        &mut self,
        target: &VisualNavigationTarget,
        cx: &mut Context<Self>,
    ) {
        match target {
            VisualNavigationTarget::Url(url) => {
                self.activate_document_or_external_link(url, cx);
            }
            VisualNavigationTarget::Heading { anchor } => {
                if let Some(offset) = self.active_tab().document.heading_offset_for_anchor(anchor) {
                    self.navigate_to_outline_heading(offset, cx);
                } else if !anchor.is_empty() {
                    cx.open_url(&format!("#{anchor}"));
                }
            }
            VisualNavigationTarget::Footnote { label } => {
                let blocks = self.active_tab().document.visual_blocks_shared();
                let needle = label.to_lowercase();
                let Some(block_index) = blocks.iter().position(|block| {
                    matches!(
                        &block.kind,
                        VisualBlockKind::FootnoteDefinition { label: def }
                            if def.to_lowercase() == needle
                    )
                }) else {
                    return;
                };
                let offset = blocks[block_index].source_range.start;
                self.move_to(offset, cx);
                self.active_tab_mut()
                    .visual_list
                    .scroll_to_reveal_item(block_index);
                cx.notify();
            }
        }
    }

    pub(super) fn move_to_visual_editor_target(
        &mut self,
        range: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        self.reveal_visual_code_at(range.start);
        if self.active_tab().selected_range != range {
            self.selection_toolbar_suppressed = false;
        }
        let tab = self.active_tab_mut();
        tab.structured_selection = None;
        tab.selected_range = range;
        tab.selection_reversed = false;
        tab.clear_visual_caret_affinity();
        tab.clear_visual_navigation_intent();
        tab.finish_undo_capture();
        tab.marked_range = None;
        tab.visual_cursor_reveal_pending = true;
        tab.visual_caret_bounds = None;
        self.center_caret_after_navigation();
        cx.notify();
    }

    pub(super) fn finish_visual_text_selection(&mut self, cx: &mut Context<Self>) {
        let toolbar_enabled = self.selection_toolbar_enabled;
        let tab = self.active_tab_mut();
        let was_selecting = tab.end_text_selection();
        tab.cell_drag_anchor = None;
        if toolbar_enabled && was_selecting && !tab.selected_range.is_empty() {
            cx.notify();
        }
    }

    pub(super) fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.reveal_visual_code_at(offset);
        self.active_tab_mut().structured_selection = None;
        self.selection_toolbar_suppressed = false;
        let tab = self.active_tab_mut();
        tab.clear_visual_caret_affinity();
        tab.clear_visual_navigation_intent();
        tab.finish_undo_capture();
        tab.marked_range = None;
        if tab.selection_reversed {
            tab.selected_range.start = offset;
        } else {
            tab.selected_range.end = offset;
        }
        if tab.selected_range.end < tab.selected_range.start {
            tab.selection_reversed = !tab.selection_reversed;
            tab.selected_range = tab.selected_range.end..tab.selected_range.start;
        }
        tab.visual_cursor_reveal_pending = true;
        tab.visual_caret_bounds = None;
        self.center_caret_after_navigation();
        cx.notify();
    }

    pub(super) fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        self.active_tab().index_for_mouse_position(position)
    }

    pub(super) fn previous_boundary(&self, offset: usize) -> usize {
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(range) = self
                .active_tab()
                .document
                .visual_table_break_range_at(offset, false)
        {
            return range.start;
        }
        self.active_tab().previous_boundary(offset)
    }

    pub(super) fn next_boundary(&self, offset: usize) -> usize {
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit)
            && let Some(range) = self
                .active_tab()
                .document
                .visual_table_break_range_at(offset, true)
        {
            return range.end;
        }
        self.active_tab().next_boundary(offset)
    }
}

fn code_language_label(
    language: Language,
    code_language: markion::code_format::CodeLanguage,
) -> &'static str {
    use markion::code_format::CodeLanguage;
    let msg = match code_language {
        CodeLanguage::Json => markion::CodeFormatMsg::LangJson,
        CodeLanguage::JavaScript => markion::CodeFormatMsg::LangJavaScript,
        CodeLanguage::TypeScript => markion::CodeFormatMsg::LangTypeScript,
        CodeLanguage::Java => markion::CodeFormatMsg::LangJava,
        CodeLanguage::Rust => markion::CodeFormatMsg::LangRust,
        CodeLanguage::Python => markion::CodeFormatMsg::LangPython,
    };
    markion::code_format_t(language, msg)
}

const DOCUMENT_TAB_SHOULDER: Pixels = px(4.);

fn active_document_tab_background(background: Rgba, border: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let radius = px(9.);
            let half_border = px(0.5);
            let left = bounds.left() + half_border;
            let right = bounds.right() - half_border;
            let top = bounds.top() + half_border;
            let bottom = bounds.bottom() - half_border;
            // Paint the lower curves past the body so adjacent tab edges can meet.
            let left_foot = bounds.left() - DOCUMENT_TAB_SHOULDER;
            let right_foot = bounds.right() + DOCUMENT_TAB_SHOULDER;
            let shoulder_top = bottom - DOCUMENT_TAB_SHOULDER;
            let trace = |mut path: PathBuilder| {
                path.move_to(point(left_foot, bottom));
                path.curve_to(point(left, shoulder_top), point(left, bottom));
                path.line_to(point(left, top + radius));
                path.curve_to(point(left + radius, top), point(left, top));
                path.line_to(point(right - radius, top));
                path.curve_to(point(right, top + radius), point(right, top));
                path.line_to(point(right, shoulder_top));
                path.curve_to(point(right_foot, bottom), point(right, bottom));
                path
            };

            let mut fill = trace(PathBuilder::fill());
            fill.line_to(point(right_foot, bounds.bottom()));
            fill.line_to(point(left_foot, bounds.bottom()));
            fill.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, background);
            }
            if let Ok(path) = trace(PathBuilder::stroke(px(1.))).build() {
                window.paint_path(path, border);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Hover tooltip for a document tab: restores the full title (and the full
/// path for file-backed tabs) that strip truncation may have hidden.
struct TabTooltip {
    palette: ThemePalette,
    title: SharedString,
    path: Option<SharedString>,
}

impl Render for TabTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette;
        div()
            .py_1()
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(palette.border)
            .bg(palette.panel_bg)
            .text_size(px(12.))
            .text_color(palette.active_text)
            .child(self.title.clone())
            .when_some(self.path.clone(), |tooltip, path| {
                tooltip.child(
                    div()
                        .text_size(px(11.))
                        .text_color(palette.muted)
                        .child(path),
                )
            })
    }
}
