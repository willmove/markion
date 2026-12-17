//! A single view over the current tree. Retain indices, never copies of every
//! path, and resolve selection, drag targets and Git decoration at render time.
use super::*;

pub(super) const TREE_ROW_HEIGHT: f32 = 27.;

pub(super) struct TreeProjection {
    query: String,
    source_len: usize,
    collapsed_count: usize,
    pub(super) indices: Vec<usize>,
    pub(super) files: usize,
    pub(super) width: f32,
}

impl TreeProjection {
    pub(super) fn build(tree: &FileTree, query: &str, collapsed: &HashSet<PathBuf>) -> Self {
        let needle = query.trim().to_ascii_lowercase();
        let mut indices = Vec::new();
        let mut files = 0;
        let mut width = 1_f32;
        let mut collapsed_depth = None;
        for (index, entry) in tree.entries.iter().enumerate() {
            if collapsed_depth.is_some_and(|depth| entry.depth > depth) {
                continue;
            }
            collapsed_depth = (needle.is_empty()
                && entry.kind == FileTreeEntryKind::Directory
                && collapsed.contains(&entry.path))
            .then_some(entry.depth);
            if !root_view::file_tree_entry_matches_query(entry, &tree.root, &needle) {
                continue;
            }
            indices.push(index);
            files += usize::from(entry.kind == FileTreeEntryKind::File);
            width = width.max(entry_width(entry));
        }
        Self {
            query: query.into(),
            source_len: tree.entries.len(),
            collapsed_count: collapsed.len(),
            indices,
            files,
            width: width + PANE_SCROLLBAR_RESERVED_WIDTH,
        }
    }
}

pub(super) fn entry_width(entry: &FileTreeEntry) -> f32 {
    entry.depth as f32 * 12. + 43. + root_view::estimate_file_tree_text_width(&entry.name)
}

/// GPUI's deferred row positioning and the overlay thumb share one offset.
pub(super) fn scroll_handles() -> (gpui::UniformListScrollHandle, ScrollHandle) {
    let list = gpui::UniformListScrollHandle::new();
    let base = list.0.borrow().base_handle.clone();
    (list, base)
}

impl MarkionApp {
    /// Call before any in-place tree mutation, replacement or collapse change,
    /// including changes which leave the number of entries unchanged.
    pub(super) fn invalidate_tree_projection(&mut self) {
        self.tree_projection.get_mut().take();
        self.picker.invalidate_files();
    }

    pub(super) fn visible_tree(&self) -> Option<Rc<TreeProjection>> {
        let tree = self.file_tree.as_ref()?;
        let mut slot = self.tree_projection.borrow_mut();
        if let Some(last) = slot.as_ref() {
            // Catch bulk expand/collapse (including clear) without comparing
            // every path on each keystroke. Same-size edits and replacements
            // also invalidate explicitly at their mutation boundaries.
            if last.query == self.file_tree_query
                && last.source_len == tree.entries.len()
                && last.collapsed_count == self.collapsed_tree_paths.len()
            {
                return Some(Rc::clone(last));
            }
            if last.query != self.file_tree_query {
                self.file_tree_scroll.set_offset(point(px(0.), px(0.)));
            }
        }
        let next = Rc::new(TreeProjection::build(
            tree,
            &self.file_tree_query,
            &self.collapsed_tree_paths,
        ));
        *slot = Some(Rc::clone(&next));
        Some(next)
    }
}

/// A rename replaces one row. A create inserts one row after the parent,
/// including when parent and editor fall on opposite sides of the viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TreeRow {
    Entry(usize),
    CreateAfter(usize),
}

