use super::*;

/// Requested only by the open details popup. Cache by the document's shared
/// preview identity, including parse preference changes at the same version.
pub(super) fn rendered_prose_count(tab: &EditorTab) -> usize {
    let blocks = tab.document.preview_blocks_shared();
    let identity = std::sync::Arc::downgrade(&blocks);
    if let Some((previous, count)) = tab.prose_count.borrow().as_ref()
        && previous.ptr_eq(&identity)
    {
        return *count;
    }
    let count = prose_units(&blocks);
    *tab.prose_count.borrow_mut() = Some((identity, count));
    count
}

fn prose_units(blocks: &[PreviewBlock]) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    blocks
        .iter()
        .map(|block| match block {
            PreviewBlock::BlockQuote { children, .. } => prose_units(children),
            PreviewBlock::CodeBlock { .. }
            | PreviewBlock::MathBlock { .. }
            | PreviewBlock::Html { .. } => 0,
            _ => block.plain_text().unicode_words().count(),
        })
        .sum()
}

#[test]
fn reading_units_skip_markup_and_nested_code() {
    let doc = MarkdownDocument::from_text(
        "**中文** [hello](https://example.org) world\n\n> ```sh\n> echo hello\n> ```",
    );
    assert_eq!(prose_units(&doc.preview_blocks_shared()), 4);
}

