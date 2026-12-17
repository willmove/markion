//! Capture on navigation or clean shutdown only. No source excerpts in session.toml.
use super::*;
use markion::ReadingPosition;
use sha2::{Digest, Sha256};

fn fingerprint(line: &str) -> String {
    format!("{:x}", Sha256::digest(line.trim_end().as_bytes()))
}

fn is_heading(line: &str) -> bool {
    let trimmed = line.trim_start();
    let title = trimmed.trim_start_matches('#');
    (1..=6).contains(&(trimmed.len() - title.len())) && title.starts_with([' ', '\t'])
}

fn line_at(text: &str, offset: usize) -> (usize, &str) {
    let start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    (start, text[start..].split('\n').next().unwrap_or_default())
}

fn anchor(path: PathBuf, text: &str, offset: usize, inset: f32) -> ReadingPosition {
    let offset = clamp_to_text_boundary(text, offset);
    let (start, line) = line_at(text, offset);
    let heading = text[..start + line.len()]
        .lines()
        .rev()
        .find(|s| is_heading(s))
        .map(fingerprint)
        .unwrap_or_default();
    ReadingPosition {
        path,
        offset,
        column: offset - start,
        fingerprint: fingerprint(line),
        heading,
        inset: inset.max(0.).round() as u32,
    }
}

fn locate(p: &ReadingPosition, text: &str) -> (usize, u32) {
    let offset = clamp_to_text_boundary(text, p.offset);
    let (start, line) = line_at(text, offset);
    if offset - start == p.column && fingerprint(line) == p.fingerprint {
        return (offset, p.inset);
    }
    // Only scan for relocation when the old line no longer matches. Prefer a
    // duplicate under the same heading, then the nearest byte position.
    let previous = p.offset.saturating_sub(p.column);
    let mut section = false;
    let mut fallback = None;
    let mut best = None;
    let mut start: usize = 0;
    for line in text.split('\n') {
        let hash = fingerprint(line);
        if is_heading(line) {
            section = hash == p.heading;
            if section
                && fallback.is_none_or(|pos| start.abs_diff(previous) < previous.abs_diff(pos))
            {
                fallback = Some(start);
            }
        }
        if hash == p.fingerprint && !line.trim().is_empty() {
            let rank = (!section, start.abs_diff(previous), start, line.len());
            if best.is_none_or(|b| rank < b) {
                best = Some(rank);
            }
        }
        start += line.len() + 1;
    }
    if let Some((_, _, start, len)) = best {
        return (
            clamp_to_text_boundary(text, start + p.column.min(len)),
            p.inset,
        );
    }
    (fallback.unwrap_or(offset), 0)
}

impl MarkionApp {
    fn reading_place(&self) -> Option<ReadingPosition> {
        let tab = self.tabs.get(self.active_tab)?.document_tab()?;
        if tab.marked_range.is_some() || tab.return_position.is_some() {
            return None;
        }
        let (offset, inset) = match self.rendered_view_mode() {
            ViewMode::Read => {
                let top = tab.preview_list.logical_scroll_top();
                (
                    tab.preview_list_blocks
                        .get(top.item_ix)?
                        .source_range()
                        .start,
                    f32::from(top.offset_in_item),
                )
            }
            ViewMode::VisualEdit => {
                let top = tab.visual_list.logical_scroll_top();
                (
                    tab.visual_list_blocks.get(top.item_ix)?.source_range.start,
                    f32::from(top.offset_in_item),
                )
            }
            ViewMode::Edit | ViewMode::Split => {
                let y = f32::from(-tab.editor_scroll.offset().y);
                (
                    tab.source_offset_for_content_y(y)
                        .unwrap_or_else(|| tab.cursor_offset()),
                    0.,
                )
            }
        };
        Some(anchor(
            self.active_tab().focus_identity().unwrap_or_default(),
            tab.document.text(),
            offset,
            inset,
        ))
    }

