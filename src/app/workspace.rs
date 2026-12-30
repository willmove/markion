use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpenPathIntent {
    ReplaceActive,
    OpenInNewTab,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExternalDropIntent {
    OpenDocument,
    ImportDocx,
    ImportDocument,
    ImportImage,
    Ignore,
}

pub(super) fn classify_external_drop_path(path: &Path) -> ExternalDropIntent {
    if is_openable_text_path(path) {
        ExternalDropIntent::OpenDocument
    } else if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("docx"))
    {
        ExternalDropIntent::ImportDocx
    } else if path.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("odt") || extension.eq_ignore_ascii_case("epub")
    }) {
        ExternalDropIntent::ImportDocument
    } else if image_extension_supported(path) {
        ExternalDropIntent::ImportImage
    } else {
        ExternalDropIntent::Ignore
    }
}

impl MarkionApp {
    /// The view mode the layout should render for the currently active tab:
    /// data-text documents clamp every non-source mode to `Edit` (their
    /// surface decisions must never read the stored mode directly).
    pub(super) fn rendered_view_mode(&self) -> ViewMode {
        effective_view_mode(self.view_mode, self.active_document_kind())
    }

    pub(super) fn set_view_mode(&mut self, view_mode: ViewMode, cx: &mut Context<Self>) {
        if self.active_tab().is_image()
            || self.input_marked_len > 0
            || self.active_tab().marked_range.is_some()
            || self
                .focused_search_field()
                .is_some_and(|field| field.marked_range.is_some())
        {
            return;
        }
        self.close_mode_panel();
        // Data-text documents have no Markdown derivation: Read, Visual Edit,
        // and Split Preview are not offered for them. While such a tab is
        // active, every view-mode write is a no-op — the document stays on its
        // source surface and the stored app-level mode is kept so a Markdown
        // tab resumes it when reactivated.
        if self.active_document_kind().is_source_only() {
            return;
        }
        if self.active_document_kind().is_diagram() && matches!(view_mode, ViewMode::VisualEdit) {
            return;
        }
        self.prepare_mode_change(view_mode);
        assign_view_mode(&mut self.view_mode, view_mode);
        self.preview_context_menu = None;
        self.editor_context_menu = None;
        self.active_tab_mut().structured_selection = None;
        if let Some(dormant) = self.active_tab_mut().dormant_visual_state.as_mut() {
            dormant.selection = None;
        }
        self.active_tab_mut().cell_drag_anchor = None;
        if let Some(tab) = self.active_tab_mut().document_tab_mut() {
            tab.sync_scroll_state.reset();
        }
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.dismiss_visual_block_menu();
        self.active_tab_mut().clear_visual_caret_affinity();
        self.active_tab_mut().clear_visual_navigation_intent();
        self.active_tab_mut().finish_undo_capture();
        self.active_tab_mut().marked_range = None;
        if matches!(view_mode, ViewMode::VisualEdit) {
            let tab = self.active_tab_mut();
            tab.visual_cursor_reveal_pending = true;
            tab.visual_caret_bounds = None;
        }
        self.center_cursor_if_typewriter();
        if self.search_visible {
            self.replace_visible = self.search_form == SearchPanelForm::Replace
                && !matches!(view_mode, ViewMode::Read);
            if matches!(view_mode, ViewMode::Read)
                && self.search_focus == Some(SearchField::Replace)
            {
                self.search_focus = Some(SearchField::Find);
                self.search_control_focus = Some(SearchOverlayControl::FindField);
            }
            self.search_generation = None;
            self.refresh_search_matches();
            if let Some(index) = self.current_search_index {
                self.select_search_match(index, cx);
            }
        }
        self.status = self.view_mode_status().into();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn view_mode_status(&self) -> &'static str {
        t(self.language, view_mode_status_message(self.view_mode))
    }

    pub(super) fn toggle_view_mode(
        &mut self,
        _: &ToggleViewMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = if self.active_document_kind().is_diagram() {
            match self.rendered_view_mode() {
                ViewMode::Edit => ViewMode::Split,
                ViewMode::Split | ViewMode::VisualEdit => ViewMode::Read,
                ViewMode::Read => ViewMode::Edit,
            }
        } else {
            self.view_mode.next()
        };
        self.set_view_mode(next, cx);
    }

    pub(super) fn toggle_source_split_mode(
        &mut self,
        _: &ToggleSourceSplitMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = if matches!(self.rendered_view_mode(), ViewMode::Edit) {
            ViewMode::Split
        } else {
            ViewMode::Edit
        };
        self.set_view_mode(target, cx);
    }

    pub(super) fn set_visual_edit_mode(
        &mut self,
        _: &SetVisualEditMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_view_mode(ViewMode::VisualEdit, cx);
    }

    pub(super) fn set_read_mode(
        &mut self,
        _: &SetReadMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_view_mode(ViewMode::Read, cx);
    }

