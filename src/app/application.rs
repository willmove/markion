use super::*;
use notify::Watcher;

const FILE_TREE_WATCH_DEBOUNCE: Duration = Duration::from_millis(400);
const FILE_TREE_POLL_INTERVAL: Duration = Duration::from_secs(2);

fn external_poll_interval(active: bool) -> Duration {
    Duration::from_secs(if active { 2 } else { 15 })
}

/// Coalesce independent watcher events without a repeating debounce timer.
/// Notify retains a permit when an event arrives between a drain and a wait.
#[derive(Default)]
struct WorkspaceEvents {
    ready: tokio::sync::Notify,
    pending: std::sync::Mutex<PendingRefresh>,
}

#[derive(Default, Debug, PartialEq, Eq)]
struct PendingRefresh {
    tree: bool,
    git: bool,
    branch: bool,
}

impl WorkspaceEvents {
    fn signal(&self, tree: bool, git: bool, branch: bool) {
        if !tree && !git && !branch {
            return;
        }
        let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        pending.tree |= tree;
        pending.git |= git;
        pending.branch |= branch;
        drop(pending);
        self.ready.notify_one();
    }

    fn drain(&self) -> PendingRefresh {
        std::mem::take(&mut *self.pending.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// Per-tab snapshot captured on the UI thread for one background round of
/// external-change detection. `recovery_id` re-locates the tab afterwards
/// (tab indices shift when other tabs close), and `known` doubles as the
/// staleness guard: an outcome only applies while the document's identity is
/// still the one that was checked. `instance`/`version` bind any reload to
/// the exact document generation that was checked, so a read completing
/// after intervening edits cannot overwrite them.
pub(super) struct ExternalCheckRequest {
    recovery_id: u64,
    path: PathBuf,
    pub(super) known: Option<DiskIdentity>,
    pub(super) read_for_reload: bool,
    instance: DocumentInstanceId,
    version: u64,
    repository_epoch: Option<ReadEpoch>,
    save_conflict_generation: u64,
}

impl ExternalCheckRequest {
    pub(super) fn capture(tab: &DocumentTabState, git: &GitOperationRegistry) -> Option<Self> {
        let path = tab.document.path()?;
        Some(Self {
            recovery_id: tab.recovery_id,
            path: path.to_path_buf(),
            known: tab.document.disk_identity().cloned(),
            read_for_reload: tab.can_auto_reload(),
            instance: tab.document.instance_id(),
            version: tab.document.version(),
            repository_epoch: git.capture_read_epoch(path),
            save_conflict_generation: tab.save_conflict_generation,
        })
    }
}

/// Snapshot captured on the UI thread when an autosave timer fires; the
/// background stage works exclusively from this, never from live app state.
pub(super) struct AutosaveRequest {
    pub(super) recovery_id: u64,
    /// `autosave_generation` at capture time. Still current at apply time
    /// means no edits raced the write, so the document may be marked clean.
    pub(super) generation: u64,
    pub(super) path: Option<PathBuf>,
    pub(super) known: Option<DiskIdentity>,
    pub(super) text: String,
    pub(super) previous_recovery: Option<PathBuf>,
    /// When false, skip writing the named destination after recovery.
    pub(super) silent_save: bool,
    pub(super) write_admission: Option<WriteAdmission>,
    pub(super) repository_epoch: Option<ReadEpoch>,
    pub(super) gate: Arc<AutosaveGate>,
}

pub(super) struct AutosaveCompletion {
    pub(super) recovery_id: u64,
    pub(super) generation: u64,
    pub(super) repository_epoch: Option<ReadEpoch>,
    pub(super) result: AutosaveOutcome,
    pub(super) gate: Arc<AutosaveGate>,
}

/// Cancellation gate shared by one in-flight autosave and its tab. The
/// background stage holds the lock for its whole disk run, so an explicit
/// discard ("Don't Save", close others, quit) either lands before the run —
/// which then writes nothing — or after it, in which case the recovery
/// snapshot the run left behind is deleted here. Either way nothing the user
/// discarded reaches disk afterwards.
#[derive(Default)]
pub(super) struct AutosaveGate(std::sync::Mutex<AutosaveGateState>);

#[derive(Default)]
struct AutosaveGateState {
    cancelled: bool,
    /// Recovery snapshot written by the run and still on disk.
    recovery: Option<PathBuf>,
    /// A committed autosave whose identity may still be in transit to the UI.
    saved: Option<AutosaveCommit>,
}

struct AutosaveCommit {
    path: PathBuf,
    baseline_digest: Option<u64>,
    identity: DiskIdentity,
}

impl AutosaveGate {
    fn lock(&self) -> std::sync::MutexGuard<'_, AutosaveGateState> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn cancel(&self) {
        let mut state = self.lock();
        state.cancelled = true;
        if let Some(recovery) = state.recovery.take() {
            let _ = delete_recovery_file(recovery);
        }
    }

    pub(super) fn is_cancelled(&self) -> bool {
        self.lock().cancelled
    }
}

impl DocumentTabState {
    pub(super) fn save_explicitly(
        &mut self,
        save: impl FnOnce(&mut MarkdownDocument) -> io::Result<()>,
    ) -> io::Result<()> {
        let gate = self.autosave_gate.clone();
        let mut autosave = gate.as_ref().map(|gate| gate.lock());
        if let Some(saved) = autosave.as_ref().and_then(|state| state.saved.as_ref())
            && self.document.path() == Some(saved.path.as_path())
            && self.document.disk_identity().map(|known| known.digest) == saved.baseline_digest
        {
            self.document
                .record_disk_identity(saved.identity.clone(), false);
        }

        let result = save(&mut self.document);
        self.last_save_error = result.as_ref().err().map(ToString::to_string);
        result?;
        if self.document.path().is_some() {
            self.bundled_example = None;
            self.draft_title = None;
        }
        if let Some(state) = &mut autosave {
            // A worker queued behind the explicit save must see this before
            // it can start. Recovery cleanup follows on the success path.
            state.cancelled = true;
        }
        Ok(())
    }
}

pub(super) enum AutosaveOutcome {
    /// The recovery snapshot itself could not be written; nothing changed.
    RecoveryFailed { error: String },
    /// Untitled document: only the recovery snapshot exists.
    RecoveryOnly { recovery: PathBuf },
    /// Destination saved; its recovery snapshot was deleted.
    Saved {
        path: PathBuf,
        identity: DiskIdentity,
    },
    /// Discarded before the run started; nothing was written.
    Cancelled,
    /// Recovery snapshot written but the destination save failed; the
    /// snapshot is kept. `external_conflict` mirrors `save()`'s
    /// `ErrorKind::AlreadyExists` contract for on-disk divergence.
    SaveFailed {
        recovery: PathBuf,
        external_conflict: bool,
        error: String,
    },
}

/// Whether a watcher event can change the file tree of `root` scanned with
/// `show_hidden`. Content and metadata writes (including our own saves) and
/// reads cannot; creates, deletes, and renames can unless every path they name
/// is excluded or hidden. Unknown kinds, rescan signals, and path-less events
/// fail open.
pub(super) fn file_tree_watch_event_is_relevant(
    event: &notify::Event,
    root: &Path,
    show_hidden: bool,
) -> bool {
    use notify::event::{EventKind, Flag, ModifyKind};
    if event.flag() == Some(Flag::Rescan) {
        return true;
    }
    match event.kind {
        EventKind::Access(_)
        | EventKind::Modify(
            ModifyKind::Data(_) | ModifyKind::Metadata(_) | ModifyKind::Any | ModifyKind::Other,
        ) => false,
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)) => {
            event.paths.is_empty()
                || event
                    .paths
                    .iter()
                    .any(|path| markion::file_tree_watch_path_is_relevant(root, path, show_hidden))
        }
        EventKind::Any | EventKind::Other => true,
    }
}

/// Whether a watcher event should request a Git details refresh. Unlike the
/// file tree, content modifications count; see
/// [`git_refresh::git_watch_path_is_relevant`] for the `.git` rules.
pub(super) fn git_watch_event_is_relevant(event: &notify::Event, root: &Path) -> bool {
    use notify::event::{EventKind, Flag};
    if event.flag() == Some(Flag::Rescan) {
        return true;
    }
    match event.kind {
        EventKind::Access(_) => false,
        _ => {
            event.paths.is_empty()
                || event
                    .paths
                    .iter()
                    .any(|path| git_refresh::git_watch_path_is_relevant(root, path))
        }
    }
}

/// Background stage of one autosave: recovery snapshot first (so a failed or
/// refused destination save still leaves the text recoverable), then the
/// destination write. All file I/O for autosave lives here, off the UI
/// thread. Recovery-file cleanup happens here too — deletes are disk I/O.
pub(super) fn run_autosave(recovery_dir: &Path, request: AutosaveRequest) -> AutosaveCompletion {
    let _write_admission = request.write_admission;
    let complete = |result| AutosaveCompletion {
        recovery_id: request.recovery_id,
        generation: request.generation,
        repository_epoch: request.repository_epoch.clone(),
        result,
        gate: request.gate.clone(),
    };
    let mut gate = request.gate.lock();
    if gate.cancelled {
        return complete(AutosaveOutcome::Cancelled);
    }
    let recovery = match markion::write_recovery_snapshot(
        recovery_dir,
        request.previous_recovery.as_deref(),
        request.path.as_deref(),
        request.known.as_ref(),
        &request.text,
    ) {
        Ok(path) => path,
        Err(err) => {
            return complete(AutosaveOutcome::RecoveryFailed {
                error: err.to_string(),
            });
        }
    };
    gate.recovery = Some(recovery.clone());
    // Untitled tabs, or named tabs with silent_save off: keep recovery only.
    let Some(path) = request.path.as_ref().filter(|_| request.silent_save) else {
        return complete(AutosaveOutcome::RecoveryOnly { recovery });
    };
    match save_text_snapshot(path, request.known.as_ref(), &request.text) {
        Ok(identity) => {
            gate.saved = Some(AutosaveCommit {
                path: path.clone(),
                baseline_digest: request.known.as_ref().map(|known| known.digest),
                identity: identity.clone(),
            });
            let _ = delete_recovery_file(&recovery);
            gate.recovery = None;
            complete(AutosaveOutcome::Saved {
                path: path.clone(),
                identity,
            })
        }
        Err(err) => complete(AutosaveOutcome::SaveFailed {
            recovery,
            external_conflict: err.kind() == io::ErrorKind::AlreadyExists,
            error: err.to_string(),
        }),
    }
}