    pub(super) fn remember_reading(&mut self) {
        if self.session.reading_disabled || self.input_marked_len > 0 {
            return;
        }
        if let Some(tab) = self.tabs.get(self.active_tab)
            && tab.path().is_some()
            && !tab.is_dirty()
            && tab.document_tab().is_some_and(|t| t.reading_checked)
            && let Some(p) = self.reading_place()
        {
            self.session.remember_position(p);
        }
    }

    pub(super) fn return_place(&self) -> Option<(TabContextTarget, ReadingPosition)> {
        Some((
            TabContextTarget::capture(self.active_tab, self.active_tab()),
            self.reading_place()?,
        ))
    }

    pub(super) fn push_return_place(&mut self, place: (TabContextTarget, ReadingPosition)) {
        if self.reading_history.len() >= 32 {
            self.reading_history.remove(0);
        }
        self.reading_history.push(place);
    }

    pub(super) fn record_return_place(&mut self) {
        if let Some(p) = self.return_place() {
            self.push_return_place(p);
        }
    }

    pub(super) fn return_to_place(&mut self, cx: &mut Context<Self>) {
        while let Some((target, position)) = self.reading_history.pop() {
            if let Some(index) = self
                .tabs
                .iter()
                .position(|t| target.matches_document_identity(t))
            {
                if self.active_tab != index {
                    self.switch_active_tab(index, cx);
                }
                self.active_tab_mut().return_position = Some(position);
                cx.notify();
                return;
            }
        }
    }