// Activation and repository events handle the common case. This also covers
// worktrees whose HEAD is outside the watched root.
const GIT_BRANCH_REFRESH_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct StatusBarContext {
    pub(super) characters: usize,
    pub(super) words: usize,
    pub(super) caret: Option<(usize, usize)>,
    pub(super) branch: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LocalizedStatusBarContext {
    pub(super) characters: String,
    pub(super) words: String,
    pub(super) caret: Option<String>,
    pub(super) branch: Option<String>,
}

impl StatusBarContext {
    pub(super) fn localized(&self, language: Language) -> LocalizedStatusBarContext {
        let characters = self.characters.to_string();
        let words = self.words.to_string();
        let caret = self.caret.map(|(line, column)| {
            let line = line.to_string();
            let column = column.to_string();
            tf(language, Msg::StatusContextLineColumn, &[&line, &column])
        });
        let branch = self
            .branch
            .as_deref()
            .map(|branch| tf(language, Msg::StatusContextBranch, &[branch]));

        LocalizedStatusBarContext {
            characters: tf(language, Msg::StatusContextCharacters, &[&characters]),
            words: tf(language, Msg::StatusContextWords, &[&words]),
            caret,
            branch,
        }
    }
}

pub(super) fn status_bar_context(
    tab: &EditorTab,
    view_mode: ViewMode,
    branch: Option<&str>,
) -> StatusBarContext {
    if tab.is_image() {
        return StatusBarContext {
            characters: 0,
            words: 0,
            caret: None,
            branch: branch.map(str::to_owned),
        };
    }
    // `basic_stats` (not `stats`) deliberately: the heading count in `stats`
    // costs a Markdown parse, which Edit mode must not pay per keystroke.
    let stats = tab.document.basic_stats();
    let caret = (!matches!(view_mode, ViewMode::Read))
        .then(|| tab.document.line_column_at(tab.cursor_offset()));

    StatusBarContext {
        characters: stats.chars,
        words: stats.words,
        caret,
        branch: branch.map(str::to_owned),
    }
}

/// A recovery record is not a destination. The disk warning outranks the
/// dirty bit, including when undo returned the document to its saved text.
pub(super) fn save_state_label(
    lang: Language,
    named: bool,
    dirty: bool,
    conflict: Option<DiskState>,
) -> String {
    match conflict {
        Some(DiskState::Modified) => p1_t(lang, P1Msg::RecoveryModified).into(),
        Some(DiskState::Missing) => p1_t(lang, P1Msg::RecoveryMissing).into(),
        _ if !named => {
            let draft = p1_t(lang, P1Msg::RecoveryUntitled);
            if dirty {
                format!("{draft} · {}", t(lang, Msg::TitleModified))
            } else {
                draft.to_owned()
            }
        }
        _ if dirty => t(lang, Msg::TitleModified).into(),
        _ => t(lang, Msg::StatusSavedLocally).into(),
    }
}

pub(super) fn inline_status_details(compact: bool, width: Pixels) -> bool {
    !compact && width >= px(1100.)
}

pub(super) fn window_title(title: &str, is_dirty: bool) -> String {
    let dirty_marker = if is_dirty { " *" } else { "" };
    format!("{MARKION_WINDOW_TITLE} - {title}{dirty_marker}")
}

pub(super) fn status_bar_feedback(save_state: &str, status: &str) -> String {
    if status.is_empty() || status == save_state {
        return save_state.to_owned();
    }
    format!("{save_state} | {status}")
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct GitBranchState {
    pub(super) context: Option<PathBuf>,
    pub(super) head_path: Option<PathBuf>,
    pub(super) branch: Option<String>,
    pub(super) generation: u64,
    pub(super) lookup_in_flight: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct GitBranchResolution {
    pub(super) head_path: Option<PathBuf>,
    pub(super) branch: Option<String>,
}

impl GitBranchState {
    pub(super) fn replace_context(&mut self, context: Option<PathBuf>) -> bool {
        if self.context == context {
            return false;
        }
        self.generation = self.generation.wrapping_add(1);
        self.context = context;
        self.head_path = None;
        self.branch = None;
        self.lookup_in_flight = false;
        true
    }

    pub(super) fn begin_lookup(&mut self) -> Option<(u64, PathBuf)> {
        if self.lookup_in_flight {
            return None;
        }
        let context = self.context.clone()?;
        self.generation = self.generation.wrapping_add(1);
        self.lookup_in_flight = true;
        Some((self.generation, context))
    }

    pub(super) fn accept(
        &mut self,
        generation: u64,
        context: &Path,
        resolution: GitBranchResolution,
    ) -> bool {
        if self.generation != generation || self.context.as_deref() != Some(context) {
            return false;
        }

        self.lookup_in_flight = false;
        let branch_changed = self.branch != resolution.branch;
        self.head_path = resolution.head_path;
        self.branch = resolution.branch;
        branch_changed
    }
}

pub(super) fn git_context_path(
    document_path: Option<&Path>,
    workspace_root: &Path,
    workspace_established: bool,
) -> Option<PathBuf> {
    document_path
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .or_else(|| workspace_established.then(|| workspace_root.to_path_buf()))
}

pub(super) fn resolve_git_branch(start: &Path) -> GitBranchResolution {
    for ancestor in start.ancestors() {
        let marker = ancestor.join(".git");
        let metadata = match fs::metadata(&marker) {
            Ok(metadata) => metadata,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return GitBranchResolution::default(),
        };

        let git_dir = if metadata.is_dir() {
            marker
        } else if metadata.is_file() {
            let Ok(contents) = fs::read_to_string(&marker) else {
                return GitBranchResolution::default();
            };
            let Some(raw_path) = contents
                .lines()
                .next()
                .and_then(|line| line.trim().strip_prefix("gitdir:"))
                .map(str::trim)
                .filter(|path| !path.is_empty())
            else {
                return GitBranchResolution::default();
            };
            let path = PathBuf::from(raw_path);
            if path.is_absolute() {
                path
            } else {
                ancestor.join(path)
            }
        } else {
            return GitBranchResolution::default();
        };

        let git_dir = fs::canonicalize(&git_dir).unwrap_or(git_dir);
        let head_path = git_dir.join("HEAD");
        let branch = fs::read_to_string(&head_path)
            .ok()
            .and_then(|head| symbolic_branch_from_head(&head));
        return GitBranchResolution {
            head_path: Some(head_path),
            branch,
        };
    }

    GitBranchResolution::default()
}

fn symbolic_branch_from_head(head: &str) -> Option<String> {
    head.trim()
        .strip_prefix("ref: refs/heads/")
        .map(str::trim)
        .filter(|branch| !branch.is_empty())
        .map(str::to_owned)
}

impl MarkionApp {
    /// File success messages already represented by the tab and save state
    /// should not occupy the entire feedback area. Keep failures, exports,
    /// other file targets and transient command feedback intact.
    pub(super) fn routine_document_feedback(&self, feedback: &str) -> bool {
        if [Msg::StatusReady, Msg::StatusNewDocument, Msg::StatusEditing]
            .into_iter()
            .any(|msg| feedback == self.tr(msg))
        {
            return true;
        }
        let Some(path) = self.active_tab().path() else {
            return false;
        };
        let path = path.to_string_lossy();
        feedback.contains(path.as_ref())
            && [Msg::StatusOpened, Msg::StatusSaved]
                .into_iter()
                .any(|msg| feedback == tf(self.language, msg, &[&path]))
    }

    pub(super) fn desired_window_title(&self) -> String {
        let tab = self.active_tab();
        window_title(&tab.title(), tab.is_dirty())
    }

    /// Apply the native window caption when it differs from the last value
    /// sent to the platform. Returns whether a platform update ran.
    pub(super) fn sync_window_title(&mut self, window: &mut Window) -> bool {
        let desired = self.desired_window_title();
        if self.applied_window_title.as_deref() == Some(desired.as_str()) {
            return false;
        }
        window.set_window_title(&desired);
        self.applied_window_title = Some(desired);
        true
    }

    pub(super) fn toggle_status_details(&mut self, cx: &mut Context<Self>) {
        self.status_details_open = !self.status_details_open;
        cx.notify();
    }

    pub(super) fn status_context_for_display(&self, detailed: bool) -> StatusBarContext {
        if detailed {
            self.current_status_bar_context()
        } else {
            // No prefix scan for the caret and no Git label on the collapsed row.
            status_bar_context(self.active_tab(), ViewMode::Read, None)
        }
    }

    pub(super) fn current_status_bar_context(&self) -> StatusBarContext {
        status_bar_context(
            self.active_tab(),
            self.rendered_view_mode(),
            self.git_branch_state.branch.as_deref(),
        )
    }

    fn desired_git_context(&self) -> Option<PathBuf> {
        git_context_path(
            self.active_tab().path(),
            &self.workspace_root,
            self.file_tree.is_some(),
        )
    }

    pub(super) fn sync_git_branch_context(&mut self, cx: &mut Context<Self>) {
        let changed = self
            .git_branch_state
            .replace_context(self.desired_git_context());
        if changed {
            cx.notify();
            self.start_git_branch_lookup(cx);
        }
    }

    pub(super) fn refresh_git_branch_context(&mut self, cx: &mut Context<Self>) {
        let desired = self.desired_git_context();
        if self.git_branch_state.context != desired {
            self.sync_git_branch_context(cx);
        } else {
            self.start_git_branch_lookup(cx);
        }
    }

    fn start_git_branch_lookup(&mut self, cx: &mut Context<Self>) {
        let Some((generation, requested_context)) = self.git_branch_state.begin_lookup() else {
            return;
        };
        let lookup_context = requested_context.clone();

        cx.spawn(async move |this, cx| {
            let resolution = cx
                .background_executor()
                .spawn(async move { resolve_git_branch(&lookup_context) })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app
                    .git_branch_state
                    .accept(generation, &requested_context, resolution)
                {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn arm_git_branch_poll(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(GIT_BRANCH_REFRESH_INTERVAL)
                    .await;
                if this
                    .update(cx, |app, cx| {
                        if app.git_ui.window_active {
                            app.refresh_git_branch_context(cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
}

pub(super) fn status_count_button(
    app: &MarkionApp,
    label: String,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let palette = app.palette();
    let entity = cx.entity();
    div()
        .id("status-count")
        .debug_selector(|| "status-count".into())
        .role(gpui::Role::Button)
        .aria_label(label.clone())
        .aria_expanded(app.status_details_open)
        .focusable()
        .tab_stop(true)
        .flex()
        .items_center()
        .rounded_md()
        .px_1()
        .cursor_pointer()
        .hover(move |style| style.bg(palette.active_bg))
        .focus(move |style| style.bg(palette.active_bg))
        .child(label)
        .child(if app.status_details_open {
            " ▾"
        } else {
            " ▴"
        })
        .on_click(cx.listener(|app, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            window.focus(&app.focus_handle, cx);
            app.toggle_status_details(cx);
        }))
        .on_key_down(cx.listener(|app, event: &KeyDownEvent, window, cx| {
            match event.keystroke.key.as_str() {
                "enter" | "space" => app.toggle_status_details(cx),
                "escape" => {
                    app.status_details_open = false;
                    window.focus(&app.focus_handle, cx);
                    cx.notify();
                }
                "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
                "tab" => window.focus_next(cx),
                _ => return,
            }
            cx.stop_propagation();
        }))
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, _, cx| {
            entity.update(cx, |app, cx| app.toggle_status_details(cx));
        })
        .on_mouse_down_out(cx.listener(|app, _: &MouseDownEvent, _, cx| {
            if app.status_details_open {
                app.status_details_open = false;
                cx.notify();
            }
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn active_path_feedback_is_compact_and_preserves_other_operations(
        cx: &mut gpui::TestAppContext,
    ) {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("写作.md");
        std::fs::write(&path, "# 草稿").unwrap();
        let app = cx.new(|cx| MarkionApp::new(cx));
        app.update(cx, |app, _| {
            app.tabs = vec![EditorTab::new(MarkdownDocument::open(&path).unwrap())];
            app.active_tab = 0;
            assert_eq!(
                app.active_tab().tree_path().unwrap(),
                comparable_document_path(&path)
            );
            for lang in [Language::ZhHans, Language::En, Language::De] {
                app.language = lang;
                for message in [Msg::StatusOpened, Msg::StatusSaved] {
                    let path = path.to_string_lossy();
                    let current = tf(lang, message, &[&path]);
                    assert!(app.routine_document_feedback(&current));
                    assert!(!app.routine_document_feedback(&format!("{current} !")));
                    assert!(!app.routine_document_feedback(&tf(lang, message, &["other.md"])));
                }
            }
            let target = temp.path().join("renamed.md");
            app.active_tab_mut().document.save_as(&target).unwrap();
            assert_eq!(app.active_tab().tree_path().unwrap(), target);
        });
    }

    #[test]
    fn drafts_are_not_files_and_disk_conflicts_survive_undo() {
        for lang in [
            Language::En,
            Language::ZhHans,
            Language::ZhHant,
            Language::Ja,
            Language::Ko,
            Language::Fr,
            Language::De,
            Language::Es,
        ] {
            let saved = save_state_label(lang, true, false, None);
            assert_eq!(saved, t(lang, Msg::StatusSavedLocally));
            for dirty in [false, true] {
                let draft = save_state_label(lang, false, dirty, None);
                assert!(draft.contains(p1_t(lang, P1Msg::RecoveryUntitled)));
                assert!(!draft.contains(&saved));
                for (state, expected) in [
                    (DiskState::Modified, P1Msg::RecoveryModified),
                    (DiskState::Missing, P1Msg::RecoveryMissing),
                ] {
                    let label = save_state_label(lang, true, dirty, Some(state));
                    assert_eq!(label, p1_t(lang, expected));
                    assert!(status_bar_feedback(&label, "PDF").ends_with(" | PDF"));
                }
            }
            assert_eq!(
                save_state_label(lang, true, true, None),
                t(lang, Msg::TitleModified)
            );
            assert_eq!(status_bar_feedback(&saved, ""), saved);
        }
    }

    #[gpui::test]
    fn count_disclosure_is_reversible_and_preserves_the_draft(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.compact_interface = true;
            app.view_mode = ViewMode::Edit;
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("中 A"))];
            app
        });
        cx.simulate_resize(size(px(800.), px(500.)));
        cx.run_until_parked();
        let button = cx.debug_bounds("status-count").unwrap();
        assert!(cx.debug_bounds("status-details").is_none());
        cx.simulate_click(button.center(), gpui::Modifiers::none());
        cx.run_until_parked();
        let details = cx.debug_bounds("status-details").unwrap();
        assert!(details.bottom() <= button.top());
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), "中 A");
            assert_eq!(app.status_context_for_display(false).caret, None);
            assert!(app.status_context_for_display(true).caret.is_some());
        });
        cx.simulate_click(button.center(), gpui::Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("status-details").is_none());
    }

    #[test]
    fn compact_and_narrow_rows_use_the_character_control() {
        assert!(!inline_status_details(true, px(1280.)));
        assert!(!inline_status_details(false, px(800.)));
        assert!(inline_status_details(false, px(1280.)));
    }
}