    pub(super) fn toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.exit_immersion(window, cx);
        let visible = !self.sidebar_open_for_toggle(SidebarPane::Left, window)
            && !self.sidebar_open_for_toggle(SidebarPane::RightOutline, window);
        self.sidebar_visible = visible;
        if self.outline_position == OutlinePosition::Right {
            self.outline_visible = visible;
        }
        if visible {
            self.reveal_sidebar_if_collapsed(SidebarPane::Left, window);
        } else {
            self.sidebar_overlay = None;
        }
        // No lazy scan here: on the welcome document the Files tab shows an
        // empty-state placeholder by design (the tree has no chosen root until
        // a real file is opened). See `update_workspace_root_from_document`.
        self.status = t(
            self.language,
            if self.sidebar_visible {
                Msg::StatusSidebarShown
            } else {
                Msg::StatusSidebarHidden
            },
        )
        .into();
        self.sidebar_visibility_override = Some(self.sidebar_visible);
        self.persist_preferences();
        self.active_menu = None;
        cx.notify();
    }

    /// Switch the sidebar to a tab and persist the choice. The file tree is
    /// not lazily scanned here: on the welcome document the Files tab shows an
    /// empty-state placeholder by design.
    pub(super) fn set_sidebar_tab(&mut self, tab: SidebarTab, cx: &mut Context<Self>) {
        if self.sidebar_tab == tab {
            return;
        }
        self.sidebar_tab = tab;
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn select_preferences_sidebar_tab(
        &mut self,
        tab: SidebarTab,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let changed = match tab {
            SidebarTab::Files => !self.files_panel_visible(),
            SidebarTab::Outline => !self.outline_panel_visible(),
        } || self.sidebar_tab != tab;
        if self.outline_position == OutlinePosition::Right && tab == SidebarTab::Outline {
            self.outline_visible = true;
            self.reveal_sidebar_if_collapsed(SidebarPane::RightOutline, window);
        } else {
            self.sidebar_visible = true;
            self.reveal_sidebar_if_collapsed(SidebarPane::Left, window);
        }
        self.sidebar_tab = tab;
        if tab == SidebarTab::Files && self.file_tree.is_none() {
            self.refresh_file_tree(cx);
        }
        self.status = t(
            self.language,
            match tab {
                SidebarTab::Files => Msg::StatusFileTreeShown,
                SidebarTab::Outline => Msg::StatusOutlineShown,
            },
        )
        .into();
        if changed {
            if tab == SidebarTab::Files || self.outline_position == OutlinePosition::Left {
                self.sidebar_visibility_override = Some(self.sidebar_visible);
            }
            self.persist_preferences();
        }
        cx.notify();
    }

    /// Drag handler for the editor/preview divider. The event bounds are the
    /// main content row, so the cursor's x offset within them maps directly to
    /// the editor's share of the width.
    pub(super) fn on_editor_split_drag(
        &mut self,
        event: &DragMoveEvent<DraggedEditorSplitHandle>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bounds = event.bounds;
        let left = f32::from(bounds.left());
        let width = f32::from(bounds.right() - bounds.left());
        if width <= 0. {
            return;
        }
        let cursor_x = f32::from(event.event.position.x);
        let ratio =
            ((cursor_x - left) / width).clamp(EDITOR_SPLIT_RATIO_MIN, EDITOR_SPLIT_RATIO_MAX);
        if (ratio - self.editor_split_ratio).abs() > f32::EPSILON {
            self.editor_split_ratio = ratio;
            self.schedule_persist_layout(cx);
            cx.notify();
        }
    }

    pub(super) fn on_editor_split_drop(
        &mut self,
        _: &DraggedEditorSplitHandle,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The ratio is updated continuously during drag; drop just finalizes.
        cx.notify();
    }

    pub(super) fn files_panel_visible(&self) -> bool {
        self.sidebar_visible
            && (self.outline_position == OutlinePosition::Right
                || self.sidebar_tab == SidebarTab::Files)
    }

    pub(super) fn outline_panel_visible(&self) -> bool {
        if self.outline_position == OutlinePosition::Right {
            self.outline_visible
        } else {
            self.sidebar_visible && self.sidebar_tab == SidebarTab::Outline
        }
    }

    pub(super) fn sidebars_visible(&self) -> bool {
        self.sidebar_visible
            || (self.outline_position == OutlinePosition::Right && self.outline_visible)
    }

    fn sidebar_open_for_toggle(&self, pane: SidebarPane, window: &Window) -> bool {
        // Preferences controls show the user's saved visibility choices.
        if self.preferences_panel_open {
            self.sidebar_requested(pane)
        } else {
            self.sidebar_is_open(pane, window)
        }
    }

    pub(super) fn set_outline_position(
        &mut self,
        position: OutlinePosition,
        cx: &mut Context<Self>,
    ) {
        if self.outline_position == position {
            return;
        }
        if position == OutlinePosition::Right {
            self.outline_visible = self.sidebar_visible;
        } else if !self.sidebar_visible && self.outline_visible {
            self.sidebar_visible = true;
            self.sidebar_visibility_override = Some(true);
            self.sidebar_tab = SidebarTab::Outline;
        }
        self.outline_position = position;
        self.persist_preferences();
        cx.notify();
    }

    /// Measure from the sidebar's outer edge, using workspace-local bounds
    /// so the resize direction follows the side on which it is rendered.
    pub(super) fn on_sidebar_resize_drag(
        &mut self,
        event: &DragMoveEvent<SidebarPane>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pointer_x = event.event.position.x;
        let right_outline = matches!(event.drag(cx), SidebarPane::RightOutline);
        let width = if right_outline {
            event.bounds.right() - pointer_x
        } else {
            pointer_x - event.bounds.left()
        };
        let new_width = f32::from(width).clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
        let current_width = if right_outline {
            &mut self.outline_width
        } else {
            &mut self.sidebar_width
        };
        if (new_width - *current_width).abs() > f32::EPSILON {
            *current_width = new_width;
            self.schedule_persist_layout(cx);
            cx.notify();
        }
    }

    pub(super) fn toggle_outline(
        &mut self,
        _: &ToggleOutline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.exit_immersion(window, cx);
        if self.outline_position == OutlinePosition::Right {
            self.outline_visible = !self.sidebar_open_for_toggle(SidebarPane::RightOutline, window);
            if self.outline_visible {
                self.reveal_sidebar_if_collapsed(SidebarPane::RightOutline, window);
            }
            self.status = t(
                self.language,
                if self.outline_visible {
                    Msg::StatusOutlineShown
                } else {
                    Msg::StatusOutlineHidden
                },
            )
            .into();
            self.persist_preferences();
            self.active_menu = None;
            cx.notify();
            return;
        }
        // Smart toggle: if the sidebar is already showing the Outline tab,
        // hide the sidebar; otherwise reveal it and switch to Outline.
        if self.sidebar_open_for_toggle(SidebarPane::Left, window)
            && self.sidebar_tab == SidebarTab::Outline
        {
            self.sidebar_visible = false;
            self.status = t(self.language, Msg::StatusSidebarHidden).into();
        } else {
            self.sidebar_visible = true;
            self.reveal_sidebar_if_collapsed(SidebarPane::Left, window);
            self.set_sidebar_tab(SidebarTab::Outline, cx);
            self.status = t(self.language, Msg::StatusOutlineShown).into();
        }
        self.sidebar_visibility_override = Some(self.sidebar_visible);
        self.persist_preferences();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn toggle_file_tree(
        &mut self,
        _: &ToggleFileTree,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.exit_immersion(window, cx);
        if self.outline_position == OutlinePosition::Right {
            self.sidebar_visible = !self.sidebar_open_for_toggle(SidebarPane::Left, window);
            if self.sidebar_visible {
                self.reveal_sidebar_if_collapsed(SidebarPane::Left, window);
                if self.file_tree.is_none() {
                    self.refresh_file_tree(cx);
                }
            }
            self.status = t(
                self.language,
                if self.sidebar_visible {
                    Msg::StatusFileTreeShown
                } else {
                    Msg::StatusFileTreeHidden
                },
            )
            .into();
            self.sidebar_visibility_override = Some(self.sidebar_visible);
            self.persist_preferences();
            self.active_menu = None;
            cx.notify();
            return;
        }
        // Smart toggle: if the sidebar is already showing the Files tab, hide
        // the sidebar; otherwise reveal it and switch to Files.
        if self.sidebar_open_for_toggle(SidebarPane::Left, window)
            && self.sidebar_tab == SidebarTab::Files
        {
            self.sidebar_visible = false;
            self.status = t(self.language, Msg::StatusSidebarHidden).into();
        } else {
            self.sidebar_visible = true;
            self.reveal_sidebar_if_collapsed(SidebarPane::Left, window);
            self.set_sidebar_tab(SidebarTab::Files, cx);
            if self.file_tree.is_none() {
                self.refresh_file_tree(cx);
            }
            self.status = t(self.language, Msg::StatusFileTreeShown).into();
        }
        self.sidebar_visibility_override = Some(self.sidebar_visible);
        self.persist_preferences();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn focus_file_tree_search(
        &mut self,
        _: &FocusFileTreeSearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.exit_immersion(window, cx);
        // The filter box only exists on the Files tab, so make sure the sidebar
        // is visible and showing Files before focusing it.
        self.sidebar_visible = true;
        self.reveal_sidebar_if_collapsed(SidebarPane::Left, window);
        self.set_sidebar_tab(SidebarTab::Files, cx);
        self.file_tree_query_focused = true;
        self.search_focus = None;
        self.search_control_focus = None;
        self.pending_name_input = None;
        self.input_marked_len = 0;
        self.status = t(self.language, Msg::StatusFilteringFiles).into();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn clear_file_tree_search(
        &mut self,
        _: &ClearFileTreeSearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.immersion.is_some() {
            if self.input_marked_len > 0
                || self
                    .active_tab()
                    .document_tab()
                    .is_some_and(|tab| tab.marked_range.is_some())
                || self
                    .focused_search_field()
                    .is_some_and(|field| field.marked_range.is_some())
            {
                return;
            }
            if self.token_editor.is_some() {
                self.cancel_token_editor(cx);
                return;
            }
            if self.link_editor.is_some() {
                self.cancel_link_editor(cx);
                return;
            }
            if self.editor_context_menu.take().is_some()
                || self.preview_context_menu.take().is_some()
            {
                cx.notify();
                return;
            }
        }
        if self.diagram_zoom.is_some() {
            self.close_diagram_zoom(window, cx);
            return;
        }
        if self.mode_panel {
            self.close_mode_panel();
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        if self.dismiss_application_menu() {
            cx.notify();
            return;
        }
        if self.examples_gallery.is_some() {
            self.close_examples_gallery(window, cx);
            return;
        }
        if self.git_ui.settings.is_some()
            || self.git_ui.onboarding.is_some()
            || self.git_ui.inspection.is_some()
        {
            self.git_ui.settings = None;
            if let Some(setup) = &self.git_ui.onboarding
                && let Some(cancellation) = &setup.cancellation
            {
                cancellation.cancel();
            }
            if self
                .git_ui
                .onboarding
                .as_ref()
                .is_none_or(|setup| !setup.busy)
            {
                self.git_ui.onboarding = None;
            }
            self.git_ui.inspection = None;
            self.git_ui.inspection_pending = None;
            self.search_focus = None;
            self.git_ui.inspection_generation = self.git_ui.inspection_generation.wrapping_add(1);
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        if self.search_focus == Some(SearchField::GitCommit) {
            self.search_focus = None;
            self.input_marked_len = 0;
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        if self.git_ui.center_open {
            self.close_git_center();
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        if self
            .link_editor
            .as_ref()
            .is_some_and(|editor| editor.kind == LinkEditorKind::ImageProperties)
        {
            self.cancel_link_editor(cx);
            return;
        }
        if self.slash_commands.is_some() {
            self.dismissed_slash_query = self.slash_commands.take().map(|state| state.query);
            cx.notify();
            return;
        }
        if self.emoji_completer.is_some() {
            self.dismissed_emoji_query = self.emoji_completer.take().map(|state| state.query);
            cx.notify();
            return;
        }
        if self.markdown_reference_open {
            self.close_markdown_reference(cx);
            return;
        }
        if self.pending_block_grip.take().is_some() {
            return;
        }
        if self.block_menu.is_some() || self.visual_table_menu.is_some() {
            if self.back_visual_context_submenu(cx) {
                return;
            }
            self.close_visual_block_menu(cx);
            return;
        }
        if self.tab_context_menu.is_some() {
            self.tab_context_menu = None;
            self.active_menu = None;
            cx.notify();
            return;
        }
        if self.preferences_panel_open {
            if self.font_picker.take().is_some()
                || self.dismiss_preference_search(window, cx)
                || self.writing_draft.take().is_some()
            {
                cx.notify();
                return;
            }
            self.close_preferences_panel(window, cx);
            return;
        }
        // Escape first cancels any open name prompt (create/rename); only if
        // none is open does it fall back to clearing the file-tree filter.
        if self.pending_name_input.is_some() {
            self.pending_name_input = None;
            self.input_marked_len = 0;
            self.active_menu = None;
            self.file_tree_context_menu = None;
            self.status = t(self.language, Msg::StatusCanceled).into();
            cx.notify();
            return;
        }
        if self.search_visible {
            self.close_search_overlay(cx);
            return;
        }
        if self.sidebar_overlay.take().is_some() {
            cx.notify();
            return;
        }
        if self.status_details_open {
            self.toggle_status_details(cx);
            return;
        }
        if self.immersion.is_some() {
            self.exit_immersion(window, cx);
            return;
        }
        if self.escape_source_selection(cx) {
            return;
        }
        self.file_tree_query.clear();
        self.file_tree_query_focused = false;
        self.pending_name_input = None;
        self.input_marked_len = 0;
        self.status = self.file_tree_summary().into();
        self.active_menu = None;
        self.file_tree_context_menu = None;
        cx.notify();
    }

    pub(super) fn refresh_file_tree_action(
        &mut self,
        _: &RefreshFileTree,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_file_tree(cx);
        self.status = t(self.language, Msg::StatusFileTreeRefreshed).into();
        self.active_menu = None;
        self.pending_name_input = None;
        self.file_tree_context_menu = None;
        cx.notify();
    }

    pub(super) fn open_file_in_new_tab_from_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if let Err(error) = self.open_supported_path(path, OpenPathIntent::OpenInNewTab, cx) {
            self.status = self.trf(Msg::StatusOpenFailed, &[&error]);
            cx.notify();
        }
    }

    /// Tab target for a non-explicit open (File → Open, file-tree click,
    /// drag-drop, Open Recent), resolved from the persisted
    /// open-in-current-tab preference. While the preference is on, only a
    /// safe-to-replace active tab (image or a clean, non-dirty document) is
    /// replaced in place; a dirty editable tab — named or untitled — diverts
    /// the open to a new tab so gestures never prompt and never discard
    /// unsaved work.
    pub(super) fn default_open_intent(&self) -> OpenPathIntent {
        if !self.open_in_current_tab || !self.active_tab().is_safe_to_replace() {
            OpenPathIntent::OpenInNewTab
        } else {
            OpenPathIntent::ReplaceActive
        }
    }

    pub(super) fn open_supported_path(
        &mut self,
        path: PathBuf,
        intent: OpenPathIntent,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let opening_started = Instant::now();
        let display_path = path.display().to_string();
        if self.focus_existing_tab_for_path(&path, cx) {
            self.record_recent_path(&path);
            self.active_menu = None;
            self.status = self.trf(Msg::StatusOpened, &[&display_path]);
            cx.notify();
            return Ok(());
        }

        if image_extension_supported(&path) {
            match intent {
                OpenPathIntent::ReplaceActive => {
                    self.replace_active_tab_with_image(path.clone(), cx)
                }
                OpenPathIntent::OpenInNewTab => self.open_image_in_new_tab(path.clone(), cx),
            }
        } else if is_openable_text_path(&path) {
            let document = MarkdownDocument::open(&path).map_err(|error| error.to_string())?;
            match intent {
                OpenPathIntent::ReplaceActive => self.replace_active_tab(document, cx),
                OpenPathIntent::OpenInNewTab => self.open_in_new_tab(document, cx),
            }
        } else {
            return Err(self
                .trf(Msg::StatusUnsupportedFile, &[&display_path])
                .to_string());
        }

        self.update_workspace_root_from_document(cx);
        if self.active_tab().is_document() {
            self.begin_visual_open_profile(opening_started);
        }
        self.record_recent_path(&path);
        self.active_menu = None;
        self.status = self.trf(Msg::StatusOpened, &[&display_path]);
        cx.notify();
        Ok(())
    }

    /// Handle files dragged in from the OS file manager and dropped onto the
    /// editor or preview pane. GPUI publishes the dragged paths as an
    /// [`ExternalPaths`] drag value (its platform layer turns an OS file drag
    /// into an internal drag on `Entered`, then fires `on_drop::<ExternalPaths>`
    /// on `Submit`); this handler is registered on both pane `div`s.
    ///
    /// The first dropped text document (Markdown, curated plain text, or
    /// data/config text) follows the default open-target preference (replacing
    /// a safe-to-replace active tab when the open-in-current-tab preference is
    /// on); every subsequent one opens in its own new tab, so a multi-file drop
    /// cannot strand earlier files by thrashing replace. Supported images are
    /// staged through the image-import flow. Word files go through the native
    /// import report in drop order. Other files and directories are skipped.
    ///
    /// A multi-file drop arrives as a single event with all paths bundled in
    /// one `ExternalPaths`, so this loops rather than taking the first path.
    pub(super) fn handle_external_drop(
        &mut self,
        dragged: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.handle_external_drop_paths(dragged.paths(), window, cx);
    }

    pub(super) fn handle_external_drop_paths(
        &mut self,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut images = Vec::new();
        let mut documents = Vec::new();
        let mut word_documents = Vec::new();
        let mut import_documents = Vec::new();
        for path in paths {
            if !path.is_file() {
                continue;
            }
            match classify_external_drop_path(path) {
                ExternalDropIntent::OpenDocument => documents.push(path.clone()),
                ExternalDropIntent::ImportDocx => word_documents.push(path.clone()),
                ExternalDropIntent::ImportDocument => import_documents.push(path.clone()),
                ExternalDropIntent::ImportImage => {
                    images.push(PendingImageInput {
                        label: path
                            .file_stem()
                            .and_then(|stem| stem.to_str())
                            .unwrap_or("image")
                            .to_string(),
                        title: None,
                        input: markion::ImageInput::Local(path.clone()),
                        source_kind: PendingImageSourceKind::Local,
                    });
                }
                ExternalDropIntent::Ignore => {}
            }
        }
        self.open_dropped_documents(&documents, cx);
        if !images.is_empty() {
            self.request_image_import(images, window, cx);
        }
        if !word_documents.is_empty() {
            self.import_dropped_docx(word_documents, window, cx);
        }
        if !import_documents.is_empty() {
            self.import_dropped_documents(import_documents, cx);
        }
    }

    /// Open a batch of dropped Markdown paths in order: the first follows the
    /// default open-target rule and every subsequent one appends a new tab,
    /// so a multi-file drop cannot strand earlier files by thrashing replace.
    pub(super) fn open_dropped_documents(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let mut opened_any = false;
        for path in paths {
            let intent = if opened_any {
                OpenPathIntent::OpenInNewTab
            } else {
                self.default_open_intent()
            };
            opened_any = true;
            if let Err(error) = self.open_supported_path(path.clone(), intent, cx) {
                self.status = self.trf(Msg::StatusOpenFailed, &[&error]);
                cx.notify();
            }
        }
    }

    pub(super) fn show_file_tree_context_menu(
        &mut self,
        target: FileTreeContextTarget,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        self.dismiss_visual_block_menu();
        self.file_tree_query_focused = false;
        self.pending_name_input = None;
        self.input_marked_len = 0;
        self.tab_context_menu = None;
        self.close_workspace_switcher();
        match &target {
            FileTreeContextTarget::Workspace => self.selected_tree_path = None,
            FileTreeContextTarget::Directory(path) | FileTreeContextTarget::File(path) => {
                self.selected_tree_path = Some(path.clone());
            }
        }
        self.file_tree_context_menu = Some(FileTreeContextMenu {
            workspace: self.workspace_root.clone(),
            target,
            position,
        });
        cx.notify();
    }

    /// Open the inline name editor for a create/rename file-tree action. The
    /// editor captures keystrokes into its buffer via the redirected-text-input
    /// path; Enter commits (`confirm_pending_name`), Escape cancels, and a
    /// click outside the field commits through the same pipeline (Explorer
    /// semantics). The initial selection pre-selects the base name for a
    /// rename (extension preserved) or the whole prefilled name otherwise.
    pub(super) fn open_name_prompt(
        &mut self,
        kind: PendingNameKind,
        parent: PathBuf,
        target: Option<PathBuf>,
        prefill: &str,
        cx: &mut Context<Self>,
    ) {
        // Close any other transient focus so the editor owns input routing.
        self.active_menu = None;
        self.dismiss_visual_block_menu();
        self.file_tree_context_menu = None;
        self.tab_context_menu = None;
        self.file_tree_query_focused = false;
        self.search_focus = None;
        self.search_control_focus = None;
        self.input_marked_len = 0;
        self.name_editor_click_away = false;
        self.pending_name_input = Some(PendingNameInput::new(kind, parent, target, prefill));
        // Keyboard commands can target a selected row that has scrolled away.
        // Request visibility once, after the inserted row is part of the list.
        if let Some(projection) = self.visible_tree()
            && let Some(index) = tree_editor_target(self, &projection)
        {
            let row = index + usize::from(kind != PendingNameKind::Rename);
            self.file_tree_list
                .scroll_to_item(row, gpui::ScrollStrategy::Nearest);
        }
        self.status = t(self.language, Msg::StatusNamingEntry).into();
        cx.notify();
    }

    pub(super) fn handle_file_tree_context_action(
        &mut self,
        action: FileTreeContextAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.file_tree_context_menu.take() else {
            return;
        };
        let target = menu.target;
        if self.workspace_root != menu.workspace
            || !match &target {
                FileTreeContextTarget::File(p) => p.is_file(),
                FileTreeContextTarget::Directory(p) => p.is_dir(),
                FileTreeContextTarget::Workspace => true,
            }
        {
            self.status = t(self.language, Msg::StatusCanceled).into();
            cx.notify();
            return;
        }
        match action {
            FileTreeContextAction::Open => {
                if let FileTreeContextTarget::File(path) = target {
                    self.open_tree_file(path, window, cx);
                }
            }
            FileTreeContextAction::OpenInNewTab => {
                if let FileTreeContextTarget::File(path) = target {
                    self.open_file_in_new_tab_from_path(path, cx);
                }
            }
            FileTreeContextAction::VersionHistory => {
                if let FileTreeContextTarget::File(path) = target {
                    self.open_file_version_history(path, cx);
                }
            }
            FileTreeContextAction::CreateFile => {
                let parent = match target {
                    FileTreeContextTarget::Directory(path) => path,
                    FileTreeContextTarget::File(path) => path
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| self.workspace_root.clone()),
                    FileTreeContextTarget::Workspace => self.workspace_root.clone(),
                };
                self.selected_tree_path = Some(parent.clone());
                self.open_name_prompt(PendingNameKind::CreateFile, parent, None, "untitled.md", cx);
            }
            FileTreeContextAction::CreateFolder => {
                let parent = match target {
                    FileTreeContextTarget::Directory(path) => path,
                    FileTreeContextTarget::File(path) => path
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| self.workspace_root.clone()),
                    FileTreeContextTarget::Workspace => self.workspace_root.clone(),
                };
                self.selected_tree_path = Some(parent.clone());
                self.open_name_prompt(
                    PendingNameKind::CreateFolder,
                    parent,
                    None,
                    "New Folder",
                    cx,
                );
            }
            FileTreeContextAction::Duplicate => {
                let path = match target {
                    FileTreeContextTarget::Directory(path) | FileTreeContextTarget::File(path) => {
                        path
                    }
                    FileTreeContextTarget::Workspace => return,
                };
                let marker = t(self.language, Msg::FileTreeDuplicateMarker).to_string();
                cx.spawn(async move |this, cx| {
                    let copied = cx
                        .background_executor()
                        .spawn(async move { FileTree::duplicate_entry(&path, &marker) })
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        match copied {
                            Ok(new_path) => {
                                let display = new_path.display().to_string();
                                app.selected_tree_path = Some(new_path);
                                app.refresh_file_tree(cx);
                                app.status = app.trf(Msg::StatusFileTreeDuplicated, &[&display]);
                            }
                            Err(error) => {
                                app.status = app
                                    .trf(Msg::StatusFileTreeDuplicateFailed, &[&error.to_string()]);
                            }
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            FileTreeContextAction::Rename => {
                let Some(path) = (match target {
                    FileTreeContextTarget::Directory(path) | FileTreeContextTarget::File(path) => {
                        Some(path)
                    }
                    FileTreeContextTarget::Workspace => None,
                }) else {
                    return;
                };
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
            FileTreeContextAction::Delete => {
                self.selected_tree_path = match target {
                    FileTreeContextTarget::Directory(path) | FileTreeContextTarget::File(path) => {
                        Some(path)
                    }
                    FileTreeContextTarget::Workspace => None,
                };
                self.delete_tree_entry(&DeleteTreeEntry, window, cx);
            }
            FileTreeContextAction::ShowInFileManager => {
                let path = target.path(&self.workspace_root);
                match reveal_in_system_file_manager(
                    &path,
                    target.kind() == FileTreeContextTargetKind::File,
                ) {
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
            FileTreeContextAction::CopyPath => {
                let path = target.path(&self.workspace_root);
                if matches!(target, FileTreeContextTarget::Workspace) {
                    return;
                }
                self.copy_tree_entry_path(&path, false, cx);
            }
            FileTreeContextAction::CopyRelativePath => {
                let path = target.path(&self.workspace_root);
                if matches!(target, FileTreeContextTarget::Workspace) {
                    return;
                }
                self.copy_tree_entry_path(&path, true, cx);
            }
            FileTreeContextAction::Refresh => {
                self.refresh_file_tree_action(&RefreshFileTree, window, cx);
            }
            FileTreeContextAction::FilterFiles => {
                self.sidebar_visible = true;
                self.set_sidebar_tab(SidebarTab::Files, cx);
                self.file_tree_query_focused = true;
                self.search_focus = None;
                self.search_control_focus = None;
                self.input_marked_len = 0;
                self.status = t(self.language, Msg::StatusFilteringFiles).into();
                cx.notify();
            }
        }
    }

    pub(super) fn selected_tree_parent(&self) -> PathBuf {
        self.selected_tree_path
            .as_ref()
            .map(|path| {
                if path.is_dir() {
                    path.clone()
                } else {
                    path.parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| self.workspace_root.clone())
                }
            })
            .unwrap_or_else(|| self.workspace_root.clone())
    }

    pub(super) fn create_tree_file(
        &mut self,
        _: &CreateTreeFile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Open the inline name prompt against the selected entry's parent (or
        // the workspace root). The actual file is created on Enter via
        // `confirm_pending_name`.
        let parent = self.selected_tree_parent();
        self.selected_tree_path = Some(parent.clone());
        self.open_name_prompt(PendingNameKind::CreateFile, parent, None, "untitled.md", cx);
    }

    pub(super) fn create_tree_folder(
        &mut self,
        _: &CreateTreeFolder,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let parent = self.selected_tree_parent();
        self.selected_tree_path = Some(parent.clone());
        self.open_name_prompt(
            PendingNameKind::CreateFolder,
            parent,
            None,
            "New Folder",
            cx,
        );
    }

    pub(super) fn rename_tree_entry(
        &mut self,
        _: &RenameTreeEntry,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.selected_tree_path.clone() else {
            self.status = t(self.language, Msg::StatusSelectTreeEntryFirst).into();
            cx.notify();
            return;
        };
        let parent = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.workspace_root.clone());
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string();
        self.open_name_prompt(PendingNameKind::Rename, parent, Some(path), &file_name, cx);
    }

    /// Commit the inline name prompt: create/rename the entry using the typed
    /// buffer. An empty buffer is rejected without touching the filesystem.
    pub(super) fn confirm_pending_name(
        &mut self,
        _: &ConfirmPendingName,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pending) = self.pending_name_input.take() else {
            return;
        };
        self.input_marked_len = 0;
        self.active_menu = None;
        self.file_tree_context_menu = None;

        let name = pending.buffer.trim();
        if name.is_empty() {
            self.status = t(self.language, Msg::StatusNameRequired).into();
            // Restore the prompt so the user can try again.
            self.pending_name_input = Some(pending);
            cx.notify();
            return;
        }

        let mut _admissions = Vec::new();
        let admission_paths = match pending.kind {
            PendingNameKind::CreateFile | PendingNameKind::CreateFolder => {
                vec![pending.parent.join(name)]
            }
            PendingNameKind::Rename => pending
                .target
                .iter()
                .cloned()
                .chain(std::iter::once(pending.parent.join(name)))
                .collect(),
        };
        for path in admission_paths {
            match self.git_operations.try_write(&path) {
                Ok(admission) => _admissions.push(admission),
                Err(error) => {
                    self.status = self.git_admission_message(&path, &error);
                    cx.notify();
                    return;
                }
            }
        }

        self.invalidate_tree_projection();
        match pending.kind {
            PendingNameKind::CreateFile => {
                let result = self
                    .file_tree
                    .get_or_insert_with(|| {
                        FileTree::scan_with_filters(
                            &self.workspace_root,
                            self.show_hidden_files,
                            self.show_code_files,
                        )
                        .unwrap_or(FileTree {
                            root: self.workspace_root.clone(),
                            entries: Vec::new(),
                            show_hidden: self.show_hidden_files,
                            show_code_files: self.show_code_files,
                        })
                    })
                    .create_unique_file(&pending.parent, name);
                match result {
                    Ok(path) => {
                        self.selected_tree_path = Some(path.clone());
                        self.status = self.trf(Msg::StatusCreated, &[&path.display().to_string()]);
                    }
                    Err(err) => {
                        self.status = self.trf(Msg::StatusCreateFileFailed, &[&err.to_string()]);
                    }
                }
            }
            PendingNameKind::CreateFolder => {
                let result = self
                    .file_tree
                    .get_or_insert_with(|| {
                        FileTree::scan_with_filters(
                            &self.workspace_root,
                            self.show_hidden_files,
                            self.show_code_files,
                        )
                        .unwrap_or(FileTree {
                            root: self.workspace_root.clone(),
                            entries: Vec::new(),
                            show_hidden: self.show_hidden_files,
                            show_code_files: self.show_code_files,
                        })
                    })
                    .create_unique_directory(&pending.parent, name);
                match result {
                    Ok(path) => {
                        self.selected_tree_path = Some(path.clone());
                        self.status = self.trf(Msg::StatusCreated, &[&path.display().to_string()]);
                    }
                    Err(err) => {
                        self.status = self.trf(Msg::StatusCreateFolderFailed, &[&err.to_string()]);
                    }
                }
            }
            PendingNameKind::Rename => {
                let Some(target) = pending.target.clone() else {
                    self.status = t(self.language, Msg::StatusRenameFailed).into();
                    cx.notify();
                    return;
                };
                // Refuse renaming any open dirty document; activating it makes
                // the save-first status target the affected tab.
                let needs_save = self.tabs.iter().position(|tab| {
                    tab.is_dirty()
                        && tab.path().is_some_and(|path| {
                            remap_path_after_move(path, &target, &target).is_some()
                        })
                });
                if let Some(index) = needs_save {
                    self.switch_active_tab(index, cx);
                    self.status = t(self.language, Msg::StatusSaveBeforeRename).into();
                    cx.notify();
                    return;
                }
                let result = self
                    .file_tree
                    .as_mut()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file tree unavailable"))
                    .and_then(|tree| tree.rename_unique(&target, name));
                match result {
                    Ok(new_path) => {
                        self.remap_tabs_after_path_change(&target, &new_path, cx);
                        self.selected_tree_path = Some(new_path.clone());
                        self.status =
                            self.trf(Msg::StatusRenamedTo, &[&new_path.display().to_string()]);
                    }
                    Err(err) => {
                        self.status = self.trf(Msg::StatusRenameFailed, &[&err.to_string()]);
                    }
                }
            }
        }
        cx.notify();
    }

    pub(super) fn delete_tree_entry(
        &mut self,
        _: &DeleteTreeEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.selected_tree_path.clone() else {
            self.status = t(self.language, Msg::StatusSelectTreeEntryFirst).into();
            cx.notify();
            return;
        };

        let detail = tf(
            self.language,
            Msg::DialogDeleteDetail,
            &[&path.display().to_string()],
        );
        let answer = window.prompt(
            PromptLevel::Warning,
            self.tr(Msg::DialogDeleteTitle),
            Some(&detail),
            &[
                PromptButton::ok(self.tr(Msg::DialogButtonDelete)),
                PromptButton::cancel(self.tr(Msg::DialogButtonCancel)),
            ],
            cx,
        );
        // A non-empty folder is removed recursively, which is destructive and
        // not undoable, so prepare a second confirmation that specifically
        // calls out that the folder *and all of its contents* will be removed.
        // It must not be created until the first prompt has been accepted:
        // GPUI custom prompts are not re-entrant and a second immediate call
        // replaces the first prompt before the user can answer it.
        let recursive_prompt = if path.is_dir() && dir_is_non_empty(&path) {
            let detail = tf(
                self.language,
                Msg::DialogDeleteFolderRecursiveDetail,
                &[&path.display().to_string()],
            );
            Some((
                self.tr(Msg::DialogDeleteFolderRecursiveTitle).to_string(),
                detail,
                self.tr(Msg::DialogButtonDelete).to_string(),
                self.tr(Msg::DialogButtonCancel).to_string(),
            ))
        } else {
            None
        };
        let window_handle = window.window_handle();
        self.active_menu = None;
        self.status = t(self.language, Msg::StatusWaitingDeleteConfirm).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let confirmed = matches!(answer.await, Ok(0));
            let recursive_confirmed = match (confirmed, recursive_prompt) {
                (true, Some((title, detail, delete_label, cancel_label))) => {
                    let second = cx.update_window(window_handle, |_, window, cx| {
                        window.prompt(
                            PromptLevel::Warning,
                            &title,
                            Some(&detail),
                            &[
                                PromptButton::ok(delete_label),
                                PromptButton::cancel(cancel_label),
                            ],
                            cx,
                        )
                    });
                    match second {
                        Ok(second) => matches!(second.await, Ok(0)),
                        Err(_) => false,
                    }
                }
                (true, None) => true,
                (false, _) => false,
            };
            let _ = this.update(cx, |app, cx| {
                if !recursive_confirmed {
                    app.status = t(app.language, Msg::StatusDeleteCanceled).into();
                    cx.notify();
                    return;
                }

                let was_active = app.active_tab().path() == Some(path.as_path());
                let _admission = match app.git_operations.try_write(&path) {
                    Ok(admission) => admission,
                    Err(error) => {
                        app.status = app.git_admission_message(&path, &error);
                        cx.notify();
                        return;
                    }
                };
                app.invalidate_tree_projection();
                let result = app
                    .file_tree
                    .as_mut()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file tree unavailable"))
                    .and_then(|tree| tree.delete(&path));
                match result {
                    Ok(()) => {
                        app.selected_tree_path = None;
                        app.session
                            .reading_positions
                            .retain(|p| !p.path.starts_with(&path));
                        app.persist_session();
                        // Any content tab for the deleted file (or a descendant
                        // of a deleted folder) becomes a fresh document. This
                        // also releases an image viewer's cache claim.
                        let affected: Vec<usize> = app
                            .tabs
                            .iter()
                            .enumerate()
                            .filter_map(|(index, tab)| {
                                tab.path()
                                    .is_some_and(|p| p == path.as_path() || p.starts_with(&path))
                                    .then_some(index)
                            })
                            .collect();
                        for index in affected {
                            app.release_tab_image_claims(index, cx);
                            app.tabs[index] = app.editor_tab_for_document(MarkdownDocument::new());
                        }
                        let _ = was_active;
                        app.status = app.trf(Msg::StatusDeleted, &[&path.display().to_string()]);
                    }
                    Err(err) => app.status = app.trf(Msg::StatusDeleteFailed, &[&err.to_string()]),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn copy_tree_entry_path(
        &mut self,
        path: &Path,
        relative: bool,
        cx: &mut Context<Self>,
    ) {
        if relative {
            let root = comparable_document_path(&self.workspace_root);
            let path = comparable_document_path(path);
            match workspace_relative_path(&root, &path) {
                Some(rel) => {
                    let display = rel.display().to_string();
                    cx.write_to_clipboard(ClipboardItem::new_string(display.clone()));
                    self.status = self.trf(Msg::StatusCopiedRelativePath, &[&display]);
                }
                None => {
                    self.status =
                        self.trf(Msg::StatusCopyPathFailed, &[&path.display().to_string()]);
                }
            }
        } else {
            let display = comparable_document_path(path).display().to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(display.clone()));
            self.status = self.trf(Msg::StatusCopiedPath, &[&display]);
        }
        cx.notify();
    }

    pub(super) fn begin_file_tree_drag(&mut self, cx: &mut Context<Self>) {
        self.file_tree_drag_active = true;
        cx.notify();
    }

    pub(super) fn handle_file_tree_row_left_up(
        &mut self,
        path: PathBuf,
        entry_kind: FileTreeEntryKind,
        force_new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.file_tree_drag_active {
            self.file_tree_drag_active = false;
            cx.notify();
            return;
        }
        self.selected_tree_path = Some(path.clone());
        self.file_tree_query_focused = false;
        self.input_marked_len = 0;
        match entry_kind {
            FileTreeEntryKind::File => {
                if force_new_tab {
                    self.open_file_in_new_tab_from_path(path, cx);
                } else {
                    self.open_tree_file(path, window, cx);
                }
            }
            FileTreeEntryKind::Directory => {
                self.invalidate_tree_projection();
                if let Some(tree) = &self.file_tree {
                    toggle_tree_folder(&path, tree, &mut self.collapsed_tree_paths);
                }
                self.status = t(self.language, Msg::StatusSelectedTreeEntry).into();
                cx.notify();
            }
        }
    }

    pub(super) fn handle_file_tree_drop(
        &mut self,
        source: &Path,
        dest_parent: &Path,
        cx: &mut Context<Self>,
    ) {
        self.file_tree_drag_active = false;
        if self.pending_name_input.is_some() {
            cx.notify();
            return;
        }
        if !file_tree_drop_into_is_actionable(source, dest_parent) {
            let source_canon = comparable_document_path(source);
            let dest_canon = comparable_document_path(dest_parent);
            let same_parent = source_canon
                .parent()
                .is_some_and(|parent| comparable_document_path(parent) == dest_canon);
            if !same_parent {
                self.status = t(self.language, Msg::StatusMoveInvalid).into();
            }
            cx.notify();
            return;
        }

        let affects_dirty = self.tabs.iter().any(|tab| {
            tab.is_dirty()
                && tab
                    .path()
                    .is_some_and(|path| remap_path_after_move(path, source, source).is_some())
        });
        if affects_dirty {
            self.status = t(self.language, Msg::StatusSaveBeforeMove).into();
            cx.notify();
            return;
        }

        let destination = source
            .file_name()
            .map(|name| dest_parent.join(name))
            .unwrap_or_else(|| dest_parent.to_path_buf());
        let mut _admissions = Vec::new();
        for path in [source, destination.as_path()] {
            match self.git_operations.try_write(path) {
                Ok(admission) => _admissions.push(admission),
                Err(error) => {
                    self.status = self.git_admission_message(path, &error);
                    cx.notify();
                    return;
                }
            }
        }

        self.invalidate_tree_projection();
        let result = self
            .file_tree
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file tree unavailable"))
            .and_then(|tree| tree.move_entry(source, dest_parent));
        match result {
            Ok(new_path) => {
                if comparable_document_path(&new_path) == comparable_document_path(source) {
                    cx.notify();
                    return;
                }
                self.remap_tabs_after_move(source, &new_path, cx);
                self.selected_tree_path = Some(new_path.clone());
                self.status = self.trf(Msg::StatusMovedTo, &[&new_path.display().to_string()]);
            }
            Err(err) => {
                let name = source
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                self.status = match err.kind() {
                    io::ErrorKind::AlreadyExists => self.trf(Msg::StatusMoveNameCollision, &[name]),
                    io::ErrorKind::InvalidInput | io::ErrorKind::PermissionDenied => {
                        t(self.language, Msg::StatusMoveInvalid).into()
                    }
                    _ => self.trf(Msg::StatusMoveFailed, &[&err.to_string()]),
                };
            }
        }
        cx.notify();
    }

    pub(super) fn remap_tabs_after_move(
        &mut self,
        source: &Path,
        new_source: &Path,
        cx: &mut Context<Self>,
    ) {
        for path in self
            .session
            .reading_positions
            .iter_mut()
            .map(|p| &mut p.path)
            .chain(&mut self.session.pinned_workspaces)
            .chain(&mut self.session.recent_files)
        {
            if let Some(new_path) = remap_path_after_move(path, source, new_source) {
                *path = new_path;
            }
        }
        self.persist_session();
        let matching: Vec<(usize, PathBuf)> = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(i, tab)| {
                tab.path()
                    .and_then(|path| remap_path_after_move(path, source, new_source))
                    .map(|new_path| (i, new_path))
            })
            .collect();
        for (index, new_path) in matching {
            self.repoint_tab_to_path(index, &new_path, cx);
        }
    }

    fn remap_tabs_after_path_change(
        &mut self,
        old_path: &Path,
        new_path: &Path,
        cx: &mut Context<Self>,
    ) {
        self.remap_tabs_after_move(old_path, new_path, cx);
    }

    fn repoint_tab_to_path(&mut self, index: usize, new_path: &Path, cx: &mut Context<Self>) {
        self.release_tab_image_claims(index, cx);
        match &mut self.tabs[index] {
            WorkspaceTab::Document(tab) => {
                if let Ok(mut document) = MarkdownDocument::open(new_path) {
                    document.set_punctuation_adjacent_bold(self.punctuation_adjacent_bold);
                    tab.undo_stack.clear();
                    tab.redo_stack.clear();
                    tab.finish_undo_capture();
                    tab.document = document;
                }
            }
            WorkspaceTab::Image(image) => {
                image.path = new_path.to_path_buf();
                image.key = PreviewImageKey::from_local_path(new_path);
            }
        }
    }
}