    // At this point both virtual lists have been synchronized with the document.
    // Wait for the async Read parse. An explicit link or user selection wins.
    pub(super) fn restore_reading_once(&mut self, mode: ViewMode) {
        let Some(tab) = self.active_tab().document_tab() else {
            return;
        };
        let returning = tab.return_position.is_some();
        if (!returning && tab.reading_checked) || tab.marked_range.is_some() {
            return;
        }
        if mode == ViewMode::Read
            && !tab.document.text().is_empty()
            && tab.preview_list_blocks.is_empty()
        {
            return;
        }
        let desired = if returning {
            self.active_tab_mut().return_position.take()
        } else if self.session.reading_disabled
            || self.active_tab().is_dirty()
            || self.search_visible
            || tab.selected_range != (0..0)
        {
            None
        } else {
            let identity = self.active_tab().focus_identity();
            self.session
                .reading_positions
                .iter()
                .find(|p| Some(&p.path) == identity.as_ref())
                .cloned()
        };
        let tab = self.active_tab_mut();
        tab.reading_checked = true;
        let Some(position) = desired else {
            return;
        };
        let (offset, inset) = locate(&position, tab.document.text());
        tab.selected_range = offset..offset;
        tab.selection_reversed = false;
        tab.structured_selection = None;
        tab.visual_cursor_reveal_pending = false;
        tab.visual_caret_follow_frames = 0;
        tab.visual_caret_bounds = None;
        let offset_in_item = px(inset.min(16384) as f32);
        match mode {
            ViewMode::Read => {
                let item_ix = tab
                    .preview_list_blocks
                    .partition_point(|b| b.source_range().start <= offset)
                    .saturating_sub(1);
                tab.preview_list.scroll_to(gpui::ListOffset {
                    item_ix,
                    offset_in_item,
                });
            }
            ViewMode::VisualEdit => {
                let item_ix = tab
                    .visual_list_blocks
                    .partition_point(|b| b.source_range.start <= offset)
                    .saturating_sub(1);
                tab.visual_list.scroll_to(gpui::ListOffset {
                    item_ix,
                    offset_in_item,
                });
            }
            ViewMode::Edit | ViewMode::Split => tab.scroll_editor_to_offset(offset),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_place_follows_paragraph_heading_and_utf8_fallback() {
        let text = "# 前言\r\n原段落 abc\r\n# 正文\r\n原段落 abc\r\n";
        let p = anchor("a.md".into(), text, text.rfind("abc").unwrap(), 12.);
        assert_eq!(locate(&p, text), (p.offset, 12));
        let moved = format!("{}{}", "insert\n".repeat(32), text);
        assert_eq!(locate(&p, &moved), (moved.rfind("abc").unwrap(), 12));
        let changed = "new\n# 正文\nreplacement\n";
        assert_eq!(locate(&p, changed), (4, 0));
        assert_eq!(locate(&p, "中"), (3, 0));
        assert_eq!(locate(&p, ""), (0, 0));
    }

    #[gpui::test]
    fn reading_place_restores_once_moves_and_ignores_dirty_work(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.md");
        let moved = dir.path().join("moved.md");
        let original = "one\n目标\n";
        fs::write(&file, format!("new\n{original}")).unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, cx| {
            app.view_mode = ViewMode::Edit;
            app.session = SessionState::default();
            app.replace_active_tab(MarkdownDocument::open(&file).unwrap(), cx);
            let path = app.active_tab().focus_identity().unwrap();
            app.session.remember_position(anchor(path, original, 4, 0.));
            app.restore_reading_once(ViewMode::Edit);
            assert_eq!(app.active_tab().cursor_offset(), 8);
            app.active_tab_mut().selected_range = 4..4;
            app.restore_reading_once(ViewMode::Edit);
            assert_eq!(app.active_tab().cursor_offset(), 4);
            app.remember_reading();
            assert_eq!(app.session.reading_positions.len(), 1);
            fs::rename(&file, &moved).unwrap();
            let source = comparable_document_path(dir.path()).join("a.md");
            app.remap_tabs_after_move(&source, &moved, cx);
            assert_eq!(
                app.session.reading_positions[0].path,
                comparable_document_path(&moved)
            );
            let before = app.session.reading_positions.clone();
            app.active_tab_mut().document.insert(0, "draft");
            app.remember_reading();
            assert_eq!(app.session.reading_positions, before);
            assert_eq!(
                fs::read_to_string(&moved).unwrap(),
                format!("new\n{original}")
            );
        });
    }
    #[gpui::test]
    fn reading_place_relative_link_back_keeps_source(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.md");
        fs::write(&file, "one\n[go](b.md)").unwrap();
        fs::write(dir.path().join("b.md"), "two").unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, cx| {
            app.view_mode = ViewMode::Edit;
            app.replace_active_tab(MarkdownDocument::open(&file).unwrap(), cx);
            app.active_tab_mut().selected_range = 4..4;
            app.activate_document_or_external_link("b.md", cx);
            assert_eq!(app.active_tab().document.text(), "two");
            app.return_to_place(cx);
            app.restore_reading_once(ViewMode::Edit);
            assert_eq!(app.active_tab().cursor_offset(), 4);
            assert!(!app.active_tab().is_dirty());
        });
    }
    #[gpui::test]
    fn reading_place_uses_the_same_identity_as_startup_and_tabs(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.md");
        fs::create_dir(dir.path().join("child")).unwrap();
        fs::write(&file, "one\ntwo").unwrap();
        let alias = dir.path().join("child/../a.md");
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, cx| {
            app.view_mode = ViewMode::Edit;
            app.session = SessionState::default();
            app.replace_active_tab(MarkdownDocument::open(&alias).unwrap(), cx);
            app.restore_reading_once(ViewMode::Edit);
            app.active_tab_mut().selected_range = 4..4;
            app.remember_reading();
            let canonical = comparable_document_path(&file);
            assert_eq!(app.session.reading_positions[0].path, canonical);
            app.replace_active_tab(MarkdownDocument::open(&canonical).unwrap(), cx);
            app.restore_reading_once(ViewMode::Edit);
            assert_eq!(app.active_tab().cursor_offset(), 4);
            app.remember_reading();
            assert_eq!(app.session.reading_positions.len(), 1);
        });
    }

    #[test]
    fn reading_place_is_bounded_and_optional() {
        let mut s = SessionState::default();
        for i in 0..200 {
            s.remember_position(anchor(format!("{i}.md").into(), "abc", 0, 0.));
        }
        assert_eq!(s.reading_positions.len(), SessionState::MAX_POSITIONS);
        s.reading_disabled = true;
        s.reading_positions.clear();
        s.remember_position(anchor("a.md".into(), "abc", 0, 0.));
        assert!(s.reading_positions.is_empty());
    }
}