pub(super) fn tree_row_at(row: usize, create_after: Option<usize>) -> TreeRow {
    match create_after {
        Some(parent) if row == parent + 1 => TreeRow::CreateAfter(parent),
        Some(parent) if row > parent + 1 => TreeRow::Entry(row - 1),
        _ => TreeRow::Entry(row),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext};
    use markion::FileTreeFileKind;

    fn notes(root: &Path, count: usize) -> FileTree {
        FileTree {
            root: root.into(),
            show_hidden: false,
            show_code_files: false,
            entries: (1..=count)
                .map(|number| {
                    let name = format!("note-{number:04}.md");
                    FileTreeEntry {
                        path: root.join(&name),
                        name,
                        depth: 0,
                        kind: FileTreeEntryKind::File,
                        file_kind: Some(FileTreeFileKind::Markdown),
                    }
                })
                .collect(),
        }
    }

    #[test]
    fn inline_creation_at_viewport_boundary_preserves_the_next_entry() {
        assert_eq!(tree_row_at(299, Some(299)), TreeRow::Entry(299));
        assert_eq!(tree_row_at(300, Some(299)), TreeRow::CreateAfter(299));
        assert_eq!(tree_row_at(301, Some(299)), TreeRow::Entry(300));
        assert_eq!(tree_row_at(635, Some(634)), TreeRow::CreateAfter(634));
        assert_eq!(tree_row_at(634, None), TreeRow::Entry(634));
    }

    #[gpui::test]
    fn projection_reused_across_edits_and_invalidated_for_same_size_changes(
        cx: &mut TestAppContext,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, _| {
            app.file_tree = Some(notes(dir.path(), 635));
            let view = app.visible_tree().unwrap();
            assert_eq!(view.files, 635);
            for _ in 0..100 {
                app.active_tab_mut().document.replace_range(0..0, "文");
                assert!(Rc::ptr_eq(&view, &app.visible_tree().unwrap()));
            }
            app.file_tree_query = "NOTE-0635".into();
            assert_eq!(app.visible_tree().unwrap().indices, vec![634]);
            app.invalidate_tree_projection();
            let tree = app.file_tree.as_mut().unwrap();
            tree.entries[634].path = dir.path().join("new.md");
            tree.entries[634].name = "new.md".into();
            assert_eq!(app.visible_tree().unwrap().files, 0);
            app.file_tree_query.clear();
            assert_eq!(app.visible_tree().unwrap().files, 635);
        });
    }

    #[gpui::test]
    fn keyboard_rename_reveals_an_offscreen_target(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.workspace_root = root.clone();
            app.sidebar_visible = true;
            app.sidebar_tab = SidebarTab::Files;
            app.file_tree = Some(notes(&root, 635));
            app
        });
        cx.simulate_resize(size(px(1024.), px(540.)));
        cx.run_until_parked();
        app.update(cx, |app, cx| {
            app.open_name_prompt(
                PendingNameKind::Rename,
                root.clone(),
                Some(root.join("note-0635.md")),
                "note-0635.md",
                cx,
            );
        });
        cx.run_until_parked();
        let editor = cx.debug_bounds("name-editor-text").expect("inline rename");
        let viewport = app.update(cx, |app, _| app.file_tree_scroll.bounds());
        assert!(viewport.contains(&editor.center()));
    }

    #[gpui::test]
    fn scrolling_reaches_and_opens_the_last_of_635_matching_files(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let last = root.join("note-0635.md");
        fs::write(&last, "last file").unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.preferences_path = root.join("config.toml");
            app.session_path = root.join("session.toml");
            app.workspace_root = root.clone();
            app.sidebar_visible = true;
            app.sidebar_tab = SidebarTab::Files;
            app.file_tree = Some(notes(&root, 635));
            app.file_tree_query = "note-".into();
            app
        });
        cx.simulate_resize(size(px(1024.), px(540.)));
        cx.run_until_parked();
        let selector: &'static str =
            Box::leak(format!("file-tree-row:{}", last.display()).into_boxed_str());
        assert!(cx.debug_bounds(selector).is_none());
        app.update(cx, |app, cx| {
            let max = app.file_tree_scroll.max_offset().y;
            assert!(max > px(600. * TREE_ROW_HEIGHT));
            app.file_tree_scroll.set_offset(point(px(0.), -max));
            cx.notify();
        });
        cx.run_until_parked();
        let row = cx.debug_bounds(selector).expect("last real row");
        cx.simulate_click(row.center(), Modifiers::none());
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), "last file");
        });
    }
}