impl MarkionApp {
    #[cfg(test)]
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self::from_startup_state(
            AppPreferences::default(),
            SessionState::default(),
            WindowAppearance::Light,
            cx,
        )
    }

    pub(super) fn from_startup_state(
        preferences: AppPreferences,
        session: SessionState,
        appearance: WindowAppearance,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut document = MarkdownDocument::new();
        let workspace_root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        // Defer the file tree scan out of the window-creation path. Scanning the
        // workspace synchronously here freezes the first frame (and the whole UI)
        // when the working directory is large. We start with no tree and let the
        // background scan (scheduled by the caller) populate it once ready.
        let file_tree = None;
        let (file_tree_list, file_tree_scroll) = tree_projection::scroll_handles();
        let preferences_path = default_preferences_path();
        let git_operations = GitOperationRegistry::default();
        if !cfg!(test)
            && let Ok(policies) = PolicyStore::new(default_git_sync_policy_path()).load()
        {
            for policy in policies.repositories {
                git_operations.register(policy.identity);
            }
        }
        let session_path = default_session_path();
        let editor_split_ratio = session.layout.normalized_split_ratio();
        let sidebar_width = session.layout.normalized_sidebar_width();
        let outline_width = session.layout.normalized_outline_width();
        let typography = DocumentTypographyMetrics::new_with_line_spacing(
            preferences.editor_font_size,
            preferences.rendered_font_size,
            preferences.paragraph_spacing,
            preferences.code_font_size,
            preferences.line_spacing,
        );
        document.set_punctuation_adjacent_bold(preferences.punctuation_adjacent_bold);
        let mut initial_tab = EditorTab::new(document);
        initial_tab.line_height = px(typography.editor_line_height);
        let themes_dir = default_themes_dir();
        let custom_themes = list_theme_definitions(&themes_dir).unwrap_or_default();
        let system_light_theme = normalize_system_theme_name(
            &preferences.system_light_theme,
            DEFAULT_SYSTEM_LIGHT_THEME,
        );
        let system_dark_theme =
            normalize_system_theme_name(&preferences.system_dark_theme, DEFAULT_SYSTEM_DARK_THEME);
        let initial_slot = SystemAppearanceSlot::from_window_appearance(appearance);
        let active_theme = if preferences.follow_system_appearance {
            let configured = match initial_slot {
                SystemAppearanceSlot::Light => system_light_theme.as_str(),
                SystemAppearanceSlot::Dark => system_dark_theme.as_str(),
            };
            Self::resolve_theme_definition_with_fallback(
                configured,
                &custom_themes,
                initial_slot.default_theme_name(),
            )
        } else {
            let theme_name = Self::configured_theme_name(
                &preferences.theme,
                preferences.custom_theme.as_deref(),
                &custom_themes,
            );
            Self::resolve_theme_definition(theme_name, &custom_themes)
        };
        let theme_palette = theme_palette_from_definition(&active_theme);
        let language = Language::from_code(&preferences.language);
        let app = Self {
            tabs: vec![initial_tab],
            active_tab: 0,
            focus_handle: cx.focus_handle(),
            active_menu: None,
            menu_navigation: Default::default(),
            mode_panel: false,
            reading_origin: None,
            width_preview: None,
            // Measured at the first render, where a window text system exists.
            menu_dropdown_offsets: [8.; 7],
            menu_dropdown_offsets_language: None,
            open_recent_submenu_open: false,
            format_images_submenu_open: false,
            backup_sync_submenu_open: false,
            advanced_git_submenu_open: false,
            workspace_switcher_open: false,
            workspace_switcher_anchor: None,
            about_dialog_open: false,
            markdown_reference_open: false,
            markdown_reference_scroll: ScrollHandle::new(),
            examples_gallery: None,
            examples_gallery_focus: cx.focus_handle(),
            status: t(language, Msg::StatusReady).into(),
            applied_window_title: None,
            publishing_service: None,
            docx_import: docx_import::DocxImportCoordinator::default(),
            image_operations: ImageOperationController::default(),
            image_cancellations: HashMap::new(),
            image_recovery_entries: markion::list_image_recovery_records(
                &markion::default_image_recovery_dir(),
            )
            .unwrap_or_default(),
            browser_launcher: Arc::new(publishing::DefaultBrowserLauncher),
            status_details_open: false,
            git_branch_state: GitBranchState::default(),
            git_operations,
            git_conflict_admission: None,
            git_background_scheduler: BackgroundFetchScheduler::default(),
            git_ui: git_panel::GitUi::default(),
            confirming_close: false,
            allow_close: false,
            csd_drag: None,
            preferences_path,
            session_path,
            startup_restore: None,
            session,
            theme: AppTheme::from_name(&active_theme.name).unwrap_or(AppTheme::Paper),
            manual_theme: preferences.theme,
            manual_custom_theme: preferences.custom_theme,
            follow_system_appearance: preferences.follow_system_appearance,
            system_light_theme,
            system_dark_theme,
            system_theme_slot: initial_slot,
            appearance_subscription: None,
            custom_themes,
            themes_dir,
            selected_theme_name: active_theme.name,
            theme_palette,
            preferences_panel_open: false,
            preferences_tab: PreferencesTab::default(),
            preferences_panel_focus: cx.focus_handle(),
            preference_search: preference_search::PreferenceSearch::new(cx),
            picker: quick_open::Picker::new(cx),
            reading_history: Vec::new(),
            preferences_general_scroll: ScrollHandle::new(),
            preferences_appearance_scroll: ScrollHandle::new(),
            preferences_images_scroll: ScrollHandle::new(),
            preferences_categories_scroll: ScrollHandle::new(),
            preferences_actions_scroll: ScrollHandle::new(),
            preferences_export_scroll: ScrollHandle::new(),
            preferences_editor_scroll: ScrollHandle::new(),
            pandoc_available_cached: None,
            code_block_preferences: preferences.code_blocks.clone(),
            code_formatter_registry: Arc::new(
                markion::code_format::CodeFormatterRegistry::with_defaults(),
            ),
            code_formatter_availability_cached: None,
            code_format_generation: 0,
            code_format_cancellation: None,
            shortcut_platform: ShortcutPlatform::current(),
            shortcut_category: ShortcutCategory::Files,
            shortcut_overrides: sanitized_shortcut_overrides(&preferences.shortcut_overrides),
            shortcut_capture: None,
            focus_mode: preferences.focus_mode,
            typewriter_mode: preferences.typewriter_mode,
            code_line_numbers: preferences.code_line_numbers,
            visual_source_lines: preferences.visual_source_lines,
            read_outline_follows_scroll: preferences.read_outline_follows_scroll,
            code_theme: preferences.code_theme,
            code_long_line_wrap: preferences.code_long_line_wrap,
            visual_code_folding: preferences.visual_code_folding,
            code_font_size: preferences.code_font_size,
            preview_adaptive_width: preferences.preview_adaptive_width,
            reading_measure: preferences.reading_measure,
            writing_draft: None,
            immersion: None,
            editor_font_size: preferences.editor_font_size,
            rendered_font_size: preferences.rendered_font_size,
            paragraph_spacing: preferences.paragraph_spacing,
            line_spacing: preferences.line_spacing,
            editor_font_family: preferences.editor_font_family,
            rendered_font_family: preferences.rendered_font_family,
            code_font_family: preferences.code_font_family,
            resolved_font_families: ResolvedFontFamilies::default(),
            font_picker: None,
            installed_font_names: Vec::new(),
            heading_menu_max_level: preferences.heading_menu_max_level,
            compact_interface: preferences.compact_interface,
            compact_translucency: preferences.compact_translucency,
            interface_zoom: preferences.interface_zoom,
            compact_backdrop_applied: None,
            compact_backdrop_blurred: true,
            sync_scroll: preferences.sync_scroll,
            show_hidden_files: preferences.show_hidden_files,
            show_code_files: preferences.show_code_files,
            stable_visual_inline: preferences.stable_visual_inline,
            selection_toolbar_enabled: preferences.selection_toolbar_enabled,
            punctuation_adjacent_bold: preferences.punctuation_adjacent_bold,
            selection_toolbar_geometry: Cell::new(None),
            block_handle_menu: preferences.block_handle_menu,
            slash_commands_enabled: preferences.slash_commands_enabled,
            selection_toolbar_suppressed: false,
            typing_chrome_suppressed: false,
            open_in_current_tab: preferences.open_in_current_tab,
            single_instance: preferences.single_instance,
            external_open_task: None,
            markdown_auto_pair: preferences.markdown_auto_pair,
            language,
            startup: preferences.startup,
            check_for_updates_on_startup: preferences.check_for_updates_on_startup,
            automatically_download_updates: preferences.automatically_download_updates,
            update_state: update::UpdateState::default(),
            last_update_check: preferences.last_update_check,
            view_mode: ViewMode::default_mode(),
            workspace_root,
            editor_split_ratio,
            sidebar_width,
            outline_width,
            layout_bounds_subscription: None,
            layout_persist_generation: 0,
            file_tree,
            sidebar_visibility_override: preferences.sidebar_visible,
            sidebar_visible: preferences.sidebar_visible.unwrap_or(true),
            sidebar_tab: preferences.sidebar_tab,
            outline_position: preferences.outline_position,
            outline_visible: preferences.outline_visible,
            sidebar_overlay: None,
            file_tree_query: String::new(),
            file_tree_query_focused: false,
            tree_projection: RefCell::new(None),
            file_tree_list,
            file_tree_scroll,
            outline_scroll: ScrollHandle::new(),
            tab_bar_scroll: ScrollHandle::new(),
            #[cfg(test)]
            last_tab_strip_reveal: None,
            input_marked_len: 0,
            suppress_typing_transforms: false,
            document_input_target: None,
            ime_input_target: None,
            selected_tree_path: None,
            collapsed_tree_paths: HashSet::new(),
            file_tree_drag_active: false,
            file_tree_needs_initial_collapse: false,
            file_tree_scan_gate: FileTreeScanGate::default(),
            file_tree_watch_generation: 0,
            file_tree_context_menu: None,
            preview_context_menu: None,
            editor_context_menu: None,
            tab_context_menu: None,
            pending_name_input: None,
            name_editor_click_away: false,
            pending_image_import: None,
            link_editor: None,
            token_editor: None,
            recovery_manager: None,
            slash_commands: None,
            dismissed_slash_query: None,
            emoji_completer: None,
            dismissed_emoji_query: None,
            block_menu: None,
            visual_table_menu: None,
            code_language_menu: None,
            visual_menu_scroll_dismiss_accum: 0.0,
            pending_block_grip: None,
            recent_ime_commit: None,
            search_visible: false,
            replace_visible: false,
            search_form: SearchPanelForm::Find,
            search_query: SearchFieldState::default(),
            replace_text: SearchFieldState::default(),
            search_case_sensitive: false,
            search_regex: false,
            search_focus: None,
            search_control_focus: None,
            search_matches: Vec::new(),
            current_search_index: None,
            search_result: SearchResultState::Idle,
            search_generation: None,
            search_debounce_generation: 0,
            visual_drag_scroll: None,
            visual_drag_epoch: 0,
            search_field_bounds: [None; 13],
            search_field_drag: None,
            overlay_text_drag: None,
            search_overlay_origin: None,
            search_overlay_bounds: None,
            search_overlay_grab: Point::default(),
            pane_scrollbar_drag: None,
            pane_scrollbars: HashMap::new(),
            auto_save_preferences: preferences.auto_save,
            git_preferences: preferences.git.clone(),
            word_cover_inputs: word_prefs::cover_inputs(&preferences.export.docx.layout, cx),
            export_preferences: preferences.export.clone(),
            image_preferences: preferences.images.clone(),
            ai_preferences: preferences.ai.clone(),
            ai_ui: ai_panel::AiUi::new(&preferences.ai, cx),
            recovery_dir: default_recovery_dir(),
            external_check_in_flight: false,
            external_poll: None,
            file_tree_watch: None,
            preview_probe_results: HashMap::new(),
            preview_probes_in_flight: HashSet::new(),
            highlight_cache: RefCell::new(HashMap::new()),
            diagram_cache: DiagramCache::new(DIAGRAM_CACHE_CAPACITY),
            diagram_zoom: None,
            preview_image_cache: PreviewImageCache::new(PREVIEW_IMAGE_CACHE_CAPACITY),
            failed_data_uri_fingerprints: std::collections::HashSet::new(),
            #[cfg(test)]
            visual_field_projection_builds: std::cell::Cell::new(0),
            math_cache: MathCache::new(MATH_CACHE_CAPACITY),
        };
        // Resolve per-plane font families once from the loaded preferences
        // and the initial theme before the first render.
        let mut app = app;
        app.recompute_resolved_font_families();
        app
    }

    /// The currently active tab (read access).
    ///
    /// `active_tab` is clamped to `tabs.len().saturating_sub(1)` before indexing
    /// so a transiently-out-of-range index (e.g. right after a tab close, before
    /// the next render updates the tab-bar closures) cannot panic. This is a
    /// defence-in-depth: the close/switch handlers also keep the index valid,
    /// but tab-bar click closures capture an `index` at render time that can be
    /// stale by the time they fire.
    pub(super) fn active_tab(&self) -> &EditorTab {
        let idx = self.active_tab.min(self.tabs.len().saturating_sub(1));
        &self.tabs[idx]
    }

    /// The currently active tab (mutable access). See [`active_tab`](Self::active_tab)
    /// for the clamping rationale.
    pub(super) fn active_tab_mut(&mut self) -> &mut EditorTab {
        let idx = self.active_tab.min(self.tabs.len().saturating_sub(1));
        &mut self.tabs[idx]
    }

    /// The document kind of the active tab's editing pipeline. Image tabs
    /// report `Markdown` (the default pipeline); callers gating text surfaces
    /// must check the tab itself for document-only actions.
    pub(super) fn active_document_kind(&self) -> DocumentKind {
        self.active_tab()
            .document_kind()
            .unwrap_or(DocumentKind::Markdown)
    }

    /// Markdown source mode and source-only files both render Edit, but only
    /// the former supports Markdown commands and completions.
    pub(super) fn supports_markdown_editing(&self) -> bool {
        self.active_tab()
            .document_kind()
            .is_some_and(DocumentKind::is_markdown)
    }

    pub(super) fn focus_existing_tab_for_path(
        &mut self,
        path: &Path,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(index) = find_tab_with_document_path(&self.tabs, path) else {
            return false;
        };
        self.switch_active_tab(index, cx);
        self.update_workspace_root_from_document(cx);
        true
    }

    /// Switch the active tab index and clear preview selection on the newly
    /// active tab's sibling context (each tab keeps its own selection, but we
    /// still refresh search / notify so the UI settles on the new tab).
    pub(super) fn switch_active_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.tabs.len() {
            return;
        }
        self.dismiss_document_editing_overlays();
        let previous = self.active_tab;
        if previous != index {
            self.remember_reading();
        }
        // Selecting in another tab's preview must not leave a drag in progress
        // on the previous tab; clear the drag flag on all tabs for safety.
        for tab in &mut self.tabs {
            if tab.is_document() {
                tab.preview_is_selecting = false;
                tab.end_text_selection();
                tab.clear_visual_caret_affinity();
                tab.finish_undo_capture();
                tab.marked_range = None;
            }
        }
        if previous != index {
            if self.tabs[previous].is_document() && self.tabs[index].is_image() {
                // Image viewing must not invalidate the document's derived
                // Markdown caches. Only release its decoded-image claims.
                self.release_tab_image_claims(previous, cx);
            } else {
                // Normal document-to-document dormancy keeps the existing
                // memory policy; leaving an image releases its viewer claim.
                let released_keys = self.tabs[previous].enter_dormant();
                let dropped = self.preview_image_cache.release_all(released_keys.iter());
                for image in dropped {
                    cx.drop_image(image, None);
                }
            }
        }
        self.active_tab = index;
        if previous != index {
            self.status = "".into();
            self.close_mode_panel();
            self.reading_origin = None;
            self.status_details_open = false;
            self.reveal_active_tab_in_strip();
        }
        self.tab_context_menu = None;
        self.editor_context_menu = None;
        self.selection_toolbar_suppressed = true;
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.dismiss_visual_block_menu();
        if self.active_tab().is_image() {
            self.search_visible = false;
            self.replace_visible = false;
            self.search_focus = None;
            self.search_control_focus = None;
            self.link_editor = None;
            self.preview_context_menu = None;
            self.editor_context_menu = None;
        }
        if self.active_tab().is_document() {
            self.refresh_tab_search();
            self.center_cursor_if_typewriter();
        } else {
            self.search_matches.clear();
            self.current_search_index = None;
        }
        self.sync_and_persist_session();
        self.sync_git_branch_context(cx);
        cx.notify();
    }

    /// Ask the tab strip to scroll the active tab fully into view with the
    /// minimal scroll amount. GPUI's `FirstVisible` strategy makes this a
    /// no-op when the tab is already visible, and the pending reveal is
    /// consumed by the strip's next layout pass (callers already notify).
    pub(super) fn reveal_active_tab_in_strip(&mut self) {
        self.tab_bar_scroll.scroll_to_item(self.active_tab);
        #[cfg(test)]
        {
            self.last_tab_strip_reveal = Some(self.active_tab);
        }
    }

    pub(super) fn begin_preview_selection(
        &mut self,
        block_index: usize,
        run_id: PreviewTextRunId,
        index: usize,
        run_text: SharedString,
        cx: &mut Context<Self>,
    ) {
        let offset = clamp_preview_offset(run_text.as_ref(), index);
        let caret = PreviewCaret {
            block_index,
            run_id,
            offset,
        };
        let tab = self.active_tab_mut();
        tab.preview_is_selecting = true;
        tab.preview_selection = Some(PreviewSelection {
            anchor: caret,
            head: caret,
        });
        // Preview interaction takes over; stop any in-progress editor drag.
        tab.end_text_selection();
        self.preview_context_menu = None;
        cx.notify();
    }

    pub(super) fn update_preview_selection_head(
        &mut self,
        block_index: usize,
        run_id: PreviewTextRunId,
        index: usize,
        run_text: SharedString,
        cx: &mut Context<Self>,
    ) {
        let offset = clamp_preview_offset(run_text.as_ref(), index);
        let tab = self.active_tab_mut();
        if !tab.preview_is_selecting {
            return;
        }
        let Some(selection) = tab.preview_selection.as_mut() else {
            return;
        };
        let head = PreviewCaret {
            block_index,
            run_id,
            offset,
        };
        if selection.head != head {
            selection.head = head;
            cx.notify();
        }
    }

    pub(super) fn end_preview_selection(&mut self, cx: &mut Context<Self>) {
        // A child may already have opened another tab during this release.
        if let Some(tab) = self.active_tab_mut().document_tab_mut()
            && tab.preview_is_selecting
        {
            tab.preview_is_selecting = false;
            cx.notify();
        }
    }

    /// Cached `SharedString` copy of the active tab's document text for the
    /// current version. GPUI stores short strings inline and shares longer
    /// strings across clones.
    pub(super) fn shared_document_text(&self) -> SharedString {
        self.active_tab().shared_document_text()
    }

    /// Syntax highlighting memoized across edits; see `highlight_cache`.
    pub(super) fn highlighted_code(
        &self,
        language: Option<&str>,
        code: &str,
    ) -> Rc<Vec<Vec<HighlightedSpan>>> {
        let key = (language.map(str::to_string), code.to_string());
        if let Some(cached) = self.highlight_cache.borrow().get(&key) {
            return cached.clone();
        }
        let highlighted = Rc::new(highlight_code(code, language));
        let mut cache = self.highlight_cache.borrow_mut();
        if cache.len() >= 128 {
            cache.clear();
        }
        cache.insert(key, highlighted.clone());
        highlighted
    }

    /// Surfaces crash snapshots awaiting a decision. The inventory scan runs
    /// on the background executor: besides reading every snapshot, it probes
    /// each one's *original document* path, which can be any destination the
    /// user ever edited — a stalled one used to freeze the window during
    /// startup, before the first frame.
    pub(super) fn check_recovery_on_startup(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let recovery_dir = self.recovery_dir.clone();
        cx.spawn(async move |this, cx| {
            let entries = cx
                .background_spawn(async move { inspect_recovery_files(&recovery_dir) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.present_recovery_inventory(entries.unwrap_or_default(), cx);
            });
        })
        .detach();
    }

    /// UI-thread half of the startup recovery scan.
    pub(super) fn present_recovery_inventory(
        &mut self,
        entries: Vec<RecoveryInventoryEntry>,
        cx: &mut Context<Self>,
    ) {
        if entries.is_empty() {
            return;
        }
        self.dismiss_visual_block_menu();
        self.recovery_manager = Some(RecoveryManagerState { entries });
        self.status = t(self.language, Msg::StatusRecoveryAvailable).into();
        cx.notify();
    }

    pub(super) fn restore_recovery_entry(
        &mut self,
        recovery_path: &Path,
        cx: &mut Context<Self>,
    ) -> io::Result<()> {
        let recovery = load_recovery_file(recovery_path)?;
        let original_path = recovery.original_path.clone();
        let document = MarkdownDocument::recovered_with_identity(
            recovery.text,
            recovery.original_path,
            recovery.disk_identity,
        );

        let reusable_index = original_path.as_deref().and_then(|path| {
            find_tab_with_document_path(&self.tabs, path).filter(|index| {
                self.tabs[*index]
                    .document_tab()
                    .is_some_and(|tab| !tab.document.is_dirty())
            })
        });
        if let Some(index) = reusable_index {
            self.switch_active_tab(index, cx);
            self.replace_active_tab(document, cx);
        } else {
            self.open_in_new_tab(document, cx);
        }
        self.active_tab_mut().last_recovery_file = Some(recovery_path.to_path_buf());
        self.remove_recovery_manager_entry(recovery_path);
        self.status = p1_tf(
            self.language,
            P1Msg::RecoveryRestored,
            &[&recovery_path.display().to_string()],
        )
        .into();
        self.sync_and_persist_session();
        cx.notify();
        Ok(())
    }

    pub(super) fn restore_all_recovery_entries(&mut self, cx: &mut Context<Self>) {
        let paths = self
            .recovery_manager
            .as_ref()
            .map(|manager| {
                manager
                    .entries
                    .iter()
                    .filter(|entry| entry.is_readable())
                    .map(|entry| entry.recovery_path.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let mut failed = false;
        for path in paths {
            failed |= self.restore_recovery_entry(&path, cx).is_err();
        }
        if failed {
            self.status = p1_tf(
                self.language,
                P1Msg::RecoverySomeFailed,
                &[p1_t(self.language, P1Msg::RecoveryUnknown)],
            )
            .into();
        }
        cx.notify();
    }

    pub(super) fn discard_recovery_entry(&mut self, recovery_path: &Path, cx: &mut Context<Self>) {
        match delete_recovery_file(recovery_path) {
            Ok(()) => {
                self.remove_recovery_manager_entry(recovery_path);
                self.status = p1_tf(
                    self.language,
                    P1Msg::RecoveryDiscarded,
                    &[&recovery_path.display().to_string()],
                )
                .into();
            }
            Err(err) => {
                self.status = p1_tf(
                    self.language,
                    P1Msg::RecoverySomeFailed,
                    &[&err.to_string()],
                )
                .into();
            }
        }
        cx.notify();
    }

    pub(super) fn discard_all_recovery_entries(&mut self, cx: &mut Context<Self>) {
        let paths = self
            .recovery_manager
            .as_ref()
            .map(|manager| {
                manager
                    .entries
                    .iter()
                    .map(|entry| entry.recovery_path.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let mut failed = false;
        for path in paths {
            if delete_recovery_file(&path).is_ok() {
                self.remove_recovery_manager_entry(&path);
            } else {
                failed = true;
            }
        }
        self.status = if failed {
            p1_tf(
                self.language,
                P1Msg::RecoverySomeFailed,
                &[p1_t(self.language, P1Msg::RecoveryUnknown)],
            )
            .into()
        } else {
            t(self.language, Msg::StatusRecoveryDiscarded).into()
        };
        cx.notify();
    }

    pub(super) fn close_recovery_manager(&mut self, cx: &mut Context<Self>) {
        self.recovery_manager = None;
        cx.notify();
    }

    fn remove_recovery_manager_entry(&mut self, recovery_path: &Path) {
        let Some(manager) = &mut self.recovery_manager else {
            return;
        };
        manager
            .entries
            .retain(|entry| entry.recovery_path != recovery_path);
        let empty = manager.entries.is_empty();
        if empty {
            self.recovery_manager = None;
        }
    }

    pub(super) fn apply_launch_layout(&mut self, intent: &StartupOpenIntent) {
        let has_workspace =
            self.session.workspace_root.is_some() || self.session.current_workspace().is_some();
        let show_files = match intent {
            StartupOpenIntent::Folder(_) => true,
            StartupOpenIntent::None => has_workspace,
            _ => false,
        };
        self.sidebar_visible = self.sidebar_visibility_override.unwrap_or(show_files);
    }

    pub(super) fn apply_startup_open_intent(
        &mut self,
        intent: StartupOpenIntent,
        cx: &mut Context<Self>,
    ) {
        match intent {
            StartupOpenIntent::None | StartupOpenIntent::Blank => {}
            StartupOpenIntent::File(path) => {
                self.open_external_documents(vec![path], true, cx).detach();
            }
            StartupOpenIntent::Files(paths) => {
                self.open_external_documents(paths, true, cx).detach();
            }
            StartupOpenIntent::Folder(path) => {
                self.open_startup_folder(path, cx);
            }
            StartupOpenIntent::ConfiguredFolder(path) => {
                cx.spawn(async move |this, cx| {
                    let directory = path.clone();
                    let result = cx
                        .background_spawn(async move { fs::read_dir(directory).map(drop) })
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if app.file_tree.is_some() {
                            return;
                        }
                        match result {
                            Ok(()) => app.open_startup_folder(path, cx),
                            Err(err) => {
                                let detail = format!("{} ({err})", path.display());
                                app.status = app.trf(Msg::StatusOpenFolderFailed, &[&detail]);
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
            StartupOpenIntent::ConfiguredPathUnavailable => {
                self.status = self.tr(Msg::StatusConfiguredStartupUnavailable).into();
                cx.notify();
            }
            StartupOpenIntent::Invalid { path, reason } => {
                let detail = startup_open_failure_detail(&path, reason);
                tracing::warn!(
                    path = ?path,
                    reason = ?reason,
                    "startup path could not be opened"
                );
                self.active_menu = None;
                self.status = self.trf(Msg::StatusOpenFailed, &[&detail]);
                cx.notify();
            }
        }
    }

    pub(super) fn open_external_documents(
        &mut self,
        paths: Vec<PathBuf>,
        startup: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Task<()> {
        // An explicit cold launch can reuse its initial draft. A live batch
        // leaves every existing tab in place even when tab reuse is enabled.
        let may_replace = self.active_tab().is_safe_to_replace()
            && if startup {
                self.tabs.len() == 1 && self.active_tab().path().is_none()
            } else {
                paths.len() == 1 && self.open_in_current_tab
            };
        let tab_target = |app: &Self| {
            let tab = app.active_tab();
            (
                app.active_tab,
                tab.path().map(Path::to_path_buf),
                tab.document_tab()
                    .map(|tab| (tab.document.instance_id(), tab.document.version())),
            )
        };
        let mut replace_target = may_replace.then(|| tab_target(self));
        self.active_menu = None;
        cx.spawn(async move |this, cx| {
            let mut failure = None;
            for path in paths {
                let display_path = path.display().to_string();
                let Ok(existing) = this.update(cx, |app, cx| {
                    if app.focus_existing_tab_for_path(&path, cx) {
                        app.record_recent_path(&path);
                        app.status = app.trf(Msg::StatusOpened, &[&display_path]);
                        cx.notify();
                        true
                    } else {
                        false
                    }
                }) else {
                    return;
                };
                if existing {
                    replace_target = None;
                    continue;
                }

                // Cloud placeholders and network files can stall. Leave the
                // window responsive and recheck tab identity after the read.
                let read_path = path.clone();
                let loaded = cx
                    .background_spawn(async move {
                        if !is_openable_text_path(&read_path)
                            || !fs::metadata(&read_path)?.is_file()
                        {
                            return Err(io::Error::from(io::ErrorKind::InvalidInput));
                        }
                        read_document_source(&read_path)
                    })
                    .await;
                let (text, identity) = match loaded {
                    Ok(loaded) => loaded,
                    Err(error) => {
                        tracing::warn!(?path, %error, "external file open failed");
                        failure = Some(format!("{display_path} ({error})"));
                        continue;
                    }
                };

                if this
                    .update(cx, |app, cx| {
                        if !app.focus_existing_tab_for_path(&path, cx) {
                            let document =
                                MarkdownDocument::from_loaded(text, path.clone(), identity);
                            if replace_target.as_ref() == Some(&tab_target(app))
                                && app.active_tab().is_safe_to_replace()
                            {
                                app.replace_active_tab(document, cx);
                            } else {
                                app.open_in_new_tab(document, cx);
                            }
                            app.update_workspace_root_from_document(cx);
                        }
                        app.record_recent_path(&path);
                        app.status = app.trf(Msg::StatusOpened, &[&display_path]);
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
                replace_target = None;
            }
            if let Some(detail) = failure {
                let _ = this.update(cx, |app, cx| {
                    app.status = app.trf(Msg::StatusOpenFailed, &[&detail]);
                    cx.notify();
                });
            }
        })
    }

    fn open_startup_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let display_path = path.display().to_string();
        self.set_workspace_root(path, cx);
        if self.sidebar_visibility_override.is_none() {
            self.sidebar_visible = true;
            self.sidebar_tab = SidebarTab::Files;
        }
        self.active_menu = None;
        self.persist_preferences();
        self.schedule_file_tree_scan(Some(display_path), cx);
        cx.notify();
    }

    pub(super) fn after_document_changed(&mut self, cx: &mut Context<Self>) {
        if self.active_tab().is_image() {
            return;
        }
        if let Some(path) = self.active_tab().path() {
            self.git_operations.note_edit(path);
        }
        self.image_operations
            .observe_document(&self.tabs[self.active_tab].document);
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.dismiss_visual_block_menu();
        self.pending_block_grip = None;
        self.recent_ime_commit = None;
        self.selection_toolbar_suppressed = true;
        self.typing_chrome_suppressed = true;
        let tab = self.active_tab_mut();
        tab.clear_visual_caret_affinity();
        tab.reset_visual_navigation_after_edit();
        let keep_selection = match tab.structured_selection.as_ref() {
            Some(markion::selection::SelectionState::Blocks(selection)) => {
                selection.version == tab.document.version()
            }
            Some(markion::selection::SelectionState::Cells(selection)) => {
                selection.target.document_version == tab.document.version()
            }
            _ => false,
        };
        if !keep_selection {
            tab.structured_selection = None;
        }
        tab.cell_drag_anchor = None;
        let document_version = tab.document.version();
        if let Some((version, _, _)) = tab.visual_input_profile.as_mut() {
            *version = document_version;
        }
        tab.visual_cursor_reveal_pending = true;
        tab.visual_marked_range_bounds = None;
        #[cfg(test)]
        {
            tab.visual_last_projection = None;
            tab.visual_last_projection_styles = None;
        }
        self.schedule_edit_search_refresh(cx);
        self.follow_caret_after_input();
        self.schedule_autosave(cx);
        self.note_visual_input_stage("mutation_ready");
    }

    /// Why edits to the active document are refused, or `None` when allowed.
    pub(super) fn active_git_lock_message(&self) -> Option<&'static str> {
        if self
            .active_tab()
            .path()
            .is_some_and(|path| self.ai_ui.locked_paths.contains(path))
        {
            return Some(markion::ai_i18n::ai_t(
                self.language,
                markion::ai_i18n::AiMsg::Running,
            ));
        }
        if self.git_ui.center_open
            || self.git_ui.onboarding.is_some()
            || self.git_ui.settings.is_some()
            || self.git_ui.inspection.is_some()
        {
            return Some(self.git_label(GitMsg::Busy));
        }
        let path = self.active_tab().path()?;
        self.git_path_lock_message(path)
    }

    /// "Busy" only while Git is actually working; an unfinished conflict or
    /// recovery item gets a message that points at resolving it instead.
    pub(super) fn git_path_lock_message(&self, path: &Path) -> Option<&'static str> {
        if self.git_operations.is_mutating(path) {
            return Some(self.git_label(GitMsg::Busy));
        }
        if self.git_ui.conflict_busy
            && self
                .git_ui
                .conflict
                .as_ref()
                .is_some_and(|view| view.draft_path.as_deref() == Some(path))
        {
            return Some(self.git_label(GitMsg::Busy));
        }
        self.git_operations
            .is_conflict_owned(path)
            .then(|| self.git_label(GitMsg::ConflictNeedsAttention))
    }

    /// Status text for a refused repository write admission on `path`.
    pub(super) fn git_admission_message(
        &self,
        path: &Path,
        error: &markion_git_sync::AdmissionError,
    ) -> SharedString {
        match error {
            markion_git_sync::AdmissionError::ConflictOwned => {
                self.git_label(GitMsg::ConflictNeedsAttention).into()
            }
            _ => self
                .git_path_lock_message(path)
                .unwrap_or_else(|| self.git_label(GitMsg::Busy))
                .into(),
        }
    }

    /// Identity/version pair of the active document. Operations derived from
    /// document state carry this pair so the checked mutation boundary can
    /// reject anything that no longer targets the live document.
    pub(super) fn active_document_target(&self) -> (DocumentInstanceId, u64) {
        (
            self.active_tab().document.instance_id(),
            self.active_tab().document.version(),
        )
    }

    /// Record the document identity/version last reported to the platform
    /// text service (selection/text/marked-range queries). A later input
    /// callback that no longer matches the active document was computed
    /// against different state and is rejected instead of reinterpreted.
    pub(super) fn note_document_input_target(&mut self) {
        self.document_input_target = Some(self.active_document_target());
    }

    /// Apply one prepared checked mutation to the active document, tying the
    /// high-level operation label to the canonical mutation sequence in the
    /// log. A rejection preserves the document, surfaces the localized
    /// integrity warning, resets stale composition/control state, and
    /// returns `None`.
    pub(super) fn apply_document_mutation(
        &mut self,
        op: &'static str,
        mutation: CheckedMutation,
    ) -> Option<MutationReceipt> {
        if let Some(message) = self.active_git_lock_message() {
            self.status = message.into();
            return None;
        }
        let origin = mutation.origin();
        match self
            .active_tab_mut()
            .document
            .apply_checked_mutation(mutation)
        {
            Ok(receipt) => {
                tracing::debug!(
                    target: "markion::editing",
                    op,
                    sequence = receipt.sequence,
                    origin = ?origin,
                    before_version = receipt.before_version,
                    after_version = receipt.after_version,
                    "canonical edit accepted by checked boundary"
                );
                Some(receipt)
            }
            Err(rejection) => {
                tracing::error!(
                    target: "markion::mutation",
                    op,
                    sequence = rejection.sequence,
                    origin = ?origin,
                    reason = ?rejection.reason,
                    expected_version = rejection.expected_version,
                    current_version = rejection.current_version,
                    "canonical edit rejected by checked boundary; document preserved"
                );
                self.warn_mutation_rejected();
                None
            }
        }
    }

    /// Shared response when the checked boundary rejects a canonical
    /// mutation, or a platform callback arrives too stale to even prepare
    /// one: the document stays untouched, stale composition/control state is
    /// reset, and the user gets the content-free localized warning pointing
    /// at the log. The boundary itself already emitted the bounded journal
    /// at error level; no authored content is exposed here.
    pub(super) fn warn_mutation_rejected(&mut self) {
        let tab = self.active_tab_mut();
        tab.marked_range = None;
        tab.finish_undo_capture();
        self.ime_input_target = None;
        self.input_marked_len = 0;
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.emoji_completer = None;
        self.dismissed_emoji_query = None;
        self.dismiss_visual_block_menu();
        self.status = p0_t(self.language, P0Msg::IntegrityMutationRejected).into();
    }

    /// Kicks one round of external-change detection. The disk work (metadata
    /// probes and any full reads) runs on the background executor from a
    /// captured snapshot; only the bookkeeping returns to the UI thread. A
    /// synchronous check here froze the whole UI for as long as one stalled
    /// file kept a metadata or read call blocked (network drive, cloud
    /// placeholder, antivirus filter), and the 2s poll re-entered the stall
    /// every cycle.
    pub(super) fn check_external_changes(&mut self, cx: &mut Context<Self>) {
        // One round in flight at a time: if the disk is stalling, piling up
        // further rounds would only queue more blocked background tasks.
        if self.external_check_in_flight {
            return;
        }
        let requests: Vec<ExternalCheckRequest> = self
            .tabs
            .iter()
            .filter_map(|tab| {
                ExternalCheckRequest::capture(tab.document_tab()?, &self.git_operations)
            })
            .collect();
        if requests.is_empty() {
            return;
        }
        self.external_check_in_flight = true;
        cx.spawn(async move |this, cx| {
            let outcomes = cx
                .background_spawn(async move {
                    requests
                        .into_iter()
                        .map(|request| {
                            let outcome = check_path_state(
                                &request.path,
                                request.known.as_ref(),
                                request.read_for_reload,
                            );
                            (request, outcome)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.external_check_in_flight = false;
                app.apply_external_check_outcomes(outcomes, cx);
            });
        })
        .detach();
    }

    /// UI-thread half of the external-change poll: re-locates each checked
    /// tab by its stable `recovery_id`, drops outcomes that went stale while
    /// the background check ran (tab closed, retargeted, or saved — its
    /// identity no longer matches the checked snapshot), and applies the rest
    /// with the same state transitions the old synchronous check performed.
    pub(super) fn apply_external_check_outcomes(
        &mut self,
        outcomes: Vec<(ExternalCheckRequest, ExternalCheckOutcome)>,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut changed = false;
        for (request, outcome) in outcomes {
            if self.ai_ui.locked_paths.contains(&request.path) {
                continue;
            }
            let Some(index) = self.tabs.iter().position(|tab| {
                tab.document_tab()
                    .is_some_and(|doc| doc.recovery_id == request.recovery_id)
            }) else {
                continue;
            };
            {
                let doc = &self.tabs[index];
                if doc.document.path() != Some(request.path.as_path())
                    || doc.document.disk_identity() != request.known.as_ref()
                    // An older "unchanged" result must not clear a newer save conflict.
                    || doc.save_conflict_generation != request.save_conflict_generation
                    || request
                        .repository_epoch
                        .as_ref()
                        .is_some_and(|epoch| !self.git_operations.read_epoch_is_current(epoch))
                {
                    continue;
                }
            }
            let previous = self.tabs[index].external_conflict;
            match outcome {
                ExternalCheckOutcome::Unchanged { refreshed } => {
                    let tab = &mut self.tabs[index];
                    if let Some(identity) = refreshed {
                        tab.document.record_disk_identity(identity, false);
                    }
                    tab.external_conflict = None;
                    if previous.is_some()
                        && index == self.active_tab
                        && [P0Msg::ExternalConflict, P0Msg::ExternalMissing]
                            .into_iter()
                            .any(|message| self.status.as_ref() == p0_t(self.language, message))
                    {
                        self.status = t(self.language, Msg::StatusReady).into();
                    }
                }
                ExternalCheckOutcome::Modified { reload } => match reload {
                    // Recheck eligibility after the background read. Instance and
                    // version staleness is decided (and journaled) by the
                    // checked boundary so a rejected reload stays attributable.
                    Some(Ok((text, identity))) if self.tabs[index].can_auto_reload() => {
                        tracing::debug!(
                            target: "markion::editing",
                            op = "reload_external_disk",
                            tab = index,
                            "clean document reloaded from disk"
                        );
                        self.release_tab_image_claims(index, cx);
                        let tab = &mut self.tabs[index];
                        // Generation-bound lifecycle replacement: the read ran
                        // off the UI thread, so it may complete after edits or
                        // a tab-slot replacement. The checked boundary rejects
                        // anything that no longer targets the exact document
                        // instance and version that was checked.
                        match tab.document.apply_external_reload_checked(
                            request.instance,
                            request.version,
                            text,
                            identity,
                        ) {
                            Ok(receipt) => {
                                tracing::debug!(
                                    target: "markion::editing",
                                    op = "reload_external_disk",
                                    sequence = receipt.sequence,
                                    after_version = receipt.after_version,
                                    "external reload accepted"
                                );
                            }
                            Err(rejection) => {
                                tracing::warn!(
                                    target: "markion::mutation",
                                    sequence = rejection.sequence,
                                    reason = ?rejection.reason,
                                    "external reload rejected; document preserved"
                                );
                                continue;
                            }
                        }
                        changed = true;
                        tab.external_conflict = None;
                        tab.selected_range = 0..0;
                        tab.selection_reversed = false;
                        tab.marked_range = None;
                        tab.undo_stack.clear();
                        tab.redo_stack.clear();
                        tab.reset_preview_list();
                        if index == self.active_tab {
                            self.status = p0_t(self.language, P0Msg::ExternalReloaded).into();
                        }
                    }
                    Some(Err(err)) if self.tabs[index].can_auto_reload() => {
                        self.tabs[index].external_conflict = Some(DiskState::Modified);
                        tracing::warn!(error = %err, "external file reload failed");
                    }
                    _ => {
                        self.tabs[index].external_conflict = Some(DiskState::Modified);
                        if index == self.active_tab && previous != Some(DiskState::Modified) {
                            self.status = p0_t(self.language, P0Msg::ExternalConflict).into();
                        }
                    }
                },
                ExternalCheckOutcome::Missing => {
                    self.tabs[index].external_conflict = Some(DiskState::Missing);
                    if index == self.active_tab && previous != Some(DiskState::Missing) {
                        self.status = p0_t(self.language, P0Msg::ExternalMissing).into();
                    }
                }
                ExternalCheckOutcome::Failed(err) => {
                    tracing::warn!(error = %err, "external file check failed");
                }
            }
            changed |= previous != self.tabs[index].external_conflict;
        }
        if changed {
            cx.notify();
        }
        changed
    }

    pub(super) fn arm_external_file_poll(&mut self, cx: &mut Context<Self>) {
        let interval = external_poll_interval(self.git_ui.window_active);
        self.external_poll = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(interval).await;
                if this
                    .update(cx, |app, cx| app.check_external_changes(cx))
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    pub(super) fn set_workspace_root(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        if self.startup_restore.is_some()
            && workspace_root_needs_reset(&self.workspace_root, self.file_tree.is_some(), &root)
        {
            self.startup_restore = None;
        }
        self.install_workspace_root(root, cx);
    }

    pub(super) fn install_workspace_root(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let root = comparable_document_path(&root);
        let root_changed =
            workspace_root_needs_reset(&self.workspace_root, self.file_tree.is_some(), &root);

        if root_changed {
            self.ai_ui.workspace_changed();
            self.invalidate_tree_projection();
            self.collapsed_tree_paths.clear();
            self.file_tree_needs_initial_collapse = true;
            self.selected_tree_path = None;
            (self.file_tree_list, self.file_tree_scroll) = tree_projection::scroll_handles();
            self.file_tree = Some(FileTree {
                root: root.clone(),
                entries: Vec::new(),
                show_hidden: self.show_hidden_files,
                show_code_files: self.show_code_files,
            });
        }

        self.workspace_root = root;
        self.sync_and_persist_session();
        self.sync_git_branch_context(cx);
        if root_changed {
            self.arm_file_tree_watch(cx);
        }
    }

    pub(super) fn update_workspace_root_from_document(&mut self, cx: &mut Context<Self>) {
        self.sync_git_branch_context(cx);
        let Some(document_path) = self.active_tab().path().map(Path::to_path_buf) else {
            return;
        };
        let current_root = self
            .file_tree
            .as_ref()
            .map(|_| self.workspace_root.as_path());
        let Some(next_root) = workspace_root_for_document(current_root, &document_path) else {
            return;
        };

        if self.file_tree.is_some()
            && scan_result_matches_workspace(&self.workspace_root, &next_root)
        {
            return;
        }

        self.set_workspace_root(next_root, cx);
        self.refresh_file_tree(cx);
    }

    pub(super) fn refresh_file_tree(&mut self, cx: &mut Context<Self>) {
        self.schedule_file_tree_scan(None, cx);
    }

    /// Scans the workspace on a background thread so the UI never blocks on a
    /// large directory tree. The previous synchronous scan was the dominant
    /// cause of the startup stall: it ran on the main thread during window
    /// creation and could walk tens of thousands of entries.
    pub(super) fn schedule_file_tree_scan(
        &mut self,
        opened_folder_display: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(generation) = self.file_tree_scan_gate.request() else {
            return;
        };
        self.spawn_file_tree_scan(generation, opened_folder_display, cx);
    }

    fn spawn_file_tree_scan(
        &mut self,
        generation: u64,
        opened_folder_display: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let requested_root = self.workspace_root.clone();
        let scan_root = requested_root.clone();
        let show_hidden = self.show_hidden_files;
        let show_code_files = self.show_code_files;
        cx.spawn(async move |this, cx| {
            // Run the filesystem traversal off the main thread.
            let scanned = cx
                .background_executor()
                .spawn(async move {
                    FileTree::scan_with_filters(&scan_root, show_hidden, show_code_files)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                let (generation_current, follow_up) = app.file_tree_scan_gate.finish(generation);
                let apply = generation_current
                    && file_tree_scan_should_apply(
                        generation,
                        app.file_tree_scan_gate.generation(),
                        &requested_root,
                        &app.workspace_root,
                    );
                if apply {
                    app.invalidate_tree_projection();
                    update_file_tree_collapse_state_from_scan(
                        &scanned,
                        &mut app.collapsed_tree_paths,
                        &mut app.file_tree_needs_initial_collapse,
                    );
                    match scanned {
                        Ok(tree) => {
                            app.file_tree = Some(tree);
                            if let Some(path) = opened_folder_display.as_deref() {
                                app.status = app.trf(Msg::StatusOpenedFolder, &[path]);
                            }
                            if app
                                .selected_tree_path
                                .as_ref()
                                .is_some_and(|path| !path.exists())
                            {
                                app.selected_tree_path = None;
                            }
                        }
                        Err(err) => {
                            app.status = app.trf(Msg::StatusOpenFolderFailed, &[&err.to_string()]);
                        }
                    }
                    cx.notify();
                }
                if let Some(next) = follow_up {
                    app.spawn_file_tree_scan(next, None, cx);
                }
            });
        })
        .detach();
    }

    /// Watch the open workspace. A failed watch falls back to a timed silent
    /// refresh. Neither path sets the manual-refresh status.
    pub(super) fn arm_file_tree_watch(&mut self, cx: &mut Context<Self>) {
        self.file_tree_watch_generation = self.file_tree_watch_generation.saturating_add(1);
        let generation = self.file_tree_watch_generation;
        // Drop the previous watcher even when it is asleep on a quiet root.
        self.file_tree_watch.take();
        if self.file_tree.is_none() {
            return;
        }
        let root = self.workspace_root.clone();
        let show_hidden = self.show_hidden_files;
        self.file_tree_watch = Some(cx.spawn(async move |this, cx| {
            let events = Arc::new(WorkspaceEvents::default());
            let signal = events.clone();
            let watch_root = root.clone();
            let watched = cx
                .background_executor()
                .spawn(async move {
                    let event_root = watch_root.clone();
                    let mut watcher = notify::recommended_watcher(
                        move |event: notify::Result<notify::Event>| {
                            // Errors fail open: a refresh is cheaper than a stale tree.
                            let relevant = event.as_ref().map_or(true, |event| {
                                file_tree_watch_event_is_relevant(event, &event_root, show_hidden)
                            });
                            let git = event.as_ref().map_or(true, |event| {
                                git_watch_event_is_relevant(event, &event_root)
                            });
                            let branch = git
                                && event.as_ref().map_or(true, |event| {
                                    event.paths.is_empty()
                                        || event.flag() == Some(notify::event::Flag::Rescan)
                                        || event.paths.iter().any(|path| {
                                            path.ends_with(".git") || path.ends_with(".git/HEAD")
                                        })
                                });
                            signal.signal(relevant, git, branch);
                        },
                    )?;
                    watcher.watch(&watch_root, notify::RecursiveMode::Recursive)?;
                    Ok::<_, notify::Error>(watcher)
                })
                .await;
            let _watcher = match watched {
                Ok(watcher) => {
                    let _ = this.update(cx, |app, _| {
                        if app.file_tree_watch_generation == generation {
                            app.git_ui.watcher_polling = false;
                        }
                    });
                    watcher
                }
                Err(_) => {
                    let _ = this.update(cx, |app, _| {
                        if app.file_tree_watch_generation == generation {
                            app.git_ui.watcher_polling = true;
                        }
                    });
                    loop {
                        cx.background_executor()
                            .timer(FILE_TREE_POLL_INTERVAL)
                            .await;
                        let still_current = this
                            .update(cx, |app, cx| {
                                if app.file_tree_watch_generation != generation {
                                    return false;
                                }
                                app.refresh_file_tree(cx);
                                true
                            })
                            .unwrap_or(false);
                        if !still_current {
                            break;
                        }
                    }
                    return;
                }
            };
            loop {
                // A platform watcher runs on a foreign thread. GPUI's deterministic
                // scheduler only permits wakes on the test thread. In that case
                // keep collecting the real events, but drain on the virtual clock
                // without registering a test waker with the OS callback.
                if !cx.is_test() {
                    events.ready.notified().await;
                }
                cx.background_executor()
                    .timer(FILE_TREE_WATCH_DEBOUNCE)
                    .await;
                let pending = events.drain();
                if pending == PendingRefresh::default() {
                    continue;
                }
                let current = this.update(cx, |app, cx| {
                    if app.file_tree_watch_generation != generation {
                        return false;
                    }
                    if pending.tree {
                        app.refresh_file_tree(cx);
                    }
                    if pending.git {
                        app.refresh_git_details(cx);
                    }
                    if pending.branch && app.git_ui.window_active {
                        app.refresh_git_branch_context(cx);
                    }
                    true
                });
                if !current.unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    pub(super) fn discard_current_recovery_file(&mut self) {
        if self.active_tab().is_image() {
            return;
        }
        if let Some(state) = self.active_tab_mut().document_tab_mut() {
            state.discard_recovery_state();
        }
    }

    pub(super) fn discard_all_tab_recovery_files(&mut self) {
        for tab in &mut self.tabs {
            if let Some(state) = tab.document_tab_mut() {
                state.discard_recovery_state();
            }
        }
    }

    /// Open `document` in a brand-new tab and make it active. Used by new
    /// untitled tabs and crash-recovery restore; filesystem-backed opens should
    /// go through the path helpers so already-open files can reuse their tab.
    pub(super) fn open_in_new_tab(&mut self, document: MarkdownDocument, cx: &mut Context<Self>) {
        let tab = self.editor_tab_for_document(document);
        self.open_tab_in_new_tab(tab, cx);
    }

    pub(super) fn open_image_in_new_tab(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let tab = self.editor_tab_for_image(path);
        self.open_tab_in_new_tab(tab, cx);
    }

    pub(super) fn open_tab_in_new_tab(&mut self, tab: EditorTab, cx: &mut Context<Self>) {
        if let (Some(restore), Some(path)) = (&mut self.startup_restore, tab.path()) {
            restore.consume(path);
        }
        self.dismiss_document_editing_overlays();
        let previous = self.active_tab;
        let opening_image = tab.is_image();
        self.remember_reading();
        // Opening a new tab leaves the previous one inactive — same dormancy
        // policy as switch_active_tab.
        if self.tabs[previous].is_document() {
            self.tabs[previous].finish_undo_capture();
            self.tabs[previous].preview_is_selecting = false;
            self.tabs[previous].clear_visual_caret_affinity();
            self.tabs[previous].marked_range = None;
        }
        if self.tabs[previous].is_document() && opening_image {
            self.release_tab_image_claims(previous, cx);
        } else {
            let released = self.tabs[previous].enter_dormant();
            let dropped = self.preview_image_cache.release_all(released.iter());
            for image in dropped {
                cx.drop_image(image, None);
            }
        }
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.tab_context_menu = None;
        if self.active_tab().is_image() {
            self.search_visible = false;
            self.replace_visible = false;
            self.search_focus = None;
            self.search_control_focus = None;
            self.link_editor = None;
            self.preview_context_menu = None;
            self.editor_context_menu = None;
        }
        if self.active_tab().is_document() {
            self.refresh_tab_search();
            self.center_cursor_if_typewriter();
        } else {
            self.search_matches.clear();
            self.current_search_index = None;
        }
        self.sync_git_branch_context(cx);
        self.reveal_active_tab_in_strip();
        cx.notify();
    }

    pub(super) fn editor_tab_for_document(&self, mut document: MarkdownDocument) -> EditorTab {
        document.set_punctuation_adjacent_bold(self.punctuation_adjacent_bold);
        let mut tab = EditorTab::new(document);
        tab.line_height = px(self.typography_metrics().editor_line_height);
        tab
    }

    pub(super) fn editor_tab_for_image(&self, path: PathBuf) -> EditorTab {
        EditorTab::new_image(path.clone(), PreviewImageKey::from_local_path(&path))
    }

    /// Replace the active tab's document in place: discard its recovery file,
    /// reset its selection/undo/scroll state, and load `document`. Used by
    /// File→New and File→Open (single-tab behaviour continuity).
    pub(super) fn replace_active_tab(
        &mut self,
        document: MarkdownDocument,
        cx: &mut Context<Self>,
    ) {
        let tab = self.editor_tab_for_document(document);
        self.replace_active_with_tab(tab, cx);
    }

    pub(super) fn replace_active_tab_with_image(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let tab = self.editor_tab_for_image(path);
        self.replace_active_with_tab(tab, cx);
    }

    pub(super) fn replace_active_with_tab(&mut self, tab: EditorTab, cx: &mut Context<Self>) {
        self.remember_reading();
        if let (Some(restore), Some(path)) = (&mut self.startup_restore, tab.path()) {
            restore.consume(path);
        }
        self.dismiss_document_editing_overlays();
        let active = self.active_tab;
        self.release_tab_image_claims(active, cx);
        if let Some(state) = self.tabs[active].document_tab_mut() {
            state.discard_recovery_state();
        }
        self.tabs[active] = tab;
        // The replaced tab no longer exists; any menu targeting it is stale.
        self.tab_context_menu = None;
        if self.active_tab().is_image() {
            self.search_visible = false;
            self.replace_visible = false;
            self.search_focus = None;
            self.search_control_focus = None;
            self.link_editor = None;
            self.preview_context_menu = None;
            self.editor_context_menu = None;
        }
        if self.active_tab().is_document() {
            self.refresh_tab_search();
            self.center_cursor_if_typewriter();
        } else {
            self.search_matches.clear();
            self.current_search_index = None;
        }
        self.sync_git_branch_context(cx);
        cx.notify();
    }

    pub(super) fn open_tree_file(
        &mut self,
        path: PathBuf,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Opening from the file tree follows the default open-target
        // preference: a safe-to-replace active tab (image or a clean
        // document, including a pristine untitled/welcome tab) is replaced
        // in place; a dirty document — named or untitled — appends a new
        // tab, so no dirty-guard prompt is ever needed here.
        self.open_tree_file_confirmed(path, cx);
    }

    pub(super) fn open_tree_file_confirmed(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let intent = self.default_open_intent();
        if let Err(error) = self.open_supported_path(path, intent, cx) {
            self.status = self.trf(Msg::StatusOpenFailed, &[&error]);
            cx.notify();
        }
    }

    /// The active tab's preview blocks, re-parsed only when typing has settled.
    ///
    /// Split/Read renders call this instead of `preview_blocks_shared()`
    /// directly. While keystrokes arrive faster than [`PREVIEW_DEBOUNCE`] it
    /// returns the blocks from the previous parse (so a keystroke's render does
    /// not pay a full-document parse), arms a timer that re-renders once the
    /// pause is long enough, and caps staleness at [`PREVIEW_MAX_STALE`] so the
    /// preview keeps moving during a continuous typing burst.
    ///
    /// The parse itself runs on a background thread (`spawn_preview_parse`), so
    /// the frames where it fires no longer stall the UI; renders between spawn
    /// and landing keep showing the previous blocks. Only the very first parse
    /// of a document is synchronous, so the pane never flashes empty.
    pub(super) fn preview_blocks_debounced(
        &mut self,
        cx: &mut Context<Self>,
    ) -> std::sync::Arc<Vec<PreviewBlock>> {
        let version = self.active_tab().document.version();
        let now = Instant::now();

        let tab = self.active_tab_mut();
        if version != tab.preview_seen_version {
            tab.preview_seen_version = version;
            tab.preview_changed_at = Some(now);
            tab.preview_debounce_generation = tab.preview_debounce_generation.wrapping_add(1);
            self.arm_preview_debounce(cx);
        }

        let tab = self.active_tab();
        if tab.preview_reflects_version == Some(version) {
            return tab.preview_list_blocks.clone();
        }
        if tab.preview_reflects_version.is_none() {
            // Nothing parsed yet (fresh/replaced document, or the first
            // Split/Read render): parse inline so this frame shows content
            // instead of a blank pane while a background parse runs.
            let blocks = self.active_tab().document.preview_blocks_shared();
            let tab = self.active_tab_mut();
            tab.preview_reflects_version = Some(version);
            tab.preview_reflects_at = Some(Instant::now());
            return blocks;
        }
        let since_change = tab.preview_changed_at.map(|at| now.duration_since(at));
        let since_parse = tab.preview_reflects_at.map(|at| now.duration_since(at));
        // One parse in flight at a time: while one runs, keep returning the
        // stale blocks; its landing notifies, and that render re-evaluates
        // whether the document moved on and another parse is due.
        if self.active_tab().preview_parse_inflight.is_none()
            && should_parse_preview_now(since_change, since_parse)
        {
            self.spawn_preview_parse(version, cx);
        }
        self.active_tab().preview_list_blocks.clone()
    }

    /// Parse the active tab's text on a background thread and fold the result
    /// back into the tab (and its document's derived caches) when it lands.
    /// The landing is matched to its tab by a globally unique task id rather
    /// than tab index — closing another tab shifts indices, and replacing the
    /// document clears the marker so a stale result is dropped, never applied.
    pub(super) fn spawn_preview_parse(&mut self, version: u64, cx: &mut Context<Self>) {
        let task_id = next_preview_parse_id();
        let text = self.active_tab().document.text().to_string();
        let punctuation_adjacent_bold = self.active_tab().document.punctuation_adjacent_bold();
        self.active_tab_mut().preview_parse_inflight = Some(task_id);
        cx.spawn(async move |this, cx| {
            let (blocks, headings) = cx
                .background_spawn(async move {
                    MarkdownDocument::derive_preview_and_outline_with_bold(
                        &text,
                        punctuation_adjacent_bold,
                    )
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                let Some(tab) = app
                    .tabs
                    .iter_mut()
                    .filter_map(EditorTab::document_tab_mut)
                    .find(|tab| tab.preview_parse_inflight == Some(task_id))
                else {
                    return;
                };
                tab.preview_parse_inflight = None;
                let blocks = std::sync::Arc::new(blocks);
                // Version-gated: refused if the document changed while the
                // parse ran. The blocks still go on screen (slightly stale
                // beats frozen mid-burst) and the version mismatch makes the
                // next render schedule a fresh parse.
                tab.document
                    .install_derived(version, blocks.clone(), headings);
                tab.preview_reflects_version = Some(version);
                tab.preview_reflects_at = Some(Instant::now());
                tab.sync_preview_list(&blocks);
                cx.notify();
            });
        })
        .detach();
    }

    /// Arm a timer that re-renders once the debounce window has passed with no
    /// further edits. Every edit bumps the tab's generation, so of the timers
    /// in flight only the one armed by the *latest* edit survives its
    /// generation check — earlier ones fire and do nothing.
    pub(super) fn arm_preview_debounce(&mut self, cx: &mut Context<Self>) {
        let instance = self.active_tab().document.instance_id();
        let generation = self.active_tab().preview_debounce_generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PREVIEW_DEBOUNCE).await;
            let _ = this.update(cx, |app, cx| {
                // Closing another tab can shift the index, and an image can
                // replace the document while the timer is pending.
                let Some(tab) = app
                    .tabs
                    .get(app.active_tab)
                    .and_then(EditorTab::document_tab)
                else {
                    return;
                };
                if tab.document.instance_id() != instance
                    || tab.preview_debounce_generation != generation
                {
                    return;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn schedule_autosave(&mut self, cx: &mut Context<Self>) {
        if self.active_tab().is_image() {
            return;
        }
        // Bump the generation even when disabled so a pending timer from a
        // previous schedule is invalidated.
        let recovery_id = self.active_tab().recovery_id;
        let autosave_enabled = self.auto_save_preferences.enabled;
        let delay = Duration::from_secs(self.auto_save_preferences.delay_secs.max(1));
        let recovery_dir = self.recovery_dir.clone();
        let tab = self.active_tab_mut();
        tab.autosave_generation = tab.autosave_generation.wrapping_add(1);
        if !autosave_enabled {
            return;
        }
        let generation = tab.autosave_generation;

        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |app, cx| {
                app.run_due_autosave(recovery_id, generation, recovery_dir, cx);
            });
        })
        .detach();
    }

    /// Fires one due autosave: validates the tab, captures the snapshot, and
    /// hands the disk work (recovery snapshot + destination save) to the
    /// background executor, so a stalled write can no longer freeze the UI
    /// mid-typing. Kept separate from scheduling so tests can exercise the
    /// generation and tab-identity checks directly.
    pub(super) fn run_due_autosave(
        &mut self,
        recovery_id: u64,
        generation: u64,
        recovery_dir: PathBuf,
        cx: &mut Context<Self>,
    ) {
        // Re-locate by stable identity because closing another tab may have
        // shifted the scheduled tab's index.
        let Some(active_index) = self.tabs.iter().position(|tab| {
            tab.document_tab()
                .is_some_and(|document| document.recovery_id == recovery_id)
        }) else {
            return;
        };
        let Some(tab) = self.tabs.get(active_index) else {
            return;
        };
        if tab.is_image() || tab.autosave_generation != generation || !tab.document.is_dirty() {
            return;
        }
        // Live preedit temporarily occupies the canonical source. A candidate
        // pause must not put it into a recovery snapshot or the destination.
        // Re-arm even for IMEs that finish by unmarking without another edit.
        if tab
            .marked_range
            .as_ref()
            .is_some_and(|range| !range.is_empty())
        {
            if active_index == self.active_tab {
                self.schedule_autosave(cx);
            }
            return;
        }
        if tab
            .path()
            .is_some_and(|path| self.ai_ui.locked_paths.contains(path))
        {
            return;
        }

        let tab = &mut self.tabs[active_index];
        // One write per tab at a time; when the running one lands, its apply
        // step re-arms if the document is dirty again.
        if tab.autosave_in_flight {
            return;
        }
        tab.autosave_in_flight = true;
        let gate = Arc::new(AutosaveGate::default());
        tab.autosave_gate = Some(gate.clone());
        let mut request = AutosaveRequest {
            recovery_id: tab.recovery_id,
            generation,
            path: tab.document.path().map(Path::to_path_buf),
            known: tab.document.disk_identity().cloned(),
            text: tab.document.text().to_string(),
            previous_recovery: tab.last_recovery_file.clone(),
            silent_save: self.auto_save_preferences.silent_save,
            write_admission: None,
            repository_epoch: None,
            gate,
        };
        if request.silent_save
            && let Some(path) = request.path.as_ref()
        {
            match self.git_operations.try_write(path) {
                Ok(admission) => {
                    request.repository_epoch = self.git_operations.capture_read_epoch(path);
                    request.write_admission = Some(admission);
                }
                Err(_) => request.silent_save = false,
            }
        }
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_spawn(async move { run_autosave(&recovery_dir, request) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.apply_autosave_outcome(outcome, cx);
            });
        })
        .detach();
    }

    /// UI-thread half of an autosave: re-locates the tab by `recovery_id`,
    /// records what the background stage did to disk, and clears the dirty
    /// flag only when no edits raced the write (`generation` unchanged). The
    /// saved identity is recorded even when edits did race — the file now
    /// holds our own snapshot, and without the identity the external-change
    /// poll would mistake that write for a foreign modification.
    pub(super) fn apply_autosave_outcome(
        &mut self,
        outcome: AutosaveCompletion,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.tabs.iter().position(|tab| {
            tab.document_tab()
                .is_some_and(|doc| doc.recovery_id == outcome.recovery_id)
        }) else {
            return;
        };
        // Cancellation also retires the in-flight flag. An older completion
        // must not clear a new autosave started after the explicit save.
        if outcome.gate.is_cancelled() {
            return;
        }
        let language = self.language;
        if let Some(state) = self.tabs[index].document_tab_mut()
            && state
                .autosave_gate
                .as_ref()
                .is_some_and(|gate| Arc::ptr_eq(gate, &outcome.gate))
        {
            state.autosave_gate = None;
        }
        if outcome
            .repository_epoch
            .as_ref()
            .is_some_and(|epoch| !self.git_operations.write_epoch_is_current(epoch))
        {
            let tab = &mut self.tabs[index];
            tab.autosave_in_flight = false;
            // A rejected disk identity does not invalidate the copy of the
            // draft. Reuse that owned path on the next attempt.
            if tab.is_dirty()
                && tab.last_recovery_file.is_none()
                && let AutosaveOutcome::RecoveryOnly { recovery }
                | AutosaveOutcome::SaveFailed { recovery, .. } = outcome.result
            {
                tab.last_recovery_file = Some(recovery);
            }
            if index == self.active_tab && tab.is_dirty() {
                self.schedule_autosave(cx);
            }
            cx.notify();
            return;
        }
        let status;
        {
            let tab = &mut self.tabs[index];
            tab.autosave_in_flight = false;
            match &outcome.result {
                AutosaveOutcome::RecoveryFailed { error }
                | AutosaveOutcome::SaveFailed { error, .. } => {
                    tab.last_save_error = Some(error.to_string())
                }
                AutosaveOutcome::Saved { .. } => tab.last_save_error = None,
                _ => {}
            }
            status = match outcome.result {
                AutosaveOutcome::Cancelled => return,
                AutosaveOutcome::RecoveryFailed { error } => {
                    tracing::warn!(error = %error, "recovery snapshot failed");
                    tf(language, Msg::StatusAutoSaveFailed, &[&error])
                }
                AutosaveOutcome::RecoveryOnly { recovery } => {
                    let status = tf(
                        language,
                        Msg::StatusRecoverySaved,
                        &[&recovery.display().to_string()],
                    );
                    tab.last_recovery_file = Some(recovery);
                    status
                }
                AutosaveOutcome::Saved { path, identity } => {
                    tab.last_recovery_file = None;
                    let clean = tab.autosave_generation == outcome.generation;
                    tab.document.record_disk_identity(identity, clean);
                    tf(
                        language,
                        Msg::StatusAutoSaved,
                        &[&path.display().to_string()],
                    )
                }
                AutosaveOutcome::SaveFailed {
                    recovery,
                    external_conflict,
                    error,
                } => {
                    tab.last_recovery_file = Some(recovery);
                    if external_conflict {
                        tab.record_save_conflict();
                    }
                    tracing::warn!(error = %error, "auto-save failed after recovery");
                    tf(language, Msg::StatusAutoSaveFailed, &[&error])
                }
            };
        }
        if index == self.active_tab {
            self.status = status.into();
        }
        // Edits that raced the write (generation advanced past the captured
        // one) may have had their own timer fire into the in-flight skip;
        // give them a fresh pass. An untitled document that stayed dirty
        // without new edits must NOT re-arm here, or recovery snapshots
        // would rewrite in a permanent loop.
        if index == self.active_tab
            && self.tabs[index].is_dirty()
            && self.tabs[index].autosave_generation != outcome.generation
        {
            self.schedule_autosave(cx);
        }
        cx.notify();
    }

    pub(super) fn search_options(&self) -> SearchOptions {
        SearchOptions {
            query: self.search_query.buffer.clone(),
            case_sensitive: self.search_case_sensitive,
            regex: self.search_regex,
        }
    }

    fn schedule_edit_search_refresh(&mut self, cx: &mut Context<Self>) {
        if !self.search_visible
            || self.search_query.buffer.is_empty()
            || self.active_tab().document.text().len() < 64 * 1024
            || matches!(self.rendered_view_mode(), ViewMode::Read)
        {
            self.refresh_search_matches();
            return;
        }
        self.search_debounce_generation = self.search_debounce_generation.wrapping_add(1);
        let generation = self.search_debounce_generation;
        let target = self.active_document_target();
        self.search_matches.clear();
        self.current_search_index = None;
        self.search_generation = None;
        self.search_result = SearchResultState::Idle;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let work = this
                .update(cx, |app, _| {
                    if app.active_tab().is_image()
                        || app.search_debounce_generation != generation
                        || app.active_document_target() != target
                        || !app.search_visible
                        || matches!(app.rendered_view_mode(), ViewMode::Read)
                    {
                        return None;
                    }
                    let key = SearchGenerationKey {
                        document: target.0,
                        document_version: target.1,
                        domain: SearchDomain::Source,
                        query: app.search_query.buffer.clone(),
                        case_sensitive: app.search_case_sensitive,
                        regex: app.search_regex,
                    };
                    Some((app.active_tab().document.clone(), app.search_options(), key))
                })
                .ok()
                .flatten();
            let Some((document, options, key)) = work else {
                return;
            };
            let matches = cx
                .background_spawn(async move {
                    document
                        .find_matches(&options)
                        .map(|matches| matches.into_iter().map(SearchTarget::Source).collect())
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.active_tab().is_document()
                    && app.search_debounce_generation == generation
                    && app.active_document_target() == target
                    && app.search_visible
                    && app.search_query.buffer == key.query
                    && app.search_case_sensitive == key.case_sensitive
                    && app.search_regex == key.regex
                {
                    app.replace_visible = app.search_form == SearchPanelForm::Replace;
                    app.install_search_matches(key, matches);
                    if app.search_focus == Some(SearchField::Find)
                        && let Some(index) = app.current_search_index
                    {
                        app.select_search_match(index, cx);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn refresh_tab_search(&mut self) {
        self.refresh_search_matches();
        // Refresh the feedback without selecting a match or moving the
        // restored caret and viewport of the destination document.
        if self.search_visible && !self.search_query.buffer.is_empty() {
            self.status = self.search_summary().into();
        }
    }

    pub(super) fn refresh_search_matches(&mut self) {
        self.search_debounce_generation = self.search_debounce_generation.wrapping_add(1);
        if !self.search_visible {
            self.search_matches.clear();
            self.current_search_index = None;
            self.search_result = SearchResultState::Idle;
            self.search_generation = None;
            return;
        }

        if self.search_query.buffer.is_empty() {
            self.search_matches.clear();
            self.current_search_index = None;
            self.search_result = SearchResultState::Idle;
            self.search_generation = None;
            return;
        }

        let domain = if matches!(self.rendered_view_mode(), ViewMode::Read) {
            SearchDomain::ReadPreview
        } else {
            SearchDomain::Source
        };
        self.replace_visible =
            self.search_form == SearchPanelForm::Replace && domain == SearchDomain::Source;
        let version = self.active_tab().document.version();
        let key = SearchGenerationKey {
            document: self.active_tab().document.instance_id(),
            document_version: version,
            domain,
            query: self.search_query.buffer.clone(),
            case_sensitive: self.search_case_sensitive,
            regex: self.search_regex,
        };
        if self.search_generation.as_ref() == Some(&key) {
            return;
        }

        if domain == SearchDomain::ReadPreview
            && self.active_tab().preview_reflects_version != Some(version)
        {
            self.search_matches.clear();
            self.current_search_index = None;
            self.search_result = SearchResultState::PendingPreview;
            // Do not retain the generation: installation of current-version
            // cached blocks must cause the same query to run again.
            self.search_generation = None;
            return;
        }

        let options = self.search_options();
        let matches = match domain {
            SearchDomain::Source => {
                self.active_tab()
                    .document
                    .find_matches(&options)
                    .map(|matches| {
                        matches
                            .into_iter()
                            .map(SearchTarget::Source)
                            .collect::<Vec<_>>()
                    })
            }
            SearchDomain::ReadPreview => SearchPattern::compile(&options).map(|pattern| {
                preview_search_matches(&self.active_tab().preview_list_blocks, &pattern)
                    .into_iter()
                    .map(SearchTarget::ReadPreview)
                    .collect()
            }),
        };

        self.install_search_matches(key, matches);
    }

    fn install_search_matches(
        &mut self,
        key: SearchGenerationKey,
        matches: Result<Vec<SearchTarget>, markion::SearchError>,
    ) {
        let domain = key.domain;
        self.search_generation = Some(key);
        let was_pending = self.search_result == SearchResultState::PendingPreview
            && self.status.as_ref() == t(self.language, Msg::SearchUpdating);
        match matches {
            Ok(matches) if matches.is_empty() => {
                self.search_matches.clear();
                self.current_search_index = None;
                self.search_result = SearchResultState::NoMatches;
            }
            Ok(matches) => {
                let origin = match domain {
                    SearchDomain::Source => self.cursor_offset(),
                    SearchDomain::ReadPreview => {
                        self.active_tab().preview_list.logical_scroll_top().item_ix
                    }
                };
                let current = matches
                    .iter()
                    .position(|target| match target {
                        SearchTarget::Source(found) => found.range.start >= origin,
                        SearchTarget::ReadPreview(found) => found.block_index >= origin,
                    })
                    .unwrap_or(0);
                self.search_matches = matches;
                self.current_search_index = Some(current);
                self.search_result = SearchResultState::Ready;
            }
            Err(err) => {
                self.search_matches.clear();
                self.current_search_index = None;
                self.search_result = SearchResultState::InvalidPattern(err.message().to_string());
                self.status = self.trf(Msg::StatusFindFailed, &[err.message()]);
            }
        }
        if was_pending {
            self.status = self.search_summary().into();
        }
    }

    pub(super) fn close_search_overlay(&mut self, cx: &mut Context<Self>) {
        hide_search_overlay_state(
            &mut self.search_visible,
            &mut self.replace_visible,
            &mut self.search_focus,
            &mut self.input_marked_len,
        );
        self.search_control_focus = None;
        self.search_field_bounds = [None; 13];
        self.search_query.marked_range = None;
        self.replace_text.marked_range = None;
        self.refresh_search_matches();
        cx.notify();
    }

    pub(super) fn select_search_match(&mut self, index: usize, cx: &mut Context<Self>) {
        self.note_read_navigation();
        if let Some(found) = self.search_matches.get(index).cloned() {
            self.current_search_index = Some(index);
            match found {
                SearchTarget::Source(found) => {
                    self.reveal_visual_code_at(found.range.start);
                    if !found.range.is_empty() {
                        self.reveal_visual_code_at(found.range.end - 1);
                    }
                    let tab = self.active_tab_mut();
                    tab.structured_selection = None;
                    tab.cell_drag_anchor = None;
                    tab.finish_undo_capture();
                    if let Some(dormant) = tab.dormant_visual_state.as_mut() {
                        dormant.selection = None;
                    }
                    tab.selected_range = found.range.clone();
                    tab.selection_reversed = false;
                    tab.marked_range = None;
                    tab.visual_cursor_reveal_pending = true;
                    tab.visual_caret_bounds = None;
                    match self.rendered_view_mode() {
                        ViewMode::VisualEdit => {
                            let blocks = self.active_tab().document.visual_blocks_shared();
                            let active_end =
                                found.range.end.saturating_sub(1).max(found.range.start);
                            if let Some(item_ix) = visual_block_index_for_offset(
                                &blocks,
                                active_end,
                                self.active_tab().document.text().len(),
                            ) {
                                self.active_tab().visual_list.scroll_to_reveal_item(item_ix);
                            }
                        }
                        ViewMode::Edit | ViewMode::Split => {
                            self.scroll_editor_to_offset(found.range.end);
                        }
                        ViewMode::Read => {}
                    }
                    self.status = self.trf(
                        Msg::StatusMatchPosition,
                        &[
                            &(index + 1).to_string(),
                            &self.search_matches.len().to_string(),
                            &found.line.to_string(),
                            &found.column.to_string(),
                        ],
                    );
                }
                SearchTarget::ReadPreview(found) => {
                    let list = &self.active_tab().preview_list;
                    if list.bounds_for_item(found.block_index).is_none() {
                        list.scroll_to(gpui::ListOffset {
                            item_ix: found.block_index,
                            offset_in_item: px(0.),
                        });
                    } else {
                        list.scroll_to_reveal_item(found.block_index);
                    }
                    self.status = self.trf(
                        Msg::StatusMatches,
                        &[&self.search_matches.len().to_string()],
                    );
                }
            }
            cx.notify();
        }
    }

    pub(super) fn jump_to_offset(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.note_read_navigation();
        self.active_tab_mut().reading_checked = true;
        self.active_tab_mut().return_position = None;
        let offset = clamp_to_text_boundary(self.active_tab().document.text(), offset);
        self.reveal_visual_code_at(offset);
        let tab = self.active_tab_mut();
        tab.structured_selection = None;
        tab.selected_range = offset..offset;
        tab.selection_reversed = false;
        tab.marked_range = None;
        tab.visual_cursor_reveal_pending = true;
        tab.visual_caret_bounds = None;
        self.scroll_editor_to_offset(offset);
        self.status = t(self.language, Msg::StatusJumpedToHeading).into();
        cx.notify();
    }

    /// Navigate to an outline heading while preserving the canonical source
    /// position used by active-section highlighting and later mode switches.
    /// Read mode additionally moves its visible virtualized preview to the
    /// exact heading block. Visual Edit top-aligns the heading block: the
    /// generic cursor reveal only scrolls minimally, which places headings
    /// below the viewport at the pane bottom instead of its top. All other
    /// modes retain `jump_to_offset` behavior.
    pub(super) fn navigate_to_outline_heading(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.record_return_place();
        let offset = clamp_to_text_boundary(self.active_tab().document.text(), offset);
        self.jump_to_offset(offset, cx);
        match self.rendered_view_mode() {
            ViewMode::Read => {
                self.active_tab_mut().read_outline_jump = Some(offset);
                let target = preview_heading_index_for_source_offset(
                    &self.active_tab().preview_list_blocks,
                    offset,
                );
                if let Some(item_ix) = target {
                    self.active_tab().preview_list.scroll_to(gpui::ListOffset {
                        item_ix,
                        offset_in_item: px(0.),
                    });
                }
            }
            ViewMode::VisualEdit => {
                let tab = self.active_tab();
                let blocks = tab.document.visual_blocks_shared();
                let text_len = tab.document.text().len();
                let target = visual_block_index_for_offset(&blocks, offset, text_len);
                if let Some(item_ix) = target {
                    self.active_tab().visual_list.scroll_to(gpui::ListOffset {
                        item_ix,
                        offset_in_item: px(0.),
                    });
                }
            }
            _ => {}
        }
    }

    /// Toggle one disclosure node in the active document's session-only
    /// outline state. Image tabs deliberately have no corresponding state.
    pub(super) fn toggle_outline_section(&mut self, key: OutlineNodeKey, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab().document_tab() else {
            return;
        };
        if tab.toggle_outline_node(key).is_some() {
            cx.notify();
        }
    }

    pub(super) fn scroll_editor_to_offset(&mut self, offset: usize) {
        self.active_tab_mut().scroll_editor_to_offset(offset);
    }

    pub(super) fn center_cursor_if_typewriter(&mut self) {
        let surface = match self.rendered_view_mode() {
            ViewMode::Edit | ViewMode::Split => Some(TypewriterSurface::Source),
            ViewMode::VisualEdit => Some(TypewriterSurface::Visual),
            ViewMode::Read => None,
        };
        let enabled = self.typewriter_mode;
        let Some(tab) = self.active_tab_mut().document_tab_mut() else {
            return;
        };
        if enabled {
            if let Some(surface) = surface {
                tab.request_typewriter_recenter(surface);
            } else {
                tab.clear_typewriter_recenter();
            }
        } else {
            tab.clear_typewriter_recenter();
        }
    }

    pub(super) fn current_preferences(&self) -> AppPreferences {
        AppPreferences {
            theme: self.manual_theme.clone(),
            custom_theme: self.manual_custom_theme.clone(),
            follow_system_appearance: self.follow_system_appearance,
            system_light_theme: self.system_light_theme.clone(),
            system_dark_theme: self.system_dark_theme.clone(),
            focus_mode: self.focus_mode,
            typewriter_mode: self.typewriter_mode,
            code_line_numbers: self.code_line_numbers,
            visual_source_lines: self.visual_source_lines,
            read_outline_follows_scroll: self.read_outline_follows_scroll,
            code_theme: self.code_theme,
            code_long_line_wrap: self.code_long_line_wrap,
            visual_code_folding: self.visual_code_folding,
            code_font_size: self.code_font_size,
            preview_adaptive_width: self.preview_adaptive_width,
            reading_measure: self.reading_measure,
            editor_font_size: self.editor_font_size,
            rendered_font_size: self.rendered_font_size,
            paragraph_spacing: self.paragraph_spacing,
            line_spacing: self.line_spacing,
            editor_font_family: self.editor_font_family.clone(),
            rendered_font_family: self.rendered_font_family.clone(),
            code_font_family: self.code_font_family.clone(),
            heading_menu_max_level: self.heading_menu_max_level,
            compact_interface: self.compact_interface,
            compact_translucency: self.compact_translucency,
            interface_zoom: self.interface_zoom,
            sync_scroll: self.sync_scroll,
            show_hidden_files: self.show_hidden_files,
            show_code_files: self.show_code_files,
            stable_visual_inline: self.stable_visual_inline,
            selection_toolbar_enabled: self.selection_toolbar_enabled,
            punctuation_adjacent_bold: self.punctuation_adjacent_bold,
            block_handle_menu: self.block_handle_menu,
            slash_commands_enabled: self.slash_commands_enabled,
            open_in_current_tab: self.open_in_current_tab,
            single_instance: self.single_instance,
            markdown_auto_pair: self.markdown_auto_pair,
            sidebar_visible: self.sidebar_visibility_override,
            sidebar_tab: self.sidebar_tab,
            outline_position: self.outline_position,
            outline_visible: self.outline_visible,
            language: self.language.code().to_string(),
            startup: self.startup.clone(),
            check_for_updates_on_startup: self.check_for_updates_on_startup,
            automatically_download_updates: self.automatically_download_updates,
            last_update_check: self.last_update_check.clone(),
            auto_save: self.auto_save_preferences,
            git: self.git_preferences.clone(),
            export: self.export_preferences.clone(),
            code_blocks: self.code_block_preferences.clone(),
            images: self.image_preferences.clone(),
            ai: self.ai_preferences.clone(),
            shortcut_overrides: self.shortcut_overrides.clone(),
        }
    }

    /// Translate a static UI message in the active language.
    pub(super) fn tr(&self, msg: Msg) -> &'static str {
        t(self.language, msg)
    }

    /// Translate a templated UI message with positional arguments.
    pub(super) fn trf(&self, msg: Msg, args: &[&str]) -> SharedString {
        tf(self.language, msg, args).into()
    }

    /// All themes the Preferences panel can offer: built-ins first (in their
    /// canonical order), then user-loaded `.theme` files.
    pub(super) fn available_themes(&self) -> Vec<ThemeDefinition> {
        let mut themes = builtin_theme_definitions();
        for custom in &self.custom_themes {
            // Skip a user theme that shadows a built-in name — built-ins win
            // so the legacy name-to-palette mapping stays stable.
            if !themes
                .iter()
                .any(|theme| theme.name.eq_ignore_ascii_case(&custom.name))
            {
                themes.push(custom.clone());
            }
        }
        themes
    }

    /// Resolve the active theme definition by `selected_theme_name`, checking
    /// built-ins first, then custom themes, then falling back to Paper.
    pub(super) fn active_theme_definition(&self) -> ThemeDefinition {
        Self::resolve_theme_definition(&self.selected_theme_name, &self.custom_themes)
    }

    pub(super) fn configured_theme_name<'a>(
        theme: &'a str,
        custom_theme: Option<&'a str>,
        custom_themes: &[ThemeDefinition],
    ) -> &'a str {
        custom_theme
            .filter(|name| custom_themes.iter().any(|theme| theme.name == *name))
            .unwrap_or(theme)
            .trim()
    }

    fn resolve_theme_definition(name: &str, custom_themes: &[ThemeDefinition]) -> ThemeDefinition {
        Self::resolve_theme_definition_with_fallback(
            name,
            custom_themes,
            DEFAULT_SYSTEM_LIGHT_THEME,
        )
    }

    pub(super) fn resolve_theme_definition_with_fallback(
        name: &str,
        custom_themes: &[ThemeDefinition],
        fallback_name: &str,
    ) -> ThemeDefinition {
        let builtins = builtin_theme_definitions();
        let trimmed = name.trim();
        builtins
            .iter()
            .find(|theme| theme.name.eq_ignore_ascii_case(trimmed))
            .or_else(|| {
                custom_themes
                    .iter()
                    .find(|theme| theme.name.eq_ignore_ascii_case(trimmed))
            })
            .or_else(|| {
                builtins
                    .iter()
                    .find(|theme| theme.name.eq_ignore_ascii_case(fallback_name))
            })
            .cloned()
            .unwrap_or_else(|| {
                builtins
                    .into_iter()
                    .next()
                    .expect("builtin theme table is non-empty")
            })
    }

    pub(super) fn palette(&self) -> ThemePalette {
        self.theme_palette
    }

    pub(super) fn set_theme_selection(&mut self, name: &str) {
        self.set_theme_selection_with_fallback(name, DEFAULT_SYSTEM_LIGHT_THEME);
    }

    pub(super) fn set_theme_selection_with_fallback(&mut self, name: &str, fallback_name: &str) {
        let resolved =
            Self::resolve_theme_definition_with_fallback(name, &self.custom_themes, fallback_name);
        self.theme = AppTheme::from_name(&resolved.name).unwrap_or(AppTheme::Paper);
        self.theme_palette = theme_palette_from_definition(&resolved);
        self.selected_theme_name = resolved.name;
    }

    /// Select a manual theme from a swatch or Cycle Theme.
    pub(super) fn apply_theme_by_name(&mut self, name: &str, cx: &mut Context<Self>) {
        self.follow_system_appearance = false;
        self.apply_effective_theme(name);
        if builtin_theme_definitions()
            .iter()
            .any(|theme| theme.name == self.selected_theme_name)
        {
            self.manual_theme = self.selected_theme_name.clone();
            self.manual_custom_theme = None;
        } else {
            self.manual_theme = AppTheme::Paper.name().to_owned();
            self.manual_custom_theme = Some(self.selected_theme_name.clone());
        }
        self.status = self.trf(Msg::StatusTheme, &[&self.theme_label()]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn apply_effective_theme(&mut self, name: &str) {
        self.apply_effective_theme_with_fallback(name, DEFAULT_SYSTEM_LIGHT_THEME);
    }

    pub(super) fn apply_effective_theme_with_fallback(&mut self, name: &str, fallback_name: &str) {
        self.set_theme_selection_with_fallback(name, fallback_name);
        // A new theme may carry different `[fonts]` contributions; re-resolve
        // and invalidate typography only when an effective family changed.
        let previous_fonts = self.resolved_font_families.clone();
        if self.recompute_resolved_font_families() != previous_fonts {
            self.refresh_typography_measurements(true, true);
        }
    }

    pub(super) fn persist_preferences(&mut self) {
        // An independent window may have changed external routing since we
        // loaded preferences. Only its own toggle and Reset change that value.
        self.reload_single_instance_preference();
        self.persist_preferences_with_open_routing();
    }

    pub(super) fn reload_single_instance_preference(&mut self) {
        if cfg!(test) && self.preferences_path == default_preferences_path() {
            return;
        }
        if let Ok(preferences) = load_app_preferences(&self.preferences_path) {
            self.single_instance = preferences.single_instance;
        }
    }

    pub(super) fn persist_preferences_with_open_routing(&mut self) {
        if cfg!(test) && self.preferences_path == default_preferences_path() {
            return;
        }
        if let Err(err) = save_app_preferences(&self.preferences_path, &self.current_preferences())
        {
            self.status = self.trf(Msg::StatusPreferencesSaveFailed, &[&err.to_string()]);
        }
    }

    /// Snapshot open path-backed in-root tabs / workspace root into `self.session`
    /// and write `session.toml`. Best-effort: failures are logged.
    pub(super) fn sync_and_persist_session(&mut self) {
        if self.file_tree.is_some() {
            let root = comparable_document_path(&self.workspace_root);
            let mut open_files: Vec<PathBuf> = self
                .tabs
                .iter()
                .filter_map(|tab| tab.path())
                .map(comparable_document_path)
                .filter(|path| path_is_within_workspace(&root, path))
                .collect();
            if let Some(restore) = &self.startup_restore {
                restore.include_pending(&root, &mut open_files);
            }
            let active_file = self
                .active_tab()
                .path()
                .map(comparable_document_path)
                .filter(|path| open_files.iter().any(|open| open == path));
            self.session.set_current_workspace(WorkspaceSnapshot::new(
                root,
                open_files,
                active_file,
            ));
        }
        self.persist_session();
    }

    pub(super) fn persist_session(&mut self) {
        if cfg!(test) {
            return;
        }
        if let Err(err) = save_session_state(&self.session_path, &self.session) {
            tracing::warn!(error = %err, "failed to save session.toml");
        }
    }

    /// Record a Markdown path in the recent-files list and persist session.
    pub(super) fn record_recent_path(&mut self, path: &Path) {
        let path = comparable_document_path(path);
        self.session.touch_recent(path);
        self.sync_and_persist_session();
    }

    /// Open one snapshot path for restore/switch. Reuses an already-open tab.
    /// Only the first previously absent path may replace a clean active tab;
    /// that opportunity is consumed even when a dirty tab must be retained.
    pub(super) fn open_restored_snapshot_path(
        &mut self,
        path: PathBuf,
        replaced_initial: &mut bool,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if self.focus_existing_tab_for_path(&path, cx) {
            return Ok(());
        }

        let replace_initial = !*replaced_initial;
        *replaced_initial = true;

        if image_extension_supported(&path) {
            if replace_initial && self.active_tab().is_safe_to_replace() {
                self.replace_active_tab_with_image(path, cx);
            } else {
                self.open_image_in_new_tab(path, cx);
            }
            return Ok(());
        }

        if is_openable_text_path(&path) {
            let document = MarkdownDocument::open(&path).map_err(|error| error.to_string())?;
            if replace_initial && !self.active_tab().is_dirty() && self.active_tab().is_document() {
                self.replace_active_tab(document, cx);
            } else {
                self.open_in_new_tab(document, cx);
            }
            return Ok(());
        }

        Err(format!("unsupported session path: {}", path.display()))
    }

    /// Explicit workspace switch: snapshot current, close clean tabs, keep dirty
    /// tabs, open the target folder's last path-backed list. No dirty prompt.
    pub(super) fn switch_to_workspace(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let root = comparable_document_path(&root);
        let display_path = root.display().to_string();

        if self.file_tree.is_some() && scan_result_matches_workspace(&self.workspace_root, &root) {
            self.close_workspace_switcher();
            cx.notify();
            return;
        }

        if !root.is_dir() {
            self.session.remove_workspace(&root);
            self.persist_session();
            self.close_workspace_switcher();
            self.status = self.trf(Msg::StatusWorkspaceFolderMissing, &[&display_path]);
            cx.notify();
            return;
        }

        self.remember_reading();
        self.sync_and_persist_session();

        self.startup_restore = None;
        let snapshot = self
            .session
            .workspaces
            .iter()
            .find(|entry| entry.root == root)
            .cloned()
            .unwrap_or_else(|| WorkspaceSnapshot::new(root.clone(), Vec::new(), None));

        let clean_targets: Vec<TabContextTarget> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, tab)| !tab.is_dirty())
            .map(|(index, tab)| TabContextTarget::capture(index, tab))
            .collect();
        if !clean_targets.is_empty() {
            self.remove_tabs_by_identity(&clean_targets, cx);
        }
        if self.tabs.is_empty() {
            self.tabs
                .push(self.editor_tab_for_document(MarkdownDocument::new()));
            self.active_tab = 0;
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.set_workspace_root(root.clone(), cx);

        let surviving: Vec<PathBuf> = snapshot
            .open_files
            .iter()
            .filter(|path| {
                path.is_file() && (is_openable_text_path(path) || image_extension_supported(path))
            })
            .cloned()
            .collect();
        let active_file = snapshot
            .active_file
            .as_ref()
            .filter(|path| surviving.iter().any(|open| open == *path))
            .cloned();

        let only_pristine_welcome = self.tabs.len() == 1
            && self.active_tab().is_document()
            && !self.active_tab().is_dirty()
            && self.active_tab().path().is_none();
        let mut replaced_initial = only_pristine_welcome;

        if surviving.is_empty() {
            if !self.tabs.iter().any(|tab| tab.is_dirty()) {
                // All previous tabs were clean and closed; keep or create welcome.
                if self.tabs.is_empty()
                    || !(self.tabs.len() == 1
                        && self.active_tab().path().is_none()
                        && !self.active_tab().is_dirty())
                {
                    self.tabs.clear();
                    self.tabs
                        .push(self.editor_tab_for_document(MarkdownDocument::new()));
                    self.active_tab = 0;
                }
            }
        } else {
            for path in &surviving {
                if let Err(err) =
                    self.open_restored_snapshot_path(path.clone(), &mut replaced_initial, cx)
                {
                    tracing::warn!(path = ?path, error = %err, "workspace switch skipped file");
                }
            }
            // Drop a leftover pristine welcome if we opened real files.
            if self.tabs.len() > 1 {
                let welcome_indexes: Vec<usize> = self
                    .tabs
                    .iter()
                    .enumerate()
                    .filter(|(_, tab)| tab.is_document() && !tab.is_dirty() && tab.path().is_none())
                    .map(|(index, _)| index)
                    .collect();
                for index in welcome_indexes.into_iter().rev() {
                    if self.tabs.len() <= 1 {
                        break;
                    }
                    self.release_tab_image_claims(index, cx);
                    self.tabs.remove(index);
                    if index < self.active_tab {
                        self.active_tab -= 1;
                    }
                }
                if self.active_tab >= self.tabs.len() {
                    self.active_tab = self.tabs.len().saturating_sub(1);
                }
            }
            if let Some(active) = active_file.as_ref() {
                let _ = self.focus_existing_tab_for_path(active, cx);
            }
        }

        self.schedule_file_tree_scan(Some(display_path.clone()), cx);
        self.sidebar_visible = true;
        self.sidebar_tab = SidebarTab::Files;
        self.close_workspace_switcher();
        self.active_menu = None;
        self.status = self.trf(Msg::StatusOpenedFolder, &[&display_path]);
        self.center_cursor_if_typewriter();
        self.sync_and_persist_session();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn close_workspace_switcher(&mut self) {
        self.workspace_switcher_open = false;
        self.workspace_switcher_anchor = None;
    }

    pub(super) fn toggle_workspace_switcher(
        &mut self,
        anchor: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        self.open_recent_submenu_open = false;
        self.file_tree_context_menu = None;
        self.tab_context_menu = None;
        if self.workspace_switcher_open {
            self.close_workspace_switcher();
        } else {
            self.workspace_switcher_open = true;
            self.workspace_switcher_anchor = Some(anchor);
        }
        cx.notify();
    }

    pub(super) fn clear_recent_files(
        &mut self,
        _: &ClearRecentFiles,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.session.clear_recent();
        self.persist_session();
        self.active_menu = None;
        self.open_recent_submenu_open = false;
        self.status = t(self.language, Msg::StatusRecentFilesCleared).into();
        cx.notify();
    }

    pub(super) fn open_recent_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let display_path = path.display().to_string();
        if !path.is_file() {
            self.session.remove_recent(&comparable_document_path(&path));
            self.persist_session();
            self.active_menu = None;
            self.open_recent_submenu_open = false;
            self.status = self.trf(Msg::StatusOpenFailed, &[&display_path]);
            cx.notify();
            return;
        }

        let intent = self.default_open_intent();
        match self.open_supported_path(path.clone(), intent, cx) {
            Ok(()) => {
                self.open_recent_submenu_open = false;
            }
            Err(error) => {
                self.session.remove_recent(&comparable_document_path(&path));
                self.persist_session();
                self.active_menu = None;
                self.open_recent_submenu_open = false;
                self.status = self.trf(Msg::StatusOpenFailed, &[&error]);
            }
        }
        cx.notify();
    }

    pub(super) fn has_text_input_focus(&self) -> bool {
        matches!(
            self.search_focus,
            Some(SearchField::Git(_) | SearchField::GitSetup(_) | SearchField::GitCommit)
        ) || self.pending_name_input.is_some()
            || self.link_editor.is_some()
            || self.token_editor.is_some()
            || self.file_tree_query_focused
            || (self.search_visible && self.search_control_focus.is_some())
    }

    pub(super) fn active_input_text_mut(&mut self) -> Option<&mut String> {
        if self.pending_name_input.is_some() {
            return self
                .pending_name_input
                .as_mut()
                .map(|pending| &mut pending.buffer);
        }
        if let Some(editor) = self.token_editor.as_mut() {
            return Some(&mut editor.draft);
        }
        match self.link_editor.as_mut() {
            Some(editor) => Some(match editor.field {
                LinkEditorField::Label => &mut editor.label,
                LinkEditorField::Url => &mut editor.url,
                LinkEditorField::Title => &mut editor.title,
            }),
            None if self.file_tree_query_focused => Some(&mut self.file_tree_query),
            None => None,
        }
    }

    pub(super) fn focused_search_field(&self) -> Option<&SearchFieldState> {
        match self.search_focus {
            Some(SearchField::Find) => Some(&self.search_query),
            Some(SearchField::Replace) => Some(&self.replace_text),
            Some(SearchField::Git(index)) => self.git_ui.settings.as_ref()?.fields.get(index),
            Some(SearchField::GitSetup(index)) => {
                self.git_ui.onboarding.as_ref()?.fields.get(index)
            }
            Some(SearchField::GitCommit) => Some(&self.git_ui.commit_draft.as_ref()?.message),
            None => None,
        }
    }

    pub(super) fn focused_search_field_mut(&mut self) -> Option<&mut SearchFieldState> {
        match self.search_focus {
            Some(SearchField::Find) => Some(&mut self.search_query),
            Some(SearchField::Replace) => Some(&mut self.replace_text),
            Some(SearchField::Git(index)) => self.git_ui.settings.as_mut()?.fields.get_mut(index),
            Some(SearchField::GitSetup(index)) => {
                self.git_ui.onboarding.as_mut()?.fields.get_mut(index)
            }
            Some(SearchField::GitCommit) => Some(&mut self.git_ui.commit_draft.as_mut()?.message),
            None => None,
        }
    }

    pub(super) fn after_input_changed(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.search_focus,
            Some(SearchField::Git(_) | SearchField::GitSetup(_) | SearchField::GitCommit)
        ) {
            if let Some(SearchField::GitSetup(index)) = self.search_focus {
                self.update_git_onboarding_defaults(index);
            }
            cx.notify();
            return;
        }
        if self.pending_name_input.is_some() {
            // The name prompt edits a single buffer; no search/tree filtering
            // runs while it is open.
            self.status = t(self.language, Msg::StatusNamingEntry).into();
        } else if self.link_editor.is_some() || self.token_editor.is_some() {
            if self.link_editor.is_some() {
                self.status = p0_t(self.language, P0Msg::EditingLink).into();
            }
        } else if self.file_tree_query_focused {
            self.status = self.file_tree_summary().into();
        } else {
            self.schedule_edit_search_refresh(cx);
            if self.search_focus == Some(SearchField::Find)
                && let Some(index) = self.current_search_index
            {
                self.select_search_match(index, cx);
            }
            self.status = self.search_summary().into();
        }
        cx.notify();
    }

    /// Insert text into the focused redirected field, first removing any
    /// trailing IME composition. `keep_marked` records the new text as the
    /// active composition (still being edited) instead of committing it.
    /// The inline name editor is caret/selection-aware (text replaces the
    /// selection at the caret); the other redirected fields keep their
    /// append-only behavior.
    pub(super) fn insert_redirected_text(
        &mut self,
        text: &str,
        keep_marked: bool,
        cx: &mut Context<Self>,
    ) {
        if self.pending_name_input.is_some() {
            self.insert_redirected_name_text(text, keep_marked, cx);
            return;
        }
        if self.link_editor.is_some() || self.token_editor.is_some() {
            self.insert_overlay_text(text, keep_marked, cx);
            return;
        }
        if let Some(field) = self.focused_search_field_mut() {
            field.replace_selection(text, keep_marked);
            self.input_marked_len = 0;
            self.search_generation = None;
            self.after_input_changed(cx);
            return;
        }
        let marked = self.input_marked_len;
        let Some(target) = self.active_input_text_mut() else {
            return;
        };
        let keep = target.len().saturating_sub(marked.min(target.len()));
        target.truncate(keep);
        target.push_str(text);
        self.input_marked_len = if keep_marked { text.len() } else { 0 };
        self.after_input_changed(cx);
    }

    /// Caret-aware insert into the inline name editor's buffer: the active
    /// IME composition (which always ends at the caret) and the selection are
    /// replaced by `text`, and the caret lands after it.
    fn insert_redirected_name_text(
        &mut self,
        text: &str,
        keep_marked: bool,
        cx: &mut Context<Self>,
    ) {
        let marked = self.input_marked_len;
        let Some(pending) = self.pending_name_input.as_mut() else {
            return;
        };
        pending.clamp_to_boundaries();
        let composition_start = pending.cursor.saturating_sub(marked.min(pending.cursor));
        let selection = pending.selection();
        let start = composition_start.min(selection.start);
        let end = pending.cursor.max(selection.end);
        pending.buffer.replace_range(start..end, text);
        pending.cursor = start + text.len();
        pending.anchor = pending.cursor;
        self.input_marked_len = if keep_marked { text.len() } else { 0 };
        self.after_input_changed(cx);
    }

    /// Move the inline name editor's caret/selection. Routed here from the
    /// Left/Right/Home/End/Select* action handlers while the editor is open
    /// so those keys never reach the document caret.
    pub(super) fn move_name_caret(&mut self, movement: NameCaretMove, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_name_input.as_mut() else {
            return;
        };
        pending.clamp_to_boundaries();
        let selection = pending.selection();
        match movement {
            NameCaretMove::Left => {
                pending.cursor = if selection.is_empty() {
                    previous_name_boundary(&pending.buffer, pending.cursor)
                } else {
                    selection.start
                };
                pending.anchor = pending.cursor;
            }
            NameCaretMove::Right => {
                pending.cursor = if selection.is_empty() {
                    next_name_boundary(&pending.buffer, pending.cursor)
                } else {
                    selection.end
                };
                pending.anchor = pending.cursor;
            }
            NameCaretMove::Home => {
                pending.cursor = 0;
                pending.anchor = 0;
            }
            NameCaretMove::End => {
                let len = pending.buffer.len();
                pending.cursor = len;
                pending.anchor = len;
            }
            NameCaretMove::SelectLeft => {
                pending.cursor = previous_name_boundary(&pending.buffer, pending.cursor);
            }
            NameCaretMove::SelectRight => {
                pending.cursor = next_name_boundary(&pending.buffer, pending.cursor);
            }
            NameCaretMove::SelectAll => {
                pending.anchor = 0;
                pending.cursor = pending.buffer.len();
            }
        }
        self.after_input_changed(cx);
    }

    /// Delete the selection (or the char before the caret) in the inline name
    /// editor. When an IME composition is active it is removed instead.
    pub(super) fn pop_name_text(&mut self, cx: &mut Context<Self>) {
        let marked = self.input_marked_len;
        let Some(pending) = self.pending_name_input.as_mut() else {
            return;
        };
        pending.clamp_to_boundaries();
        if marked > 0 {
            let composition_start = pending.cursor.saturating_sub(marked.min(pending.cursor));
            pending
                .buffer
                .replace_range(composition_start..pending.cursor, "");
            pending.cursor = composition_start;
            pending.anchor = composition_start;
            self.input_marked_len = 0;
        } else {
            let selection = pending.selection();
            if selection.is_empty() {
                let start = previous_name_boundary(&pending.buffer, pending.cursor);
                pending.buffer.replace_range(start..pending.cursor, "");
                pending.cursor = start;
            } else {
                pending.buffer.replace_range(selection.clone(), "");
                pending.cursor = selection.start;
            }
            pending.anchor = pending.cursor;
        }
        self.after_input_changed(cx);
    }

    /// Delete the selection (or the char after the caret) in the inline name
    /// editor — the Delete-key counterpart of `pop_name_text`.
    fn delete_name_text_forward(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_name_input.as_mut() else {
            return;
        };
        pending.clamp_to_boundaries();
        self.input_marked_len = 0;
        let selection = pending.selection();
        if selection.is_empty() {
            let end = next_name_boundary(&pending.buffer, pending.cursor);
            pending.buffer.replace_range(pending.cursor..end, "");
        } else {
            pending.buffer.replace_range(selection.clone(), "");
            pending.cursor = selection.start;
        }
        pending.anchor = pending.cursor;
        self.after_input_changed(cx);
    }

    pub(super) fn push_text_input(&mut self, text: &str, cx: &mut Context<Self>) {
        self.insert_redirected_text(text, false, cx);
    }

    pub(super) fn move_search_caret(
        &mut self,
        movement: SearchCaretMove,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(field) = self.focused_search_field_mut() else {
            return false;
        };
        field.move_caret(movement);
        self.input_marked_len = 0;
        cx.notify();
        true
    }

    pub(super) fn cycle_search_overlay_focus(&mut self, forward: bool, cx: &mut Context<Self>) {
        if !self.search_visible {
            return;
        }
        let mut stops = vec![
            SearchOverlayControl::FindField,
            SearchOverlayControl::Previous,
            SearchOverlayControl::Next,
            SearchOverlayControl::MatchCase,
            SearchOverlayControl::Regex,
        ];
        if self.replace_visible {
            stops.insert(1, SearchOverlayControl::ReplaceField);
            stops.extend([
                SearchOverlayControl::ReplaceCurrent,
                SearchOverlayControl::ReplaceAll,
            ]);
        }
        stops.push(SearchOverlayControl::Close);
        let current = self
            .search_control_focus
            .and_then(|control| stops.iter().position(|candidate| *candidate == control))
            .unwrap_or(0);
        let next = if forward {
            (current + 1) % stops.len()
        } else if current == 0 {
            stops.len() - 1
        } else {
            current - 1
        };
        let control = stops[next];
        self.search_control_focus = Some(control);
        self.search_focus = match control {
            SearchOverlayControl::FindField => Some(SearchField::Find),
            SearchOverlayControl::ReplaceField => Some(SearchField::Replace),
            _ => None,
        };
        cx.notify();
    }

    pub(super) fn replace_search_text_utf16(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        marked: bool,
        selected_utf16: Option<Range<usize>>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(field) = self.focused_search_field_mut() else {
            return false;
        };
        field.clamp_to_boundaries();
        let range = range_utf16
            .map(|range| field.range_from_utf16(range))
            .or_else(|| field.marked_range.clone())
            .unwrap_or_else(|| field.selection());
        field.buffer.replace_range(range.clone(), new_text);
        let inserted_end = range.start + new_text.len();
        if let Some(selected) = selected_utf16 {
            let inserted = SearchFieldState::new(new_text);
            field.anchor = range.start + inserted.utf16_to_byte(selected.start);
            field.cursor = range.start + inserted.utf16_to_byte(selected.end);
        } else {
            field.cursor = inserted_end;
            field.anchor = inserted_end;
        }
        field.marked_range = marked.then_some(range.start..inserted_end);
        self.input_marked_len = 0;
        self.search_generation = None;
        self.after_input_changed(cx);
        true
    }

    pub(super) fn pop_text_input(&mut self, cx: &mut Context<Self>) -> bool {
        if self.pending_name_input.is_some() {
            self.pop_name_text(cx);
            return true;
        }
        if let Some(field) = self.focused_search_field_mut() {
            let changed = field.backspace();
            if changed {
                self.search_generation = None;
                self.after_input_changed(cx);
            }
            return true;
        }
        if self.backspace_overlay_text(cx) {
            return true;
        }
        self.input_marked_len = 0;
        if let Some(target) = self.active_input_text_mut() {
            target.pop();
            self.after_input_changed(cx);
            true
        } else {
            false
        }
    }

    /// Delete-forward variant of `pop_text_input` for the Delete key; returns
    /// true when the inline name editor consumed the event.
    pub(super) fn delete_text_input_forward(&mut self, cx: &mut Context<Self>) -> bool {
        if self.pending_name_input.is_some() {
            self.delete_name_text_forward(cx);
            return true;
        }
        if let Some(field) = self.focused_search_field_mut() {
            let changed = field.delete_forward();
            if changed {
                self.search_generation = None;
                self.after_input_changed(cx);
            }
            return true;
        }
        if self.delete_overlay_text_forward(cx) {
            return true;
        }
        false
    }

    pub(super) fn search_summary(&self) -> String {
        match &self.search_result {
            SearchResultState::Idle => t(self.language, Msg::StatusFindQueryEmpty).to_string(),
            SearchResultState::PendingPreview => t(self.language, Msg::SearchUpdating).to_string(),
            SearchResultState::InvalidPattern(error) => {
                tf(self.language, Msg::SearchInvalidRegex, &[error])
            }
            SearchResultState::NoMatches => t(self.language, Msg::StatusNoMatches).to_string(),
            SearchResultState::Ready => tf(
                self.language,
                Msg::StatusMatches,
                &[&self.search_matches.len().to_string()],
            ),
        }
    }

    pub(super) fn file_tree_summary(&self) -> String {
        let count = self.visible_tree().map_or(0, |view| view.files);
        let msg = if self.file_tree_query.is_empty() {
            Msg::StatusFilesVisible
        } else {
            Msg::StatusFileMatches
        };
        tf(self.language, msg, &[&count.to_string()])
    }
}

#[cfg(test)]
mod refresh_tests {
    use super::*;
    use gpui::TestAppContext;

    #[test]
    fn foreground_cadence_and_independent_watcher_signals() {
        assert_eq!(external_poll_interval(true), Duration::from_secs(2));
        assert_eq!(external_poll_interval(false), Duration::from_secs(15));
        let events = WorkspaceEvents::default();
        events.signal(false, true, true);
        events.signal(true, false, false);
        assert_eq!(
            events.drain(),
            PendingRefresh {
                tree: true,
                git: true,
                branch: true
            }
        );
        events.signal(false, false, false);
        assert_eq!(events.drain(), PendingRefresh::default());
    }

    #[gpui::test]
    fn only_new_disk_states_refresh_the_ui(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("observed.md");
        fs::write(&path, "saved").unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::open(&path).unwrap())];
            app
        });
        app.update(cx, |app, cx| {
            let capture = |app: &MarkionApp| {
                ExternalCheckRequest::capture(app.active_tab(), &app.git_operations).unwrap()
            };
            let unchanged = || ExternalCheckOutcome::Unchanged { refreshed: None };
            let stale = capture(app);
            assert!(!app.apply_external_check_outcomes(vec![(capture(app), unchanged())], cx));
            assert!(app.apply_external_check_outcomes(
                vec![(capture(app), ExternalCheckOutcome::Missing)],
                cx
            ));
            app.status = "PDF".into();
            assert!(!app.apply_external_check_outcomes(
                vec![(capture(app), ExternalCheckOutcome::Missing)],
                cx
            ));
            assert_eq!(app.status.as_ref(), "PDF");
            app.active_tab_mut().save_conflict_generation += 1;
            assert!(!app.apply_external_check_outcomes(vec![(stale, unchanged())], cx));
            assert_eq!(app.active_tab().external_conflict, Some(DiskState::Missing));
            assert!(app.apply_external_check_outcomes(vec![(capture(app), unchanged())], cx));
            assert_eq!(app.active_tab().external_conflict, None);
            assert_eq!(app.status.as_ref(), "PDF");
        });
    }
}
