use super::compact_chrome::{COMPACT_BAR_HEIGHT, COMPACT_MENU_LEFT};
use super::file_icons::{self, IconKind};
use super::tree_projection::{TREE_ROW_HEIGHT, TreeProjection, TreeRow, tree_row_at};
use super::window_controls;
use super::*;
use crate::ui::icon::{Icon, icon};

impl Focusable for MarkionApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MarkionApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.finish_diagram_viewport_after_draw(cx);
        self.refresh_picker_if_needed();
        if self.update_state.installing {
            // Remove editor input/action handlers during the final handoff.
            let palette = self.palette();
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(palette.app_bg)
                .text_color(palette.text)
                .child(self.tr(Msg::StatusUpdateInstalling))
                .into_any_element();
        }
        self.note_visual_input_stage("render_begin");
        self.discard_stale_visual_menus();
        if self
            .code_language_menu
            .as_ref()
            .is_some_and(|menu| !menu.current(self))
        {
            self.close_language_menu(window, cx);
        }
        // Dropdown anchors follow the rendered labels; re-measure only when
        // the interface language changed since the cached table was built.
        if !self.compact_interface {
            self.ensure_menu_dropdown_offsets(window);
        }
        self.sync_compact_backdrop(window);
        // Data-text documents have no Markdown derivation, so every non-source
        // view mode clamps to Edit for this render. The stored app-level mode
        // is untouched: switching back to a Markdown/plain-text tab resumes it.
        let view_mode = effective_view_mode(self.view_mode, self.active_document_kind());
        let active_kind = self.active_document_kind();
        // Data-text documents render their source surface in the code font
        // slot (monospace fallback chain); prose keeps the editor slot.
        let source_font_family = if active_kind.uses_code_font() {
            self.resolved_font_families.code.clone()
        } else {
            self.resolved_font_families.editor.clone()
        };
        if matches!(view_mode, ViewMode::VisualEdit)
            && let Some(tab) = self.active_tab_mut().document_tab_mut()
        {
            tab.visual_caret_painted = false;
            #[cfg(test)]
            {
                tab.visual_frame_generation = tab.visual_frame_generation.wrapping_add(1);
                tab.visual_last_caret_paint = None;
            }
        }
        let active_is_image = self.active_tab().is_image();
        let connected_to_tab_strip =
            self.compact_interface || document_tab_band_visible(self.tabs.len());
        if active_is_image || active_kind.bypasses_markdown_pipeline() {
            self.slash_commands = None;
            self.dismissed_slash_query = None;
            self.emoji_completer = None;
            self.dismissed_emoji_query = None;
        } else {
            self.sync_slash_command_state(cx);
            self.sync_emoji_completer_state(cx);
        }
        let palette = self.palette();
        let typography = self.typography_metrics();
        // The preview pane is hidden in Edit mode, so skip the full-document
        // parse that produces its blocks. That parse is invalidated on every
        // keystroke and, on large documents, is the dominant per-key cost
        // (~4ms at 100 KB, ~25ms at 600 KB); paying it while nothing renders it
        // is pure waste. Split/Read still parse eagerly as before.
        let preview_blocks: std::sync::Arc<Vec<PreviewBlock>> =
            if active_is_image || matches!(view_mode, ViewMode::Edit | ViewMode::VisualEdit) {
                std::sync::Arc::new(Vec::new())
            } else if active_kind.is_diagram() {
                let blocks = self.active_tab().diagram_preview_blocks();
                self.active_tab_mut().sync_preview_list(&blocks);
                blocks
            } else {
                // Debounced: mid-typing renders reuse the previous parse and a
                // timer re-renders once typing settles (see PREVIEW_DEBOUNCE).
                // The parse itself runs on a background thread and lands via
                // spawn_preview_parse, so it never stalls a frame.
                let blocks = self.preview_blocks_debounced(cx);
                // Fold the blocks into the virtualized preview list (splices
                // only the changed range, preserving scroll; a reused Arc is a
                // pointer-compare no-op).
                self.active_tab_mut().sync_preview_list(&blocks);
                if self.search_visible
                    && matches!(view_mode, ViewMode::Read)
                    && matches!(self.search_result, SearchResultState::PendingPreview)
                    && self.active_tab().preview_reflects_version
                        == Some(self.active_tab().document.version())
                {
                    self.search_generation = None;
                    self.refresh_tab_search();
                    if let Some(index) = self.current_search_index {
                        self.select_search_match(index, cx);
                    }
                }
                blocks
            };
        let visual_blocks: std::sync::Arc<Vec<VisualBlock>> =
            if !active_is_image && matches!(view_mode, ViewMode::VisualEdit) {
                let blocks = self.active_tab().document.visual_blocks_shared();
                let inset = px(self.typography_metrics().preview_row_line_height);
                let table_anchor = self.active_tab().visible_table_remeasure_anchor(&blocks);
                self.active_tab_mut().sync_visual_list(&blocks);
                if let Some(anchor) = table_anchor
                    && self.active_tab().visual_list.logical_scroll_top() != anchor
                {
                    self.active_tab().visual_list.scroll_to(anchor);
                }
                let padding_changed = self.active_tab_mut().refresh_visual_end_padding();
                if self.typewriter_mode && padding_changed {
                    self.active_tab_mut()
                        .request_typewriter_recenter(TypewriterSurface::Visual);
                }
                if let Some(index) = self
                    .active_tab_mut()
                    .take_visual_cursor_reveal_index(&blocks)
                {
                    let list = self.active_tab().visual_list.clone();
                    let caret = self.active_tab().visual_caret_bounds;
                    let viewport = list.viewport_bounds();
                    let is_table = matches!(blocks[index].kind, VisualBlockKind::Table { .. });
                    let follow_after_paint = list.bounds_for_item(index).is_some_and(|bounds| {
                        bounds.intersects(&viewport)
                            && (is_table
                                || (caret.is_none()
                                    && visual_caret_pixel_delta(viewport, bounds, inset).is_some()))
                    });
                    if table_anchor.is_some() || follow_after_paint {
                        // A visible row can belong to a clipped list item.
                        // Let the freshly painted caret decide how far to scroll.
                        self.active_tab_mut().visual_caret_bounds = None;
                    } else {
                        apply_visual_caret_reveal(&list, index, caret, inset);
                    }
                    self.active_tab_mut().visual_caret_follow_frames = 2;
                }
                if self.typewriter_mode && self.active_tab_mut().reconcile_visual_typewriter() {
                    cx.notify();
                }
                blocks
            } else {
                std::sync::Arc::new(Vec::new())
            };
        if !active_is_image && view_mode == ViewMode::Read {
            self.align_read_entry();
        }
        self.restore_reading_once(view_mode);
        self.note_visual_input_stage("visual_model_ready");
        let document_dir = self
            .active_tab()
            .document_tab()
            .and_then(DocumentTabState::resource_dir)
            .map(PathBuf::from);
        let active_tab = self.active_tab;
        if let Some(key) = self.active_tab().image().map(|image| image.key.clone()) {
            self.ensure_image_tab(active_tab, key, cx);
        } else {
            self.refresh_tab_image_claims(
                active_tab,
                &preview_blocks,
                &visual_blocks,
                document_dir.as_deref(),
                cx,
            );
            self.ensure_preview_images(
                &preview_blocks,
                &visual_blocks,
                document_dir.as_deref(),
                cx,
            );
        }
        // Source-mapped Split Preview coupling runs after the list reflects the
        // current debounced blocks and before scrollbar thumbs read offsets.
        if !active_is_image {
            let entity = cx.entity();
            self.active_tab()
                .preview_list
                .set_scroll_handler(move |_, _, cx| {
                    entity.update(cx, |app, cx| {
                        app.mark_sync_scroll_driver(PaneScrollTarget::Preview);
                        if app.read_outline_follows_scroll
                            && matches!(app.rendered_view_mode(), ViewMode::Read)
                        {
                            cx.notify();
                        }
                    });
                });
            self.reconcile_sync_scroll(cx);
            self.ensure_math_renders(
                &preview_blocks,
                &visual_blocks,
                1.0,
                window.scale_factor(),
                palette.text,
                cx,
            );
        }
        self.sync_window_title(window);
        // Client-side decorations (GNOME Wayland, as on Ubuntu 26.04): the
        // platform draws no title bar, so the menu bar additionally hosts
        // the window-control cluster and a drag region. Platforms reporting
        // server-side decorations (macOS, Windows, X11, or a Wayland
        // compositor that grants them) keep the bar — and test fixtures —
        // unchanged.
        let csd_decorated = matches!(
            window.window_decorations(),
            gpui::Decorations::Client { .. }
        );
        let csd_radii = window_controls::csd_corner_radii(
            window.window_decorations(),
            window.is_maximized(),
            window.is_fullscreen(),
        );
        window.set_client_corner_radii(csd_radii);
        let csd_margin = window_controls::csd_margin(
            window.window_decorations(),
            window.is_maximized(),
            window.is_fullscreen(),
        );
        window.set_client_inset(window_controls::csd_client_inset(
            window.window_decorations(),
            window.is_maximized(),
            window.is_fullscreen(),
        ));
        let (csd_drag, csd_controls) = if csd_decorated {
            (
                Some(window_controls::csd_drag_region(cx)),
                Some(window_controls::csd_window_controls(
                    self,
                    window,
                    cx,
                    csd_radii.top_right,
                )),
            )
        } else {
            (None, None)
        };
        let is_dirty = self.active_tab().is_dirty();
        let viewport = window_controls::content_viewport_size(window);
        let inline_details = inline_status_details(self.compact_interface, viewport.width);
        if active_is_image {
            self.status_details_open = false;
        }
        let show_details = self.status_details_open;
        let status_feedback = if active_is_image {
            self.status.to_string()
        } else {
            let save_state = save_state_label(
                self.language,
                self.active_tab().path().is_some(),
                is_dirty,
                self.active_tab().external_conflict,
            );
            let tab = self.active_tab();
            let feedback = self.status.as_ref();
            if let Some(error) = tab.last_save_error.as_deref() {
                format!(
                    "{} · {} · {}",
                    tab.title(),
                    save_state,
                    self.trf(Msg::StatusSaveFailed, &[error])
                )
            } else if tab.autosave_in_flight && tab.external_conflict.is_none() {
                format!(
                    "{save_state} · {}",
                    desktop_t(self.language, DesktopMsg::Saving)
                )
            } else if self.routine_document_feedback(feedback) {
                save_state
            } else {
                status_bar_feedback(&save_state, feedback)
            }
        };
        let LocalizedStatusBarContext {
            characters: status_characters,
            words: status_words,
            caret: status_caret,
            branch: status_branch,
        } = self
            .status_context_for_display(inline_details || show_details)
            .localized(self.language);
        let markdown_counts = !active_is_image
            && !self
                .active_tab()
                .document_kind()
                .is_some_and(|kind| kind.bypasses_markdown_pipeline());
        let status_characters = if markdown_counts {
            self.trf(Msg::StatusSourceCounts, &[&status_characters])
                .to_string()
        } else {
            status_characters
        };
        let status_popup = show_details.then(|| {
            div()
                .id("status-details")
                .debug_selector(|| "status-details".into())
                .absolute()
                .right(px(12.))
                .bottom(px(32.))
                .max_w((viewport.width - px(24.)).max(px(1.)))
                .px_3()
                .py_2()
                .rounded_md()
                .shadow_md()
                .bg(palette.panel_bg)
                .border_1()
                .border_color(palette.border)
                .text_color(palette.text)
                .text_size(px(13.))
                .flex()
                .flex_col()
                .gap_1()
                .when(markdown_counts, |popup| {
                    let count = status_bar::rendered_prose_count(self.active_tab());
                    popup.child(self.trf(Msg::StatusReadingUnits, &[&count.to_string()]))
                })
                .child(if markdown_counts {
                    self.trf(Msg::StatusSourceCounts, &[&status_words])
                        .to_string()
                } else {
                    status_words.clone()
                })
                .children(status_caret.clone())
                .children(status_branch.clone())
        });
        let has_status_branch = inline_details && status_branch.is_some();
        let (editor_width, preview_width) =
            view_mode_pane_widths(view_mode, self.editor_split_ratio);
        let constrain_read_preview =
            read_mode_preview_is_constrained(view_mode, self.page_width().full)
                .then(|| self.reading_width());
        // Captured by value into the virtualized preview `list`'s per-item
        // render closure, which must be `'static` and cannot borrow `self`.
        let preview_items = preview_blocks.clone();
        let preview_items_doc_dir = document_dir.clone();
        let preview_code_line_numbers = self.code_line_numbers;
        let preview_code_theme = self.code_theme;
        let preview_code_wrap = self.code_long_line_wrap;
        let preview_display_scale = window.scale_factor();
        let preview_list_state = self
            .active_tab()
            .document_tab()
            .map(|tab| tab.preview_list.clone())
            .unwrap_or_else(|| ListState::new(0, ListAlignment::Top, px(PREVIEW_LIST_OVERDRAW)));
        let visual_items = visual_blocks.clone();
        let visual_items_doc_dir = document_dir.clone();
        let visual_list_state = self
            .active_tab()
            .document_tab()
            .map(|tab| tab.visual_list.clone())
            .unwrap_or_else(|| ListState::new(0, ListAlignment::Top, px(PREVIEW_LIST_OVERDRAW)));
        let editor_scroll = self
            .active_tab()
            .document_tab()
            .map(|tab| tab.editor_scroll.clone())
            .unwrap_or_else(ScrollHandle::new);
        let source_typewriter_boundary_space =
            if self.typewriter_mode && matches!(view_mode, ViewMode::Edit | ViewMode::Split) {
                typewriter_trailing_space(
                    editor_scroll.bounds().size.height,
                    px(typography.editor_line_height),
                )
            } else {
                px(0.)
            };
        let docked_ai_width = self.docked_ai_width(viewport.width);
        let workspace_width = viewport.width - docked_ai_width.unwrap_or(px(0.));
        let sidebar_layout = self.sidebar_layout(workspace_width);
        self.sidebar_overlay = self
            .sidebar_overlay
            .filter(|&pane| self.sidebar_requested(pane) && sidebar_layout.width(pane).is_none());
        let files_displayed = self.files_panel_visible()
            && (sidebar_layout.left.is_some() || self.sidebar_overlay == Some(SidebarPane::Left));
        if !files_displayed && self.file_tree_query_focused {
            self.file_tree_query_focused = false;
            self.input_marked_len = 0;
        }
        let block_menu_max_height = px((f32::from(viewport.height) - 32.0).max(120.0).min(520.0));
        let selection_toolbar = self.selection_toolbar_target();
        self.begin_menu_frame(viewport);
        let compact_menu_viewport = self.compact_interface.then_some(viewport);
        // Anchor both Git flyouts below the actual import and save groups.
        let save_rows = if active_is_image {
            1
        } else {
            2 + usize::from(cfg!(target_os = "macos"))
        };
        let rows_before_git = 6 + usize::from(self.docx_import.is_running()) + save_rows;
        let git_menu_top = px(28. + 4. + rows_before_git as f32 * 24. + 2. * 9.);
        let main_menu = self.active_menu.filter(|menu| {
            if !self.compact_interface {
                return true;
            }
            match menu {
                AppMenu::All => false,
                AppMenu::File => {
                    !(self.open_recent_submenu_open
                        || self.backup_sync_submenu_open
                        || self.advanced_git_submenu_open)
                }
                AppMenu::Format => !self.format_images_submenu_open,
                _ => true,
            }
        });

        let macos_titlebar_height = window_controls::macos_titlebar_inset(window);
        let linux_titlebar_height = window_controls::linux_titlebar_inset(window);

        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .font_family(".SystemUIFont")
            // The transparent resize/shadow margin: content lives inside it,
            // while the absolute grips below sit at the surface edges.
            .pt(csd_margin.top)
            .pr(csd_margin.right)
            .pb(csd_margin.bottom)
            .pl(csd_margin.left)
            .when(csd_decorated && self.compact_interface, |outer| {
                window_controls::track_compact_window_drag(outer, cx)
            })
            .children(window_controls::csd_resize_grips(cx, csd_margin))
            .when(macos_titlebar_height > px(0.), |outer| {
                outer.child(self.macos_titlebar_row(macos_titlebar_height, window, cx))
            })
            .when(linux_titlebar_height > px(0.), |outer| {
                outer.child(self.linux_titlebar_row(linux_titlebar_height, window, cx))
            })
            .child(
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .when(!self.compact_uses_window_backdrop(), |inner| inner.bg(palette.app_bg))
            // The rounded silhouette: corner pixels stay unpainted so the
            // transparent CSD surface shows the desktop through them.
            .rounded_tl(csd_radii.top_left)
            .rounded_tr(csd_radii.top_right)
            .rounded_bl(csd_radii.bottom_left)
            .rounded_br(csd_radii.bottom_right)
            .when(csd_decorated, |inner| {
                inner.shadow(vec![gpui::BoxShadow {
                    inset: false,
                    color: gpui::black().opacity(0.28),
                    offset: point(px(0.), px(2.)),
                    blur_radius: px(8.),
                    spread_radius: px(0.),
                }])
            })
            .text_color(palette.text)
            .font_family(".SystemUIFont")
            .id("document-workspace")
            .role(gpui::Role::Group)
            .aria_label(self.active_tab().title())
            .track_focus(&self.focus_handle(cx))
            .when(self.active_menu.is_some(),|root|root
                .capture_key_down(cx.listener(|app,e:&KeyDownEvent,w,cx|{
                    let key=e.keystroke.key.as_str();
                    if matches!(key,"up"|"down"|"right"|"left"|"enter"|"escape") && app.menu_key(key,w,cx){cx.stop_propagation()}
                }))
                .capture_action(cx.listener(|app,_:&Down,w,cx|if app.menu_key("down",w,cx){cx.stop_propagation()}))
                .capture_action(cx.listener(|app,_:&Up,w,cx|if app.menu_key("up",w,cx){cx.stop_propagation()}))
                .capture_action(cx.listener(|app,_:&Left,w,cx|if app.menu_key("left",w,cx){cx.stop_propagation()}))
                .capture_action(cx.listener(|app,_:&Right,w,cx|if app.menu_key("right",w,cx){cx.stop_propagation()}))
                .capture_action(cx.listener(|app,_:&InsertNewline,w,cx|if app.menu_key("enter",w,cx){cx.stop_propagation()}))
            )

            .on_action(cx.listener(Self::new_document))
            .on_action(cx.listener(Self::open_document))
            .on_action(cx.listener(Self::open_folder))
            .on_action(cx.listener(Self::import_docx))
            .on_action(cx.listener(Self::cancel_docx_import))
            .on_action(cx.listener(Self::import_document))
            .on_action(cx.listener(Self::show_git_sync))
            .on_action(cx.listener(Self::show_file_version_history))
            .on_action(cx.listener(Self::commit_locally))
            .on_action(cx.listener(Self::check_remote))
            .on_action(cx.listener(Self::pull_updates))
            .on_action(cx.listener(Self::push_commits))
            .on_action(cx.listener(Self::setup_git_sync))
            .on_action(cx.listener(Self::sync_now))
            .on_action(cx.listener(Self::resolve_git_conflict))
            .on_action(cx.listener(Self::clear_recent_files))
            .on_action(cx.listener(Self::quick_open))
            .on_action(cx.listener(Self::toggle_immersion))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::toggle_ai_panel))
            .on_action(cx.listener(Self::toggle_file_tree))
            .on_action(cx.listener(Self::focus_file_tree_search))
            .on_action(cx.listener(Self::clear_file_tree_search))
            .on_action(cx.listener(Self::refresh_file_tree_action))
            .on_action(cx.listener(Self::create_tree_file))
            .on_action(cx.listener(Self::create_tree_folder))
            .on_action(cx.listener(Self::rename_tree_entry))
            .on_action(cx.listener(Self::delete_tree_entry))
            .on_action(cx.listener(Self::confirm_pending_name))
            .on_action(cx.listener(Self::cycle_theme))
            .on_action(cx.listener(Self::show_shortcuts))
            .on_action(cx.listener(Self::show_markdown_reference))
            .on_action(cx.listener(Self::show_examples_templates))
            .on_action(cx.listener(Self::show_preferences))
            .on_action(cx.listener(Self::reset_preferences))
            .on_action(cx.listener(Self::check_for_updates))
            .on_action(cx.listener(Self::about))
            .on_action(cx.listener(Self::quit))
            .on_action(cx.listener(Self::new_tab))
            .on_action(cx.listener(Self::open_in_new_tab_action))
            .on_action(cx.listener(Self::close_tab))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::prev_tab))
            .on_action(cx.listener(Self::report_memory))
            .when(!active_is_image && self.diagram_zoom.is_none(), |root| {
                #[cfg(target_os = "macos")]
                let root = root.on_action(cx.listener(Self::save_document_to_path));
                root.on_action(cx.listener(Self::save_document))
                    .on_action(cx.listener(Self::save_document_as))
                    .on_action(cx.listener(Self::export_markdown))
                    .on_action(cx.listener(Self::export_html))
                    .on_action(cx.listener(Self::export_plain_html))
                    .on_action(cx.listener(Self::export_pdf))
                    .on_action(cx.listener(Self::export_latex))
                    .on_action(cx.listener(Self::export_docx))
                    .on_action(cx.listener(Self::export_png))
                    .on_action(cx.listener(Self::export_jpeg))
                    .on_action(cx.listener(Self::publish_wechat))
                    .on_action(cx.listener(Self::organize_local_images))
                    .on_action(cx.listener(Self::insert_image_file))
                    .on_action(cx.listener(Self::insert_image_url))
                    .on_action(cx.listener(Self::upload_selected_image))
                    .on_action(cx.listener(Self::save_selected_image_locally))
                    .on_action(cx.listener(Self::upload_document_images))
                    .on_action(cx.listener(Self::save_document_images_locally))
                    .on_action(cx.listener(Self::cancel_image_operations))
                    .on_action(cx.listener(Self::toggle_view_mode))
                    .on_action(cx.listener(Self::toggle_source_split_mode))
                    .on_action(cx.listener(Self::set_visual_edit_mode))
                    .on_action(cx.listener(Self::set_read_mode))
                    .on_action(cx.listener(Self::toggle_outline))
                    .on_action(cx.listener(Self::toggle_focus_mode))
                    .on_action(cx.listener(Self::toggle_typewriter_mode))
                    .on_action(cx.listener(Self::toggle_code_line_numbers))
                    .on_action(cx.listener(Self::show_find))
                    .on_action(cx.listener(Self::show_replace))
                    .on_action(cx.listener(Self::find_next))
                    .on_action(cx.listener(Self::find_previous))
                    .on_action(cx.listener(Self::replace_current_match))
                    .on_action(cx.listener(Self::replace_all_matches))
                    .on_action(cx.listener(Self::toggle_find_case_sensitive))
                    .on_action(cx.listener(Self::toggle_find_regex))
                    .on_action(cx.listener(Self::backspace))
                    .on_action(cx.listener(Self::delete))
                    .on_action(cx.listener(Self::left))
                    .on_action(cx.listener(Self::right))
                    .on_action(cx.listener(Self::word_left))
                    .on_action(cx.listener(Self::word_right))
                    .on_action(cx.listener(Self::select_word_left))
                    .on_action(cx.listener(Self::select_word_right))
                    .on_action(cx.listener(Self::delete_word_left))
                    .on_action(cx.listener(Self::delete_word_right))
                    .on_action(cx.listener(Self::up))
                    .on_action(cx.listener(Self::down))
                    .on_action(cx.listener(Self::select_left))
                    .on_action(cx.listener(Self::select_right))
                    .on_action(cx.listener(Self::select_up))
                    .on_action(cx.listener(Self::select_down))
                    .on_action(cx.listener(Self::move_blocks_up))
                    .on_action(cx.listener(Self::move_blocks_down))
                    .on_action(cx.listener(Self::select_all))
                    .on_action(cx.listener(Self::home))
                    .on_action(cx.listener(Self::end))
                    .on_action(cx.listener(Self::select_home))
                    .on_action(cx.listener(Self::select_end))
                    .on_action(cx.listener(Self::page_up))
                    .on_action(cx.listener(Self::page_down))
                    .on_action(cx.listener(Self::select_page_up))
                    .on_action(cx.listener(Self::select_page_down))
                    .on_action(cx.listener(Self::insert_newline))
                    .on_action(cx.listener(Self::search_previous_or_newline))
                    .on_action(cx.listener(Self::indent))
                    .on_action(cx.listener(Self::outdent))
                    .on_action(cx.listener(Self::paste))
                    .on_action(cx.listener(Self::paste_plain_text))
                    .on_action(cx.listener(Self::cut))
                    .on_action(cx.listener(Self::copy))
                    .on_action(cx.listener(Self::undo))
                    .on_action(cx.listener(Self::redo))
                    .on_action(cx.listener(Self::bold))
                    .on_action(cx.listener(Self::italic))
                    .on_action(cx.listener(Self::inline_code))
                    .on_action(cx.listener(Self::underline))
                    .on_action(cx.listener(Self::strikethrough))
                    .on_action(cx.listener(Self::inline_math))
                    .on_action(cx.listener(Self::superscript))
                    .on_action(cx.listener(Self::subscript))
                    .on_action(cx.listener(Self::clear_formatting))
                    .on_action(cx.listener(Self::insert_link))
                    .on_action(cx.listener(Self::insert_image))
                    .on_action(cx.listener(Self::paragraph))
                    .on_action(cx.listener(Self::heading1))
                    .on_action(cx.listener(Self::heading2))
                    .on_action(cx.listener(Self::heading3))
                    .on_action(cx.listener(Self::heading4))
                    .on_action(cx.listener(Self::heading5))
                    .on_action(cx.listener(Self::heading6))
                    .on_action(cx.listener(Self::unordered_list))
                    .on_action(cx.listener(Self::ordered_list))
                    .on_action(cx.listener(Self::task_list))
                    .on_action(cx.listener(Self::block_quote))
                    .on_action(cx.listener(Self::code_fence))
                    .on_action(cx.listener(Self::format_code_block))
                    .on_action(cx.listener(Self::format_table))
                    .on_action(cx.listener(Self::table_add_row))
                    .on_action(cx.listener(Self::table_delete_row))
                    .on_action(cx.listener(Self::table_move_row_up))
                    .on_action(cx.listener(Self::table_move_row_down))
                    .on_action(cx.listener(Self::table_add_column))
                    .on_action(cx.listener(Self::table_delete_column))
                    .on_action(cx.listener(Self::show_visual_block_context_menu))
            })
            .flex()
            .flex_col()
            .child(if self.immersion.is_some() {
                writing::exit_row(self,csd_drag,csd_controls,cx)
            } else if self.compact_interface {
                self.compact_row(csd_radii, csd_drag, csd_controls, window, cx)
            } else {
                div().h(px(28.)).child(
                    div()
                        .h(px(28.))
                        .px_2()
                        .border_b_1()
                        .border_color(palette.border)
                        .bg(palette.panel_bg)
                        .flex()
                        .items_center()
                        .gap_1()
                        // GPUI cannot clip children to a curve, so the bar
                        // carries the top radii itself and keeps its painted
                        // content out of the corner zone: left padding equals
                        // the radius, and the control cluster sits flush right.
                        .when(csd_decorated, |row| {
                            row.pl_3()
                                .pr_0()
                                .rounded_tl(csd_radii.top_left)
                                .rounded_tr(csd_radii.top_right)
                        })
                        .children(MENU_BAR_CATEGORIES.into_iter().map(|(menu, msg)| {
                            menu_title_button(
                                ElementId::named_usize("standard-menu-title", menu.index()),
                                self.tr(msg),
                                self.active_menu == Some(menu),
                                palette,
                                cx.listener(move |app, _: &(), _, cx| {
                                    app.toggle_menu(menu, cx);
                                }),
                                cx.listener(move |app, _: &MouseMoveEvent, _, cx| {
                                    app.hover_menu(menu, cx);
                                }),
                            )
                            .debug_selector(move || format!("standard-menu-title-{}", menu.index()))
                        }))
                        .when(viewport.width>=px(720.),|row|row.child(div().flex_1()).child(self.writing_controls(window,cx)))
                        .when_some(csd_drag, |row, drag| row.child(drag))
                        .when_some(csd_controls, |row, controls| row.child(controls)),
                )
            })
            .child(
                div()
                    .id("workspace-row")
                    .debug_selector(|| "workspace-row".to_string())
                    .relative()
                    .flex()
                    .when_some(docked_ai_width, |row, width| row.mr(width))
                    .flex_1()
                    .min_h_0()
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::close_menu))
                    // Both side panes span the complete workspace height. Divider
                    // drag coordinates are relative to this outer workspace row.
                    .on_drag_move::<SidebarPane>(cx.listener(Self::on_sidebar_resize_drag))
                    .on_drag_move::<DraggedVisualBlock>(cx.listener(Self::on_visual_block_drag_move))
                    .on_drop::<SidebarPane>(cx.listener(|_, _, _, cx| {
                        cx.notify();
                    }))
                    .on_drop::<DraggedTableColumnHandle>(
                        cx.listener(MarkionApp::on_visual_table_column_drag_drop),
                    )
                    .on_drop::<DraggedImageResizeHandle>(
                        cx.listener(MarkionApp::on_visual_image_resize_drag_drop),
                    )
                    .when_some(sidebar_layout.left, |row, width| {
                        row.child(sidebar_view(self, width, cx))
                            .child(sidebar_resize_handle_view(palette.border, SidebarPane::Left, cx))
                    })
                    .child(
                        div()
                            .id("document-workspace-column")
                            .debug_selector(|| "document-workspace-column".to_string())
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .when(self.compact_interface, |column| column.bg(palette.app_bg))
                            .when(!self.compact_interface && self.immersion.is_none(), |column| {
                                column.child(self.tab_bar_view(false, cx))
                            })
                            // A tab-bar Rename reuses the file-tree name
                            // prompt, whose inline field normally renders at
                            // the top of the tree panel. When that panel is
                            // not visible (sidebar hidden or on Outline),
                            // render the same prompt under the tab bar so the
                            // redirected keystrokes stay visible.
                            .when(
                                self.pending_name_input.is_some()
                                    && !files_displayed,
                                |column| column.child(pending_name_prompt_view(self, cx)),
                            )
                            .when(active_is_image, |column| {
                                column.child(image_tab_view(self, palette, connected_to_tab_strip))
                            })
                            .when(!active_is_image, |column| {
                                column.child(
                                div()
                                    .id("main-content-row")
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    // Pane split coordinates must exclude the sidebar,
                                    // so its drag handler lives on this document-only row.
                                    .on_drag_move::<DraggedEditorSplitHandle>(
                                        cx.listener(Self::on_editor_split_drag),
                                    )
                                    .on_drop::<DraggedEditorSplitHandle>(
                                        cx.listener(Self::on_editor_split_drop),
                                    )
                                    .child(
                                        div()
                            // Sized by the draggable split ratio instead of a flat
                            // flex_1, so dragging the divider actually resizes it.
                            .flex_basis(DefiniteLength::Fraction(editor_width))
                            .flex_shrink(1.)
                            .min_w_0()
                            .min_h_0()
                            .p(px(PANE_OUTER_PADDING))
                            .when(matches!(view_mode, ViewMode::Split), |style| {
                                style.border_r_1()
                            })
                            .border_color(palette.border)
                            .flex()
                            .flex_col()
                            // Accept files dragged from the OS file manager.
                            // The preview pane registers the same handler; the
                            // sidebar/file-tree area deliberately does not.
                            .on_drop::<ExternalPaths>(cx.listener(Self::handle_external_drop))
                            .child(if matches!(view_mode, ViewMode::VisualEdit) {
                                visual_edit_surface_view(
                                    visual_items,
                                    visual_items_doc_dir,
                                    visual_list_state,
                                    palette,
                                    window.scale_factor(),
                                    typography,
                                    self.resolved_font_families.rendered.clone(),
                                    connected_to_tab_strip,
                                    constrain_read_preview,
                                    selection_toolbar,
                                    self.language,
                                    self.immersion.is_none() && !self.typewriter_mode && self.active_tab().path().is_none() && self.active_tab().marked_range.is_none() && self.active_tab().document.text().is_empty(),
                                    cx,
                                )
                            } else {
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .child(
                                        div()
                                            .size_full()
                                            .p(px(PANE_INNER_PADDING))
                                            .bg(palette.surface_bg)
                                            .border_1()
                                            .when(connected_to_tab_strip, |style| style.border_t_0())
                                            .border_color(palette.border)
                                            .line_height(px(typography.editor_line_height))
                                            .text_size(px(typography.editor_font_size))
                                            .font_family(source_font_family.clone())
                                            .cursor(CursorStyle::IBeam)
                                            .id("editor-scroll")
                                            .overflow_y_scroll()
                                            .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                                            .track_scroll(&editor_scroll)
                                            .on_scroll(cx.listener(|app, _, _, _| {
                                                app.mark_sync_scroll_driver(
                                                    PaneScrollTarget::Editor,
                                                );
                                            }))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(Self::on_mouse_down),
                                            )
                                            .on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(Self::on_mouse_up),
                                            )
                                            .on_mouse_up(MouseButton::Right,cx.listener(|a,e:&MouseUpEvent,_,cx|{
                                                a.show_editor_context_menu(e.position,cx);
                                            }))
                                            .on_mouse_up_out(
                                                MouseButton::Left,
                                                cx.listener(Self::on_mouse_up),
                                            )
                                            .on_mouse_move(cx.listener(Self::on_mouse_move))
                                            .child(
                                                div()
                                                    .w_full()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        div()
                                                            .w_full()
                                                            .h(source_typewriter_boundary_space)
                                                            .flex_none(),
                                                    )
                                                    .child(EditorElement {
                                                        app: cx.entity(),
                                                        typewriter_boundary_space:
                                                            source_typewriter_boundary_space,
                                                    })
                                                    .child(
                                                        div()
                                                            .w_full()
                                                            .h(source_typewriter_boundary_space)
                                                            .flex_none(),
                                                    ),
                                            ),
                                    )
                                    .child(pane_scrollbar_view(
                                        PaneScrollTarget::Editor,
                                        &editor_scroll,
                                        palette,
                                        cx,
                                    ))
                            })
                            .when(matches!(view_mode, ViewMode::Read), |style| {
                                style.hidden()
                            }),
                    )
                    // Editor/preview divider: only in Split view, where both
                    // panes are visible. In Edit/Read the hidden pane is
                    // display:none and the divider would have nothing to split.
                    .when(matches!(view_mode, ViewMode::Split), |d| {
                        d.child(editor_split_handle_view(palette.border, cx))
                    })
                    .child(
                        div()
                            // Remaining fraction goes to the preview pane.
                            .flex_basis(DefiniteLength::Fraction(preview_width))
                            .flex_shrink(1.)
                            .min_w_0()
                            .min_h_0()
                            .p(px(PANE_OUTER_PADDING))
                            .flex()
                            .flex_col()
                            // Same external-file drop handler as the editor
                            // pane, so a drop lands wherever the cursor is.
                            .on_drop::<ExternalPaths>(cx.listener(Self::handle_external_drop))
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .when(
                                        matches!(view_mode, ViewMode::Read)
                                            && self.search_focus == Some(SearchField::Find),
                                        |pane| {
                                            pane.child(
                                                div()
                                                    .absolute()
                                                    .size_full()
                                                    .child(VisualInputElement { app: cx.entity() }),
                                            )
                                        },
                                    )
                                    .child(
                                        div()
                                            .size_full()
                                            .when(view_mode != ViewMode::Read, |pane| {
                                                pane.pl(px(PANE_INNER_PADDING))
                                            })
                                            .pr(px(PREVIEW_SCROLLBAR_SAFE_RIGHT_PADDING))
                                            .bg(palette.surface_bg)
                                            .font_family(
                                                self.resolved_font_families.rendered.clone(),
                                            )
                                            .border_1()
                                            .when(connected_to_tab_strip, |style| style.border_t_0())
                                            .border_color(palette.border)
                                            .on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                    app.end_preview_selection(cx);
                                                }),
                                            )
                                            .on_mouse_up_out(
                                                MouseButton::Left,
                                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                    app.end_preview_selection(cx);
                                                }),
                                            )
                                            .on_mouse_up(
                                                MouseButton::Right,
                                                cx.listener(|app, event: &MouseUpEvent, _, cx| {
                                                    app.show_preview_context_menu(
                                                        event.position,
                                                        None,
                                                        cx,
                                                    );
                                                }),
                                            )
                                            .child(
                                                // Virtualized preview: `list` builds
                                                // elements only for blocks near the
                                                // viewport, so preview render cost is
                                                // O(visible) rather than O(document).
                                                //
                                                // Padding lives on this wrapper, not on
                                                // the list element itself: GPUI's list
                                                // scroll math (`max_offset_for_scrollbar`)
                                                // ignores the list's own padding, so
                                                // padding on the list would make the last
                                                // row permanently unreachable at the
                                                // bottom. The wrapper keeps both insets
                                                // while the list's bounds cover exactly
                                                // its scrollable content.
                                                div()
                                                    .size_full()
                                                    .pt(px(PANE_INNER_PADDING))
                                                    .pb(px(PANE_INNER_PADDING))
                                                    .child(
                                                        list(
                                                            preview_list_state.clone(),
                                                            cx.processor(
                                                                move |app,
                                                                      ix: usize,
                                                                      _window,
                                                                      cx| {
                                                                    let block =
                                                                        &preview_items[ix];
                                                                    let row = div()
                                                                .debug_selector(move || {
                                                                    format!(
                                                                        "preview-block-row-{ix}"
                                                                    )
                                                                })
                                                                .w_full()
                                                                .line_height(px(typography
                                                                    .preview_row_line_height))
                                                                .child(preview_block_view(
                                                                    app,
                                                                    block,
                                                                    ix,
                                                                    preview_items_doc_dir
                                                                        .as_deref(),
                                                                    preview_code_line_numbers,
                                                                    preview_code_theme,
                                                                    preview_code_wrap,
                                                                    preview_display_scale,
                                                                    cx,
                                                                ));
                                                            if view_mode == ViewMode::Read {
                                                                rendered_document_column(
                                                                    row,
                                                                    constrain_read_preview,
                                                                )
                                                                    .into_any_element()
                                                            } else {
                                                                row.into_any_element()
                                                            }
                                                        },
                                                    ),
                                                )
                                                    .size_full(),
                                            ),
                                        ),
                                    )
                                    .child(preview_list_scrollbar_view(
                                        &preview_list_state,
                                        palette,
                                        cx,
                                    )),
                            )
                            .when(
                                matches!(view_mode, ViewMode::Edit | ViewMode::VisualEdit),
                                |style| style.hidden(),
                            ),
                                    ),
                                )
                            }),
                    )
                    .when_some(sidebar_layout.right, |row, width| {
                        row.child(sidebar_resize_handle_view(palette.border, SidebarPane::RightOutline, cx))
                            .child(sidebar_panel_view(self, SidebarTab::Outline, true, width, cx))
                    })
                    .when_some(self.sidebar_overlay, |row, pane| {
                        row.child(sidebar_overlay_view(self, pane, workspace_width, cx))
                    }),
            )
            .child(
                div()
                    .h(px(markion_ui::STATUS))
                    .px_3()
                    .when(self.compact_interface, |row| {
                        row.bg(self.secondary_panel_background(palette))
                            .rounded_bl(csd_radii.bottom_left)
                            .rounded_br(csd_radii.bottom_right)
                            .on_mouse_down(MouseButton::Left, cx.listener(Self::close_menu))
                    })
                    .border_t_1()
                    .border_color(palette.border)
                    .text_size(px(12.))
                    .text_color(palette.muted)
                    .flex()
                    .items_center()
                    .gap_3()
                    .when(!active_is_image, |row| {
                        let (glyph, color) = if self.active_tab().external_conflict.is_some() || self.active_tab().last_save_error.is_some() {
                            (Icon::TriangleAlert, palette.destructive_text)
                        } else if is_dirty {
                            (Icon::FileText, palette.active_text)
                        } else if self.active_tab().path().is_some() {
                            (Icon::Check, palette.active_text)
                        } else {
                            (Icon::File, palette.muted)
                        };
                        row.child(icon(glyph, 15., color))
                    })
                    .child(
                        div()
                            .debug_selector(|| "status-bar-feedback".to_string())
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(palette.text)
                            .child(status_feedback),
                    )
                    .when(!active_is_image && (self.active_tab().last_save_error.is_some() || self.active_tab().external_conflict.is_some()),|v|{
                        let label=self.tr(Msg::ItemSave);
                        v.child(crate::ui::control::button("retry-save",palette.controls(),label,Default::default())
                             .debug_selector(||"retry-save".into()).px_2().h(px(22.)).child(label)
                             .on_click(cx.listener(|app,_,w,cx|app.save_document(&SaveDocument,w,cx))))
                    })
                    .children(git_panel::workspace_entry(self, cx))
                    .when(self.ai_preferences.enabled || self.ai_ui.open || self.ai_ui.running(), |row| row.child(ai_panel::entry_view(self, cx)))
                    .when(!self.compact_interface && self.immersion.is_none() && viewport.width<px(720.),|row|row.child(self.writing_controls(window,cx)))
                    .when(!self.compact_interface && self.immersion.is_none(), |row| row.child(self.quick_open_button(window, cx)).child(self.outline_toggle_button(window, cx)))
                    .child(
                        div()
                            .debug_selector(|| "status-bar-context".to_string())
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .whitespace_nowrap()
                            .when_some(status_branch.filter(|_| inline_details), |row, branch| {
                                row.child(
                                    div()
                                        .debug_selector(|| "status-bar-branch".to_string())
                                        .max_w(px(160.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(branch),
                                )
                            })
                            .when(!active_is_image, |row| {
                                if !inline_details {
                                    return row.child(status_count_button(self, status_characters, cx));
                                }
                                row.when(has_status_branch, |row| row.child("|"))
                                    .child(status_count_button(self, status_characters, cx))
                                    .child("|")
                                    .child(status_words)
                                    .when_some(status_caret, |row, caret| {
                                        row.child("|").child(caret)
                                    })
                            }),
                    ),
            )
            .children(status_popup)
            .when(self.mode_panel && !active_is_image, |root|root.child(self.mode_overlay(window,cx)))
            .when_some(
                compact_menu_viewport.filter(|_| self.active_menu.is_some()),
                |root, viewport| root.child(compact_menu_categories((self.active_menu==Some(AppMenu::All)).then_some(&self.menu_navigation),self, viewport, cx)),
            )
            .child(active_menu_dropdown((self.menu_depth()==0).then_some(&self.menu_navigation),
                main_menu,
                compact_menu_viewport,
                self.language,
                view_mode,
                &self.menu_dropdown_offsets,
                self.heading_menu_max_level,
                &self.shortcut_overrides,
                !active_is_image,
                self.docx_import.is_running(),
                palette,
                cx,
            ))
            .when(
                self.active_menu == Some(AppMenu::File) && self.open_recent_submenu_open,
                |root| {
                    root.child(open_recent_submenu_panel(Some(&self.menu_navigation),
                        self.language,
                        self.session.recent_files.clone(),
                        AppMenu::File.dropdown_left(&self.menu_dropdown_offsets),
                        AppMenu::File.dropdown_width(self.language),
                        compact_menu_viewport,
                        palette,
                        cx,
                    ))
                },
            )
            .when(
                self.active_menu == Some(AppMenu::Format) && self.format_images_submenu_open,
                |root| {
                    root.child(format_images_submenu_panel(Some(&self.menu_navigation),
                        self.language,
                        AppMenu::Format.dropdown_left(&self.menu_dropdown_offsets),
                        AppMenu::Format.dropdown_width(self.language),
                        compact_menu_viewport,
                        &self.shortcut_overrides,
                        palette,
                        cx,
                    ))
                },
            )
            .when(
                self.active_menu == Some(AppMenu::File) && self.backup_sync_submenu_open,
                |root| {
                    root.child(backup_sync_submenu_panel(Some(&self.menu_navigation),
                        self.language,
                        git_menu_top,
                        AppMenu::File.dropdown_left(&self.menu_dropdown_offsets),
                        AppMenu::File.dropdown_width(self.language),
                        compact_menu_viewport,
                        !active_is_image,
                        &self.shortcut_overrides,
                        palette,
                        cx,
                    ))
                },
            )
            .when(
                self.active_menu == Some(AppMenu::File) && self.advanced_git_submenu_open,
                |root| {
                    root.child(advanced_git_submenu_panel(Some(&self.menu_navigation),
                        self.language,
                        git_menu_top + px(24.),
                        AppMenu::File.dropdown_left(&self.menu_dropdown_offsets),
                        AppMenu::File.dropdown_width(self.language),
                        compact_menu_viewport,
                        &self.shortcut_overrides,
                        palette,
                        cx,
                    ))
                },
            )
            .when(self.git_ui.center_open, |root| {
                root.child(git_panel::center_view(self, cx))
            })
            .when(self.git_ui.settings.is_some(), |root| {
                root.child(git_panel::settings_view(self, cx))
            })
            .when(self.git_ui.onboarding.is_some(), |root| {
                root.child(git_panel::onboarding_view(self, cx))
            })
            .when(self.git_ui.inspection.is_some(), |root| {
                root.child(git_panel::inspection_view(self, cx))
            })
            .when(
                self.git_ui.conflict.is_some() && self.git_ui.conflict_surface_open,
                |root| root.child(git_conflicts::conflict_view(self, cx)),
            )
            .when(self.search_visible, |root| {
                root.child(search_panel_view(self, window, cx))
            })
            .when(self.file_tree_context_menu.is_some(), |root| {
                root.child(file_tree_context_menu_view(self, cx))
            })
            .when(self.workspace_switcher_open, |root| {
                root.child(workspace_switcher_overlay_view(self, cx))
            })
            .when(self.preview_context_menu.is_some(), |root| {
                root.child(preview_context_menu_view(self, cx))
            })
            .when(self.editor_context_menu.is_some(), |root| {
                root.child(editor_context_menu_view(self, cx))
            })
            .when(self.tab_context_menu.is_some(), |root| {
                root.child(tab_context_menu_view(self, cx))
            })
            .when(self.block_menu.is_some(), |root| {
                root.child(visual_block_menu_overlay_view(
                    self,
                    block_menu_max_height,
                    cx,
                ))
            })
            .when(self.visual_table_menu.is_some(), |root| {
                root.child(visual_table_menu_view(self, cx))
            })
            .when(self.preferences_panel_open, |root| {
                root.child(preferences_panel_view(self, window, cx))
            })
            .when(self.ai_ui.open && self.immersion.is_none() && !self.preferences_panel_open, |root| {
                root.child(ai_panel::panel_view(self, window, cx))
            })
            .when(self.link_editor.is_some(), |root| {
                root.child(link_editor_view(self, window, cx))
            })
            .when(self.token_editor.is_some(), |root| {
                root.child(token_editor_view(self, window, cx))
            })
            .when(self.slash_commands.is_some(), |root| {
                root.child(slash_command_palette_view(self, cx))
            })
            .when(
                self.emoji_completer.is_some() && self.slash_commands.is_none(),
                |root| root.child(emoji_completer_palette_view(self, cx)),
            )
            .when(self.recovery_manager.is_some(), |root| {
                root.child(recovery_manager_view(self, cx))
            })
            .when(self.about_dialog_open, |root| {
                root.child(about_dialog_view(self, cx))
            })
            .when(self.markdown_reference_open, |root| {
                root.child(markdown_reference_view(self, cx))
            })
            .when_some(self.examples_gallery.as_ref(), |root, gallery| {
                root.child(examples_gallery::gallery_view(self, gallery, window, cx))
            })
            .children(self.diagram_zoom_view(cx))
            // Hairline window outline, painted above the chrome. No id and no
            // listeners, so it registers no hitbox and stays input-transparent.
            .when(csd_decorated, |root| {
                root.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_tl(csd_radii.top_left)
                        .rounded_tr(csd_radii.top_right)
                        .rounded_bl(csd_radii.bottom_left)
                        .rounded_br(csd_radii.bottom_right)
                        .border_1()
                        .border_color(palette.border),
                )
            })
            )
            .when_some(self.code_language_menu.as_ref(), |outer, menu| {
                outer.child(code_language::overlay(menu, self, window, cx))
            })
            .when(self.picker.open, |outer| outer.child(quick_open::overlay(self,window,cx)))
            .into_any_element()
    }
}

/// Root-hosted About Markion modal. The platform prompt detail is plain text,
/// so this purpose-built surface owns the interactive external-link rows.
pub(super) fn about_dialog_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let version = tf(
        app.language,
        Msg::DialogAboutVersion,
        &[env!("CARGO_PKG_VERSION")],
    );
    let mut links = div().flex().flex_col().gap_2().child(about_link_row(
        app,
        AboutLink::GithubStar,
        palette,
        cx,
    ));
    for link in AboutLink::ALL {
        links = links.child(about_link_row(app, link, palette, cx));
    }

    div()
        .id("about-dialog-overlay")
        .debug_selector(|| "about-dialog-overlay".to_string())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .bg(rgba(0x00000055))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .child(
            crate::ui::control::popup(palette.controls())
                .id("about-dialog-panel")
                .role(gpui::Role::Dialog)
                .aria_label(app.tr(Msg::DialogAboutTitle))
                .max_h_full()
                .overflow_y_scroll()
                .debug_selector(|| "about-dialog-panel".to_string())
                .w_full()
                .max_w(px(480.))
                .p_5()
                .text_color(palette.text)
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .debug_selector(|| "about-dialog-title".to_string())
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(app.tr(Msg::DialogAboutTitle)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .debug_selector(|| "about-dialog-version".to_string())
                                .text_size(px(13.))
                                .text_color(palette.muted)
                                .child(version),
                        )
                        .child(
                            div()
                                .debug_selector(|| "about-dialog-description".to_string())
                                .text_size(px(14.))
                                .child(app.tr(Msg::DialogAboutDescription)),
                        )
                        .child(
                            div()
                                .debug_selector(|| "about-dialog-star-invite".to_string())
                                .text_size(px(14.))
                                .text_color(palette.muted)
                                .child(app.tr(Msg::DialogAboutStarInvite)),
                        ),
                )
                .child(links)
                .child(
                    div().flex().justify_end().child(
                        div()
                            .id("about-dialog-ok")
                            .debug_selector(|| "about-dialog-ok".to_string())
                            .px_4()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(palette.active_bg)
                            .text_color(palette.active_text)
                            .hover(|style| style.bg(palette.surface_bg))
                            .child(app.tr(Msg::DialogButtonOk))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.close_about_dialog(cx);
                                }),
                            ),
                    ),
                ),
        )
}

/// Root-hosted Markdown syntax reference overlay. Presentation-only: it never
/// opens a document tab or touches derived Markdown caches.
pub(super) fn markdown_reference_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let sections = markdown_reference(app.language);
    let mut body = div()
        .id("markdown-reference-body")
        .debug_selector(|| "markdown-reference-body".to_string())
        .w_full()
        .max_h(px(420.))
        .overflow_y_scroll()
        .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
        .track_scroll(&app.markdown_reference_scroll)
        .flex()
        .flex_col()
        .gap_3();
    for (index, section) in sections.into_iter().enumerate() {
        let mut example_block = div()
            .rounded_sm()
            .px_2()
            .py_1()
            .bg(palette.surface_bg)
            .border_1()
            .border_color(palette.border)
            .font_family(DEFAULT_CODE_FONT_FAMILY)
            .text_size(px(12.))
            .flex()
            .flex_col()
            .gap_0();
        for line in section.example.lines() {
            example_block = example_block.child(div().child(line.to_string()));
        }
        body = body.child(
            div()
                .id(ElementId::from(("markdown-reference-section", index)))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(section.title),
                )
                .child(example_block)
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(palette.muted)
                        .child(section.caption),
                ),
        );
    }

    div()
        .id("markdown-reference-overlay")
        .debug_selector(|| "markdown-reference-overlay".to_string())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .bg(rgba(0x00000055))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .child(
            crate::ui::control::popup(palette.controls())
                .id("markdown-reference-panel")
                .role(gpui::Role::Dialog)
                .aria_label(app.tr(Msg::ItemMarkdownReference))
                .max_h_full()
                .overflow_y_scroll()
                .debug_selector(|| "markdown-reference-panel".to_string())
                .w_full()
                .max_w(px(560.))
                .p_5()
                .text_color(palette.text)
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .debug_selector(|| "markdown-reference-title".to_string())
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(app.tr(Msg::DialogMarkdownReferenceTitle)),
                )
                .child(markdown_tutorial_link_row(app, palette, cx))
                .child(div().relative().w_full().max_h(px(420.)).child(body).child(
                    pane_scrollbar_view(
                        PaneScrollTarget::MarkdownReference,
                        &app.markdown_reference_scroll,
                        palette,
                        cx,
                    ),
                ))
                .child(
                    div().flex().justify_end().child(
                        div()
                            .id("markdown-reference-ok")
                            .debug_selector(|| "markdown-reference-ok".to_string())
                            .px_4()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(palette.active_bg)
                            .text_color(palette.active_text)
                            .hover(|style| style.bg(palette.surface_bg))
                            .child(app.tr(Msg::DialogButtonOk))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.close_markdown_reference(cx);
                                }),
                            ),
                    ),
                ),
        )
}

fn markdown_tutorial_link_row(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let url = super::kenhuang_markdown_tutorial_url(app.language);
    div()
        .debug_selector(|| "markdown-reference-tutorial-row".to_string())
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .text_color(palette.muted)
                .child(app.tr(Msg::DialogMarkdownReferenceTutorial)),
        )
        .child(
            div()
                .id("markdown-reference-tutorial-link")
                .debug_selector(|| "markdown-reference-tutorial-link".to_string())
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .text_color(palette.active_text)
                .underline()
                .hover(|style| style.bg(palette.active_bg))
                .child(url)
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                        app.open_markdown_tutorial_link(cx);
                    }),
                ),
        )
}

fn about_link_row(
    app: &MarkionApp,
    link: AboutLink,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    div()
        .debug_selector(move || link.row_selector().to_string())
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .text_color(palette.muted)
                .child(app.tr(link.label())),
        )
        .child(
            div()
                .id(link.link_selector())
                .debug_selector(move || link.link_selector().to_string())
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .text_color(palette.active_text)
                .underline()
                .hover(|style| style.bg(palette.active_bg))
                .child(link.url())
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                        app.open_about_link(link, cx);
                    }),
                ),
        )
}

fn image_tab_view(
    app: &MarkionApp,
    palette: ThemePalette,
    connected_to_tab_strip: bool,
) -> impl IntoElement {
    let image_tab = app
        .active_tab()
        .image()
        .expect("image tab view is rendered only for image content");
    let path = image_tab.path.display().to_string();
    let content = match app.image_tab_entry(&image_tab.key) {
        PreviewImageEntry::Pending => div()
            .debug_selector(|| "image-tab-loading".to_string())
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(palette.muted)
            .child(app.tr(Msg::StatusImageLoading).to_string()),
        PreviewImageEntry::Ready(ready) => div()
            .debug_selector(|| "image-tab-ready".to_string())
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                img(ImageSource::Render(ready.image))
                    .debug_selector(|| "image-tab-bitmap".to_string())
                    .size_full()
                    .max_w(px(ready.display_width as f32))
                    .max_h(px(ready.display_height as f32))
                    .object_fit(gpui::ObjectFit::ScaleDown),
            ),
        PreviewImageEntry::Error(error) => div()
            .debug_selector(|| "image-tab-error".to_string())
            .size_full()
            .px_6()
            .flex()
            .items_center()
            .justify_center()
            .text_center()
            .text_color(palette.muted)
            .child(app.trf(Msg::StatusImageUnavailable, &[&path, &error])),
    };

    div()
        .id("image-tab-scroll")
        .debug_selector(|| "image-tab-surface".to_string())
        .flex_1()
        .min_h_0()
        .min_w_0()
        .m(px(PANE_OUTER_PADDING))
        .border_1()
        .when(connected_to_tab_strip, |surface| surface.border_t_0())
        .border_color(palette.border)
        .bg(palette.surface_bg)
        .overflow_x_scroll()
        .overflow_y_scroll()
        .track_scroll(&image_tab.scroll)
        .child(content)
}

fn visual_block_menu_overlay_view(
    app: &MarkionApp,
    max_height: Pixels,
    cx: &mut Context<MarkionApp>,
) -> AnyElement {
    let Some(menu) = app.block_menu.as_ref() else {
        return Empty.into_any_element();
    };
    let state = menu.clone();
    let Some(presentation) = app.block_menu_presentation() else {
        return Empty.into_any_element();
    };
    let ai_controls = (app.ai_preferences.enabled
        && !app.active_tab().safe_selected_range().is_empty())
    .then(|| ai_panel::selection_actions(app, cx));
    anchored()
        .position(menu.anchor)
        .offset(point(px(8.), px(8.)))
        .child(
            div()
                .debug_selector(|| "visual-block-menu-overlay".to_string())
                .child(visual_block_menu(
                    app.language,
                    state,
                    presentation,
                    app.palette(),
                    max_height,
                    ai_controls,
                    cx,
                )),
        )
        .into_any_element()
}

fn selection_toolbar_view(
    app: &MarkionApp,
    target: VisualSelectionFormatTarget,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let app_entity = cx.entity();
    let actions = [
        (
            SelectionFormatAction::Bold,
            Msg::ItemBold,
            "selection-toolbar-bold",
        ),
        (
            SelectionFormatAction::Italic,
            Msg::ItemItalic,
            "selection-toolbar-italic",
        ),
        (
            SelectionFormatAction::InlineCode,
            Msg::ItemInlineCode,
            "selection-toolbar-code",
        ),
        (
            SelectionFormatAction::Link,
            Msg::ItemLink,
            "selection-toolbar-link",
        ),
    ];
    div()
        .id("visual-selection-toolbar")
        .debug_selector(|| "visual-selection-toolbar".to_string())
        .occlude()
        .p_1()
        .rounded_md()
        .border_1()
        .border_color(palette.border)
        .bg(palette.surface_bg)
        .shadow_md()
        .font_family(".SystemUIFont")
        .line_height(px(15.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .children(actions.into_iter().map(|(action, label, id)| {
            let app_entity = app_entity.clone();
            let target = target.clone();
            div()
                .id(id)
                .debug_selector(|| id.to_string())
                .flex_shrink_0()
                .px_2()
                .py_1()
                .rounded_sm()
                .text_size(px(11.))
                .cursor_pointer()
                .hover(move |style| style.bg(palette.active_bg))
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    app_entity.update(cx, |app, cx| {
                        app.activate_selection_toolbar_action(action, target.clone(), cx);
                    });
                })
                .child(t(app.language, label))
        }))
}

fn completion_palette_panel(app: &MarkionApp, id: &'static str) -> Stateful<Div> {
    palette_controls::panel(app.palette(), id)
}

fn completion_palette_button(
    app: &MarkionApp,
    id: &'static str,
    selected: bool,
    label: SharedString,
) -> Stateful<Div> {
    palette_controls::button(app.palette(), id, selected, true, false, label).cursor_pointer()
}

fn document_overlay_anchor_for_offset(app: &MarkionApp, source_offset: usize) -> Point<Pixels> {
    let block_index = matches!(app.rendered_view_mode(), ViewMode::VisualEdit)
        .then(|| {
            visual_block_index_for_offset(
                &app.active_tab().document.visual_blocks_shared(),
                source_offset,
                app.active_tab().document.text().len(),
            )
        })
        .flatten();
    app.document_overlay_anchor(block_index)
}

fn slash_command_palette_view(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> impl IntoElement {
    let palette = app.palette();
    let state = app
        .slash_commands
        .clone()
        .expect("slash palette is rendered only while its state is present");
    let commands = localized_slash_commands(app.language, &state.query.query);
    let mut format_commands: Vec<_> = commands
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, command)| command.is_compact())
        .collect();
    // H1–H5 and Text form the first six-button row; retain each command's index
    // in the filtered results so keyboard navigation keeps its usual order.
    format_commands.sort_by_key(|(_, command)| match command {
        SlashPaletteCommand::Block(SlashCommand::Heading(level)) => usize::from(*level) - 1,
        _ => {
            SlashPaletteCommand::ALL
                .iter()
                .position(|item| item == command)
                .unwrap()
                + 6
        }
    });
    let anchor = document_overlay_anchor_for_offset(app, state.query.source_range.start);
    let query = state.query;
    anchored()
        .position(anchor)
        .offset(point(px(8.), px(8.)))
        .child(
            completion_palette_panel(app, "slash-command-palette")
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.muted)
                        .child(p1_t(app.language, P1Msg::SlashCommands)),
                )
                .when(commands.is_empty(), |panel| {
                    panel.child(
                        div()
                            .px_2()
                            .py_2()
                            .text_size(px(12.))
                            .text_color(palette.muted)
                            .child(p1_t(app.language, P1Msg::NoCommands)),
                    )
                })
                .when(!format_commands.is_empty(), |panel| {
                    panel.child(
                        div()
                            .id("slash-command-grid")
                            .debug_selector(|| "slash-command-grid".to_string())
                            .flex()
                            .flex_wrap()
                            .gap(px(2.))
                            .children(format_commands.into_iter().map(|(index, command)| {
                                slash_command_button(
                                    app,
                                    command,
                                    index,
                                    state.selected,
                                    query.clone(),
                                    cx,
                                )
                            })),
                    )
                })
                .when(
                    commands.iter().any(|command| !command.is_compact()),
                    |panel| {
                        panel.child(
                            div()
                                .pt_2()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .when(
                                    commands.iter().any(|command| command.is_compact()),
                                    |section| section.border_t_1().border_color(palette.border),
                                )
                                .children(
                                    commands
                                        .iter()
                                        .copied()
                                        .enumerate()
                                        .filter(|(_, command)| !command.is_compact())
                                        .map(|(index, command)| {
                                            slash_command_button(
                                                app,
                                                command,
                                                index,
                                                state.selected,
                                                query.clone(),
                                                cx,
                                            )
                                        }),
                                ),
                        )
                    },
                )
                .when(!commands.is_empty(), |panel| {
                    panel.child(
                        div()
                            .id("slash-command-caption")
                            .debug_selector(|| "slash-command-caption".to_string())
                            .px_2()
                            .text_size(px(11.))
                            .text_color(palette.muted)
                            .child(slash_command_label(app.language, commands[state.selected])),
                    )
                }),
        )
}

fn slash_command_button(
    app: &MarkionApp,
    command: SlashPaletteCommand,
    index: usize,
    selected: usize,
    query: SlashQuery,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    use crate::ui::icon::{Icon, icon};

    let palette = app.palette();
    let selected = index == selected;
    let label = SharedString::from(slash_command_label(app.language, command));
    let hover_query = query.clone();
    let color = if selected {
        palette.active_text
    } else {
        palette.text
    };
    completion_palette_button(
        app,
        slash_command_element_id(index),
        selected,
        label.clone(),
    )
    .when(!command.is_compact(), |button| {
        button.w_full().px_2().justify_start()
    })
    .when(command.is_compact(), |button| button.w(px(36.)))
    .child(match command {
        SlashPaletteCommand::Block(SlashCommand::Heading(level)) => {
            div().child(format!("H{level}")).into_any_element()
        }
        _ => icon(
            match command {
                SlashPaletteCommand::Block(SlashCommand::Text) => Icon::Text,
                SlashPaletteCommand::Block(SlashCommand::BulletedList) => Icon::List,
                SlashPaletteCommand::Block(SlashCommand::NumberedList) => Icon::ListOrdered,
                SlashPaletteCommand::Block(SlashCommand::TaskList) => Icon::ListTodo,
                SlashPaletteCommand::Block(SlashCommand::Quote) => Icon::Quote,
                SlashPaletteCommand::Block(SlashCommand::CodeBlock) => Icon::Braces,
                SlashPaletteCommand::Block(SlashCommand::Divider) => Icon::Minus,
                SlashPaletteCommand::Block(SlashCommand::Table) => Icon::Table,
                SlashPaletteCommand::Link => Icon::Link,
                SlashPaletteCommand::Formula => Icon::Sigma,
                SlashPaletteCommand::Image => Icon::FileImage,
                SlashPaletteCommand::Block(SlashCommand::Heading(_)) => unreachable!(),
            },
            18.,
            color,
        )
        .into_any_element(),
    })
    .when(!command.is_compact(), |button| {
        button.child(div().text_size(px(13.)).child(label))
    })
    .on_hover(cx.listener(move |app, hovered: &bool, _, cx| {
        if *hovered
            && let Some(state) = &mut app.slash_commands
            && state.query == hover_query
            && state.selected != index
        {
            state.selected = index;
            cx.notify();
        }
    }))
    .on_mouse_up(
        MouseButton::Left,
        cx.listener(move |app, _: &MouseUpEvent, _, cx| {
            app.execute_slash_command(query.clone(), command, cx);
        }),
    )
}

pub(super) fn slash_command_element_id(index: usize) -> &'static str {
    const IDS: [&str; 16] = [
        "slash-command-0",
        "slash-command-1",
        "slash-command-2",
        "slash-command-3",
        "slash-command-4",
        "slash-command-5",
        "slash-command-6",
        "slash-command-7",
        "slash-command-8",
        "slash-command-9",
        "slash-command-10",
        "slash-command-11",
        "slash-command-12",
        "slash-command-13",
        "slash-command-14",
        "slash-command-15",
    ];
    IDS[index.min(IDS.len() - 1)]
}

fn emoji_completer_palette_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let state = app
        .emoji_completer
        .clone()
        .expect("emoji palette is rendered only while its state is present");
    let matches = emoji_shortcodes_matching(&state.query.query);
    let visible_start = state.selected / EMOJI_PALETTE_LIMIT * EMOJI_PALETTE_LIMIT;
    let anchor = document_overlay_anchor_for_offset(app, state.query.source_range.start);
    let caption = matches
        .get(state.selected)
        .map(|(name, _)| format!(":{name}:  ·  {}/{}", state.selected + 1, matches.len()));
    let query = state.query;
    anchored()
        .position(anchor)
        .offset(point(px(8.), px(8.)))
        .child(
            completion_palette_panel(app, "emoji-completer-palette")
                .on_scroll(cx.listener(|app, event: &gpui::ScrollEvent, _, cx| {
                    let delta = event.delta.pixel_delta(px(16.)).y;
                    if delta != px(0.) {
                        app.page_emoji_selection(delta < px(0.), cx);
                        cx.stop_propagation();
                    }
                }))
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.muted)
                        .child(p1_t(app.language, P1Msg::EmojiShortcodes)),
                )
                .when(matches.is_empty(), |panel| {
                    panel.child(
                        div()
                            .px_2()
                            .py_2()
                            .text_size(px(12.))
                            .text_color(palette.muted)
                            .child(p1_t(app.language, P1Msg::NoEmojiMatches)),
                    )
                })
                .when(!matches.is_empty(), |panel| {
                    panel.child(
                        div()
                            .id("emoji-completer-grid")
                            .debug_selector(|| "emoji-completer-grid".to_string())
                            .flex()
                            .flex_wrap()
                            .gap(px(2.))
                            .children(
                                matches
                                    .into_iter()
                                    .enumerate()
                                    .skip(visible_start)
                                    .take(EMOJI_PALETTE_LIMIT)
                                    .map(|(index, (name, glyph))| {
                                        let query = query.clone();
                                        let hover_query = query.clone();
                                        completion_palette_button(
                                            app,
                                            emoji_completer_element_id(index - visible_start),
                                            index == state.selected,
                                            format!(":{name}:").into(),
                                        )
                                        .w(px(36.))
                                        .text_size(px(18.))
                                        .child(glyph)
                                        .on_mouse_move(cx.listener(move |app, _, _, cx| {
                                            if let Some(state) = &mut app.emoji_completer
                                                && state.query == hover_query
                                                && state.selected != index
                                            {
                                                state.selected = index;
                                                cx.notify();
                                            }
                                        }))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                                                app.execute_emoji_completion(
                                                    query.clone(),
                                                    name,
                                                    cx,
                                                );
                                            }),
                                        )
                                    }),
                            ),
                    )
                })
                .when_some(caption, |panel, caption| {
                    panel.child(
                        div()
                            .id("emoji-completer-caption")
                            .debug_selector(|| "emoji-completer-caption".to_string())
                            .px_2()
                            .text_size(px(11.))
                            .text_color(palette.muted)
                            .truncate()
                            .child(caption),
                    )
                }),
        )
}

pub(super) fn emoji_completer_element_id(index: usize) -> &'static str {
    const IDS: [&str; EMOJI_PALETTE_LIMIT] = [
        "emoji-completer-0",
        "emoji-completer-1",
        "emoji-completer-2",
        "emoji-completer-3",
        "emoji-completer-4",
        "emoji-completer-5",
        "emoji-completer-6",
        "emoji-completer-7",
        "emoji-completer-8",
        "emoji-completer-9",
        "emoji-completer-10",
        "emoji-completer-11",
        "emoji-completer-12",
        "emoji-completer-13",
        "emoji-completer-14",
        "emoji-completer-15",
        "emoji-completer-16",
        "emoji-completer-17",
        "emoji-completer-18",
        "emoji-completer-19",
        "emoji-completer-20",
        "emoji-completer-21",
        "emoji-completer-22",
        "emoji-completer-23",
        "emoji-completer-24",
        "emoji-completer-25",
        "emoji-completer-26",
        "emoji-completer-27",
        "emoji-completer-28",
        "emoji-completer-29",
        "emoji-completer-30",
        "emoji-completer-31",
        "emoji-completer-32",
        "emoji-completer-33",
        "emoji-completer-34",
        "emoji-completer-35",
    ];
    IDS[index.min(IDS.len() - 1)]
}

fn recovery_manager_view(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Div {
    let palette = app.palette();
    let entries = app
        .recovery_manager
        .as_ref()
        .map(|manager| manager.entries.clone())
        .unwrap_or_default();
    let readable_count = entries.iter().filter(|entry| entry.is_readable()).count();

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(rgba(0x00000066))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .child(
            crate::ui::control::popup(palette.controls())
                .w_full()
                .max_w(px(760.))
                .max_h(px(580.))
                .p_4()
                .text_color(palette.text)
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(16.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(p1_t(app.language, P1Msg::RecoveryManagerTitle)),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(palette.muted)
                                        .child(p1_t(app.language, P1Msg::RecoveryManagerDetail)),
                                ),
                        )
                        .child(
                            div()
                                .id("recovery-manager-close")
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .cursor_pointer()
                                .text_color(palette.muted)
                                .hover(|style| style.bg(palette.surface_bg))
                                .child("✕")
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                        app.close_recovery_manager(cx);
                                    }),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("recovery-manager-entries")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .scrollbar_width(px(8.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(entries.into_iter().enumerate().map(|(index, entry)| {
                            let restore_path = entry.recovery_path.clone();
                            let discard_path = entry.recovery_path.clone();
                            let recovery_label = entry.recovery_path.display().to_string();
                            let original_label = entry
                                .original_path
                                .as_ref()
                                .map(|path| path.display().to_string())
                                .unwrap_or_else(|| {
                                    p1_t(app.language, P1Msg::RecoveryUntitled).to_string()
                                });
                            let source_label = p1_t(
                                app.language,
                                match entry.source_state {
                                    RecoverySourceState::Untitled => P1Msg::RecoveryUntitled,
                                    RecoverySourceState::Unchanged => P1Msg::RecoveryUnchanged,
                                    RecoverySourceState::Modified => P1Msg::RecoveryModified,
                                    RecoverySourceState::Missing => P1Msg::RecoveryMissing,
                                    RecoverySourceState::Unknown => P1Msg::RecoveryUnknown,
                                },
                            );
                            let readable = entry.is_readable();
                            let error = entry.error.clone();
                            div()
                                .id(("recovery-entry", index))
                                .p_3()
                                .rounded_md()
                                .border_1()
                                .border_color(palette.border)
                                .bg(palette.surface_bg)
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(original_label),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(palette.muted)
                                                .child(recovery_label),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(if readable {
                                                    palette.muted
                                                } else {
                                                    rgb(0xdc2626)
                                                })
                                                .child(error.map_or_else(
                                                    || source_label.to_string(),
                                                    |error| {
                                                        p1_tf(
                                                            app.language,
                                                            P1Msg::RecoveryUnreadable,
                                                            &[&error],
                                                        )
                                                    },
                                                )),
                                        ),
                                )
                                .when(readable, |row| {
                                    row.child(
                                        div()
                                            .id(("restore-recovery", index))
                                            .px_3()
                                            .py_1()
                                            .rounded_md()
                                            .bg(palette.active_bg)
                                            .text_color(palette.active_text)
                                            .cursor_pointer()
                                            .child(t(app.language, Msg::DialogButtonRestore))
                                            .on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                                                    if let Err(err) = app
                                                        .restore_recovery_entry(&restore_path, cx)
                                                    {
                                                        app.status = p1_tf(
                                                            app.language,
                                                            P1Msg::RecoverySomeFailed,
                                                            &[&err.to_string()],
                                                        )
                                                        .into();
                                                        cx.notify();
                                                    }
                                                }),
                                            ),
                                    )
                                })
                                .child(
                                    div()
                                        .id(("discard-recovery", index))
                                        .px_3()
                                        .py_1()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(palette.border)
                                        .cursor_pointer()
                                        .child(t(app.language, Msg::DialogButtonDiscard))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                                                app.discard_recovery_entry(&discard_path, cx);
                                            }),
                                        ),
                                )
                        })),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .child(
                            div()
                                .id("keep-recoveries")
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .border_1()
                                .border_color(palette.border)
                                .cursor_pointer()
                                .child(p1_t(app.language, P1Msg::KeepForLater))
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                        app.close_recovery_manager(cx);
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .id("discard-all-recoveries")
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .border_1()
                                .border_color(palette.border)
                                .cursor_pointer()
                                .child(p1_t(app.language, P1Msg::DiscardAll))
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                        app.discard_all_recovery_entries(cx);
                                    }),
                                ),
                        )
                        .when(readable_count > 0, |row| {
                            row.child(
                                div()
                                    .id("restore-all-recoveries")
                                    .debug_selector(|| "restore-all-recoveries".to_string())
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(palette.active_bg)
                                    .text_color(palette.active_text)
                                    .cursor_pointer()
                                    .child(p1_t(app.language, P1Msg::RestoreAll))
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                            app.restore_all_recovery_entries(cx);
                                        }),
                                    ),
                            )
                        }),
                ),
        )
}

fn token_editor_view(
    app: &MarkionApp,
    window: &Window,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let editor = app.token_editor.as_ref().expect("token editor visible");
    let title = match editor.kind {
        TokenEditorKind::MathPayload => app.tr(Msg::VisualInlineEditFormula),
        TokenEditorKind::Raw => app.tr(Msg::VisualInlineEditSource),
    };
    let field_label = match editor.kind {
        TokenEditorKind::MathPayload => app.tr(Msg::VisualInlineFormulaLabel),
        TokenEditorKind::Raw => app.tr(Msg::VisualInlineSourceLabel),
    };
    let overlay_anchor = document_overlay_anchor_for_offset(app, editor.source_range.start);
    let viewport = window_controls::content_viewport_size(window);
    let field_height = (viewport.height - px(140.)).clamp(px(18.), px(144.));
    anchored()
        .position(overlay_anchor)
        .offset(point(px(8.), px(8.)))
        .snap_to_window_with_margin(px(8.))
        .child(
            crate::ui::control::popup(palette.controls())
                .id("document-token-editor")
                .debug_selector(|| "document-token-editor".to_string())
                .w((viewport.width - px(16.)).clamp(px(1.), px(420.)))
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_mouse_down_out(cx.listener(|app, _: &MouseDownEvent, _, cx| {
                    if app.token_editor.take().is_some() {
                        app.input_marked_len = 0;
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .border_1()
                        .border_color(rgb(0x2563eb))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(palette.muted)
                                .child(field_label),
                        )
                        .child(token_editor_value(editor, field_height, cx)),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            div()
                                .id("token-editor-cancel")
                                .px_3()
                                .py_1()
                                .cursor(CursorStyle::PointingHand)
                                .child(t(app.language, Msg::DialogButtonCancel))
                                .on_click(cx.listener(|app, _, _, cx| app.cancel_token_editor(cx))),
                        )
                        .child(
                            div()
                                .id("token-editor-apply")
                                .px_3()
                                .py_1()
                                .cursor(CursorStyle::PointingHand)
                                .child(t(app.language, Msg::DialogButtonOk))
                                .on_click(
                                    cx.listener(|app, _, _, cx| app.confirm_token_editor(cx)),
                                ),
                        ),
                ),
        )
}

fn token_editor_value(
    editor: &TokenEditorState,
    max_height: Pixels,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let cursor = editor.cursor;
    let selection = cursor.min(editor.anchor)..cursor.max(editor.anchor);
    let show_caret = selection.is_empty();
    // Give the empty draft a line for the caret and hit testing.
    let draft = if editor.draft.is_empty() {
        " ".into()
    } else {
        editor.draft.clone()
    };
    let text = StyledText::new(draft).with_highlights((!show_caret).then_some((
        selection,
        HighlightStyle {
            background_color: Some(rgba(0x2563eb30).into()),
            ..Default::default()
        },
    )));
    let layout = text.layout().clone();
    let click_layout = layout.clone();
    let entity = cx.entity();
    div()
        .id("token-editor-scroll")
        .debug_selector(|| "token-editor-scroll".to_string())
        .mt_1()
        .w_full()
        .max_h(max_height)
        .overflow_x_hidden()
        .overflow_y_scroll()
        .child(
            div()
                .id("token-editor-text")
                .debug_selector(|| "token-editor-text".to_string())
                .relative()
                .w_full()
                .pr(px(2.))
                .text_size(px(13.))
                .line_height(px(18.))
                .cursor(CursorStyle::IBeam)
                .child(text)
                .child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if show_caret && let Some(origin) = layout.position_for_index(cursor) {
                                window.paint_quad(fill(
                                    Bounds::new(origin, size(px(1.5), layout.line_height())),
                                    rgb(0x2563eb),
                                ));
                            }
                            let drag_entity = entity.clone();
                            let drag_layout = layout.clone();
                            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                                if phase == DispatchPhase::Bubble && event.dragging() {
                                    drag_entity.update(cx, |app, cx| {
                                        if app.overlay_text_drag == Some(OverlayTextDrag::Token) {
                                            let offset = preview_index_for_position(
                                                &drag_layout,
                                                event.position,
                                            );
                                            app.drag_overlay_caret(
                                                OverlayTextDrag::Token,
                                                offset,
                                                cx,
                                            );
                                        }
                                    });
                                }
                            });
                            let up_entity = entity.clone();
                            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                                if phase == DispatchPhase::Bubble
                                    && event.button == MouseButton::Left
                                {
                                    up_entity.update(cx, |app, _| {
                                        if app.overlay_text_drag == Some(OverlayTextDrag::Token) {
                                            app.overlay_text_drag = None;
                                        }
                                    });
                                }
                            });
                        },
                    )
                    .absolute()
                    .size_full(),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        window.focus(&app.focus_handle, cx);
                        app.overlay_text_drag =
                            (event.click_count < 2).then_some(OverlayTextDrag::Token);
                        let offset = preview_index_for_position(&click_layout, event.position);
                        app.place_token_editor_caret(
                            offset,
                            event.modifiers.shift,
                            event.click_count,
                            cx,
                        );
                    }),
                ),
        )
}

/// One line of an overlay editor: the value, a caret or selection, and a click
/// that maps the pointer to a byte offset in that value.
fn overlay_caret_value(
    id: &'static str,
    value: &str,
    editor: &LinkEditorState,
    field: LinkEditorField,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let drag = OverlayTextDrag::Link(field);
    let active = editor.field == field;
    let cursor = clamp_search_boundary(value, editor.cursor);
    let anchor = clamp_search_boundary(value, editor.anchor);
    // Display pasted line breaks as spaces without changing draft byte offsets.
    let text: SharedString = value.replace(['\r', '\n'], " ").into();
    let painted_line = Rc::new(RefCell::new(None::<(Pixels, gpui::ShapedLine)>));
    let line_for_click = painted_line.clone();
    let app_entity = cx.entity();
    let drag_entity = app_entity.clone();
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .mt_1()
        .w_full()
        .h(px(18.))
        .overflow_hidden()
        .text_size(px(13.))
        .cursor(CursorStyle::IBeam)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, cx| {
                    let style = window.text_style();
                    let run = TextRun {
                        len: text.len(),
                        font: style.font(),
                        color: style.color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let line = window.text_system().shape_line(text, px(13.), &[run], None);
                    let caret_width = px(1.5);
                    let visible_width = (bounds.size.width - caret_width).max(Pixels::ZERO);
                    let caret_x = line.x_for_index(cursor);
                    let scroll = window
                        .use_keyed_state("link-field-scroll", cx, |_, _| Cell::new(Pixels::ZERO));
                    let scroll = scroll.read(cx);
                    let offset = if active {
                        let min = (caret_x - visible_width).max(Pixels::ZERO);
                        let max = (line.width - visible_width).max(Pixels::ZERO).min(caret_x);
                        scroll.get().clamp(min, max)
                    } else {
                        Pixels::ZERO
                    };
                    scroll.set(offset);
                    let origin = bounds.origin - point(offset, Pixels::ZERO);
                    let height = bounds.size.height;
                    if active && cursor != anchor {
                        let anchor_x = line.x_for_index(anchor);
                        window.paint_quad(fill(
                            Bounds::new(
                                origin + point(caret_x.min(anchor_x), Pixels::ZERO),
                                size((caret_x - anchor_x).abs(), height),
                            ),
                            rgba(0x2563eb30),
                        ));
                    }
                    let _ = line.paint(origin, height, gpui::TextAlign::Left, None, window, cx);
                    if active && cursor == anchor {
                        window.paint_quad(fill(
                            Bounds::new(
                                origin + point(caret_x, Pixels::ZERO),
                                size(caret_width, height),
                            ),
                            rgb(0x2563eb),
                        ));
                    }
                    *painted_line.borrow_mut() = Some((origin.x, line.clone()));

                    let move_entity = drag_entity.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                        if phase == DispatchPhase::Bubble && event.dragging() {
                            move_entity.update(cx, |app, cx| {
                                if app.overlay_text_drag == Some(drag) {
                                    let offset =
                                        line.closest_index_for_x(event.position.x - origin.x);
                                    app.drag_overlay_caret(drag, offset, cx);
                                }
                            });
                        }
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                            drag_entity.update(cx, |app, _| {
                                if app.overlay_text_drag == Some(drag) {
                                    app.overlay_text_drag = None;
                                }
                            });
                        }
                    });
                },
            )
            .size_full(),
        )
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            cx.stop_propagation();
            let offset = line_for_click
                .borrow()
                .as_ref()
                .map_or(0, |(origin_x, line)| {
                    line.closest_index_for_x(event.position.x - *origin_x)
                });
            app_entity.update(cx, |app, cx| {
                window.focus(&app.focus_handle, cx);
                app.overlay_text_drag = (event.click_count < 2).then_some(drag);
                app.place_link_editor_caret(
                    field,
                    offset,
                    event.modifiers.shift,
                    event.click_count,
                    cx,
                );
            });
        })
}

fn link_editor_view(
    app: &MarkionApp,
    window: &Window,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let editor = app.link_editor.as_ref().expect("link editor visible");
    let preference_editor = editor.kind.is_preference();
    let value_label = match editor.kind {
        LinkEditorKind::ImageDirectory => image_t(app.language, ImageMsg::Directory),
        LinkEditorKind::PicGoEndpoint => image_t(app.language, ImageMsg::Endpoint),
        LinkEditorKind::PicGoCoreArguments | LinkEditorKind::ImageCommandArguments => {
            image_t(app.language, ImageMsg::Arguments)
        }
        LinkEditorKind::Link => p0_t(app.language, P0Msg::LinkUrl),
        LinkEditorKind::Image | LinkEditorKind::ImageProperties => {
            context_menu_t(app.language, ContextMenuMsg::ImageUrl)
        }
    };
    let field = |id: &'static str,
                 label: &'static str,
                 value: &str,
                 kind: LinkEditorField,
                 cx: &mut Context<MarkionApp>| {
        div()
            .id(id)
            .p_2()
            .rounded_sm()
            .border_1()
            .border_color(if editor.field == kind {
                rgb(0x2563eb)
            } else {
                palette.border
            })
            .cursor(CursorStyle::IBeam)
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |app, _, _, cx| app.focus_link_editor_field(kind, cx)),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(palette.muted)
                    .child(label),
            )
            .child(overlay_caret_value(
                match kind {
                    LinkEditorField::Label => "link-editor-label-text",
                    LinkEditorField::Url => "link-editor-url-text",
                    LinkEditorField::Title => "link-editor-title-text",
                },
                value,
                editor,
                kind,
                cx,
            ))
    };
    let overlay_anchor = if preference_editor {
        app.document_overlay_anchor(None)
    } else {
        document_overlay_anchor_for_offset(app, editor.source_range.start)
    };
    let viewport = window_controls::content_viewport_size(window);
    anchored()
        .position(overlay_anchor)
        .offset(point(px(8.), px(8.)))
        .snap_to_window_with_margin(px(8.))
        .child(
            crate::ui::control::popup(palette.controls())
                .id("document-link-editor")
                .debug_selector(|| "document-link-editor".to_string())
                .w((viewport.width - px(16.)).clamp(px(1.), px(420.)))
                .max_h((viewport.height - px(16.)).max(px(1.)))
                .overflow_y_scroll()
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .when(editor.kind == LinkEditorKind::Link, |panel| {
                    panel.on_mouse_down_out(cx.listener(|app, _: &MouseDownEvent, _, cx| {
                        if app
                            .link_editor
                            .as_ref()
                            .is_some_and(|editor| editor.kind == LinkEditorKind::Link)
                        {
                            app.cancel_link_editor(cx);
                        }
                    }))
                })
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(match editor.kind {
                            LinkEditorKind::Image | LinkEditorKind::ImageProperties => {
                                image_t(app.language, ImageMsg::EditImage)
                            }
                            LinkEditorKind::ImageDirectory => {
                                image_t(app.language, ImageMsg::Directory)
                            }
                            LinkEditorKind::PicGoEndpoint => {
                                image_t(app.language, ImageMsg::Endpoint)
                            }
                            LinkEditorKind::PicGoCoreArguments
                            | LinkEditorKind::ImageCommandArguments => {
                                image_t(app.language, ImageMsg::Arguments)
                            }
                            LinkEditorKind::Link => p0_t(app.language, P0Msg::EditLink),
                        }),
                )
                .when(editor.kind == LinkEditorKind::Image, |panel| {
                    panel.child(
                        div()
                            .id("link-editor-choose-image")
                            .debug_selector(|| "link-editor-choose-image".to_string())
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(palette.border)
                            .cursor_pointer()
                            .hover(move |style| style.bg(palette.active_bg))
                            .child(image_t(app.language, ImageMsg::ChooseFile))
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.choose_image_from_settings(window, cx);
                            })),
                    )
                })
                .when(!preference_editor, |panel| {
                    panel.child(field(
                        "link-editor-label",
                        if matches!(
                            editor.kind,
                            LinkEditorKind::Image | LinkEditorKind::ImageProperties
                        ) {
                            context_menu_t(app.language, ContextMenuMsg::ImageAlt)
                        } else {
                            p0_t(app.language, P0Msg::LinkText)
                        },
                        &editor.label,
                        LinkEditorField::Label,
                        cx,
                    ))
                })
                .child(field(
                    "link-editor-url",
                    value_label,
                    &editor.url,
                    LinkEditorField::Url,
                    cx,
                ))
                .when(!preference_editor, |panel| {
                    panel.child(field(
                        "link-editor-title",
                        p0_t(app.language, P0Msg::OptionalTitle),
                        &editor.title,
                        LinkEditorField::Title,
                        cx,
                    ))
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            div()
                                .id("link-editor-cancel")
                                .px_3()
                                .py_1()
                                .cursor(CursorStyle::PointingHand)
                                .child(t(app.language, Msg::DialogButtonCancel))
                                .on_click(cx.listener(|app, _, _, cx| app.cancel_link_editor(cx))),
                        )
                        .child(
                            div()
                                .id("link-editor-apply")
                                .px_3()
                                .py_1()
                                .rounded_sm()
                                .bg(rgb(0x2563eb))
                                .text_color(rgb(0xffffff))
                                .cursor(CursorStyle::PointingHand)
                                .child(p0_t(app.language, P0Msg::Apply))
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.confirm_link_editor(window, cx)
                                })),
                        ),
                ),
        )
}

fn rendered_document_column(row: Div, constrain_width: Option<f32>) -> Div {
    if let Some(width) = constrain_width {
        // Center the wide column as before, with a minimum leading margin
        // so the grip fits even when there is little or no space to center.
        div()
            .w_full()
            .pl(px(PANE_INNER_PADDING))
            .flex()
            .child(
                div()
                    .flex_1()
                    .min_w(px(VISUAL_BLOCK_GRIP_GUTTER - PANE_INNER_PADDING)),
            )
            .child(row.min_w_0().max_w(px(width)))
            .child(div().flex_1())
    } else {
        div().w_full().pl(px(VISUAL_BLOCK_GRIP_GUTTER)).child(row)
    }
}

pub(super) fn visual_edit_surface_view(
    items: std::sync::Arc<Vec<VisualBlock>>,
    document_dir: Option<PathBuf>,
    list_state: ListState,
    palette: ThemePalette,
    display_scale: f32,
    typography: DocumentTypographyMetrics,
    rendered_font_family: SharedString,
    connected_to_tab_band: bool,
    constrain_width: Option<f32>,
    selection_toolbar: Option<(usize, VisualSelectionFormatTarget)>,
    language: Language,
    show_examples: bool,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let input_bridge = VisualInputElement { app: cx.entity() };
    let visual_list_app = cx.entity();
    let scrollbar_list = list_state.clone();
    let preview_row_line_height = typography.preview_row_line_height;
    let row_processor = cx.processor(move |app, ix: usize, _window, cx| {
        if ix >= items.len() {
            return visual_end_padding_view(app, cx).into_any_element();
        }
        let row = div()
            .debug_selector(move || format!("visual-document-row-{ix}"))
            .w_full()
            .line_height(px(preview_row_line_height))
            .when(app.typewriter_mode && ix == 0, |row| {
                let boundary_space =
                    app.active_tab()
                        .visual_end_padding_height
                        .unwrap_or_else(|| {
                            visual_end_padding_height(
                                app.active_tab().visual_list.viewport_bounds().size.height,
                            )
                        });
                row.pt(boundary_space)
            })
            .child(visual_block_view(
                app,
                &items[ix],
                ix,
                document_dir.as_deref(),
                display_scale,
                cx,
            ));
        let row = if app.visual_source_lines {
            let block = &items[ix];
            // Number the first source line of prose and the actual payload
            // lines of open code blocks (painted in visual_code_editor).
            let code_lines = matches!(
                block.kind,
                VisualBlockKind::CodeBlock {
                    diagram_source: None,
                    ..
                }
            ) && matches!(block.editor, Some(VisualBlockEditor::Code { .. }))
                && !(app.visual_code_folding
                    && app
                        .active_tab()
                        .folded_visual_code_blocks
                        .contains(&block.id));
            let starts = app.active_tab().shared_line_offsets();
            let line = starts.partition_point(|&start| start <= block.source_range.start);
            let gutter = (starts.len().ilog10().max(3) + 1) as f32 * 8.;
            let row = row.relative().when(
                !code_lines && !matches!(block.kind, VisualBlockKind::Whitespace),
                |row| {
                    row.child(
                        div()
                            .absolute()
                            .left(px(-VISUAL_BLOCK_GRIP_GUTTER - gutter))
                            .w(px(gutter))
                            .text_right()
                            .text_size(px(11.))
                            .top_0()
                            .text_color(palette.muted)
                            .child(line.to_string()),
                    )
                },
            );
            div().w_full().pl(px(gutter)).child(row)
        } else {
            row
        };
        let row = rendered_document_column(row, constrain_width).into_any_element();
        if let Some((index, target)) = &selection_toolbar
            && *index == ix
        {
            return SelectionToolbarRow {
                app: cx.entity(),
                row,
                toolbar: Some(selection_toolbar_view(app, target.clone(), cx).into_any_element()),
            }
            .into_any_element();
        }
        row
    });
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .on_scroll(cx.listener(|app, event: &gpui::ScrollEvent, window, cx| {
            app.close_language_menu(window, cx);
            app.handle_visual_block_menu_scroll(event, cx);
        }))
        // Resolve pending grip clicks in Bubble phase (not Capture with
        // stop_propagation) so GPUI's descendant MouseUp capture handlers
        // always clear `pending_mouse_down` and `clicked_state`.
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|app, event: &MouseUpEvent, _, cx| {
                if app.finish_visual_block_grip_press(
                    event.position,
                    event.modifiers,
                    cx.has_active_drag(),
                    cx,
                ) {
                    cx.stop_propagation();
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|app, event: &MouseUpEvent, _, cx| {
                app.finish_visual_block_grip_press(
                    event.position,
                    event.modifiers,
                    cx.has_active_drag(),
                    cx,
                );
            }),
        )
        .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
            if app.typing_chrome_suppressed {
                app.typing_chrome_suppressed = false;
                cx.notify();
            }
        }))
        .child(
            div()
                .size_full()
                .pr(px(PREVIEW_SCROLLBAR_SAFE_RIGHT_PADDING))
                .bg(palette.surface_bg)
                .font_family(rendered_font_family)
                .border_1()
                .when(connected_to_tab_band, |surface| surface.border_t_0())
                .border_color(palette.border)
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, _: &MouseDownEvent, _, cx| {
                        // Bubble after row/chrome handlers: collapse expanded
                        // source panes unless a collapsible block retained this click.
                        if !app.active_tab().expanded_visual_source_blocks.is_empty()
                            || app.active_tab().retain_visual_source_expand.is_some()
                        {
                            app.active_tab_mut().apply_visual_source_outside_click();
                            cx.notify();
                        }
                    }),
                )
                // Keep the writing-area padding outside the list's scroll extent.
                .child(
                    div()
                        .size_full()
                        .pt(px(PANE_INNER_PADDING))
                        .pb(px(PANE_INNER_PADDING))
                        .child(VisualListElement {
                            list: list(list_state, row_processor).size_full(),
                            app: visual_list_app,
                        }),
                ),
        )
        .child(
            div()
                .absolute()
                .top(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .left(px(0.))
                .child(input_bridge),
        )
        .when(show_examples, |surface| {
            // Only the buttons capture input. The insertion row remains a
            // normal Visual Edit row, independent of the helper's layout.
            let actions = div().w_full().flex().flex_wrap().gap_2().children(
                [
                    ("blank-draft-open", Icon::FolderOpen, Msg::ItemOpen),
                    (
                        "blank-draft-examples",
                        Icon::FileText,
                        Msg::ItemExamplesTemplates,
                    ),
                    ("blank-draft-quick", Icon::Search, Msg::QuickOpen),
                ]
                .into_iter()
                .map(|(id, glyph, msg)| {
                    let label = t(language, msg);
                    let run = move |app: &mut MarkionApp,
                                    _: &(),
                                    w: &mut Window,
                                    cx: &mut Context<MarkionApp>| {
                        match msg {
                            Msg::ItemOpen => app.open_document(&OpenDocument, w, cx),
                            Msg::ItemExamplesTemplates => {
                                app.show_examples_templates(&ShowExamplesTemplates, w, cx)
                            }
                            _ => app.quick_open(&QuickOpen, w, cx),
                        }
                    };
                    let accessible = cx.listener(run);
                    crate::ui::control::button(id, palette.controls(), label, Default::default())
                        .debug_selector(move || id.into())
                        .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
                            accessible(&(), w, cx)
                        })
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .h(px(32.))
                        .rounded_md()
                        .bg(palette.panel_bg)
                        .border_1()
                        .border_color(palette.border)
                        .text_color(palette.text)
                        .text_size(px(12.))
                        .cursor_pointer()
                        .child(icon(glyph, 15., palette.active_text))
                        .child(label)
                        .on_click(
                            cx.listener(move |app, _: &ClickEvent, w, cx| run(app, &(), w, cx)),
                        )
                }),
            );
            surface.child(
                div()
                    .absolute()
                    .left(px(1.))
                    .right(px(PREVIEW_SCROLLBAR_SAFE_RIGHT_PADDING + 1.))
                    .top(px(38. + typography.paragraph_line_height))
                    .child(rendered_document_column(actions, constrain_width)),
            )
        })
        .child(list_pane_scrollbar_view(
            "visual-pane-scrollbar",
            &scrollbar_list,
            PaneScrollTarget::Visual,
            palette,
            cx,
        ))
}

pub(super) fn search_panel_view(
    app: &MarkionApp,
    window: &Window,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let summary = match app.search_result {
        SearchResultState::Ready => app.trf(
            Msg::SearchProgress,
            &[
                &app.current_search_index
                    .map_or(1, |index| index + 1)
                    .to_string(),
                &app.search_matches.len().to_string(),
            ],
        ),
        _ => app.search_summary().into(),
    };
    let can_navigate = matches!(app.search_result, SearchResultState::Ready);
    let can_replace = can_navigate && app.replace_visible;
    let invalid = matches!(app.search_result, SearchResultState::InvalidPattern(_));
    let top = px(8.
        + if app.compact_interface {
            COMPACT_BAR_HEIGHT
        } else {
            28. + document_tab_band_height(app.tabs.len())
        });
    let viewport = window_controls::content_viewport_size(window);
    let moved_width = px(SEARCH_OVERLAY_MAX_WIDTH)
        .min(viewport.width - px(2. * SEARCH_OVERLAY_MARGIN))
        .max(px(0.));
    // A moved overlay is re-clamped every frame against the current viewport
    // so a window shrink pulls it back inside; the stored origin is kept.
    let moved_origin = app.search_overlay_origin.map(|origin| {
        let height = app
            .search_overlay_bounds
            .map_or(px(80.), |bounds| bounds.size.height);
        clamp_search_overlay_origin(origin, size(moved_width, height), viewport)
    });
    let bounds_entity = cx.entity();

    let container = match moved_origin {
        Some(origin) => div().absolute().left(origin.x).top(origin.y).w(moved_width),
        None => div()
            .absolute()
            .top(top)
            .left(px(SEARCH_OVERLAY_MARGIN))
            .right(px(SEARCH_OVERLAY_MARGIN))
            .flex()
            .justify_end(),
    };
    container.child(
        crate::ui::control::popup(palette.controls())
            .id("search-panel")
            .role(gpui::Role::Group)
            .aria_label(app.tr(Msg::ItemFind))
            .debug_selector(|| "search-panel".to_string())
            .relative()
            .w_full()
            .max_w(px(SEARCH_OVERLAY_MAX_WIDTH))
            .px_3()
            .py_2()
            .occlude()
            .flex()
            .flex_col()
            .gap_2()
            .on_drag_move::<DraggedSearchOverlay>(cx.listener(
                |app, event: &DragMoveEvent<DraggedSearchOverlay>, window, cx| {
                    let Some(bounds) = app.search_overlay_bounds else {
                        return;
                    };
                    let origin = clamp_search_overlay_origin(
                        event.event.position
                            - app.search_overlay_grab
                            - point(px(0.), window_controls::top_titlebar_inset(window)),
                        bounds.size,
                        window_controls::content_viewport_size(window),
                    );
                    if app.search_overlay_origin != Some(origin) {
                        app.search_overlay_origin = Some(origin);
                        cx.notify();
                    }
                },
            ))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, _, cx| {
                        // The canvas fills the panel's padding box; add
                        // back the 1 px border to get the panel's bounds.
                        let border = px(1.);
                        let panel = Bounds {
                            origin: bounds.origin - point(border, border),
                            size: size(
                                bounds.size.width + border * 2.,
                                bounds.size.height + border * 2.,
                            ),
                        };
                        bounds_entity.update(cx, |app, _| {
                            app.search_overlay_bounds = Some(panel);
                        });
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(search_overlay_grip(app, palette, cx))
            .child(
                div()
                    .debug_selector(|| "search-find-row".to_string())
                    .w_full()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div()
                            .w(px(56.))
                            .text_size(px(12.))
                            .text_color(palette.muted)
                            .child(app.tr(Msg::SearchFind)),
                    )
                    .child(search_field_view(
                        SearchField::Find,
                        &app.search_query,
                        app.search_focus == Some(SearchField::Find),
                        invalid,
                        palette,
                        cx,
                    ))
                    .child(
                        div()
                            .min_w(px(52.))
                            .text_size(px(12.))
                            .text_color(palette.muted)
                            .child(summary),
                    )
                    .child(search_toolbar_button(
                        app.tr(Msg::SearchPrev),
                        palette,
                        app.search_control_focus == Some(SearchOverlayControl::Previous),
                        can_navigate,
                        cx.listener(MarkionApp::click_find_previous),
                    ))
                    .child(search_toolbar_button(
                        app.tr(Msg::SearchNext),
                        palette,
                        app.search_control_focus == Some(SearchOverlayControl::Next),
                        can_navigate,
                        cx.listener(MarkionApp::click_find_next),
                    ))
                    .child(search_toolbar_button(
                        app.tr(Msg::SearchMatchCase),
                        palette,
                        app.search_case_sensitive
                            || app.search_control_focus == Some(SearchOverlayControl::MatchCase),
                        true,
                        cx.listener(MarkionApp::click_toggle_case),
                    ))
                    .child(search_toolbar_button(
                        app.tr(Msg::SearchUseRegex),
                        palette,
                        app.search_regex
                            || app.search_control_focus == Some(SearchOverlayControl::Regex),
                        true,
                        cx.listener(MarkionApp::click_toggle_regex),
                    ))
                    .child(search_toolbar_button(
                        app.tr(Msg::SearchClose),
                        palette,
                        app.search_control_focus == Some(SearchOverlayControl::Close),
                        true,
                        cx.listener(MarkionApp::click_close_search),
                    )),
            )
            .when(app.replace_visible, |panel| {
                panel.child(
                    div()
                        .debug_selector(|| "search-replace-row".to_string())
                        .w_full()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            div()
                                .w(px(56.))
                                .text_size(px(12.))
                                .text_color(palette.muted)
                                .child(app.tr(Msg::SearchReplace)),
                        )
                        .child(search_field_view(
                            SearchField::Replace,
                            &app.replace_text,
                            app.search_focus == Some(SearchField::Replace),
                            false,
                            palette,
                            cx,
                        ))
                        .child(search_toolbar_button(
                            app.tr(Msg::SearchReplaceCurrent),
                            palette,
                            app.search_control_focus == Some(SearchOverlayControl::ReplaceCurrent),
                            can_replace,
                            cx.listener(MarkionApp::click_replace_current),
                        ))
                        .child(search_toolbar_button(
                            app.tr(Msg::SearchReplaceAll),
                            palette,
                            app.search_control_focus == Some(SearchOverlayControl::ReplaceAll),
                            can_replace,
                            cx.listener(MarkionApp::click_replace_all),
                        )),
                )
            })
            .when(
                app.search_form == SearchPanelForm::Replace
                    && matches!(app.rendered_view_mode(), ViewMode::Read),
                |panel| {
                    panel.child(
                        div()
                            .debug_selector(|| "search-read-guidance".to_string())
                            .text_size(px(12.))
                            .text_color(palette.muted)
                            .child(app.tr(Msg::SearchReadReplaceUnavailable)),
                    )
                },
            ),
    )
}

const SEARCH_OVERLAY_MAX_WIDTH: f32 = 680.;

/// The overlay's move grip: a dotted strip in the panel's leading padding.
/// Press records the grab offset, a drag moves the panel (see the panel's
/// `on_drag_move`), and a double-click restores the default position.
fn search_overlay_grip(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let tooltip_label = SharedString::from(app.tr(Msg::SearchMoveGrip));
    div()
        .id("search-overlay-grip")
        .debug_selector(|| "search-overlay-grip".to_string())
        .absolute()
        .left(px(1.))
        .top(px(6.))
        .bottom(px(6.))
        .w(px(10.))
        .rounded_sm()
        .cursor(CursorStyle::OpenHand)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .hover(move |style| style.bg(palette.border))
        .children((0..4).map(move |_| div().size(px(2.)).rounded_full().bg(palette.muted)))
        .tooltip(move |_, cx| {
            cx.new(|_| SearchTooltip {
                palette,
                label: tooltip_label.clone(),
            })
            .into()
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                if event.click_count >= 2 {
                    if app.search_overlay_origin.take().is_some() {
                        cx.notify();
                    }
                    return;
                }
                if let Some(bounds) = app.search_overlay_bounds {
                    app.search_overlay_grab = event.position - bounds.origin;
                }
            }),
        )
        .on_drag(DraggedSearchOverlay, |_, _, _, cx| cx.new(|_| Empty))
}

pub(super) fn hide_search_overlay_state(
    search_visible: &mut bool,
    replace_visible: &mut bool,
    search_focus: &mut Option<SearchField>,
    input_marked_len: &mut usize,
) {
    *search_visible = false;
    *replace_visible = false;
    *search_focus = None;
    *input_marked_len = 0;
}

pub(super) fn search_field_view(
    field_kind: SearchField,
    field: &SearchFieldState,
    active: bool,
    invalid: bool,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let border = if invalid {
        palette.invalid
    } else if active {
        palette.active_bg
    } else {
        palette.border
    };
    let buffer = field.buffer.clone();
    let selection = field.selection();
    let before = buffer.get(..selection.start).unwrap_or("").to_string();
    let selected = buffer.get(selection.clone()).unwrap_or("").to_string();
    let after = buffer.get(selection.end..).unwrap_or("").to_string();
    let has_selection = !selection.is_empty();
    let text_bounds: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
    // Where the buffer's first glyph is painted (after padding and horizontal
    // scroll) and the font it is shaped with, so pointer x maps to a byte
    // offset by measuring the real text instead of estimating glyph widths.
    let text_metrics: Rc<RefCell<Option<(Pixels, Font)>>> = Rc::new(RefCell::new(None));
    let metrics_for_click = text_metrics.clone();
    let bounds_for_click = text_bounds.clone();
    let buffer_for_click = buffer.clone();
    let app_entity = cx.entity();
    let bounds_entity = app_entity.clone();
    let drag_entity = app_entity.clone();
    let debug_selector = match field_kind {
        SearchField::Find => "search-find-field",
        SearchField::Replace => "search-replace-field",
        SearchField::Git(index) => [
            "git-root-field",
            "git-new-root-field",
            "git-message-field",
            "git-author-field",
            "git-email-field",
            "git-file-types-field",
        ][index],
        SearchField::GitSetup(index) => [
            "git-setup-remote-field",
            "git-setup-destination-field",
            "git-setup-branch-field",
            "git-setup-author-field",
            "git-setup-email-field",
        ][index],
        SearchField::GitCommit => "git-commit-message-field",
    };

    div()
        .id(match field_kind {
            SearchField::Find => "search-find-field",
            SearchField::Replace => "search-replace-field",
            SearchField::Git(index) => [
                "git-root-field",
                "git-new-root-field",
                "git-message-field",
                "git-author-field",
                "git-email-field",
                "git-file-types-field",
            ][index],
            SearchField::GitSetup(index) => [
                "git-setup-remote-field",
                "git-setup-destination-field",
                "git-setup-branch-field",
                "git-setup-author-field",
                "git-setup-email-field",
            ][index],
            SearchField::GitCommit => "git-commit-message-field",
        })
        .debug_selector(move || debug_selector.to_string())
        .min_w(px(180.))
        .max_w(px(300.))
        .flex_1()
        .relative()
        .overflow_x_scroll()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(border)
        .bg(palette.surface_bg)
        .text_color(palette.text)
        .text_size(px(12.))
        .cursor(CursorStyle::IBeam)
        .hover(move |style| style.border_color(palette.active_bg))
        // The editable area contains only the exact field buffer. Identity,
        // empty-state feedback and validation live in adjacent chrome.
        .child(
            div()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .relative()
                .child(div().child(before))
                .when(has_selection, |d| {
                    d.child(div().bg(palette.input_selection).child(selected))
                })
                .when(active && !has_selection, |d| {
                    d.child(div().w(px(1.5)).h(px(13.)).bg(palette.active_bg))
                })
                .child(div().child(after))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let font = window.text_style().font();
                            *text_metrics.borrow_mut() = Some((bounds.left(), font.clone()));
                            // Window-level listeners keep a drag selection
                            // extending after the pointer leaves the field.
                            let move_entity = drag_entity.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    if phase != DispatchPhase::Bubble || !event.dragging() {
                                        return;
                                    }
                                    move_entity.update(cx, |app, cx| {
                                        if app.search_field_drag != Some(field_kind)
                                            || app.search_focus != Some(field_kind)
                                        {
                                            return;
                                        }
                                        let Some(field) = app.focused_search_field_mut() else {
                                            return;
                                        };
                                        let offset = search_field_offset_at(
                                            window,
                                            &font,
                                            &field.buffer,
                                            event.position.x - bounds.left(),
                                            px(12.),
                                        );
                                        if field.cursor != offset {
                                            field.cursor = offset;
                                            field.marked_range = None;
                                            cx.notify();
                                        }
                                    });
                                },
                            );
                            let up_entity = drag_entity.clone();
                            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                                if phase == DispatchPhase::Bubble
                                    && event.button == MouseButton::Left
                                {
                                    up_entity.update(cx, |app, _| {
                                        if app.search_field_drag == Some(field_kind) {
                                            app.search_field_drag = None;
                                        }
                                    });
                                }
                            });
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                ),
        )
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, _, cx| {
                    *text_bounds.borrow_mut() = Some(bounds);
                    bounds_entity.update(cx, |app, _| {
                        app.search_field_bounds[match field_kind {
                            SearchField::Find => 0,
                            SearchField::Replace => 1,
                            SearchField::Git(index) => index + 2,
                            SearchField::GitSetup(index) => index + 8,
                            SearchField::GitCommit => 7,
                        }] = Some(bounds);
                    });
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            cx.stop_propagation();
            let offset = match metrics_for_click.borrow().as_ref() {
                Some((origin_x, font)) => search_field_offset_at(
                    window,
                    font,
                    &buffer_for_click,
                    event.position.x - *origin_x,
                    px(12.),
                ),
                None => {
                    let Some(bounds) = bounds_for_click.borrow().as_ref().copied() else {
                        return;
                    };
                    name_x_to_offset(&buffer_for_click, event.position.x - bounds.left())
                }
            };
            app_entity.update(cx, |app, cx| {
                window.focus(&app.focus_handle, cx);
                app.search_visible = !matches!(
                    field_kind,
                    SearchField::Git(_) | SearchField::GitSetup(_) | SearchField::GitCommit
                );
                app.search_focus = Some(field_kind);
                app.search_control_focus = match field_kind {
                    SearchField::Find => Some(SearchOverlayControl::FindField),
                    SearchField::Replace => Some(SearchOverlayControl::ReplaceField),
                    SearchField::Git(_) | SearchField::GitSetup(_) | SearchField::GitCommit => None,
                };
                app.file_tree_query_focused = false;
                app.search_field_drag = (event.click_count < 2).then_some(field_kind);
                if let Some(field) = app.focused_search_field_mut() {
                    let offset = clamp_search_boundary(&field.buffer, offset);
                    match event.click_count {
                        // Double-click selects the word, triple-click the field.
                        2 => {
                            let word = search_word_range(&field.buffer, offset);
                            field.anchor = word.start;
                            field.cursor = word.end;
                        }
                        count if count >= 3 => {
                            field.anchor = 0;
                            field.cursor = field.buffer.len();
                        }
                        _ => {
                            field.cursor = offset;
                            if !event.modifiers.shift {
                                field.anchor = field.cursor;
                            }
                        }
                    }
                    field.marked_range = None;
                }
                cx.notify();
            });
        })
}

/// The byte offset in a single-line field's `buffer` closest to `x`, measured
/// from the first glyph with the field's real shaped text.
fn search_field_offset_at(
    window: &Window,
    font: &Font,
    buffer: &str,
    x: Pixels,
    font_size: Pixels,
) -> usize {
    if buffer.is_empty() {
        return 0;
    }
    let run = TextRun {
        len: buffer.len(),
        font: font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let index = window
        .text_system()
        .layout_line(buffer, font_size, &[run], None)
        .closest_index_for_x(x);
    clamp_search_boundary(buffer, index)
}

fn search_toolbar_button(
    label: &'static str,
    palette: ThemePalette,
    active: bool,
    enabled: bool,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let tooltip_label = SharedString::from(label);
    crate::ui::control::button(
        SharedString::from(format!("search-button-{label}")),
        palette.controls(),
        label,
        markion_ui::State {
            selected: active,
            disabled: !enabled,
            ..Default::default()
        },
    )
    .tooltip(move |_, cx| {
        cx.new(|_| SearchTooltip {
            palette,
            label: tooltip_label.clone(),
        })
        .into()
    })
    .px_2()
    .border_1()
    .border_color(palette.border)
    .when(enabled, |v| v.on_mouse_up(MouseButton::Left, listener))
    .child(label)
}

pub(super) struct SearchTooltip {
    pub(super) palette: ThemePalette,
    pub(super) label: SharedString,
}

impl Render for SearchTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let tip = div();
        #[cfg(test)]
        let tip = {
            let label = self.label.clone();
            tip.debug_selector(move || format!("tooltip-{label}"))
        };
        tip.py_1()
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(self.palette.border)
            .bg(self.palette.panel_bg)
            .text_size(px(12.))
            .text_color(self.palette.text)
            .child(self.label.clone())
    }
}

/// Inline name editor field used when the file-tree panel is hidden (the
/// tab-bar Rename action): a bordered single-line input with the localized
/// "Name" label, a visible caret and selection, and click-to-position.
pub(super) fn pending_name_prompt_view(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Div {
    let palette = app.palette();
    if app.pending_name_input.is_none() {
        return div().hidden();
    }
    let label = app.tr(Msg::FileTreeNamePromptLabel);
    div()
        .debug_selector(|| "document-name-prompt".to_string())
        .mb_2()
        .min_w(px(180.))
        .max_w(px(320.))
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        // The editor is always active when shown (it captures keystrokes),
        // so use the same accent blue as the active search field.
        .border_color(rgb(0x2563eb))
        .bg(palette.surface_bg)
        .text_size(px(12.))
        .text_color(palette.text)
        .flex()
        .items_center()
        .gap_2()
        .child(div().text_color(palette.muted).child(label))
        .child(name_editor_text_view(app, cx))
}

/// Locate an inline editor only when a name operation is pending.
pub(super) fn tree_editor_target(app: &MarkionApp, projection: &TreeProjection) -> Option<usize> {
    let pending = app.pending_name_input.as_ref()?;
    let target = match pending.kind {
        PendingNameKind::Rename => pending.target.as_ref()?,
        _ => &pending.parent,
    };
    let tree = app.file_tree.as_ref()?;
    projection
        .indices
        .iter()
        .position(|&index| tree.entries[index].path == *target)
}

/// Map a click's x-offset (relative to the text's left edge) to a byte offset
/// in `text`, snapping to the nearest character boundary. Uses the same
/// per-glyph width estimate the tree uses for its content width and horizontal
/// scroll, so the caret lands where clicks appear.
fn name_x_to_offset(text: &str, rel_x: Pixels) -> usize {
    let rel = f32::from(rel_x).max(0.);
    let mut acc = 0f32;
    let mut offset = 0usize;
    for ch in text.chars() {
        let w = if ch.is_ascii() { 7. } else { 12. };
        if acc + w * 0.5 > rel {
            break;
        }
        acc += w;
        offset += ch.len_utf8();
    }
    offset
}

/// The editable text portion of the inline name editor: the buffer with a
/// visible caret (when the selection is collapsed) and selection highlight
/// (when non-empty), plus click-to-position. Captures the text element's
/// bounds via a `canvas` overlay so a mouse-down can map its window x to a
/// caret offset.
fn name_editor_text_view(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Stateful<Div> {
    let app_entity = cx.entity();
    let pending = app
        .pending_name_input
        .as_ref()
        .expect("name editor view requires an open prompt");
    let buffer = pending.buffer.clone();
    let selection = pending.selection();
    let before = buffer.get(..selection.start).unwrap_or("").to_string();
    let selected = buffer.get(selection.clone()).unwrap_or("").to_string();
    let after = buffer.get(selection.end..).unwrap_or("").to_string();
    let has_selection = !selected.is_empty();
    let text_bounds: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
    let bounds_for_click = text_bounds.clone();
    let buffer_for_click = buffer.clone();

    div()
        .id("name-editor-text")
        .debug_selector(|| "name-editor-text".into())
        .relative()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .child(div().child(before))
                .when(has_selection, |d| {
                    d.child(div().bg(rgba(0x2563eb30)).child(selected))
                })
                .when(!has_selection, |d| {
                    d.child(div().w(px(1.5)).h(px(13.)).bg(rgb(0x2563eb)))
                })
                .child(div().child(after)),
        )
        // Capture this element's bounds so a mouse-down can map its window x
        // to a caret byte offset. Paints nothing; only the bounds matter.
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, _, _| {
                    *text_bounds.borrow_mut() = Some(bounds);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .on_mouse_down(MouseButton::Left, move |event, _window, cx| {
            // Clicks inside the field position the caret instead of
            // click-away-committing (handled by the ancestor workspace-row).
            cx.stop_propagation();
            let offset = match bounds_for_click.borrow().as_ref() {
                Some(bounds) => {
                    name_x_to_offset(&buffer_for_click, event.position.x - bounds.left())
                }
                None => return,
            };
            app_entity.update(cx, |app, cx| {
                if let Some(pending) = app.pending_name_input.as_mut() {
                    pending.clamp_to_boundaries();
                    let max = pending.buffer.len();
                    pending.cursor = offset.min(max);
                    if event.modifiers.shift {
                        // anchor stays; cursor extends the selection
                    } else {
                        pending.anchor = pending.cursor;
                    }
                    cx.notify();
                }
            });
        })
}

/// An editor rendered in place of a tree row: the entry's icon plus the
/// editable name field. Used both for in-row rename/create editing and for the
/// panel-top fallback when the target row is not visible.
fn name_editor_row_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
    depth: usize,
    icon_kind: IconKind,
    tree_content_width: f32,
) -> Div {
    let palette = app.chrome_item_palette(app.palette());
    let text_color = palette.active_text;
    div()
        .ml(px(depth as f32 * 12.))
        .w_full()
        .min_w(px(tree_content_width))
        .px_2()
        .py(px(1.))
        .rounded_md()
        .bg(palette.active_bg)
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(text_color)
        .flex()
        .items_center()
        .gap_2()
        .min_w_0()
        .child(file_icons::file_tree_icon(
            icon_kind,
            true,
            text_color,
            palette.active_text,
        ))
        .child(name_editor_text_view(app, cx))
}

/// The panel-top fallback editor (target row not visible). Renders a single
/// editor row at depth 0 with the icon appropriate to the in-flight action.
fn name_editor_fallback_row_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
    tree_content_width: f32,
) -> Div {
    let pending = app
        .pending_name_input
        .as_ref()
        .expect("fallback editor requires an open prompt");
    let icon_kind = match pending.kind {
        PendingNameKind::CreateFolder => IconKind::Folder,
        PendingNameKind::CreateFile => {
            file_icons::icon_for(&pending.parent.join(&pending.buffer), false)
        }
        PendingNameKind::Rename => pending
            .target
            .as_ref()
            .map(|path| file_icons::icon_for(path, path.is_dir()))
            .unwrap_or(IconKind::File),
    };
    name_editor_row_view(app, cx, 0, icon_kind, tree_content_width)
}

struct FileTreeDragPreview {
    name: String,
}

impl Render for FileTreeDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py(px(1.))
            .rounded_md()
            .text_size(px(12.))
            .child(self.name.clone())
    }
}

/// Build only the measured row and the viewport requested by GPUI.
fn file_tree_rows(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
    projection: &TreeProjection,
    range: Range<usize>,
    create_after: Option<usize>,
) -> Vec<AnyElement> {
    let Some(tree) = &app.file_tree else {
        return Vec::new();
    };
    let palette = app.chrome_item_palette(app.palette());
    let entity = cx.entity();
    let active = app.active_tab().tree_path().map(Path::to_path_buf);
    let pending = app.pending_name_input.as_ref();
    let width = projection.width;
    range
        .map(|row| {
            let kind = tree_row_at(row, create_after);
            let (TreeRow::Entry(index) | TreeRow::CreateAfter(index)) = kind;
            let entry = &tree.entries[projection.indices[index]];
            let content = if let TreeRow::CreateAfter(_) = kind {
                let input = pending.expect("create editor is open");
                let icon = match input.kind {
                    PendingNameKind::CreateFolder => IconKind::Folder,
                    _ => file_icons::icon_for(&input.parent.join(&input.buffer), false),
                };
                name_editor_row_view(app, cx, entry.depth + 1, icon, width).into_any_element()
            } else if pending.is_some_and(|p| {
                p.kind == PendingNameKind::Rename && p.target.as_ref() == Some(&entry.path)
            }) {
                let icon =
                    file_icons::icon_for(&entry.path, entry.kind == FileTreeEntryKind::Directory);
                name_editor_row_view(app, cx, entry.depth, icon, width).into_any_element()
            } else {
                let decoration = app
                    .git_ui
                    .snapshot
                    .as_ref()
                    .filter(|details| details.workspace == app.workspace_root)
                    .and_then(|details| {
                        entry
                            .path
                            .strip_prefix(&details.identity.worktree_root)
                            .ok()
                            .and_then(|path| details.decorations.get(path))
                    })
                    .cloned();
                file_tree_entry_row(
                    &entity,
                    &palette,
                    entry,
                    &active,
                    &app.selected_tree_path,
                    &app.collapsed_tree_paths,
                    width,
                    pending.is_none(),
                    decoration,
                )
                .into_any_element()
            };
            div()
                .h(px(TREE_ROW_HEIGHT))
                .min_w(px(width))
                .w_full()
                .child(content)
                .into_any_element()
        })
        .collect()
}

/// One normal (non-editing) file-tree row: indentation, icon, label, and the
/// left/right click handlers. Extracted from the old inline closure so the
/// editor row can be interleaved in `file_tree_rows`.
#[allow(clippy::too_many_arguments)]
fn file_tree_entry_row(
    app_entity: &Entity<MarkionApp>,
    palette: &ThemePalette,
    entry: &FileTreeEntry,
    active_path: &Option<PathBuf>,
    selected_path: &Option<PathBuf>,
    collapsed_tree_paths: &HashSet<PathBuf>,
    tree_content_width: f32,
    drag_enabled: bool,
    git_decoration: Option<String>,
) -> Stateful<Div> {
    let left_app_entity = app_entity.clone();
    let right_app_entity = app_entity.clone();
    let drag_app_entity = app_entity.clone();
    let drop_app_entity = app_entity.clone();
    let click_path = entry.path.clone();
    let dest_parent = file_tree_drop_parent_for_target(&entry.path, entry.kind);
    let dest_path = dest_parent.clone();
    let drop_path = dest_parent;
    let drag_path = entry.path.clone();
    let entry_kind = entry.kind;
    let preview_name = entry.name.clone();
    let context_target = match entry.kind {
        FileTreeEntryKind::Directory => FileTreeContextTarget::Directory(entry.path.clone()),
        FileTreeEntryKind::File => FileTreeContextTarget::File(entry.path.clone()),
    };
    let is_active = active_path.as_ref() == Some(&entry.path);
    let is_selected = selected_path.as_ref() == Some(&entry.path);
    let is_collapsed =
        entry.kind == FileTreeEntryKind::Directory && collapsed_tree_paths.contains(&entry.path);
    let clickable = entry.kind == FileTreeEntryKind::File;
    let icon_kind = file_icons::icon_for(&entry.path, entry.kind == FileTreeEntryKind::Directory);
    let bg = if is_active {
        palette.active_bg
    } else if is_selected {
        palette.surface_bg
    } else {
        palette.panel_bg
    };
    let text_color = if is_active || is_selected {
        palette.active_text
    } else if clickable {
        palette.text
    } else {
        palette.muted
    };
    let drop_highlight = palette.active_bg;
    let row_id = entry.path.to_string_lossy().into_owned();

    div()
        .id(SharedString::from(format!("file-tree-row:{row_id}")))
        .debug_selector(move || format!("file-tree-row:{row_id}"))
        .mb(px(0.))
        .ml(px(entry.depth as f32 * 12.))
        .w_full()
        .min_w(px(tree_content_width))
        .px_2()
        .h(px(TREE_ROW_HEIGHT - 2.))
        .flex()
        .items_center()
        .rounded_md()
        .bg(bg)
        .text_size(px(13.))
        .line_height(px(17.))
        .text_color(text_color)
        .when(is_active, |row| {
            row.font_weight(gpui::FontWeight::SEMIBOLD).child(
                div()
                    .absolute()
                    .left_0()
                    .top_1()
                    .bottom_1()
                    .w(px(2.))
                    .rounded_full()
                    .bg(palette.active_text),
            )
        })
        .cursor_pointer()
        .hover(move |style| {
            if clickable || entry_kind == FileTreeEntryKind::Directory {
                style.bg(palette.active_bg)
            } else {
                style
            }
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_1()
                .min_w_0()
                .child(file_icons::file_tree_icon(
                    icon_kind,
                    !is_collapsed,
                    if is_active { text_color } else { palette.muted },
                    palette.active_text,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_nowrap()
                        .child(entry.name.clone()),
                )
                .when_some(git_decoration, |row, status| {
                    row.child(
                        div()
                            .text_size(px(10.))
                            .text_color(palette.muted)
                            .child(status),
                    )
                }),
        )
        .when(drag_enabled, |row| {
            row.on_drag(
                DraggedFileTreeEntry {
                    path: drag_path,
                    kind: entry_kind,
                },
                move |_, _, _, cx| {
                    drag_app_entity.update(cx, |app, cx| app.begin_file_tree_drag(cx));
                    cx.new(|_| FileTreeDragPreview {
                        name: preview_name.clone(),
                    })
                },
            )
        })
        .can_drop({
            let dest = drop_path.clone();
            move |value, _, _| {
                value
                    .downcast_ref::<DraggedFileTreeEntry>()
                    .is_some_and(|dragged| file_tree_drop_into_is_actionable(&dragged.path, &dest))
            }
        })
        .drag_over::<DraggedFileTreeEntry>(move |style, dragged, _, _| {
            if file_tree_drop_into_is_actionable(&dragged.path, &drop_path) {
                style.bg(drop_highlight)
            } else {
                style
            }
        })
        .on_drop::<DraggedFileTreeEntry>(move |dragged, _, cx| {
            drop_app_entity.update(cx, |app, cx| {
                app.handle_file_tree_drop(&dragged.path, &dest_path, cx);
            });
        })
        .on_mouse_up(MouseButton::Left, move |event, window, cx| {
            // A click that click-away-committed the inline name editor — or
            // one made while it is still open (a refused commit leaves it
            // open) — must not open a file or toggle a folder; the click
            // belongs to the editor, not the row.
            let (editor_open, click_away) = {
                let app = left_app_entity.read(cx);
                (app.pending_name_input.is_some(), app.name_editor_click_away)
            };
            if editor_open || click_away {
                left_app_entity.update(cx, |app, cx| {
                    app.name_editor_click_away = false;
                    cx.notify();
                });
                return;
            }
            let focus_handle = left_app_entity.read(cx).focus_handle.clone();
            window.focus(&focus_handle, cx);
            let click_path = click_path.clone();
            let force_new_tab = event.modifiers.secondary(cx);
            left_app_entity.update(cx, |app, cx| {
                app.handle_file_tree_row_left_up(click_path, entry_kind, force_new_tab, window, cx);
            });
        })
        .on_mouse_up(MouseButton::Right, {
            move |event, window, cx| {
                cx.stop_propagation();
                let focus_handle = right_app_entity.read(cx).focus_handle.clone();
                window.focus(&focus_handle, cx);
                right_app_entity.update(cx, |app, cx| {
                    app.show_file_tree_context_menu(context_target.clone(), event.position, cx);
                });
            }
        })
}

pub(super) fn file_tree_panel_body(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Div {
    let palette = app.palette();

    // Empty state: until a workspace root is established the tree has no chosen
    // root. Prefer listing recent workspaces when available.
    let Some(projection) = app.visible_tree() else {
        return file_tree_empty_state(app, palette, cx);
    };

    let app_entity = cx.entity();
    let tree_content_width = projection.width;
    let editor_target = tree_editor_target(app, &projection);
    let create_after = editor_target.filter(|_| {
        app.pending_name_input
            .as_ref()
            .is_some_and(|input| input.kind != PendingNameKind::Rename)
    });
    let row_count = projection.indices.len() + usize::from(create_after.is_some());
    let rows_entity = app_entity.clone();
    let rows = gpui::uniform_list("file-tree-scroll", row_count, move |range, _, cx| {
        rows_entity.update(cx, |app, cx| {
            file_tree_rows(app, cx, &projection, range, create_after)
        })
    })
    .track_scroll(&app.file_tree_list)
    .with_horizontal_sizing_behavior(gpui::ListHorizontalSizingBehavior::Unconstrained)
    .w_full()
    .min_h_0()
    .h(px(TREE_ROW_HEIGHT * row_count as f32));
    let background_app_entity = app_entity.clone();
    let header_drop_entity = app_entity.clone();
    let pad_drop_entity = app_entity.clone();
    let drop_highlight = app.chrome_item_palette(palette).active_bg;
    let workspace_root = app.workspace_root.clone();
    let header_root = workspace_root.clone();
    let pad_root = workspace_root.clone();
    let root_label = app
        .workspace_root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_else(|| app.tr(Msg::FileTreeWorkspaceFallback))
        .to_string();

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        // Workspace name is a switcher for recent folders; still a drop target.
        .child(
            div()
                .id("file-tree-workspace-root")
                .debug_selector(|| "file-tree-workspace-root".to_string())
                .mb_1()
                .can_drop({
                    let dest = header_root.clone();
                    move |value, _, _| {
                        value
                            .downcast_ref::<DraggedFileTreeEntry>()
                            .is_some_and(|dragged| {
                                file_tree_drop_into_is_actionable(&dragged.path, &dest)
                            })
                    }
                })
                .drag_over::<DraggedFileTreeEntry>(move |style, dragged, _, _| {
                    if file_tree_drop_into_is_actionable(&dragged.path, &header_root) {
                        style.bg(drop_highlight)
                    } else {
                        style
                    }
                })
                .on_drop::<DraggedFileTreeEntry>(move |dragged, _, cx| {
                    header_drop_entity.update(cx, |app, cx| {
                        app.handle_file_tree_drop(&dragged.path, &app.workspace_root.clone(), cx);
                    });
                })
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .id("file-tree-workspace-switcher-toggle")
                                .role(gpui::Role::Button)
                                .aria_label(root_label.clone())
                                .font_weight(FontWeight::SEMIBOLD)
                                .h(px(30.))
                                .flex_1()
                                .min_w_0()
                                .cursor_pointer()
                                .flex()
                                .gap_1()
                                .items_center()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .text_size(px(13.))
                                .text_color(palette.text)
                                .hover(move |style| style.bg(drop_highlight))
                                // Keep workspace-row close_menu from eating the toggle
                                // mouse-down when the switcher is already open (otherwise
                                // down closes and up re-opens).
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_mouse_up(MouseButton::Left, {
                                    let entity = app_entity.clone();
                                    move |event, _, cx| {
                                        cx.stop_propagation();
                                        entity.update(cx, |app, cx| {
                                            app.toggle_workspace_switcher(event.position, cx);
                                        });
                                    }
                                })
                                .child(div().truncate().child(root_label))
                                .child(icon(Icon::ChevronDown, 14., palette.muted)),
                        )
                        .child({
                            let code_on = app.show_code_files;
                            let code_bg = if code_on {
                                drop_highlight
                            } else {
                                palette.panel_bg
                            };
                            let code_color = if code_on {
                                palette.active_text
                            } else {
                                palette.muted
                            };
                            let code_entity = app_entity.clone();
                            div()
                                .id("file-tree-code-files-toggle")
                                .debug_selector(|| "file-tree-code-files-toggle".to_string())
                                .flex_none()
                                .cursor_pointer()
                                .p_1()
                                .rounded_md()
                                .bg(code_bg)
                                .hover(move |style| style.bg(drop_highlight))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                                    cx.stop_propagation();
                                    code_entity.update(cx, |app, cx| {
                                        app.toggle_show_code_files(cx);
                                    });
                                })
                                .child(crate::ui::icon::icon(
                                    crate::ui::icon::Icon::FileCode,
                                    14.0,
                                    code_color,
                                ))
                        }),
                ),
        )
        // Inline name editor for create/rename. When the target row is among
        // the visible rows the editor renders in place inside the tree (see
        // `file_tree_rows`); otherwise it falls back to the top of the panel so
        // it is always visible (rename target filtered out or inside a
        // collapsed folder, or create against the root / a hidden parent).
        .when(
            app.pending_name_input.is_some() && editor_target.is_none(),
            |panel| panel.child(name_editor_fallback_row_view(app, cx, tree_content_width)),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .id("file-tree-body")
                        .size_full()
                        .flex()
                        .flex_col()
                        .on_mouse_up(MouseButton::Right, move |event, _, cx| {
                            background_app_entity.update(cx, |app, cx| {
                                app.show_file_tree_context_menu(
                                    FileTreeContextTarget::Workspace,
                                    event.position,
                                    cx,
                                );
                            });
                        })
                        .child(rows)
                        .child(
                            div()
                                .id("file-tree-workspace-drop-pad")
                                .flex_1()
                                .min_h(px(32.))
                                .w_full()
                                .can_drop({
                                    let dest = pad_root.clone();
                                    move |value, _, _| {
                                        value.downcast_ref::<DraggedFileTreeEntry>().is_some_and(
                                            |dragged| {
                                                file_tree_drop_into_is_actionable(
                                                    &dragged.path,
                                                    &dest,
                                                )
                                            },
                                        )
                                    }
                                })
                                .drag_over::<DraggedFileTreeEntry>(move |style, dragged, _, _| {
                                    if file_tree_drop_into_is_actionable(&dragged.path, &pad_root) {
                                        style.bg(drop_highlight)
                                    } else {
                                        style
                                    }
                                })
                                .on_drop::<DraggedFileTreeEntry>(move |dragged, _, cx| {
                                    pad_drop_entity.update(cx, |app, cx| {
                                        app.handle_file_tree_drop(
                                            &dragged.path,
                                            &app.workspace_root.clone(),
                                            cx,
                                        );
                                    });
                                }),
                        ),
                )
                .child(pane_scrollbar_view(
                    PaneScrollTarget::FileTree,
                    &app.file_tree_scroll,
                    palette,
                    cx,
                )),
        )
}

#[cfg(test)]
pub(super) fn filtered_visible_file_tree_entries(
    tree: &FileTree,
    query: &str,
    collapsed_paths: &HashSet<PathBuf>,
    limit: usize,
) -> (Vec<FileTreeEntry>, usize) {
    let projection = TreeProjection::build(tree, query, collapsed_paths);
    let entries = projection
        .indices
        .iter()
        .take(limit)
        .map(|&index| tree.entries[index].clone())
        .collect();
    (entries, projection.indices.len())
}

pub(super) fn file_tree_entry_matches_query(
    entry: &FileTreeEntry,
    root: &Path,
    query: &str,
) -> bool {
    query.is_empty()
        || entry.name.to_ascii_lowercase().contains(query)
        || entry
            .path
            .strip_prefix(root)
            .ok()
            .and_then(Path::to_str)
            .map(|path| path.to_ascii_lowercase().contains(query))
            .unwrap_or(false)
}

#[cfg(test)]
pub(super) fn file_tree_content_width(entries: &[FileTreeEntry]) -> f32 {
    entries
        .iter()
        .map(tree_projection::entry_width)
        .fold(1., f32::max)
        + PANE_SCROLLBAR_RESERVED_WIDTH
}

pub(super) fn estimate_file_tree_text_width(text: &str) -> f32 {
    text.chars()
        .map(|ch| if ch.is_ascii() { 7. } else { 12. })
        .sum()
}

/// Whether `path` is a directory that contains at least one entry.
/// Used to decide whether deleting the folder needs a second (recursive)
/// confirmation: empty folders are safe to remove with a single confirm.
pub(super) fn dir_is_non_empty(path: &Path) -> bool {
    fs::read_dir(path)
        .map(|mut entries| entries.next().is_some())
        .unwrap_or(false)
}

pub(super) fn reveal_in_system_file_manager(path: &Path, select_file: bool) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        let path = dunce::simplified(path);
        let mut command = Command::new("explorer");
        if select_file {
            // Explorer parses a comma-separated option and path. Quote the path itself.
            let mut argument = std::ffi::OsString::from("/select,\"");
            argument.push(path);
            argument.push("\"");
            command.raw_arg(argument);
        } else {
            command.arg(path);
        }
        command.spawn().map(|_| ())
    }
    #[cfg(target_os = "macos")]
    {
        let mut command = Command::new("open");
        if select_file {
            command.arg("-R").arg(path);
        } else {
            command.arg(path);
        }
        command.spawn().map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = if select_file {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        Command::new("xdg-open").arg(target).spawn().map(|_| ())
    }
}

pub(super) fn outline_position_offset(app: &MarkionApp) -> usize {
    let tab = app.active_tab();
    if app.read_outline_follows_scroll && matches!(app.rendered_view_mode(), ViewMode::Read) {
        if tab.read_outline_jump == Some(tab.cursor_offset()) {
            return tab.cursor_offset();
        }
        let list = &tab.preview_list;
        let top = list.logical_scroll_top();
        if let Some(first) = tab.preview_list_blocks.get(top.item_ix) {
            // At the end, include short final sections that cannot reach the top.
            if top.item_ix > 0
                && list
                    .bounds_for_item(tab.preview_list_blocks.len() - 1)
                    .is_some_and(|last| last.bottom() <= list.viewport_bounds().bottom() + px(1.))
            {
                return tab.document.text().len();
            }
            return first.source_range().start;
        }
    }
    tab.cursor_offset()
}

pub(super) fn outline_panel_body(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Div {
    let palette = app.palette();
    let item_palette = app.chrome_item_palette(palette);
    let tab = app.active_tab();
    let unsupported = tab.is_image()
        || tab
            .document_kind()
            .is_some_and(|kind| kind.bypasses_markdown_pipeline());
    let outline = if unsupported {
        Vec::new()
    } else {
        tab.document.outline()
    };
    if outline.is_empty() {
        let message = desktop_t(
            app.language,
            if unsupported {
                DesktopMsg::NoOutline
            } else {
                DesktopMsg::NoHeadings
            },
        );
        let close = app.tr(Msg::HideOutlinePane);
        return div()
            .flex_1()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .text_size(px(13.))
            .text_color(palette.muted)
            .child(
                div()
                    .debug_selector(|| "outline-empty".into())
                    .child(message),
            )
            .child(
                crate::ui::control::button(
                    "outline-empty-close",
                    palette.controls(),
                    close,
                    Default::default(),
                )
                .debug_selector(|| "outline-empty-close".into())
                .focusable()
                .tab_stop(true)
                .child(close)
                .on_click(cx.listener(|app, _, w, cx| app.toggle_outline(&ToggleOutline, w, cx)))
                .on_key_down(cx.listener(|app, e: &KeyDownEvent, w, cx| {
                    if matches!(e.keystroke.key.as_str(), "space" | "enter") {
                        app.toggle_outline(&ToggleOutline, w, cx);
                        w.focus(&app.focus_handle, cx);
                        cx.stop_propagation();
                    }
                })),
            );
    }
    let offset = outline_position_offset(app);
    let current = outline
        .partition_point(|heading| heading.offset <= offset)
        .checked_sub(1);
    let projection = tab.outline_projection(&outline, current);
    let app_entity = cx.entity();

    div().flex_1().min_h_0().flex().flex_col().child(
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("outline-scroll")
                    .debug_selector(|| "outline-scroll".to_string())
                    .size_full()
                    .overflow_y_scroll()
                    .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                    .track_scroll(&app.outline_scroll)
                    .children(projection.rows.into_iter().map(|row| {
                        let heading = &outline[row.outline_index];
                        let disclosure_app_entity = app_entity.clone();
                        let label_app_entity = app_entity.clone();
                        let index = row.outline_index;
                        let offset = heading.offset;
                        let title = heading.title.clone();
                        let background = if row.active {
                            item_palette.active_bg
                        } else {
                            item_palette.panel_bg
                        };
                        let text_color = if row.active {
                            palette.active_text
                        } else {
                            palette.text
                        };
                        let disclosure = if row.has_children {
                            let icon = if row.collapsed {
                                crate::ui::icon::Icon::ChevronRight
                            } else {
                                crate::ui::icon::Icon::ChevronDown
                            };
                            let key = row.key.clone();
                            div()
                                .debug_selector(move || {
                                    format!("outline-heading-disclosure-{index}")
                                })
                                .size(px(OUTLINE_DISCLOSURE_SLOT_SIZE))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_sm()
                                .cursor_pointer()
                                .hover(move |style| style.bg(item_palette.surface_bg))
                                .child(crate::ui::icon::icon(
                                    icon,
                                    OUTLINE_DISCLOSURE_ICON_SIZE,
                                    text_color,
                                ))
                                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    let focus_handle =
                                        disclosure_app_entity.read(cx).focus_handle.clone();
                                    window.focus(&focus_handle, cx);
                                    disclosure_app_entity.update(cx, |app, cx| {
                                        app.toggle_outline_section(key.clone(), cx);
                                    });
                                })
                        } else {
                            div()
                                .debug_selector(move || {
                                    format!("outline-heading-disclosure-placeholder-{index}")
                                })
                                .size(px(OUTLINE_DISCLOSURE_SLOT_SIZE))
                                .flex_none()
                        };

                        div()
                            .debug_selector(move || format!("outline-heading-row-{index}"))
                            .mb(px(OUTLINE_ROW_GAP))
                            .ml(px((heading.level.saturating_sub(1) as f32) * 12.))
                            .w_full()
                            .px_2()
                            .py(px(OUTLINE_ROW_VERTICAL_PADDING))
                            .flex()
                            .items_center()
                            .rounded_md()
                            .bg(background)
                            .text_size(px(12.))
                            .line_height(px(OUTLINE_ROW_LINE_HEIGHT))
                            .text_color(text_color)
                            .hover(move |style| style.bg(item_palette.active_bg))
                            .child(disclosure)
                            .child(
                                div()
                                    .debug_selector(move || {
                                        format!("outline-heading-label-{index}")
                                    })
                                    .flex_1()
                                    .min_w_0()
                                    .cursor_pointer()
                                    .child(title)
                                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                        let focus_handle =
                                            label_app_entity.read(cx).focus_handle.clone();
                                        window.focus(&focus_handle, cx);
                                        label_app_entity.update(cx, |app, cx| {
                                            app.navigate_to_outline_heading(offset, cx);
                                        });
                                    }),
                            )
                    })),
            )
            .child(pane_scrollbar_view(
                PaneScrollTarget::Outline,
                &app.outline_scroll,
                palette,
                cx,
            )),
    )
}

/// Unified left sidebar: a tab bar switches between the Files panel and the
/// document Outline for Left placement. Right placement always renders Files
/// here and places Outline in its own pane after the document workspace.
fn sidebar_view(app: &MarkionApp, width: Pixels, cx: &mut Context<MarkionApp>) -> Div {
    let active_tab = if app.outline_position == OutlinePosition::Right {
        SidebarTab::Files
    } else {
        app.sidebar_tab
    };
    sidebar_panel_view(app, active_tab, false, width, cx)
}

fn sidebar_overlay_view(
    app: &MarkionApp,
    pane: SidebarPane,
    workspace_width: Pixels,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let width = workspace_width.max(px(0.));
    match pane {
        SidebarPane::Left => sidebar_view(app, width.min(px(app.sidebar_width)), cx).left_0(),
        SidebarPane::RightOutline => sidebar_panel_view(
            app,
            SidebarTab::Outline,
            true,
            width.min(px(app.outline_width)),
            cx,
        )
        .right_0(),
    }
    .absolute()
    .top_0()
    .bottom_0()
    .overflow_hidden()
    .occlude()
    .bg(app.palette().panel_bg)
    .shadow_lg()
}

fn sidebar_panel_view(
    app: &MarkionApp,
    active_tab: SidebarTab,
    right_outline: bool,
    width: Pixels,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let item_palette = app.chrome_item_palette(palette);
    let app_entity = cx.entity();
    let detached = app.outline_position == OutlinePosition::Right;

    let files_active = active_tab == SidebarTab::Files;
    let outline_active = active_tab == SidebarTab::Outline;
    let files_bg = if files_active {
        item_palette.active_bg
    } else {
        item_palette.panel_bg
    };
    let files_text = if files_active {
        palette.active_text
    } else {
        palette.text
    };
    let outline_bg = if outline_active {
        item_palette.active_bg
    } else {
        item_palette.panel_bg
    };
    let outline_text = if outline_active {
        palette.active_text
    } else {
        palette.text
    };
    let hover_bg = item_palette.active_bg;

    div()
        .debug_selector(move || {
            if right_outline {
                "workspace-outline"
            } else {
                "workspace-sidebar"
            }
            .to_string()
        })
        .w(width)
        .min_h_0()
        .flex_shrink_0()
        .p(px(SIDEBAR_COMPACT_PADDING))
        .when(right_outline, |style| style.border_l_1())
        .when(!right_outline, |style| style.border_r_1())
        .border_color(palette.border)
        .bg(app.secondary_panel_background(palette))
        .flex()
        .flex_col()
        // Tab bar: Files / Outline. The active tab uses the same active-palette
        // highlight as tree rows so the two stay visually consistent.
        .when(!detached, |container| {
            container.child(
                div()
                    .debug_selector(|| "sidebar-tab-bar".to_string())
                    .mb(px(SIDEBAR_TAB_CONTENT_GAP))
                    .flex()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(files_bg)
                            .text_size(px(12.))
                            .text_color(files_text)
                            .cursor_pointer()
                            .hover(move |style| style.bg(hover_bg))
                            .child(app.tr(Msg::LabelFiles))
                            .on_mouse_up(MouseButton::Left, {
                                let app_entity = app_entity.clone();
                                move |_, _, cx| {
                                    app_entity.update(cx, |app, cx| {
                                        app.set_sidebar_tab(SidebarTab::Files, cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(outline_bg)
                            .text_size(px(12.))
                            .text_color(outline_text)
                            .cursor_pointer()
                            .hover(move |style| style.bg(hover_bg))
                            .child(app.tr(Msg::LabelOutline))
                            .on_mouse_up(MouseButton::Left, {
                                let app_entity = app_entity.clone();
                                move |_, _, cx| {
                                    app_entity.update(cx, |app, cx| {
                                        app.set_sidebar_tab(SidebarTab::Outline, cx);
                                    });
                                }
                            }),
                    ),
            )
        })
        .when(detached, |container| {
            container.child(
                div()
                    .debug_selector(move || {
                        if right_outline {
                            "outline-pane-header"
                        } else {
                            "files-pane-header"
                        }
                        .to_string()
                    })
                    .mb(px(SIDEBAR_TAB_CONTENT_GAP))
                    .py_1()
                    .text_size(px(12.))
                    .text_center()
                    .child(app.tr(if right_outline {
                        Msg::LabelOutline
                    } else {
                        Msg::LabelFiles
                    })),
            )
        })
        .child(match active_tab {
            SidebarTab::Files => file_tree_panel_body(app, cx),
            SidebarTab::Outline if app.active_tab().is_image() => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .px_3()
                .text_center()
                .text_size(px(12.))
                .text_color(palette.muted)
                .child(app.tr(Msg::StatusImageActionUnavailable).to_string()),
            SidebarTab::Outline => outline_panel_body(app, cx),
        })
}

pub(super) fn pane_scrollbar_view(
    target: PaneScrollTarget,
    scroll_handle: &ScrollHandle,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let id = match target {
        PaneScrollTarget::Editor => "editor-pane-scrollbar",
        PaneScrollTarget::Preview => "preview-pane-scrollbar",
        PaneScrollTarget::Visual => "visual-pane-scrollbar",
        PaneScrollTarget::PreferencesGeneral => "preferences-general-scrollbar",
        PaneScrollTarget::PreferencesAppearance => "preferences-appearance-scrollbar",
        PaneScrollTarget::PreferencesImages => "preferences-images-scrollbar",
        PaneScrollTarget::PreferencesShortcutCategories => "preferences-categories-scrollbar",
        PaneScrollTarget::PreferencesShortcutActions => "preferences-actions-scrollbar",
        PaneScrollTarget::PreferencesExport => "preferences-export-scrollbar",
        PaneScrollTarget::PreferencesEditor => "preferences-editor-scrollbar",
        PaneScrollTarget::FileTree => "file-tree-scrollbar",
        PaneScrollTarget::Outline => "outline-scrollbar",
        PaneScrollTarget::MarkdownReference => "markdown-reference-scrollbar",
        PaneScrollTarget::ExamplesGallery => "examples-gallery-scrollbar",
    };
    scrollbar::render_handle_scrollbar_view(id, target, scroll_handle, palette, cx)
}

/// The custom-drawn overlay scrollbar for a virtualized document `list`.
///
/// Mirrors [`pane_scrollbar_view`] but reads geometry from [`ListState`]'s
/// estimated scrollbar API (`viewport_bounds`,
/// `estimated_max_offset_for_scrollbar`,
/// `estimated_scroll_px_offset_for_scrollbar`) instead of a `ScrollHandle`, and
/// drives the list during a drag via `set_estimated_offset_from_scrollbar`.
/// The estimated API counts unmeasured blocks at the average measured block
/// height, so the thumb size and drag range cover the whole document and not
/// only the blocks near the viewport that the list has measured. The
/// `scrollbar_drag_started`/`_ended` calls freeze the reported content height
/// for the duration of a drag so the thumb does not jump as off-screen blocks
/// get measured.
///
/// Preview overlays pass [`PaneScrollTarget::Preview`] so Split Preview can mark
/// a sync-scroll driver. Visual Edit passes [`PaneScrollTarget::Visual`], which
/// is drag identity only and never records a Preview/Editor driver.
pub(super) fn list_pane_scrollbar_marks_sync_driver(target: PaneScrollTarget) -> bool {
    matches!(target, PaneScrollTarget::Preview)
}

pub(super) fn preview_list_scrollbar_view(
    list_state: &ListState,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    list_pane_scrollbar_view(
        "preview-pane-scrollbar",
        list_state,
        PaneScrollTarget::Preview,
        palette,
        cx,
    )
}

pub(super) fn list_pane_scrollbar_view(
    id: &'static str,
    list_state: &ListState,
    target: PaneScrollTarget,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    scrollbar::render_list_scrollbar_view(
        id,
        list_state,
        target,
        list_pane_scrollbar_marks_sync_driver(target),
        palette,
        cx,
    )
}

/// A vertical resize divider rendered between two panes. Visually it is a 1px
/// rule, but an 8px-wide transparent handle is layered on top so the grab target
/// is usable. Double-clicking the handle restores the default split. Pattern
/// follows Zed's `render_resize_handle`.
pub(super) fn editor_split_handle_view(
    border_color: Rgba,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    div()
        .id("editor-split-resize-container")
        .relative()
        .h_full()
        .flex_shrink_0()
        .w(px(SIDEBAR_DIVIDER_WIDTH))
        .bg(border_color)
        .child(
            div()
                .id("editor-split-resize-handle")
                .absolute()
                .left(px(-RESIZE_HANDLE_WIDTH / 2.0))
                .w(px(RESIZE_HANDLE_WIDTH))
                .h_full()
                .cursor(CursorStyle::ResizeColumn)
                .block_mouse_except_scroll()
                .on_click(cx.listener(move |app, event: &ClickEvent, _, cx| {
                    // Double-click resets the editor/preview split to 50/50.
                    if event.click_count() >= 2 {
                        app.editor_split_ratio = DEFAULT_EDITOR_SPLIT_RATIO;
                        app.schedule_persist_layout(cx);
                        cx.notify();
                    }
                }))
                .on_drag(DraggedEditorSplitHandle, move |_, _, _, cx| {
                    cx.new(|_| Empty)
                }),
        )
}

/// Resize divider for the sidebar's inner edge: same visual pattern as the
/// editor split handle, but keyed on the sidebar pane and resets to the
/// default sidebar width on double-click.
pub(super) fn sidebar_resize_handle_view(
    border_color: Rgba,
    target: SidebarPane,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    div()
        .id(match target {
            SidebarPane::Left => "sidebar-resize-container",
            SidebarPane::RightOutline => "outline-resize-container",
        })
        .debug_selector(move || {
            match target {
                SidebarPane::Left => "sidebar-resize-container",
                SidebarPane::RightOutline => "outline-resize-container",
            }
            .to_string()
        })
        .relative()
        .h_full()
        .flex_shrink_0()
        .w(px(SIDEBAR_DIVIDER_WIDTH))
        .bg(border_color)
        .child(
            div()
                .id(match target {
                    SidebarPane::Left => "sidebar-resize-handle",
                    SidebarPane::RightOutline => "outline-resize-handle",
                })
                .debug_selector(move || {
                    match target {
                        SidebarPane::Left => "sidebar-resize-handle",
                        SidebarPane::RightOutline => "outline-resize-handle",
                    }
                    .to_string()
                })
                .absolute()
                .left(px(-RESIZE_HANDLE_WIDTH / 2.0))
                .w(px(RESIZE_HANDLE_WIDTH))
                .h_full()
                .cursor(CursorStyle::ResizeColumn)
                .block_mouse_except_scroll()
                .on_click(cx.listener(move |app, event: &ClickEvent, _, cx| {
                    if event.click_count() >= 2 {
                        match target {
                            SidebarPane::Left => app.sidebar_width = DEFAULT_SIDEBAR_WIDTH,
                            SidebarPane::RightOutline => app.outline_width = DEFAULT_SIDEBAR_WIDTH,
                        }
                        app.schedule_persist_layout(cx);
                        cx.notify();
                    }
                }))
                .on_drag(target, move |_, _, _, cx| cx.new(|_| Empty)),
        )
}

pub(super) fn file_tree_context_menu_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let menu = app
        .file_tree_context_menu
        .as_ref()
        .expect("file-tree context menu view requires open menu state");
    let position = menu.position;
    let target_kind = menu.target.kind();
    let name = match &menu.target {
        FileTreeContextTarget::Workspace => &app.workspace_root,
        FileTreeContextTarget::File(p) | FileTreeContextTarget::Directory(p) => p,
    }
    .file_name()
    .unwrap_or_default()
    .to_string_lossy()
    .into_owned();
    anchored().position(position).child(
        crate::ui::control::popup(palette.controls())
            .w(px(240.))
            .occlude()
            .p_1()
            .child(menu_muted_label(name, palette))
            .child(menu_separator(palette))
            .children(
                file_tree_context_actions(target_kind)
                    .iter()
                    .copied()
                    .map(|action| {
                        let target = menu.target.clone();
                        let label = file_tree_context_action_label(app.language, action);
                        let destructive = action == FileTreeContextAction::Delete;
                        div()
                            .flex_none()
                            .when(destructive, |v| v.child(menu_separator(palette)))
                            .child(command_row(
                                None,
                                label,
                                label.into(),
                                None,
                                palette,
                                markion_ui::State {
                                    destructive,
                                    ..Default::default()
                                },
                                false,
                                cx.listener(move |app, _, w, cx| {
                                    if app.file_tree_context_menu.as_ref().is_some_and(|m| {
                                        m.target == target && m.position == position
                                    }) {
                                        app.handle_file_tree_context_action(action, w, cx);
                                    }
                                }),
                            ))
                    }),
            ),
    )
}

pub(super) fn preview_context_action_label(action: PreviewContextAction) -> Msg {
    match action {
        PreviewContextAction::CopyPlain => Msg::ItemPreviewCopyPlain,
        PreviewContextAction::CopyMarkdown => Msg::ItemPreviewCopyMarkdown,
        PreviewContextAction::CopyHtml => Msg::ItemPreviewCopyHtml,
        PreviewContextAction::SelectAll => Msg::ItemPreviewSelectAll,
        PreviewContextAction::CopyLinkAddress => Msg::ItemPreviewCopyLinkAddress,
    }
}

/// Only file-backed actions require the target tab to have a path; untitled
/// tabs render those items disabled.
pub(super) fn tab_context_action_enabled(action: TabContextAction, target_has_path: bool) -> bool {
    match action {
        TabContextAction::CloseTab
        | TabContextAction::CloseOthers
        | TabContextAction::CloseToTheRight => true,
        TabContextAction::Rename
        | TabContextAction::CopyPath
        | TabContextAction::RevealInFileManager
        | TabContextAction::VersionHistory => target_has_path,
    }
}

pub(super) fn tab_context_menu_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let menu = app
        .tab_context_menu
        .as_ref()
        .expect("tab context menu view requires open menu state");
    let position = menu.position;
    let target_has_path = menu.target.path.is_some();
    let mut items: Vec<Div> = Vec::new();
    if let Some(tab) = app.tabs.get(menu.target.index) {
        items.push(menu_muted_label(tab.title(), palette));
    }
    for &group in TAB_CONTEXT_ACTION_GROUPS {
        items.push(menu_separator(palette));
        for &action in group {
            let target = menu.target.clone();
            let label = tab_context_action_label(app.language, action);
            let disabled = !tab_context_action_enabled(action, target_has_path);
            items.push(div().flex_none().child(command_row(
                None,
                label,
                label.into(),
                None,
                palette,
                markion_ui::State {
                    disabled,
                    ..Default::default()
                },
                false,
                cx.listener(move |app, _, w, cx| {
                    if app
                        .tab_context_menu
                        .as_ref()
                        .is_some_and(|m| m.target == target && m.position == position)
                    {
                        app.handle_tab_context_action(action, w, cx);
                    }
                }),
            )));
        }
    }
    anchored().position(position).child(
        crate::ui::control::popup(palette.controls())
            .w(px(250.))
            .occlude()
            .p_1()
            .children(items),
    )
}

fn editor_context_menu_view(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> impl IntoElement {
    let palette = app.palette();
    let menu = app
        .editor_context_menu
        .as_ref()
        .expect("editor context menu is rendered only while open");
    let has_selection = !menu.selection.is_empty();
    let in_fenced_code = !app.active_tab().is_image()
        && !matches!(app.rendered_view_mode(), ViewMode::Read)
        && markion::code_format::fenced_code_block_for_range(
            &app.active_tab().document,
            menu.selection.clone(),
            false,
        )
        .is_some();
    let mut items: Vec<(EditorContextAction, &'static str, bool)> = vec![
        (
            EditorContextAction::Cut,
            t(app.language, Msg::ItemCut),
            has_selection,
        ),
        (
            EditorContextAction::Copy,
            t(app.language, Msg::ItemCopy),
            has_selection,
        ),
        (
            EditorContextAction::Paste,
            t(app.language, Msg::ItemPaste),
            true,
        ),
        (
            EditorContextAction::SelectAll,
            t(app.language, Msg::ItemSelectAll),
            true,
        ),
    ];
    if in_fenced_code {
        items.push((
            EditorContextAction::FormatCodeBlock,
            markion::code_format_t(app.language, markion::CodeFormatMsg::FormatCodeBlock),
            true,
        ));
    }
    let owner = menu.owner;
    let position = menu.position;
    anchored().position(position).child(
        crate::ui::control::popup(palette.controls())
            .w(px(240.))
            .occlude()
            .p_1()
            .when(app.ai_preferences.enabled && has_selection, |panel| {
                panel.child(ai_panel::selection_actions(app, cx))
            })
            .children(items.into_iter().map(move |(action, label, enabled)| {
                let id = match action {
                    EditorContextAction::Cut => "editor-context-cut",
                    EditorContextAction::Copy => "editor-context-copy",
                    EditorContextAction::Paste => "editor-context-paste",
                    EditorContextAction::SelectAll => "editor-context-select-all",
                    EditorContextAction::FormatCodeBlock => "editor-context-format-code",
                };
                command_row(
                    None,
                    id,
                    label.into(),
                    None,
                    palette,
                    markion_ui::State {
                        disabled: !enabled,
                        ..Default::default()
                    },
                    false,
                    cx.listener(move |app, _, w, cx| {
                        if app
                            .editor_context_menu
                            .as_ref()
                            .is_some_and(|m| m.owner == owner && m.position == position)
                        {
                            app.handle_editor_context_action(action, w, cx);
                        }
                    }),
                )
                .debug_selector(move || id.to_string())
            })),
    )
}

pub(super) fn preview_context_menu_view(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Div {
    let palette = app.palette();
    let Some(menu) = &app.preview_context_menu else {
        return div().hidden();
    };
    let position = menu.position;
    let link_url = menu.link_url.clone();
    let blocks = app.active_tab().preview_list_blocks.clone();
    let has_selection = preview_selection_takes_copy_precedence(
        app.active_tab().preview_selection.as_ref(),
        &blocks,
    );
    let owner = menu.owner;
    let items: Vec<(PreviewContextAction, bool)> = {
        let mut items = vec![
            (PreviewContextAction::CopyPlain, has_selection),
            (PreviewContextAction::CopyMarkdown, has_selection),
            (PreviewContextAction::CopyHtml, has_selection),
            (PreviewContextAction::SelectAll, true),
        ];
        if link_url.is_some() {
            items.push((PreviewContextAction::CopyLinkAddress, true));
        }
        items
    };

    div().absolute().child(
        anchored().position(position).child(
            crate::ui::control::popup(palette.controls())
                .w(px(248.))
                .occlude()
                .p_1()
                .when(
                    app.ai_preferences.enabled
                        && (has_selection || !app.active_tab().safe_selected_range().is_empty()),
                    |d| d.child(ai_panel::selection_actions(app, cx)),
                )
                .when_some(menu.here, |v, offset| {
                    let label = desktop_t(app.language, DesktopMsg::Here);
                    v.child(
                        command_row(
                            None,
                            "read-edit-here",
                            label.into(),
                            None,
                            palette,
                            Default::default(),
                            false,
                            cx.listener(move |app, _, w, cx| {
                                if app.preview_context_menu.as_ref().is_some_and(|m| {
                                    m.owner == owner
                                        && m.position == position
                                        && m.here == Some(offset)
                                }) {
                                    app.edit_here(w, cx);
                                }
                            }),
                        )
                        .debug_selector(|| "read-edit-here".into()),
                    )
                    .child(menu_separator(palette))
                })
                .children(items.into_iter().map(move |(action, enabled)| {
                    let label = t(app.language, preview_context_action_label(action));
                    command_row(
                        None,
                        label,
                        label.into(),
                        None,
                        palette,
                        markion_ui::State {
                            disabled: !enabled,
                            ..Default::default()
                        },
                        false,
                        cx.listener(move |app, _, _, cx| {
                            if app
                                .preview_context_menu
                                .as_ref()
                                .is_some_and(|m| m.owner == owner && m.position == position)
                            {
                                app.handle_preview_context_action(action, cx);
                            }
                        }),
                    )
                })),
        ),
    )
}

pub(super) fn menu_title_button(
    id: ElementId,
    label: &'static str,
    active: bool,
    palette: ThemePalette,
    activate: impl Fn(&(), &mut Window, &mut App) + 'static,
    hover_listener: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let background = if active {
        palette.active_bg
    } else {
        palette.panel_bg
    };
    let foreground = if active {
        palette.active_text
    } else {
        palette.text
    };
    let hover_bg = if active {
        palette.active_bg
    } else {
        palette.surface_bg
    };

    let activate = Rc::new(activate);
    let pointer_activate = activate.clone();
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .aria_expanded(active)
        .px_2()
        .py_1()
        .rounded_md()
        .bg(background)
        .text_size(px(13.))
        .text_color(foreground)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
            pointer_activate(&(), window, cx);
        })
        .on_a11y_action(gpui::AccessibleAction::Expand, {
            let activate = activate.clone();
            move |_, window, cx| {
                if !active {
                    activate(&(), window, cx);
                }
            }
        })
        .on_a11y_action(gpui::AccessibleAction::Collapse, {
            let activate = activate.clone();
            move |_, window, cx| {
                if active {
                    activate(&(), window, cx);
                }
            }
        })
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
            activate(&(), window, cx);
        })
        .on_mouse_move(hover_listener)
        .child(label)
}

/// All activation paths go through the same owner callback. The MouseUpEvent
/// adapter is retained for the existing application handlers.
fn command_row(
    nav: Option<&desktop::MenuNavigation>,
    id: impl Into<ElementId>,
    label: SharedString,
    shortcut: Option<String>,
    palette: ThemePalette,
    state: markion_ui::State,
    parent: bool,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let colors = palette.controls();
    let listener = Rc::new(listener);
    let activate = Rc::new({
        let listener = listener.clone();
        move |w: &mut Window, cx: &mut App| {
            let event = MouseUpEvent {
                button: MouseButton::Left,
                position: w.mouse_position(),
                modifiers: Default::default(),
                click_count: 1,
            };
            listener(&event, w, cx)
        }
    });
    let access = activate.clone();
    let bounds = Rc::new(std::cell::Cell::new(None));
    let mut state = state;
    if !state.disabled
        && let Some(nav) = nav
    {
        state.focused = nav.register(parent, activate.clone(), bounds.clone());
    }
    crate::ui::control::menu_row(id, colors, label.clone(), state)
        .justify_between()
        .when(!state.disabled, |v| {
            v.focusable()
                .tab_stop(true)
                .focus_visible(move |style| style.border_color(colors.focus))
                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                .on_mouse_up(MouseButton::Left, move |e, w, cx| listener(e, w, cx))
                .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| access(w, cx))
                .on_key_down(move |e, w, cx| {
                    match e.keystroke.key.as_str() {
                        "down" => w.focus_next(cx),
                        "up" => w.focus_prev(cx),
                        "enter" | "space" => activate(w, cx),
                        "right" if parent => activate(w, cx),
                        _ => return,
                    }
                    cx.stop_propagation()
                })
        })
        .child(
            div()
                .on_children_prepainted(move |rects, _, _| bounds.set(rects.first().copied()))
                .min_w_0()
                .truncate()
                .child(label),
        )
        .when(parent, |v| {
            v.child(icon(Icon::ChevronRight, 14., colors.text))
        })
        .when_some(shortcut, |row, key| {
            row.aria_keyshortcuts(key.clone())
                .child(crate::ui::control::shortcut(colors, key))
        })
}
pub(super) fn menu_action_button(
    nav: Option<&desktop::MenuNavigation>,
    label: impl Into<SharedString>,
    shortcut: Option<String>,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let label = label.into();
    div().w_full().flex_none().child(command_row(
        nav,
        label.clone(),
        label,
        shortcut,
        palette,
        Default::default(),
        false,
        listener,
    ))
}

/// Parent row for a nested menu (e.g. File → Open Recent). Trailing chevron
/// signals the flyout; hover opens and click toggles.
pub(super) fn menu_submenu_parent_button(
    nav: Option<&desktop::MenuNavigation>,
    label: impl Into<SharedString>,
    palette: ThemePalette,
    hover_listener: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    click_listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let label = label.into();
    div().w_full().flex_none().child(
        command_row(
            nav,
            label.clone(),
            label,
            None,
            palette,
            Default::default(),
            true,
            click_listener,
        )
        .on_mouse_move(hover_listener),
    )
}

pub(super) fn menu_muted_label(label: impl Into<SharedString>, palette: ThemePalette) -> Div {
    div()
        .w_full()
        .px_3()
        .py_1()
        .text_size(px(12.))
        .text_color(palette.muted)
        .child(label.into())
}

fn image_action_unavailable_menu_row(language: Language, palette: ThemePalette) -> Div {
    menu_muted_label(t(language, Msg::StatusImageActionUnavailable), palette)
        .debug_selector(|| "image-document-actions-unavailable".to_string())
}

pub(super) fn menu_separator(palette: ThemePalette) -> Div {
    div().h(px(1.)).my_1().bg(palette.border)
}

pub(super) fn heading_item_msg(level: u8) -> Msg {
    match level {
        1 => Msg::ItemH1,
        2 => Msg::ItemH2,
        3 => Msg::ItemH3,
        4 => Msg::ItemH4,
        5 => Msg::ItemH5,
        6 => Msg::ItemH6,
        _ => Msg::ItemH1,
    }
}

pub(super) fn heading_native_menu_items(language: Language, max_level: u8) -> Vec<MenuItem> {
    (1..=max_level)
        .map(|level| match level {
            1 => MenuItem::action(t(language, heading_item_msg(level)), Heading1),
            2 => MenuItem::action(t(language, heading_item_msg(level)), Heading2),
            3 => MenuItem::action(t(language, heading_item_msg(level)), Heading3),
            4 => MenuItem::action(t(language, heading_item_msg(level)), Heading4),
            5 => MenuItem::action(t(language, heading_item_msg(level)), Heading5),
            6 => MenuItem::action(t(language, heading_item_msg(level)), Heading6),
            _ => MenuItem::action(t(language, heading_item_msg(level)), Heading1),
        })
        .collect()
}

fn application_menu_panel(
    nav: Option<&desktop::MenuNavigation>,
    id: ElementId,
    left: Pixels,
    top: Pixels,
    width: Pixels,
    compact_layout: Option<(Size<Pixels>, bool)>,
    palette: ThemePalette,
) -> Stateful<Div> {
    let (left, top, width) = if let Some((viewport, command_column)) = compact_layout {
        let category_width = (viewport.width / 3.).min(px(198.));
        let left = px(COMPACT_MENU_LEFT)
            + if command_column {
                category_width
            } else {
                px(0.)
            };
        let available = (viewport.width - left - px(COMPACT_MENU_LEFT)).max(px(0.));
        let width = if command_column {
            width
        } else {
            category_width
        };
        (left, px(COMPACT_BAR_HEIGHT), width.min(available))
    } else if let Some(keys) = nav {
        let viewport = keys.viewport;
        let width = width.min((viewport.width - px(8.)).max(px(20.)));
        let left = left.min((viewport.width - width - px(4.)).max(px(0.)));
        let top = top.min((viewport.height - px(120.)).max(px(0.)));
        (left, top, width)
    } else {
        (left, top, width)
    };

    div()
        .id(id)
        .absolute()
        .top(top)
        .left(left)
        .w(width)
        .role(gpui::Role::Menu)
        .tab_group()
        .when_some(nav, |v, n| {
            v.track_scroll(&n.scroll)
                .max_h((n.viewport.height - top - px(8.)).max(px(0.)))
                .overflow_y_scroll()
        })
        // Capture mouse hits ahead of the workspace's click-away handler.
        .occlude()
        .py_1()
        .border_1()
        .border_color(palette.border)
        .rounded_md()
        .bg(palette.panel_bg)
        .text_color(palette.text)
        .shadow_md()
        .flex()
        .flex_col()
        .when_some(compact_layout, |panel, (viewport, _)| {
            panel
                .max_h((viewport.height - top - px(8.)).max(px(0.)))
                .overflow_y_scroll()
        })
}

fn compact_menu_categories(
    nav: Option<&desktop::MenuNavigation>,
    app: &MarkionApp,
    viewport: Size<Pixels>,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let palette = app.palette();
    let exit = |app: &mut MarkionApp, window: &mut Window, cx: &mut Context<MarkionApp>| {
        app.dismiss_application_menu();
        app.quit(&Quit, window, cx);
    };
    application_menu_panel(
        nav,
        "compact-menu-categories".into(),
        px(0.),
        px(0.),
        px(0.),
        Some((viewport, false)),
        palette,
    )
    .debug_selector(|| "compact-menu-categories".to_string())
    .children(MENU_BAR_CATEGORIES.into_iter().map(|(category, msg)| {
        command_row(
            nav,
            ElementId::named_usize("compact-menu-category", category.index()),
            app.tr(msg).into(),
            None,
            palette,
            Default::default(),
            true,
            cx.listener(move |app, _, _, cx| app.hover_menu(category, cx)),
        )
        .on_mouse_move(cx.listener(move |app, _, _, cx| app.hover_menu(category, cx)))
        .aria_expanded(app.active_menu == Some(category))
        .on_a11y_action(gpui::AccessibleAction::Expand, {
            let listener = cx.listener(move |app, _, _, cx| app.hover_menu(category, cx));
            move |_, window, cx| listener(&(), window, cx)
        })
        .on_a11y_action(gpui::AccessibleAction::Collapse, {
            let listener = cx.listener(move |app, _, _, cx| {
                if app.active_menu == Some(category) {
                    app.hover_menu(AppMenu::All, cx);
                }
            });
            move |_, window, cx| listener(&(), window, cx)
        })
        .when(app.active_menu == Some(category), |row| {
            row.bg(palette.active_bg)
        })
        .debug_selector(move || format!("compact-menu-category-{}", category.index()))
    }))
    .child(menu_separator(palette))
    .child(
        menu_action_button(
            nav,
            app.tr(Msg::ItemExit),
            Some(
                menu_shortcuts::QUIT
                    .effective_label(&app.shortcut_overrides, ShortcutPlatform::current()),
            ),
            palette,
            cx.listener(move |app, _: &MouseUpEvent, window, cx| exit(app, window, cx)),
        )
        .id("compact-menu-exit")
        .role(gpui::Role::MenuItem)
        .aria_label(app.tr(Msg::ItemExit))
        .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
            app.hover_menu(AppMenu::All, cx);
        }))
        .on_a11y_action(gpui::AccessibleAction::Click, {
            let listener = cx.listener(move |app, _, window, cx| exit(app, window, cx));
            move |_, window, cx| listener(&(), window, cx)
        })
        .debug_selector(|| "compact-menu-exit".to_string()),
    )
}

fn compact_menu_back_row(
    label: &'static str,
    menu: AppMenu,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    menu_action_button(
        None,
        format!("‹  {label}"),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, _, cx| {
            app.dismiss_application_menu();
            app.active_menu = Some(menu);
            cx.notify();
        }),
    )
    .debug_selector(|| "compact-menu-back".to_string())
}

pub(super) fn active_menu_dropdown(
    nav: Option<&desktop::MenuNavigation>,
    menu: Option<AppMenu>,
    compact_viewport: Option<Size<Pixels>>,
    language: Language,
    view_mode: ViewMode,
    menu_offsets: &[f32; 7],
    heading_menu_max_level: u8,
    shortcut_overrides: &BTreeMap<String, String>,
    document_actions_enabled: bool,
    docx_import_in_progress: bool,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let Some(menu) = menu else {
        return div().id("closed-app-menu").hidden();
    };

    let compact = compact_viewport.is_some();
    let panel = application_menu_panel(
        nav,
        ElementId::named_usize("app-menu", menu.index()),
        menu.dropdown_left(menu_offsets),
        px(28.),
        menu.dropdown_width(language),
        compact_viewport.map(|viewport| (viewport, true)),
        palette,
    )
    .debug_selector(|| "application-menu-panel".to_string());

    // Menu items call their handler directly via cx.listener, exactly like the
    // menu-bar title buttons. Dispatching through window.dispatch_action here
    // proved unreliable (the action never reached the focused handlers), so the
    // items appeared to do nothing when clicked.
    //
    // Labels are translated at render time from the app's active language, so
    // switching language via View → Language reflows the menu immediately.
    let shortcut_platform = ShortcutPlatform::current();
    macro_rules! action_item {
        (@build $msg:expr, $method:ident, $action:expr, $shortcut:expr) => {
            menu_action_button(nav,
                t(language, $msg),
                $shortcut,
                palette,
                cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                    if compact && app.dismiss_application_menu() {
                        cx.notify();
                    }
                    app.$method(&$action, window, cx);
                }),
            )
        };
        ($msg:expr, $method:ident, $action:expr, $shortcut:expr) => {
            action_item!(
                @build $msg,
                $method,
                $action,
                Some($shortcut.effective_label(shortcut_overrides, shortcut_platform))
            )
        };
        ($msg:expr, $method:ident, $action:expr) => {
            action_item!(@build $msg, $method, $action, None)
        };
    }
    macro_rules! mode_item {
        ($msg:expr, $method:ident, $action:expr, $shortcut:expr, $active:expr) => {{
            let activate =
                move |app: &mut MarkionApp, window: &mut Window, cx: &mut Context<MarkionApp>| {
                    if compact && app.dismiss_application_menu() {
                        cx.notify();
                    }
                    app.$method(&$action, window, cx);
                };
            menu_action_button(
                nav,
                t(language, $msg),
                Some($shortcut.effective_label(shortcut_overrides, shortcut_platform)),
                palette,
                cx.listener(move |app, _: &MouseUpEvent, window, cx| activate(app, window, cx)),
            )
            .id(stringify!($method))
            .aria_label(t(language, $msg))
            .when_some($active, |row, active| {
                row.role(gpui::Role::MenuItemRadio).aria_toggled(if active {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
            })
            .when($active.is_none(), |row| {
                row.role(gpui::Role::MenuItem)
                    .aria_description(t(language, view_mode_status_message(view_mode)))
            })
            .on_a11y_action(gpui::AccessibleAction::Click, {
                let listener = cx.listener(move |app, _, window, cx| activate(app, window, cx));
                move |_, window, cx| listener(&(), window, cx)
            })
        }};
    }
    // File-menu rows close the nested flyouts when hovered so only one nested
    // surface stays open (each parent row opens its own).
    macro_rules! file_action_item {
        ($($tt:tt)*) => {
            action_item!($($tt)*).on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
                app.close_file_submenus(cx);
            }))
        };
    }

    match menu {
        AppMenu::All => panel,
        AppMenu::File => panel
            .child(file_action_item!(
                Msg::ItemNew,
                new_document,
                NewDocument,
                menu_shortcuts::NEW_DOCUMENT
            ))
            .child(file_action_item!(
                Msg::ItemOpen,
                open_document,
                OpenDocument,
                menu_shortcuts::OPEN_DOCUMENT
            ))
            .child(file_action_item!(
                Msg::ItemOpenFolder,
                open_folder,
                OpenFolder,
                menu_shortcuts::OPEN_FOLDER
            ))
            .child(file_action_item!(
                Msg::ItemImportDocx,
                import_docx,
                ImportDocx
            ))
            .when(docx_import_in_progress, |panel| {
                panel.child(file_action_item!(
                    Msg::ItemCancelDocxImport,
                    cancel_docx_import,
                    CancelDocxImport
                ))
            })
            .child(file_action_item!(
                Msg::ItemImportDocument,
                import_document,
                ImportDocument
            ))
            .child(menu_separator(palette))
            .child(menu_submenu_parent_button(
                nav,
                t(language, Msg::ItemOpenRecent),
                palette,
                cx.listener(move |app, _: &MouseMoveEvent, _, cx| {
                    if !compact {
                        app.open_open_recent_submenu(cx);
                    }
                }),
                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                    app.toggle_open_recent_submenu(cx);
                }),
            ))
            .when(document_actions_enabled, |panel| {
                let panel = panel
                    .child(file_action_item!(
                        Msg::ItemSave,
                        save_document,
                        SaveDocument,
                        menu_shortcuts::SAVE_DOCUMENT
                    ))
                    .child(file_action_item!(
                        Msg::ItemSaveAs,
                        save_document_as,
                        SaveDocumentAs,
                        menu_shortcuts::SAVE_DOCUMENT_AS
                    ));
                #[cfg(target_os = "macos")]
                let panel = panel.child(file_action_item!(
                    Msg::ItemSaveToPath,
                    save_document_to_path,
                    SaveDocumentToPath
                ));
                panel
            })
            .when(!document_actions_enabled, |panel| {
                panel.child(image_action_unavailable_menu_row(language, palette))
            })
            .child(menu_separator(palette))
            .child(menu_submenu_parent_button(
                nav,
                git_t(language, GitMsg::BackupAndSync),
                palette,
                cx.listener(move |app, _: &MouseMoveEvent, _, cx| {
                    if !compact {
                        app.open_backup_sync_submenu(cx);
                    }
                }),
                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                    app.toggle_backup_sync_submenu(cx);
                }),
            ))
            .child(menu_submenu_parent_button(
                nav,
                git_t(language, GitMsg::AdvancedGitTools),
                palette,
                cx.listener(move |app, _: &MouseMoveEvent, _, cx| {
                    if !compact {
                        app.open_advanced_git_submenu(cx);
                    }
                }),
                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                    app.toggle_advanced_git_submenu(cx);
                }),
            ))
            .child(menu_separator(palette))
            .child(file_action_item!(
                Msg::ItemNewTab,
                new_tab,
                NewTab,
                menu_shortcuts::NEW_TAB
            ))
            .child(file_action_item!(
                Msg::ItemOpenInNewTab,
                open_in_new_tab_action,
                OpenInNewTab,
                menu_shortcuts::OPEN_IN_NEW_TAB
            ))
            .child(file_action_item!(
                Msg::ItemCloseTab,
                close_tab,
                CloseTab,
                menu_shortcuts::CLOSE_TAB
            ))
            .child(file_action_item!(
                Msg::ItemNextTab,
                next_tab,
                NextTab,
                menu_shortcuts::NEXT_TAB
            ))
            .child(file_action_item!(
                Msg::ItemPrevTab,
                prev_tab,
                PrevTab,
                menu_shortcuts::PREV_TAB
            ))
            .child(menu_separator(palette))
            .child(file_action_item!(
                Msg::ItemPreferences,
                show_preferences,
                ShowPreferences,
                menu_shortcuts::SHOW_PREFERENCES
            ))
            .child(file_action_item!(
                Msg::ItemResetPreferences,
                reset_preferences,
                ResetPreferences
            ))
            .when(!compact, |panel| {
                panel.child(menu_separator(palette)).child(
                    file_action_item!(Msg::ItemExit, quit, Quit, menu_shortcuts::QUIT)
                        .debug_selector(|| "file-menu-exit".to_string()),
                )
            }),
        AppMenu::Edit if !document_actions_enabled => {
            panel.child(image_action_unavailable_menu_row(language, palette))
        }
        AppMenu::Edit => panel
            .child(action_item!(
                Msg::ItemUndo,
                undo,
                Undo,
                menu_shortcuts::UNDO
            ))
            .child(action_item!(
                Msg::ItemRedo,
                redo,
                Redo,
                menu_shortcuts::REDO
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemCopy,
                copy,
                Copy,
                menu_shortcuts::COPY
            ))
            .child(action_item!(Msg::ItemCut, cut, Cut, menu_shortcuts::CUT))
            .child(action_item!(
                Msg::ItemPaste,
                paste,
                Paste,
                menu_shortcuts::PASTE
            ))
            .child(action_item!(
                Msg::ItemPastePlain,
                paste_plain_text,
                PastePlainText,
                menu_shortcuts::PASTE_PLAIN
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemSelectAll,
                select_all,
                SelectAll,
                menu_shortcuts::SELECT_ALL
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemFind,
                show_find,
                ShowFind,
                menu_shortcuts::SHOW_FIND
            ))
            .child(action_item!(
                Msg::ItemReplace,
                show_replace,
                ShowReplace,
                menu_shortcuts::SHOW_REPLACE
            ))
            .child(action_item!(
                Msg::ItemFindNext,
                find_next,
                FindNext,
                menu_shortcuts::FIND_NEXT
            ))
            .child(action_item!(
                Msg::ItemFindPrevious,
                find_previous,
                FindPrevious,
                menu_shortcuts::FIND_PREVIOUS
            )),
        AppMenu::View if !document_actions_enabled => panel
            .child(action_item!(
                Msg::QuickOpen,
                quick_open,
                QuickOpen,
                menu_shortcuts::QUICK_OPEN
            ))
            .child(menu_action_button(
                nav,
                markion::ai_i18n::ai_t(language, markion::ai_i18n::AiMsg::Tab),
                Some(
                    menu_shortcuts::TOGGLE_AI_PANEL
                        .effective_label(shortcut_overrides, shortcut_platform),
                ),
                palette,
                cx.listener(|a, _, w, cx| a.toggle_ai_panel(&ToggleAiPanel, w, cx)),
            ))
            .child(image_action_unavailable_menu_row(language, palette))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemToggleSidebar,
                toggle_sidebar,
                ToggleSidebar,
                menu_shortcuts::TOGGLE_SIDEBAR
            ))
            .child(action_item!(
                Msg::ItemFiles,
                toggle_file_tree,
                ToggleFileTree,
                menu_shortcuts::TOGGLE_FILE_TREE
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemCycleTheme,
                cycle_theme,
                CycleTheme,
                menu_shortcuts::CYCLE_THEME
            )),
        AppMenu::View => panel
            .role(gpui::Role::Menu)
            .aria_label(t(language, Msg::MenuView))
            .child(action_item!(
                Msg::QuickOpen,
                quick_open,
                QuickOpen,
                menu_shortcuts::QUICK_OPEN
            ))
            .child(menu_action_button(
                nav,
                markion::ai_i18n::ai_t(language, markion::ai_i18n::AiMsg::Tab),
                Some(
                    menu_shortcuts::TOGGLE_AI_PANEL
                        .effective_label(shortcut_overrides, shortcut_platform),
                ),
                palette,
                cx.listener(|a, _, w, cx| a.toggle_ai_panel(&ToggleAiPanel, w, cx)),
            ))
            .child(mode_item!(
                Msg::ItemToggleView,
                toggle_view_mode,
                ToggleViewMode,
                menu_shortcuts::TOGGLE_VIEW_MODE,
                None::<bool>
            ))
            .child(mode_item!(
                Msg::ItemSourceSplitPreview,
                toggle_source_split_mode,
                ToggleSourceSplitMode,
                menu_shortcuts::SOURCE_SPLIT_MODE,
                Some(matches!(view_mode, ViewMode::Edit | ViewMode::Split))
            ))
            .child(mode_item!(
                Msg::ItemVisualEditMode,
                set_visual_edit_mode,
                SetVisualEditMode,
                menu_shortcuts::SET_VISUAL_EDIT_MODE,
                Some(view_mode == ViewMode::VisualEdit)
            ))
            .child(mode_item!(
                Msg::ItemReadMode,
                set_read_mode,
                SetReadMode,
                menu_shortcuts::SET_READ_MODE,
                Some(view_mode == ViewMode::Read)
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemToggleSidebar,
                toggle_sidebar,
                ToggleSidebar,
                menu_shortcuts::TOGGLE_SIDEBAR
            ))
            .child(action_item!(
                Msg::ItemFiles,
                toggle_file_tree,
                ToggleFileTree,
                menu_shortcuts::TOGGLE_FILE_TREE
            ))
            .child(action_item!(
                Msg::ItemOutline,
                toggle_outline,
                ToggleOutline,
                menu_shortcuts::TOGGLE_OUTLINE
            ))
            .child(action_item!(
                Msg::Immersive,
                toggle_immersion,
                ToggleImmersion
            ))
            .child(action_item!(
                Msg::ItemFocusMode,
                toggle_focus_mode,
                ToggleFocusMode,
                menu_shortcuts::TOGGLE_FOCUS_MODE
            ))
            .child(action_item!(
                Msg::ItemTypewriterMode,
                toggle_typewriter_mode,
                ToggleTypewriterMode,
                menu_shortcuts::TOGGLE_TYPEWRITER_MODE
            ))
            .child(action_item!(
                Msg::ItemCodeLineNumbers,
                toggle_code_line_numbers,
                ToggleCodeLineNumbers,
                menu_shortcuts::TOGGLE_CODE_LINE_NUMBERS
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemCycleTheme,
                cycle_theme,
                CycleTheme,
                menu_shortcuts::CYCLE_THEME
            )),
        AppMenu::Paragraph | AppMenu::Format if !document_actions_enabled => {
            panel.child(image_action_unavailable_menu_row(language, palette))
        }
        AppMenu::Paragraph => {
            let with_core_headings = panel
                .child(
                    action_item!(
                        Msg::ItemParagraph,
                        paragraph,
                        Paragraph,
                        menu_shortcuts::PARAGRAPH
                    )
                    .debug_selector(|| "paragraph-menu-first-command".to_string()),
                )
                .child(action_item!(
                    Msg::ItemH1,
                    heading1,
                    Heading1,
                    menu_shortcuts::HEADING_1
                ))
                .child(action_item!(
                    Msg::ItemH2,
                    heading2,
                    Heading2,
                    menu_shortcuts::HEADING_2
                ))
                .child(action_item!(
                    Msg::ItemH3,
                    heading3,
                    Heading3,
                    menu_shortcuts::HEADING_3
                ));
            let with_headings = with_core_headings
                .child(action_item!(
                    Msg::ItemH4,
                    heading4,
                    Heading4,
                    menu_shortcuts::HEADING_4
                ))
                .child(action_item!(
                    Msg::ItemH5,
                    heading5,
                    Heading5,
                    menu_shortcuts::HEADING_5
                ));
            let with_headings = if heading_menu_max_level >= EXTENDED_HEADING_MENU_MAX_LEVEL {
                with_headings.child(action_item!(
                    Msg::ItemH6,
                    heading6,
                    Heading6,
                    menu_shortcuts::HEADING_6
                ))
            } else {
                with_headings
            };
            with_headings
                .child(menu_separator(palette))
                .child(action_item!(
                    Msg::ItemBullets,
                    unordered_list,
                    UnorderedList,
                    menu_shortcuts::UNORDERED_LIST
                ))
                .child(action_item!(
                    Msg::ItemNumbers,
                    ordered_list,
                    OrderedList,
                    menu_shortcuts::ORDERED_LIST
                ))
                .child(action_item!(
                    Msg::ItemTask,
                    task_list,
                    TaskList,
                    menu_shortcuts::TASK_LIST
                ))
                .child(action_item!(
                    Msg::ItemQuote,
                    block_quote,
                    BlockQuote,
                    menu_shortcuts::BLOCK_QUOTE
                ))
                .child(action_item!(
                    Msg::ItemCodeFence,
                    code_fence,
                    CodeFence,
                    menu_shortcuts::CODE_FENCE
                ))
                .child(menu_action_button(
                    nav,
                    markion::code_format_t(language, markion::CodeFormatMsg::FormatCodeBlock),
                    Some(
                        menu_shortcuts::FORMAT_CODE_BLOCK
                            .effective_label(shortcut_overrides, shortcut_platform),
                    ),
                    palette,
                    cx.listener(|app, _: &MouseUpEvent, window, cx| {
                        app.format_code_block(&FormatCodeBlock, window, cx);
                    }),
                ))
                .child(menu_separator(palette))
                .child(action_item!(
                    Msg::ItemFormatTable,
                    format_table,
                    FormatTable,
                    menu_shortcuts::FORMAT_TABLE
                ))
                .child(action_item!(
                    Msg::ItemAddTableRow,
                    table_add_row,
                    TableAddRow,
                    menu_shortcuts::TABLE_ADD_ROW
                ))
                .child(action_item!(
                    Msg::ItemDeleteTableRow,
                    table_delete_row,
                    TableDeleteRow,
                    menu_shortcuts::TABLE_DELETE_ROW
                ))
                .child(action_item!(
                    Msg::ItemMoveRowUp,
                    table_move_row_up,
                    TableMoveRowUp,
                    menu_shortcuts::TABLE_MOVE_ROW_UP
                ))
                .child(action_item!(
                    Msg::ItemMoveRowDown,
                    table_move_row_down,
                    TableMoveRowDown,
                    menu_shortcuts::TABLE_MOVE_ROW_DOWN
                ))
                .child(action_item!(
                    Msg::ItemAddTableColumn,
                    table_add_column,
                    TableAddColumn,
                    menu_shortcuts::TABLE_ADD_COLUMN
                ))
                .child(action_item!(
                    Msg::ItemDeleteTableColumn,
                    table_delete_column,
                    TableDeleteColumn,
                    menu_shortcuts::TABLE_DELETE_COLUMN
                ))
        }
        AppMenu::Format => panel
            .child(action_item!(
                Msg::ItemBold,
                bold,
                Bold,
                menu_shortcuts::BOLD
            ))
            .child(action_item!(
                Msg::ItemItalic,
                italic,
                Italic,
                menu_shortcuts::ITALIC
            ))
            .child(action_item!(Msg::ItemUnderline, underline, Underline))
            .child(action_item!(
                Msg::ItemStrikethrough,
                strikethrough,
                Strikethrough
            ))
            .child(action_item!(
                Msg::ItemInlineCode,
                inline_code,
                InlineCode,
                menu_shortcuts::INLINE_CODE
            ))
            .child(action_item!(Msg::ItemInlineMath, inline_math, InlineMath))
            .child(action_item!(Msg::ItemSuperscript, superscript, Superscript))
            .child(action_item!(Msg::ItemSubscript, subscript, Subscript))
            .child(action_item!(
                Msg::ItemLink,
                insert_link,
                InsertLink,
                menu_shortcuts::INSERT_LINK
            ))
            .child(
                menu_submenu_parent_button(
                    nav,
                    image_t(language, ImageMsg::Tab),
                    palette,
                    cx.listener(move |app, _: &MouseMoveEvent, _, cx| {
                        if !compact {
                            app.open_format_images_submenu(cx);
                        }
                    }),
                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                        app.toggle_format_images_submenu(cx);
                    }),
                )
                .debug_selector(|| "format-menu-images".to_string()),
            )
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemClearFormatting,
                clear_formatting,
                ClearFormatting
            )),
        AppMenu::Export if !document_actions_enabled => {
            panel.child(image_action_unavailable_menu_row(language, palette))
        }
        AppMenu::Export => panel
            .child(action_item!(
                Msg::ItemExportMarkdown,
                export_markdown,
                ExportMarkdown
            ))
            .child(action_item!(
                Msg::ItemExportHtml,
                export_html,
                ExportHtml,
                menu_shortcuts::EXPORT_HTML
            ))
            .child(action_item!(
                Msg::ItemExportPlainHtml,
                export_plain_html,
                ExportPlainHtml,
                menu_shortcuts::EXPORT_PLAIN_HTML
            ))
            .child(action_item!(
                Msg::ItemExportPdf,
                export_pdf,
                ExportPdf,
                menu_shortcuts::EXPORT_PDF
            ))
            .child(action_item!(
                Msg::ItemExportLatex,
                export_latex,
                ExportLatex,
                menu_shortcuts::EXPORT_LATEX
            ))
            .child(action_item!(
                Msg::ItemExportDocx,
                export_docx,
                ExportDocx,
                menu_shortcuts::EXPORT_DOCX
            ))
            .child(action_item!(
                Msg::ItemExportPng,
                export_png,
                ExportPng,
                menu_shortcuts::EXPORT_PNG
            ))
            .child(action_item!(
                Msg::ItemExportJpeg,
                export_jpeg,
                ExportJpeg,
                menu_shortcuts::EXPORT_JPEG
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemPublishWechat,
                publish_wechat,
                PublishWechat
            ))
            .child(action_item!(
                Msg::ItemOrganizeLocalImages,
                organize_local_images,
                OrganizeLocalImages
            )),
        AppMenu::Help => panel
            .child(action_item!(
                Msg::ItemCheckForUpdates,
                check_for_updates,
                CheckForUpdates
            ))
            .child(menu_separator(palette))
            .child(action_item!(
                Msg::ItemMarkdownReference,
                show_markdown_reference,
                ShowMarkdownReference,
                menu_shortcuts::SHOW_MARKDOWN_REFERENCE
            ))
            .child(action_item!(
                Msg::ItemExamplesTemplates,
                show_examples_templates,
                ShowExamplesTemplates
            ))
            .child(action_item!(
                Msg::ItemReportIssue,
                report_issue,
                ReportIssue
            ))
            .child(action_item!(
                Msg::ItemOnlineDocs,
                open_online_docs,
                OpenOnlineDocs
            ))
            .child(menu_separator(palette))
            .child(action_item!(Msg::ItemAboutMarkion, about, AboutMarkion)),
    }
}

fn workspace_display_name(root: &Path, fallback: &str) -> String {
    root.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.to_string())
        .unwrap_or_else(|| fallback.to_string())
}

pub(super) fn file_tree_empty_state(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let recent = app.session.workspaces.clone();
    if recent.is_empty() {
        return div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px_4()
            .py_6()
            .text_size(px(12.))
            .text_color(palette.muted)
            .text_center()
            .child(app.tr(Msg::FileTreeEmptyState).to_string());
    }

    let hover_bg = app.chrome_item_palette(palette).active_bg;
    let fallback = app.tr(Msg::FileTreeWorkspaceFallback).to_string();
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .px_3()
        .py_4()
        .gap_2()
        .child(
            div()
                .text_size(px(12.))
                .text_color(palette.muted)
                .child(app.tr(Msg::FileTreeRecentWorkspaces).to_string()),
        )
        .children(recent.into_iter().map(|snapshot| {
            let label = workspace_display_name(&snapshot.root, &fallback);
            let root = snapshot.root.clone();
            div()
                .id(SharedString::from(format!(
                    "empty-recent-workspace-{}",
                    root.display()
                )))
                .cursor_pointer()
                .px_2()
                .py_1()
                .rounded_md()
                .text_size(px(12.))
                .text_color(palette.text)
                .hover(|style| style.bg(hover_bg))
                .on_mouse_up(MouseButton::Left, {
                    let root = root.clone();
                    cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                        app.switch_to_workspace(root.clone(), cx);
                    })
                })
                .child(label)
        }))
        .child(
            div()
                .mt_2()
                .cursor_pointer()
                .px_2()
                .py_1()
                .rounded_md()
                .text_size(px(12.))
                .text_color(palette.muted)
                .hover(|style| style.bg(hover_bg))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|app, _: &MouseUpEvent, window, cx| {
                        app.open_folder(&OpenFolder, window, cx);
                    }),
                )
                .child(app.tr(Msg::ItemOpenFolder).to_string()),
        )
}

pub(super) fn workspace_switcher_overlay_view(
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let anchor = app
        .workspace_switcher_anchor
        .unwrap_or_else(|| point(px(8.), px(56.)));
    // Root-hosted like other overlays so the file-tree scroll sibling cannot
    // paint over (and steal hits from) an absolute menu nested in the header.
    anchored().position(anchor).child(workspace_switcher_menu(
        &app.workspace_root,
        &app.session.workspaces,
        &app.session.pinned_workspaces,
        app.language,
        palette,
        cx,
    ))
}

pub(super) fn workspace_switcher_menu(
    current_root: &Path,
    workspaces: &[WorkspaceSnapshot],
    pins: &[PathBuf],
    language: Language,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let fallback = t(language, Msg::FileTreeWorkspaceFallback).to_string();
    let current = comparable_document_path(current_root);
    let panel = div()
        .id("file-tree-workspace-switcher")
        .max_h(px(360.))
        .overflow_y_scroll()
        .min_w(px(200.))
        .max_w(px(320.))
        .occlude()
        .py_1()
        .border_1()
        .border_color(palette.border)
        .rounded_md()
        .bg(palette.panel_bg)
        .text_color(palette.text)
        .shadow_md()
        .flex()
        .flex_col();

    let add = !pins.contains(&current);
    let root = current.clone();
    let panel = panel
        .child(
            menu_action_button(
                None,
                t(language, if add { Msg::QuickPin } else { Msg::QuickUnpin }),
                Some(if add { "☆" } else { "★" }.into()),
                palette,
                cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                    app.pin_workspace(root.clone(), add, cx)
                }),
            )
            .flex_none(),
        )
        .children(pins.iter().map(|path| {
            let root = path.clone();
            let remove = root.clone();
            div()
                .flex()
                .items_center()
                .w_full()
                .flex_none()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |s| s.bg(palette.surface_bg))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(move |app, _, _, cx| {
                                app.switch_to_workspace(root.clone(), cx)
                            }),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .truncate()
                                .child(format!("★ {}", workspace_display_name(path, &fallback))),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(palette.muted)
                                .truncate()
                                .child(path.display().to_string()),
                        ),
                )
                .child(
                    div()
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .text_color(palette.muted)
                        .hover(move |s| s.bg(palette.surface_bg))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(move |app, _, _, cx| {
                                app.pin_workspace(remove.clone(), false, cx)
                            }),
                        )
                        .child("×"),
                )
        }))
        .child(menu_separator(palette));
    let panel = panel.children(workspaces.iter().filter(|s| !pins.contains(&s.root)).map(
        |snapshot| {
            let is_current = snapshot.root == current;
            let label = workspace_display_name(&snapshot.root, &fallback);
            let label = if is_current {
                format!("✓ {label}")
            } else {
                label
            };
            let root = snapshot.root.clone();
            menu_action_button(
                None,
                label,
                None,
                palette,
                cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                    app.switch_to_workspace(root.clone(), cx);
                }),
            )
        },
    ));

    panel
        .child(menu_separator(palette))
        .child(menu_action_button(
            None,
            t(language, Msg::ItemOpenFolder),
            None,
            palette,
            cx.listener(|app, _: &MouseUpEvent, window, cx| {
                app.open_folder(&OpenFolder, window, cx);
            }),
        ))
}

/// Nested Format → Images flyout. It keeps the top-level Format menu compact
/// while preserving the existing insertion, selected-image, and document-wide
/// action handlers.
pub(super) fn format_images_submenu_panel(
    nav: Option<&desktop::MenuNavigation>,
    language: Language,
    menu_left: Pixels,
    menu_width: Pixels,
    compact_viewport: Option<Size<Pixels>>,
    shortcut_overrides: &BTreeMap<String, String>,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    const SUBMENU_TOP: f32 = 28. + 4. + 9. * 24.;
    const OVERLAP: f32 = 4.;
    let shortcut_platform = ShortcutPlatform::current();
    let close = |app: &mut MarkionApp| {
        app.active_menu = None;
        app.format_images_submenu_open = false;
    };

    application_menu_panel(
        nav,
        "app-submenu-format-images".into(),
        menu_left + menu_width - px(OVERLAP),
        px(SUBMENU_TOP),
        px(304.),
        compact_viewport.map(|viewport| (viewport, true)),
        palette,
    )
    .debug_selector(|| "app-submenu-format-images".to_string())
    .when(compact_viewport.is_some(), |panel| {
        panel
            .child(compact_menu_back_row(
                t(language, Msg::MenuFormat),
                AppMenu::Format,
                palette,
                cx,
            ))
            .child(menu_separator(palette))
    })
    .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
        app.open_format_images_submenu(cx);
    }))
    .child(menu_action_button(
        nav,
        t(language, Msg::ItemImage),
        Some(menu_shortcuts::INSERT_IMAGE.effective_label(shortcut_overrides, shortcut_platform)),
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.insert_image(&InsertImage, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        image_t(language, ImageMsg::InsertFile),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.insert_image_file(&InsertImageFile, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        image_t(language, ImageMsg::InsertUrl),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.insert_image_url(&InsertImageUrl, window, cx);
        }),
    ))
    .child(menu_separator(palette))
    .child(menu_action_button(
        nav,
        image_t(language, ImageMsg::UploadSelected),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.upload_selected_image(&UploadSelectedImage, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        image_t(language, ImageMsg::SaveSelected),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.save_selected_image_locally(&SaveSelectedImageLocally, window, cx);
        }),
    ))
    .child(menu_separator(palette))
    .child(menu_action_button(
        nav,
        image_t(language, ImageMsg::UploadDocument),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.upload_document_images(&UploadDocumentImages, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        image_t(language, ImageMsg::SaveDocument),
        None,
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.save_document_images_locally(&SaveDocumentImagesLocally, window, cx);
        }),
    ))
}

/// Nested Backup and Sync → Advanced Git Tools flyout. The ordinary menu keeps
/// one-step backup actions visible while preserving the existing Git controls
/// for experienced users and automation.
/// Nested File → Backup and Sync flyout: sync-center entry, per-document
/// version history (only with an active text document), and the plain-language
/// sync actions. Positioned to the right of the File dropdown with a small
/// overlap so the pointer can travel from the parent row without a gap.
pub(super) fn backup_sync_submenu_panel(
    nav: Option<&desktop::MenuNavigation>,
    language: Language,
    menu_top: Pixels,
    menu_left: Pixels,
    menu_width: Pixels,
    compact_viewport: Option<Size<Pixels>>,
    document_actions_enabled: bool,
    shortcut_overrides: &BTreeMap<String, String>,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    const OVERLAP: f32 = 4.;
    let shortcut_platform = ShortcutPlatform::current();
    let close = |app: &mut MarkionApp| {
        app.active_menu = None;
        app.backup_sync_submenu_open = false;
    };

    let panel = application_menu_panel(
        nav,
        "app-submenu-backup-sync".into(),
        menu_left + menu_width - px(OVERLAP),
        menu_top,
        px(280.),
        compact_viewport.map(|viewport| (viewport, true)),
        palette,
    )
    .debug_selector(|| "app-submenu-backup-sync".to_string())
    .when(compact_viewport.is_some(), |panel| {
        panel
            .child(compact_menu_back_row(
                t(language, Msg::MenuFile),
                AppMenu::File,
                palette,
                cx,
            ))
            .child(menu_separator(palette))
    })
    .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
        app.open_backup_sync_submenu(cx);
    }))
    .child(menu_action_button(
        nav,
        git_t(language, GitMsg::ViewStatus),
        Some(menu_shortcuts::SHOW_GIT_SYNC.effective_label(shortcut_overrides, shortcut_platform)),
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.show_git_sync(&ShowGitSync, window, cx);
        }),
    ));

    // Version History follows the active document, so it is offered only
    // where the save group is (a text document is active).
    let panel = if document_actions_enabled {
        panel.child(menu_action_button(
            nav,
            git_t(language, GitMsg::VersionHistory),
            None,
            palette,
            cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                close(app);
                app.show_file_version_history(&ShowFileVersionHistory, window, cx);
            }),
        ))
    } else {
        panel
    };

    panel
        .child(menu_action_button(
            nav,
            t(language, Msg::ItemGitSyncNow),
            Some(menu_shortcuts::SYNC_NOW.effective_label(shortcut_overrides, shortcut_platform)),
            palette,
            cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                close(app);
                app.sync_now(&SyncNow, window, cx);
            }),
        ))
        .child(menu_action_button(
            nav,
            t(language, Msg::ItemGitResolveConflict),
            Some(
                menu_shortcuts::RESOLVE_GIT_CONFLICT
                    .effective_label(shortcut_overrides, shortcut_platform),
            ),
            palette,
            cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                close(app);
                app.resolve_git_conflict(&ResolveGitConflict, window, cx);
            }),
        ))
        .child(menu_action_button(
            nav,
            t(language, Msg::ItemGitSyncSetup),
            None,
            palette,
            cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                close(app);
                app.setup_git_sync(&SetupGitSync, window, cx);
            }),
        ))
}

pub(super) fn advanced_git_submenu_panel(
    nav: Option<&desktop::MenuNavigation>,
    language: Language,
    menu_top: Pixels,
    menu_left: Pixels,
    menu_width: Pixels,
    compact_viewport: Option<Size<Pixels>>,
    shortcut_overrides: &BTreeMap<String, String>,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    const OVERLAP: f32 = 4.;
    let shortcut_platform = ShortcutPlatform::current();
    let close = |app: &mut MarkionApp| {
        app.active_menu = None;
        app.advanced_git_submenu_open = false;
    };

    application_menu_panel(
        nav,
        "app-submenu-advanced-git".into(),
        menu_left + menu_width - px(OVERLAP),
        menu_top,
        px(304.),
        compact_viewport.map(|viewport| (viewport, true)),
        palette,
    )
    .debug_selector(|| "app-submenu-advanced-git".to_string())
    .when(compact_viewport.is_some(), |panel| {
        panel
            .child(compact_menu_back_row(
                t(language, Msg::MenuFile),
                AppMenu::File,
                palette,
                cx,
            ))
            .child(menu_separator(palette))
    })
    .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
        app.open_advanced_git_submenu(cx);
    }))
    .child(menu_action_button(
        nav,
        git_t(language, GitMsg::Commit),
        Some(menu_shortcuts::COMMIT_LOCALLY.effective_label(shortcut_overrides, shortcut_platform)),
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.commit_locally(&CommitLocally, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        git_t(language, GitMsg::Fetch),
        Some(menu_shortcuts::CHECK_REMOTE.effective_label(shortcut_overrides, shortcut_platform)),
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.check_remote(&CheckRemote, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        git_t(language, GitMsg::Pull),
        Some(menu_shortcuts::PULL_UPDATES.effective_label(shortcut_overrides, shortcut_platform)),
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.pull_updates(&PullUpdates, window, cx);
        }),
    ))
    .child(menu_action_button(
        nav,
        git_t(language, GitMsg::Push),
        Some(menu_shortcuts::PUSH_COMMITS.effective_label(shortcut_overrides, shortcut_platform)),
        palette,
        cx.listener(move |app, _: &MouseUpEvent, window, cx| {
            close(app);
            app.push_commits(&PushCommits, window, cx);
        }),
    ))
}

/// Nested File → Open Recent flyout: recent paths (or empty placeholder) and
/// Clear Recent Files. Positioned to the right of the File dropdown with a
/// small overlap so the pointer can travel from the parent row without a gap.
pub(super) fn open_recent_submenu_panel(
    nav: Option<&desktop::MenuNavigation>,
    language: Language,
    recent_files: Vec<PathBuf>,
    file_menu_left: Pixels,
    file_menu_width: Pixels,
    compact_viewport: Option<Size<Pixels>>,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    // Align with the Open Recent parent row: menu-bar offset + panel padding +
    // New/Open/Open Folder + separator.
    const SUBMENU_TOP: f32 = 28. + 4. + 3. * 24. + 9.;
    const OVERLAP: f32 = 4.;

    let panel = application_menu_panel(
        nav,
        "app-submenu-open-recent".into(),
        file_menu_left + file_menu_width - px(OVERLAP),
        px(SUBMENU_TOP),
        px(280.),
        compact_viewport.map(|viewport| (viewport, true)),
        palette,
    )
    .debug_selector(|| "app-submenu-open-recent".to_string())
    .when(compact_viewport.is_some(), |panel| {
        panel
            .child(compact_menu_back_row(
                t(language, Msg::MenuFile),
                AppMenu::File,
                palette,
                cx,
            ))
            .child(menu_separator(palette))
    })
    .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
        // Keep the flyout open while the pointer is over it.
        app.open_open_recent_submenu(cx);
    }));

    let panel = if recent_files.is_empty() {
        panel.child(menu_muted_label(
            t(language, Msg::ItemOpenRecentEmpty),
            palette,
        ))
    } else {
        panel.children(recent_files.into_iter().map(|path| {
            let label = path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string())
                .unwrap_or_else(|| path.display().to_string());
            let open_path = path.clone();
            menu_action_button(
                nav,
                label,
                None,
                palette,
                cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                    app.open_recent_path(open_path.clone(), cx);
                }),
            )
        }))
    };

    panel.child(menu_action_button(
        nav,
        t(language, Msg::ItemClearRecentFiles),
        None,
        palette,
        cx.listener(|app, _: &MouseUpEvent, window, cx| {
            app.clear_recent_files(&ClearRecentFiles, window, cx);
        }),
    ))
}

/// Modal overlay for the in-app Preferences panel. Clicks dispatch through
/// `cx.listener` closures so each setting updates live app state and persists
/// through the existing preferences path.
pub(super) fn preferences_panel_view(
    app: &MarkionApp,
    window: &Window,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let active_tab = app.preferences_tab;
    let panel_width = 800.;
    let panel_height =
        (window_controls::content_viewport_size(window).height - px(32.)).clamp(px(0.), px(560.));

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(rgba(0x00000055))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .child(
            crate::ui::control::popup(palette.controls())
                .id("preferences-dialog")
                .role(gpui::Role::Dialog)
                .aria_label(app.tr(Msg::ItemPreferences))
                .track_focus(&app.preferences_panel_focus)
                .on_action(cx.listener(|app, _: &Indent, window, cx| {
                    app.preference_tab_key(true, window, cx);
                }))
                .on_action(cx.listener(|app, _: &Outdent, window, cx| {
                    app.preference_tab_key(false, window, cx);
                }))
                .on_action(cx.listener(|app, _: &Left, _, cx| {
                    app.step_preference_tab(false, cx);
                    cx.stop_propagation();
                }))
                .on_action(cx.listener(|app, _: &Right, _, cx| {
                    app.step_preference_tab(true, cx);
                    cx.stop_propagation();
                }))
                .on_key_down(cx.listener(|app, event: &KeyDownEvent, window, cx| {
                    app.handle_shortcut_capture_key(event, window, cx);
                }))
                .w_full()
                .max_w(px(panel_width))
                .h(panel_height)
                .overflow_hidden()
                .py_4()
                .text_color(palette.text)
                .flex()
                .flex_col()
                // Title bar.
                .child(
                    div()
                        .px_4()
                        .pb_3()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(app.tr(Msg::PrefPanelTitle)),
                        )
                        .child(preference_search::field(app, window, cx))
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .cursor_pointer()
                                .text_color(palette.muted)
                                .hover(|style| style.bg(palette.surface_bg))
                                .child("✕")
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                                        app.close_preferences_panel(window, cx);
                                    }),
                                ),
                        ),
                )
                .when(app.preference_search.is_active(), |panel| panel.child(preference_search::results(app, cx)))
                .when(!app.preference_search.is_active(), |panel| panel
                .child(preferences_tab_strip(app, palette, cx))
                // Scrollable body.
                .when(active_tab == PreferencesTab::General, |panel| {
                    panel.child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .child(
                                div()
                                    .id("preferences-panel-body")
                                    .size_full()
                                    .px_4()
                                    .overflow_y_scroll()
                                    .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                                    .track_scroll(&app.preferences_general_scroll)
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    // Language choices appear first so the rest of the
                                    // panel immediately reflects the user's UI language.
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(palette.muted)
                                                    .child(app.tr(Msg::PrefPanelLanguageSection)),
                                            )
                                            .child(div().flex().flex_wrap().gap_2().children(
                                                Language::all().iter().map(|&lang| {
                                                    let is_active = app.language == lang;
                                                    preference_language_button(
                                                lang.native_name(),
                                                is_active,
                                                palette,
                                                cx.listener(
                                                    move |app, _: &MouseUpEvent, _window, cx| {
                                                        app.apply_language(lang, cx);
                                                    },
                                                ),
                                            )
                                                }),
                                            )),
                                    )
                                    .child(preferences_interface_zoom(app, palette, cx))
                                    .child(preferences_startup_section(app, palette, cx))
                                    // Other settings.
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(palette.muted)
                                                    .child(app.tr(Msg::PrefPanelOtherSection)),
                                            )
                                            .child(app.locate_preference(Msg::PrefPanelCompactInterface,
                                                preference_boolean_row(
                                                    app.tr(Msg::PrefPanelCompactInterface),
                                                    app.compact_interface,
                                                    app.language,
                                                    palette,
                                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                        app.toggle_compact_interface(cx);
                                                    }),
                                                )
                                                .debug_selector(|| {
                                                    "preference-compact-interface".to_string()
                                                }),
                                            ))
                                            .when(app.compact_interface, |section| {
                                                section.child(app.locate_preference(Msg::PrefPanelCompactTranslucency,
                                                    preference_boolean_row(
                                                        app.tr(Msg::PrefPanelCompactTranslucency),
                                                        app.compact_translucency,
                                                        app.language,
                                                        palette,
                                                        cx.listener(
                                                            |app, _: &MouseUpEvent, _, cx| {
                                                                app.toggle_compact_translucency(cx);
                                                            },
                                                        ),
                                                    )
                                                    .debug_selector(|| {
                                                        "preference-compact-translucency"
                                                            .to_string()
                                                    }),
                                                ))
                                            })
                                            .child(app.locate_preference(Msg::PrefPanelFocusMode, preference_boolean_row(
                                                app.tr(Msg::PrefPanelFocusMode),
                                                app.focus_mode,
                                                app.language,
                                                palette,
                                                cx.listener(|app, _: &MouseUpEvent, window, cx| {
                                                    app.toggle_focus_mode(
                                                        &ToggleFocusMode,
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelTypewriterMode, preference_boolean_row(
                                                app.tr(Msg::PrefPanelTypewriterMode),
                                                app.typewriter_mode,
                                                app.language,
                                                palette,
                                                cx.listener(|app, _: &MouseUpEvent, window, cx| {
                                                    app.toggle_typewriter_mode(
                                                        &ToggleTypewriterMode,
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelPreviewAdaptiveWidth, preference_boolean_row(
                                                app.tr(Msg::PrefPanelPreviewAdaptiveWidth),
                                                app.preview_adaptive_width,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_preview_adaptive_width(cx);
                                                    },
                                                ),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelHeadingMenu, preference_heading_menu_row(app, palette, cx)))
                                            .child(app.locate_preference(Msg::PrefPanelPunctuationAdjacentBold,
                                                preference_boolean_row(
                                                    app.tr(Msg::PrefPanelPunctuationAdjacentBold),
                                                    app.punctuation_adjacent_bold,
                                                    app.language,
                                                    palette,
                                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                        app.toggle_punctuation_adjacent_bold(cx);
                                                    }),
                                                )
                                                .debug_selector(|| {
                                                    "preference-punctuation-adjacent-bold"
                                                        .to_string()
                                                }),
                                            ))
                                            .child(app.locate_preference(Msg::PrefPanelSyncScroll, preference_boolean_row(
                                                app.tr(Msg::PrefPanelSyncScroll),
                                                app.sync_scroll,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_sync_scroll(cx);
                                                    },
                                                ),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelShowHiddenFiles, preference_boolean_row(
                                                app.tr(Msg::PrefPanelShowHiddenFiles),
                                                app.show_hidden_files,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_show_hidden_files(cx);
                                                    },
                                                ),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelShowCodeFiles,
                                                preference_boolean_row(
                                                    app.tr(Msg::PrefPanelShowCodeFiles),
                                                    app.show_code_files,
                                                    app.language,
                                                    palette,
                                                    cx.listener(
                                                        |app, _: &MouseUpEvent, _window, cx| {
                                                            app.toggle_show_code_files(cx);
                                                        },
                                                    ),
                                                )
                                                .debug_selector(|| {
                                                    "preference-show-code-files".to_string()
                                                }),
                                            ))
                                            .child(app.locate_preference(Msg::PrefPanelShowSyntaxMarkers, preference_boolean_row(
                                                app.tr(Msg::PrefPanelShowSyntaxMarkers),
                                                !app.stable_visual_inline,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_stable_visual_inline(cx);
                                                    },
                                                ),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelSelectionToolbar,
                                                preference_boolean_row(
                                                    app.tr(Msg::PrefPanelSelectionToolbar),
                                                    app.selection_toolbar_enabled,
                                                    app.language,
                                                    palette,
                                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                        app.toggle_selection_toolbar(cx);
                                                    }),
                                                )
                                                .debug_selector(|| {
                                                    "preference-selection-toolbar".to_string()
                                                }),
                                            ))
                                            .child(preference_boolean_row(
                                                block_grip_t(app.language, BlockGripMsg::ShowMenu),
                                                app.block_handle_menu,
                                                app.language,
                                                palette,
                                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                    app.toggle_block_handle_menu(cx);
                                                }),
                                            ))
                                            .child(app.locate_preference(Msg::PrefPanelSlashCommands,
                                                preference_boolean_row(
                                                    app.tr(Msg::PrefPanelSlashCommands),
                                                    app.slash_commands_enabled,
                                                    app.language,
                                                    palette,
                                                    cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                        app.toggle_slash_commands(cx);
                                                    }),
                                                )
                                                .debug_selector(|| {
                                                    "preference-slash-commands".to_string()
                                                }),
                                            ))
                                            .child(app.locate_preference(Msg::PrefPanelSingleInstance, preference_boolean_row(
                                                app.tr(Msg::PrefPanelSingleInstance),
                                                app.single_instance,
                                                app.language,
                                                palette,
                                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                    app.toggle_single_instance(cx);
                                                }),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelOpenInCurrentTab, preference_boolean_row(
                                                app.tr(Msg::PrefPanelOpenInCurrentTab),
                                                app.open_in_current_tab,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_open_in_current_tab(cx);
                                                    },
                                                ),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelMarkdownAutoPair, preference_boolean_row(
                                                app.tr(Msg::PrefPanelMarkdownAutoPair),
                                                app.markdown_auto_pair,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_markdown_auto_pair(cx);
                                                    },
                                                ),
                                            )))
                                            .child(app.locate_preference(Msg::PrefPanelSidebar, preference_sidebar_row(app, palette, cx)))
                                            .child(app.locate_preference(Msg::PrefPanelOutlinePosition, preference_outline_position_row(
                                                app, palette, cx,
                                            ))),
                                    )
                                    // Auto-save (silent write-back + delay).
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(palette.muted)
                                                    .child(app.tr(Msg::PrefPanelAutoSaveSection)),
                                            )
                                            .child(preference_boolean_row(
                                                app.tr(Msg::PrefPanelSilentSave),
                                                app.auto_save_preferences.silent_save,
                                                app.language,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.toggle_silent_save(cx);
                                                    },
                                                ),
                                            ))
                                            .child(preference_numeric_row(
                                                app.tr(Msg::PrefPanelAutoSaveDelay),
                                                app.auto_save_preferences.delay_secs as u16,
                                                MIN_AUTO_SAVE_DELAY_SECS as u16,
                                                MAX_AUTO_SAVE_DELAY_SECS as u16,
                                                "s",
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        if let Some(value) = preference_step_value(
                                                            app.auto_save_preferences.delay_secs
                                                                as u16,
                                                            MIN_AUTO_SAVE_DELAY_SECS as u16,
                                                            MAX_AUTO_SAVE_DELAY_SECS as u16,
                                                            -1,
                                                        ) {
                                                            app.set_auto_save_delay_secs(
                                                                value as i64,
                                                                cx,
                                                            );
                                                        }
                                                    },
                                                ),
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        if let Some(value) = preference_step_value(
                                                            app.auto_save_preferences.delay_secs
                                                                as u16,
                                                            MIN_AUTO_SAVE_DELAY_SECS as u16,
                                                            MAX_AUTO_SAVE_DELAY_SECS as u16,
                                                            1,
                                                        ) {
                                                            app.set_auto_save_delay_secs(
                                                                value as i64,
                                                                cx,
                                                            );
                                                        }
                                                    },
                                                ),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(palette.muted)
                                                    .child(app.tr(Msg::PrefPanelUpdatesSection)),
                                            )
                                            .child(preference_boolean_row(
                                                app.tr(Msg::PrefPanelAutomaticUpdateDownloads),
                                                app.automatically_download_updates,
                                                app.language,
                                                palette,
                                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                                    app.toggle_automatic_update_downloads(cx);
                                                }),
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(palette.muted)
                                                    .child(app.tr(
                                                        if app.supports_signed_updates() {
                                                            Msg::PrefPanelUpdateCheckHint
                                                        } else {
                                                            Msg::PrefPanelManualUpdateHint
                                                        },
                                                    )),
                                            ),
                                    )
                                    .child(git_panel::preferences_view(app, cx)),
                            )
                            .child(pane_scrollbar_view(
                                PaneScrollTarget::PreferencesGeneral,
                                &app.preferences_general_scroll,
                                palette,
                                cx,
                            )),
                    )
                })
                .when(active_tab == PreferencesTab::Appearance, |panel| {
                    panel.child(preferences_appearance_body(app, palette, cx))
                })
                .when(active_tab == PreferencesTab::Images, |panel| {
                    panel.child(preferences_images_body(app, palette, cx))
                })
                .when(active_tab == PreferencesTab::Shortcuts, |panel| {
                    panel.child(preferences_shortcuts_body(app, palette, cx))
                })
                .when(active_tab == PreferencesTab::Export, |panel| {
                    panel.child(preferences_export_body(app, palette, cx))
                })
                .when(active_tab == PreferencesTab::Editor, |panel| {
                    panel.child(code_format_prefs::preferences_editor_body(app, palette, cx))
                })
                .when(active_tab == PreferencesTab::Ai, |panel| {
                    panel.child(ai_panel::settings_view(app, cx))
                })),
        )
}

fn preferences_interface_zoom(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.muted)
                .child(app.tr(Msg::PrefPanelInterfaceZoom)),
        )
        .child(div().flex().flex_wrap().gap_2().children(
            markion::INTERFACE_ZOOM_OPTIONS.into_iter().map(|zoom| {
                preference_option_button(
                    format!("{zoom}%"),
                    app.interface_zoom == zoom,
                    palette,
                    cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                        app.set_interface_zoom(zoom, window, cx);
                    }),
                )
                .debug_selector(move || format!("interface-zoom-{zoom}"))
            }),
        ))
}

fn preferences_startup_section(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let choices = [
        (
            StartupBehavior::RestoreSession,
            Msg::PrefPanelStartupRestore,
        ),
        (StartupBehavior::Blank, Msg::PrefPanelStartupBlank),
        (StartupBehavior::OpenFile(None), Msg::PrefPanelStartupFile),
        (
            StartupBehavior::OpenFolder(None),
            Msg::PrefPanelStartupFolder,
        ),
    ];
    let path = match &app.startup {
        StartupBehavior::OpenFile(path) | StartupBehavior::OpenFolder(path) => path.as_deref(),
        _ => None,
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.muted)
                .child(app.tr(Msg::PrefPanelStartupSection)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(choices.into_iter().map(|(choice, label)| {
                    let active =
                        std::mem::discriminant(&app.startup) == std::mem::discriminant(&choice);
                    preference_language_button(
                        app.tr(label),
                        active,
                        palette,
                        cx.listener(move |app, _: &MouseUpEvent, _, cx| match choice {
                            StartupBehavior::OpenFile(_) => app.choose_startup_path(true, cx),
                            StartupBehavior::OpenFolder(_) => app.choose_startup_path(false, cx),
                            _ => app.set_startup_behavior(choice.clone(), cx),
                        }),
                    )
                })),
        )
        .when_some(path, |section, path| {
            section.child(
                div()
                    .text_size(px(12.))
                    .child(path.to_string_lossy().into_owned()),
            )
        })
        .child(
            div()
                .text_size(px(12.))
                .text_color(palette.muted)
                .child(app.tr(Msg::PrefPanelStartupHint)),
        )
}

fn preferences_tab_strip(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    div()
        .id("preferences-tab-strip")
        .track_scroll(&app.preference_search.tabs)
        .px_4()
        .pb_3()
        .flex_none()
        .flex()
        .flex_nowrap()
        .overflow_x_scroll()
        .items_center()
        .gap_1()
        .child(preferences_tab_button(
            app.tr(Msg::PrefPanelTabGeneral),
            app.preferences_tab == PreferencesTab::General,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::General, cx);
            }),
        ))
        .child(preferences_tab_button(
            app.tr(Msg::PrefPanelTabAppearance),
            app.preferences_tab == PreferencesTab::Appearance,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::Appearance, cx);
            }),
        ))
        .child(preferences_tab_button(
            image_t(app.language, ImageMsg::Tab),
            app.preferences_tab == PreferencesTab::Images,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::Images, cx);
            }),
        ))
        .child(preferences_tab_button(
            app.tr(Msg::PrefPanelTabShortcuts),
            app.preferences_tab == PreferencesTab::Shortcuts,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::Shortcuts, cx);
            }),
        ))
        .child(preferences_tab_button(
            app.tr(Msg::PrefPanelTabExport),
            app.preferences_tab == PreferencesTab::Export,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::Export, cx);
            }),
        ))
        .child(preferences_tab_button(
            markion::code_format_t(app.language, markion::CodeFormatMsg::PrefTabEditor),
            app.preferences_tab == PreferencesTab::Editor,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::Editor, cx);
            }),
        ))
        .child(preferences_tab_button(
            markion::ai_i18n::ai_t(app.language, markion::ai_i18n::AiMsg::Tab),
            app.preferences_tab == PreferencesTab::Ai,
            palette,
            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                app.select_preferences_tab(PreferencesTab::Ai, cx);
            }),
        ))
}

fn preferences_images_body(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let language = app.language;
    let policy_row = |label: &'static str, buttons: Vec<Div>| {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(palette.muted)
                    .child(label),
            )
            .child(div().flex().items_center().gap_1().children(buttons))
    };
    let local = app.image_preferences.local_policy;
    let clipboard = app.image_preferences.clipboard_policy;
    let remote = app.image_preferences.remote_policy;
    let uploader = app.image_preferences.uploader;
    let document_path = app
        .active_tab()
        .document
        .path()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("untitled.md"));
    let resolved =
        markion::resolve_resource_directory(&document_path, &app.image_preferences.directory)
            .map(|directory| directory.relative_url_prefix)
            .unwrap_or_else(|error| format!("⚠ {error}"));

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id("preferences-images-body")
                .debug_selector(|| "preferences-images-body".to_string())
                .size_full()
                .px_4()
                .overflow_y_scroll()
                .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                .track_scroll(&app.preferences_images_scroll)
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(preference_section_header(image_t(
                            language,
                            ImageMsg::Policies,
                        )))
                        .child(policy_row(
                            image_t(language, ImageMsg::LocalFiles),
                            vec![
                                preference_option_button(
                                    image_t(language, ImageMsg::Keep).into(),
                                    local == markion::LocalImagePolicy::Keep,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_local_image_policy(
                                            markion::LocalImagePolicy::Keep,
                                            cx,
                                        )
                                    }),
                                ),
                                preference_option_button(
                                    image_t(language, ImageMsg::Copy).into(),
                                    local == markion::LocalImagePolicy::Copy,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_local_image_policy(
                                            markion::LocalImagePolicy::Copy,
                                            cx,
                                        )
                                    }),
                                ),
                                preference_option_button(
                                    image_t(language, ImageMsg::Upload).into(),
                                    local == markion::LocalImagePolicy::Upload,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_local_image_policy(
                                            markion::LocalImagePolicy::Upload,
                                            cx,
                                        )
                                    }),
                                ),
                            ],
                        ))
                        .child(policy_row(
                            image_t(language, ImageMsg::Clipboard),
                            vec![
                                preference_option_button(
                                    image_t(language, ImageMsg::Save).into(),
                                    clipboard == markion::ClipboardImagePolicy::Save,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_clipboard_image_policy(
                                            markion::ClipboardImagePolicy::Save,
                                            cx,
                                        )
                                    }),
                                ),
                                preference_option_button(
                                    image_t(language, ImageMsg::Upload).into(),
                                    clipboard == markion::ClipboardImagePolicy::Upload,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_clipboard_image_policy(
                                            markion::ClipboardImagePolicy::Upload,
                                            cx,
                                        )
                                    }),
                                ),
                            ],
                        ))
                        .child(policy_row(
                            image_t(language, ImageMsg::RemoteFiles),
                            vec![
                                preference_option_button(
                                    image_t(language, ImageMsg::Keep).into(),
                                    remote == markion::RemoteImagePolicy::Keep,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_remote_image_policy(
                                            markion::RemoteImagePolicy::Keep,
                                            cx,
                                        )
                                    }),
                                ),
                                preference_option_button(
                                    image_t(language, ImageMsg::Download).into(),
                                    remote == markion::RemoteImagePolicy::Download,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_remote_image_policy(
                                            markion::RemoteImagePolicy::Download,
                                            cx,
                                        )
                                    }),
                                ),
                                preference_option_button(
                                    image_t(language, ImageMsg::Upload).into(),
                                    remote == markion::RemoteImagePolicy::Upload,
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.set_remote_image_policy(
                                            markion::RemoteImagePolicy::Upload,
                                            cx,
                                        )
                                    }),
                                ),
                            ],
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(preference_section_header(image_t(
                            language,
                            ImageMsg::Resources,
                        )))
                        .child(policy_row(
                            image_t(language, ImageMsg::Directory),
                            ["{document}.assets", "assets", "assets/{document}"]
                                .into_iter()
                                .map(|template| {
                                    preference_option_button(
                                        template.into(),
                                        app.image_preferences.directory == template,
                                        palette,
                                        cx.listener(move |app, _, _, cx| {
                                            app.set_image_resource_directory(template, cx)
                                        }),
                                    )
                                })
                                .collect(),
                        ))
                        .child(image_editable_value_row(
                            image_t(language, ImageMsg::Directory),
                            app.image_preferences.directory.clone(),
                            palette,
                            cx.listener(|app, _, _, cx| {
                                app.open_image_preference_editor(LinkEditorKind::ImageDirectory, cx)
                            }),
                        ))
                        .child(image_value_row(
                            image_t(language, ImageMsg::ResolvedDirectory),
                            resolved,
                            palette,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(preference_section_header(image_t(
                            language,
                            ImageMsg::Provider,
                        )))
                        .child(
                            div().flex().flex_wrap().gap_1().children(
                                [
                                    (ImageMsg::Disabled, markion::ImageUploaderKind::None),
                                    (ImageMsg::PicGoHttp, markion::ImageUploaderKind::PicGoHttp),
                                    (ImageMsg::PicGoCore, markion::ImageUploaderKind::PicGoCore),
                                    (ImageMsg::CustomCommand, markion::ImageUploaderKind::Command),
                                ]
                                .into_iter()
                                .map(|(label, value)| {
                                    preference_option_button(
                                        image_t(language, label).into(),
                                        uploader == value,
                                        palette,
                                        cx.listener(move |app, _, _, cx| {
                                            app.set_image_uploader(value, cx)
                                        }),
                                    )
                                }),
                            ),
                        )
                        .when(
                            uploader == markion::ImageUploaderKind::PicGoHttp,
                            |section| {
                                section.child(image_editable_value_row(
                                    image_t(language, ImageMsg::Endpoint),
                                    app.image_preferences.picgo_http.endpoint.clone(),
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.open_image_preference_editor(
                                            LinkEditorKind::PicGoEndpoint,
                                            cx,
                                        )
                                    }),
                                ))
                            },
                        )
                        .when(
                            uploader == markion::ImageUploaderKind::PicGoCore,
                            |section| {
                                section
                                    .child(preference_path_row(
                                        image_t(language, ImageMsg::Program),
                                        app.image_preferences
                                            .picgo_core
                                            .executable
                                            .clone()
                                            .unwrap_or_else(|| "picgo".into()),
                                        app.image_preferences.picgo_core.executable.is_some(),
                                        palette,
                                        language,
                                        cx.listener(|app, _, window, cx| {
                                            app.choose_image_provider_program(true, window, cx)
                                        }),
                                        cx.listener(|app, _, _, cx| {
                                            app.image_preferences.picgo_core.executable = None;
                                            app.persist_preferences();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(preference_path_row(
                                        image_t(language, ImageMsg::ConfigFile),
                                        app.image_preferences
                                            .picgo_core
                                            .config_path
                                            .clone()
                                            .unwrap_or_default(),
                                        app.image_preferences.picgo_core.config_path.is_some(),
                                        palette,
                                        language,
                                        cx.listener(|app, _, window, cx| {
                                            app.choose_picgo_config(window, cx)
                                        }),
                                        cx.listener(|app, _, _, cx| {
                                            app.image_preferences.picgo_core.config_path = None;
                                            app.persist_preferences();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(image_editable_value_row(
                                        image_t(language, ImageMsg::Arguments),
                                        app.image_preferences.picgo_core.launcher_args.join(" "),
                                        palette,
                                        cx.listener(|app, _, _, cx| {
                                            app.open_image_preference_editor(
                                                LinkEditorKind::PicGoCoreArguments,
                                                cx,
                                            )
                                        }),
                                    ))
                            },
                        )
                        .when(uploader == markion::ImageUploaderKind::Command, |section| {
                            section
                                .child(preference_path_row(
                                    image_t(language, ImageMsg::Program),
                                    app.image_preferences
                                        .command
                                        .executable
                                        .clone()
                                        .unwrap_or_default(),
                                    app.image_preferences.command.executable.is_some(),
                                    palette,
                                    language,
                                    cx.listener(|app, _, window, cx| {
                                        app.choose_image_provider_program(false, window, cx)
                                    }),
                                    cx.listener(|app, _, _, cx| {
                                        app.image_preferences.command.executable = None;
                                        app.persist_preferences();
                                        cx.notify();
                                    }),
                                ))
                                .child(image_editable_value_row(
                                    image_t(language, ImageMsg::Arguments),
                                    app.image_preferences.command.args.join(" "),
                                    palette,
                                    cx.listener(|app, _, _, cx| {
                                        app.open_image_preference_editor(
                                            LinkEditorKind::ImageCommandArguments,
                                            cx,
                                        )
                                    }),
                                ))
                        })
                        .child(preference_numeric_row(
                            image_t(language, ImageMsg::Timeout),
                            app.image_preferences.timeout_secs as u16,
                            markion::MIN_IMAGE_TRANSFER_TIMEOUT_SECS as u16,
                            markion::MAX_IMAGE_TRANSFER_TIMEOUT_SECS as u16,
                            "s",
                            palette,
                            cx.listener(|app, _, _, cx| app.step_image_timeout(-5, cx)),
                            cx.listener(|app, _, _, cx| app.step_image_timeout(5, cx)),
                        ))
                        .child(preference_option_button(
                            image_t(language, ImageMsg::TestUpload).into(),
                            false,
                            palette,
                            cx.listener(|app, _, window, cx| app.test_image_upload(window, cx)),
                        )),
                )
                .child(image_operation_status_section(app, palette, cx)),
        )
        .child(pane_scrollbar_view(
            PaneScrollTarget::PreferencesImages,
            &app.preferences_images_scroll,
            palette,
            cx,
        ))
}

fn image_operation_status_section(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let operation_rows = app
        .image_operations
        .operations()
        .rev()
        .take(8)
        .map(|operation| {
            let progress = operation.progress();
            image_value_row(
                image_recovery_t(app.language, ImageRecoveryMsg::Operations),
                format!(
                    "#{} · ✓{}  …{}  !{}  ?{}",
                    operation.id.0,
                    progress.succeeded,
                    progress.queued + progress.running,
                    progress.failed,
                    progress.unapplied + progress.uncertain,
                ),
                palette,
            )
        })
        .collect::<Vec<_>>();
    let recovery_rows = app
        .image_recovery_entries
        .iter()
        .map(|entry| {
            let manifest = entry.manifest_path.clone();
            let copy_manifest = manifest.clone();
            let reveal_manifest = manifest.clone();
            let name = manifest
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("image-operation")
                .to_owned();
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(div().text_size(px(12.)).truncate().child(name))
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .child(preference_option_button(
                            image_recovery_t(app.language, ImageRecoveryMsg::CopyUrl).into(),
                            false,
                            palette,
                            cx.listener(move |app, _, _, cx| {
                                app.copy_image_recovery_url(&copy_manifest, cx)
                            }),
                        ))
                        .child(preference_option_button(
                            image_recovery_t(app.language, ImageRecoveryMsg::RevealFile).into(),
                            false,
                            palette,
                            cx.listener(move |app, _, _, cx| {
                                app.reveal_image_recovery_file(&reveal_manifest, cx)
                            }),
                        ))
                        .child(preference_option_button(
                            image_recovery_t(app.language, ImageRecoveryMsg::Discard).into(),
                            false,
                            palette,
                            cx.listener(move |app, _, _, cx| {
                                app.discard_image_recovery(manifest.clone(), cx)
                            }),
                        )),
                )
        })
        .collect::<Vec<_>>();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(preference_section_header(image_recovery_t(
            app.language,
            ImageRecoveryMsg::Operations,
        )))
        .children(operation_rows)
        .when(!app.image_cancellations.is_empty(), |section| {
            section.child(preference_option_button(
                image_recovery_t(app.language, ImageRecoveryMsg::Cancel).into(),
                false,
                palette,
                cx.listener(|app, _, window, cx| {
                    app.cancel_image_operations(&CancelImageOperations, window, cx)
                }),
            ))
        })
        .when(!recovery_rows.is_empty(), |section| {
            section
                .child(preference_section_header(image_recovery_t(
                    app.language,
                    ImageRecoveryMsg::Recovery,
                )))
                .children(recovery_rows)
        })
}

fn image_value_row(label: &'static str, value: String, palette: ThemePalette) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .text_size(px(12.))
        .child(div().text_color(palette.muted).child(label))
        .child(
            div()
                .max_w(px(360.))
                .px_2()
                .py_1()
                .rounded_sm()
                .border_1()
                .border_color(palette.border)
                .bg(palette.surface_bg)
                .truncate()
                .child(value),
        )
}

fn image_editable_value_row(
    label: &'static str,
    value: String,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    image_value_row(label, value, palette)
        .cursor_pointer()
        .hover(move |style| style.border_color(palette.active_bg))
        .on_mouse_up(MouseButton::Left, listener)
}

#[track_caller]
fn setting_button(
    label: SharedString,
    selected: bool,
    enabled: bool,
    p: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let colors = p.controls();
    let action = Rc::new(listener);
    let activate = Rc::new({
        let action = action.clone();
        move |w: &mut Window, cx: &mut App| {
            action(
                &MouseUpEvent {
                    position: w.mouse_position(),
                    button: MouseButton::Left,
                    modifiers: Default::default(),
                    click_count: 1,
                },
                w,
                cx,
            );
        }
    });
    let access = activate.clone();
    let site = std::panic::Location::caller();
    let id = SharedString::from(format!("{}:{}:{label}", site.file(), site.line()));
    crate::ui::control::button(
        id,
        colors,
        label.clone(),
        markion_ui::State {
            selected,
            disabled: !enabled,
            ..Default::default()
        },
    )
    .border_1()
    .border_color(if selected { colors.focus } else { colors.edge })
    .when(!selected, |v| v.bg(p.surface_bg))
    .child(label)
    .when(enabled, |v| {
        v.focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_color(colors.focus))
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .on_mouse_up(MouseButton::Left, move |e, w, cx| action(e, w, cx))
            .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| access(w, cx))
            .on_key_down(move |e, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    activate(w, cx);
                    cx.stop_propagation()
                }
            })
    })
}

fn preferences_tab_button(
    label: &'static str,
    active: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex_none()
        .whitespace_nowrap()
        .child(setting_button(label.into(), active, true, palette, listener).px_3())
}

fn system_theme_slot_button(
    slot: SystemAppearanceSlot,
    label: &'static str,
    theme: &ThemeDefinition,
    selected: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let slot_id = match slot {
        SystemAppearanceSlot::Light => "preferences-system-theme-slot-light",
        SystemAppearanceSlot::Dark => "preferences-system-theme-slot-dark",
    };
    let colors = theme.colors;
    let background = if selected {
        palette.active_bg
    } else {
        palette.surface_bg
    };
    let border = if selected {
        palette.active_text
    } else {
        palette.border
    };
    let label_color = if selected {
        palette.active_text
    } else {
        palette.muted
    };
    let value_color = if selected {
        palette.active_text
    } else {
        palette.text
    };

    div()
        .id(slot_id)
        .debug_selector(move || slot_id.to_string())
        .flex_1()
        .min_w_0()
        .px_2()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(border)
        .bg(background)
        .cursor_pointer()
        .hover(move |style| style.border_color(palette.active_text))
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .on_mouse_up(MouseButton::Left, listener)
        .child(
            div()
                .w(px(32.))
                .h(px(22.))
                .flex_shrink_0()
                .rounded_sm()
                .border_1()
                .border_color(palette.border)
                .overflow_hidden()
                .flex()
                .flex_row()
                .child(div().flex_1().h_full().bg(rgb(colors.app_bg)))
                .child(div().flex_1().h_full().bg(rgb(colors.surface_bg)))
                .child(div().flex_1().h_full().bg(rgb(colors.active_bg)))
                .child(div().w(px(5.)).h_full().bg(rgb(colors.active_text))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(label_color)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(value_color)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(theme.name.clone()),
                ),
        )
}

/// Preferences panel Appearance tab body: theme swatch grid plus document
/// typography. In manual mode, selecting a theme card applies immediately and
/// persists; in follow-system mode, Light/Dark slot buttons pick which
/// appearance slot the filtered swatch grid configures.
fn preferences_appearance_body(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let app_entity = cx.entity();
    let follow_system = app.follow_system_appearance;
    let active_slot = app.system_theme_slot;
    let light_slot_theme = app.resolve_system_theme_definition(SystemAppearanceSlot::Light);
    let dark_slot_theme = app.resolve_system_theme_definition(SystemAppearanceSlot::Dark);
    let themes: Vec<ThemeDefinition> = app
        .available_themes()
        .into_iter()
        .filter(|theme| !follow_system || theme.is_dark == active_slot.is_dark())
        .collect();
    let active_name = if follow_system {
        match active_slot {
            SystemAppearanceSlot::Light => light_slot_theme.name.clone(),
            SystemAppearanceSlot::Dark => dark_slot_theme.name.clone(),
        }
    } else {
        app.selected_theme_name.clone()
    };

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id("preferences-appearance-body")
                .size_full()
                .px_4()
                .py_3()
                .overflow_y_scroll()
                .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                .track_scroll(&app.preferences_appearance_scroll)
                .flex()
                .flex_col()
                .gap_4()
                .child(writing::style_preview(app, palette, cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.muted)
                                .child(app.tr(Msg::PrefPanelThemeSection)),
                        )
                        .child(
                            preference_boolean_row(
                                app.tr(Msg::PrefPanelFollowSystemAppearance),
                                app.follow_system_appearance,
                                app.language,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, window, cx| {
                                    app.toggle_follow_system_appearance(window.appearance(), cx);
                                }),
                            )
                            .id("preferences-follow-system-appearance")
                            .debug_selector(|| "preferences-follow-system-appearance".to_string()),
                        )
                        .when(follow_system, |section| {
                            section.child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .child(system_theme_slot_button(
                                        SystemAppearanceSlot::Light,
                                        app.tr(Msg::PrefPanelSystemLightTheme),
                                        &light_slot_theme,
                                        active_slot == SystemAppearanceSlot::Light,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.select_system_theme_slot(
                                                SystemAppearanceSlot::Light,
                                                cx,
                                            );
                                        }),
                                    ))
                                    .child(system_theme_slot_button(
                                        SystemAppearanceSlot::Dark,
                                        app.tr(Msg::PrefPanelSystemDarkTheme),
                                        &dark_slot_theme,
                                        active_slot == SystemAppearanceSlot::Dark,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.select_system_theme_slot(
                                                SystemAppearanceSlot::Dark,
                                                cx,
                                            );
                                        }),
                                    )),
                            )
                        })
                        .child(div().flex().flex_wrap().gap_2().children(themes.iter().map(
                            |theme| {
                                let theme_name = theme.name.clone();
                                let is_active = theme.name.eq_ignore_ascii_case(&active_name);
                                let colors = theme.colors;
                                let app_entity = app_entity.clone();
                                let border = if is_active {
                                    palette.active_text
                                } else {
                                    palette.border
                                };
                                div()
                                    .debug_selector(|| format!("preferences-theme-{theme_name}"))
                                    .w(px(120.))
                                    .p_2()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(border)
                                    .bg(rgb(colors.panel_bg))
                                    .cursor_pointer()
                                    .hover(move |style| style.border_color(palette.active_text))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                        app_entity.update(cx, |app, cx| {
                                            if follow_system {
                                                app.set_system_theme(
                                                    active_slot,
                                                    &theme_name,
                                                    window.appearance(),
                                                    cx,
                                                );
                                            } else {
                                                app.apply_theme_by_name(&theme_name, cx);
                                            }
                                        });
                                    })
                                    .child(
                                        div()
                                            .h(px(28.))
                                            .rounded_sm()
                                            .flex()
                                            .child(div().flex_1().bg(rgb(colors.app_bg)))
                                            .child(div().flex_1().bg(rgb(colors.surface_bg)))
                                            .child(div().flex_1().bg(rgb(colors.active_bg)))
                                            .child(div().w(px(6.)).bg(rgb(colors.active_text))),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_1()
                                            .text_size(px(11.))
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .text_color(rgb(colors.text))
                                                    .child(theme.name.clone()),
                                            )
                                            .when(is_active, |row| {
                                                row.child(
                                                    div()
                                                        .debug_selector(|| {
                                                            "preferences-active-theme-marker"
                                                                .to_string()
                                                        })
                                                        .text_color(rgb(colors.active_text))
                                                        .child("✓"),
                                                )
                                            }),
                                    )
                            },
                        ))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.muted)
                                .child(app.tr(Msg::PrefPanelTypographySection)),
                        )
                        .child(app.locate_preference(
                            Msg::PrefPanelEditorFontSize,
                            preference_numeric_row(
                                app.tr(Msg::PrefPanelEditorFontSize),
                                app.editor_font_size,
                                MIN_EDITOR_FONT_SIZE,
                                MAX_EDITOR_FONT_SIZE,
                                "px",
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.editor_font_size,
                                        MIN_EDITOR_FONT_SIZE,
                                        MAX_EDITOR_FONT_SIZE,
                                        -1,
                                    ) {
                                        app.set_editor_font_size(value as i64, cx);
                                    }
                                }),
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.editor_font_size,
                                        MIN_EDITOR_FONT_SIZE,
                                        MAX_EDITOR_FONT_SIZE,
                                        1,
                                    ) {
                                        app.set_editor_font_size(value as i64, cx);
                                    }
                                }),
                            ),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefPanelRenderedFontSize,
                            preference_numeric_row(
                                app.tr(Msg::PrefPanelRenderedFontSize),
                                app.rendered_font_size,
                                MIN_RENDERED_FONT_SIZE,
                                MAX_RENDERED_FONT_SIZE,
                                "px",
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.rendered_font_size,
                                        MIN_RENDERED_FONT_SIZE,
                                        MAX_RENDERED_FONT_SIZE,
                                        -1,
                                    ) {
                                        app.set_rendered_font_size(value as i64, cx);
                                    }
                                }),
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.rendered_font_size,
                                        MIN_RENDERED_FONT_SIZE,
                                        MAX_RENDERED_FONT_SIZE,
                                        1,
                                    ) {
                                        app.set_rendered_font_size(value as i64, cx);
                                    }
                                }),
                            ),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefPanelParagraphSpacing,
                            preference_numeric_row(
                                app.tr(Msg::PrefPanelParagraphSpacing),
                                app.paragraph_spacing,
                                MIN_PARAGRAPH_SPACING,
                                MAX_PARAGRAPH_SPACING,
                                "px",
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.paragraph_spacing,
                                        MIN_PARAGRAPH_SPACING,
                                        MAX_PARAGRAPH_SPACING,
                                        -1,
                                    ) {
                                        app.set_paragraph_spacing(value as i64, cx);
                                    }
                                }),
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.paragraph_spacing,
                                        MIN_PARAGRAPH_SPACING,
                                        MAX_PARAGRAPH_SPACING,
                                        1,
                                    ) {
                                        app.set_paragraph_spacing(value as i64, cx);
                                    }
                                }),
                            ),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefPanelLineSpacing,
                            preference_numeric_row(
                                app.tr(Msg::PrefPanelLineSpacing),
                                app.line_spacing,
                                MIN_LINE_SPACING,
                                MAX_LINE_SPACING,
                                "%",
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.line_spacing,
                                        MIN_LINE_SPACING,
                                        MAX_LINE_SPACING,
                                        -5,
                                    ) {
                                        app.set_line_spacing(value as i64, cx);
                                    }
                                }),
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    if let Some(value) = preference_step_value(
                                        app.line_spacing,
                                        MIN_LINE_SPACING,
                                        MAX_LINE_SPACING,
                                        5,
                                    ) {
                                        app.set_line_spacing(value as i64, cx);
                                    }
                                }),
                            ),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefCompactSpacing,
                            div().flex().justify_end().child(preference_option_button(
                                app.tr(Msg::PrefCompactSpacing).to_string(),
                                app.paragraph_spacing == 8 && app.line_spacing == 100,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                    app.use_compact_spacing(cx)
                                }),
                            )),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefVisualSourceLines,
                            preference_boolean_row(
                                app.tr(Msg::PrefVisualSourceLines),
                                app.visual_source_lines,
                                app.language,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                    app.visual_source_lines = !app.visual_source_lines;
                                    app.refresh_typography_measurements(false, true);
                                    app.persist_preferences();
                                    cx.notify();
                                }),
                            ),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefReadOutlineFollow,
                            preference_boolean_row(
                                app.tr(Msg::PrefReadOutlineFollow),
                                app.read_outline_follows_scroll,
                                app.language,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                                    app.read_outline_follows_scroll =
                                        !app.read_outline_follows_scroll;
                                    app.persist_preferences();
                                    cx.notify();
                                }),
                            ),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefPanelEditorFontFamily,
                            preference_font_row(app, FontSlot::Editor, cx),
                        ))
                        .child(app.locate_preference(
                            Msg::PrefPanelRenderedFontFamily,
                            preference_font_row(app, FontSlot::Rendered, cx),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.muted)
                                .child(app.tr(Msg::PrefPanelCodeSection)),
                        )
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_size(px(12.))
                                .px_1()
                                .py_1()
                                .gap_3()
                                .child(
                                    div()
                                        .text_color(palette.muted)
                                        .child(app.tr(Msg::PrefPanelCodeTheme)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .flex_wrap()
                                        .child(preference_option_button(
                                            app.tr(Msg::PrefPanelFontFollowThemeAction).to_string(),
                                            app.code_theme == CodeTheme::Follow,
                                            palette,
                                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                                app.set_code_theme(CodeTheme::Follow, cx);
                                            }),
                                        ))
                                        .child(preference_option_button(
                                            app.tr(Msg::PrefPanelCodeThemeLight).to_string(),
                                            app.code_theme == CodeTheme::Light,
                                            palette,
                                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                                app.set_code_theme(CodeTheme::Light, cx);
                                            }),
                                        ))
                                        .child(preference_option_button(
                                            app.tr(Msg::PrefPanelCodeThemeDark).to_string(),
                                            app.code_theme == CodeTheme::Dark,
                                            palette,
                                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                                app.set_code_theme(CodeTheme::Dark, cx);
                                            }),
                                        )),
                                ),
                        )
                        .child(preference_boolean_row(
                            app.tr(Msg::PrefPanelCodeLineNumbers),
                            app.code_line_numbers,
                            app.language,
                            palette,
                            cx.listener(|app, _: &MouseUpEvent, window, cx| {
                                app.toggle_code_line_numbers(&ToggleCodeLineNumbers, window, cx);
                            }),
                        ))
                        .child(preference_boolean_row(
                            app.tr(Msg::PrefPanelCodeWrap),
                            app.code_long_line_wrap,
                            app.language,
                            palette,
                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                app.toggle_code_wrap(cx);
                            }),
                        ))
                        .child(
                            preference_boolean_row(
                                app.tr(Msg::PrefPanelVisualCodeFolding),
                                app.visual_code_folding,
                                app.language,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.toggle_visual_code_folding(cx);
                                }),
                            )
                            .id("preferences-visual-code-folding")
                            .debug_selector(|| "preferences-visual-code-folding".to_string()),
                        )
                        .child({
                            // Stepper shows the effective size (explicit, or
                            // derived from the reading size when unset).
                            let effective_code_font_size = app
                                .code_font_size
                                .unwrap_or_else(|| {
                                    app.typography_metrics().code_font_size.round() as u16
                                })
                                .clamp(MIN_CODE_FONT_SIZE, MAX_CODE_FONT_SIZE);
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_size(px(12.))
                                .px_1()
                                .py_1()
                                .gap_3()
                                .child(
                                    div()
                                        .text_color(palette.muted)
                                        .child(app.tr(Msg::PrefPanelCodeFontSize)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .child(preference_numeric_button(
                                            "−",
                                            effective_code_font_size > MIN_CODE_FONT_SIZE,
                                            palette,
                                            cx.listener(
                                                move |app, _: &MouseUpEvent, _window, cx| {
                                                    if let Some(value) = preference_step_value(
                                                        effective_code_font_size,
                                                        MIN_CODE_FONT_SIZE,
                                                        MAX_CODE_FONT_SIZE,
                                                        -1,
                                                    ) {
                                                        app.set_code_font_size(value as i64, cx);
                                                    }
                                                },
                                            ),
                                        ))
                                        .child(
                                            div()
                                                .min_w(px(54.))
                                                .h(px(26.))
                                                .px_2()
                                                .rounded_sm()
                                                .border_1()
                                                .border_color(palette.border)
                                                .bg(palette.surface_bg)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_color(palette.text)
                                                .child(format!("{effective_code_font_size} px")),
                                        )
                                        .child(preference_numeric_button(
                                            "+",
                                            effective_code_font_size < MAX_CODE_FONT_SIZE,
                                            palette,
                                            cx.listener(
                                                move |app, _: &MouseUpEvent, _window, cx| {
                                                    if let Some(value) = preference_step_value(
                                                        effective_code_font_size,
                                                        MIN_CODE_FONT_SIZE,
                                                        MAX_CODE_FONT_SIZE,
                                                        1,
                                                    ) {
                                                        app.set_code_font_size(value as i64, cx);
                                                    }
                                                },
                                            ),
                                        ))
                                        .when(app.code_font_size.is_some(), |row| {
                                            row.child(preference_option_button(
                                                app.tr(Msg::PrefPanelCodeFontFollowReading)
                                                    .to_string(),
                                                false,
                                                palette,
                                                cx.listener(
                                                    |app, _: &MouseUpEvent, _window, cx| {
                                                        app.clear_code_font_size(cx);
                                                    },
                                                ),
                                            ))
                                        }),
                                )
                        })
                        .child(preference_font_row(app, FontSlot::Code, cx)),
                ),
        )
        .child(pane_scrollbar_view(
            PaneScrollTarget::PreferencesAppearance,
            &app.preferences_appearance_scroll,
            palette,
            cx,
        ))
}

/// Preferences panel Export tab body: backend choice with the pandoc
/// availability line, pandoc-only engine options, and the DOCX/PDF option
/// sections. Every control applies immediately and persists.
fn preferences_export_body(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let backend = app.export_preferences.backend;
    let pandoc = backend == ExportBackendPreference::Pandoc;

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id("preferences-export-body")
                .size_full()
                .px_4()
                .py_3()
                .overflow_y_scroll()
                .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                .track_scroll(&app.preferences_export_scroll)
                .flex()
                .flex_col()
                .gap_4()
                // Export engine (backend) choice.
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(preference_section_header(
                            app.tr(Msg::PrefExportEngineSection),
                        ))
                        .child(div().flex().flex_wrap().gap_2().children([
                            preference_option_button(
                                app.tr(Msg::PrefExportBackendBuiltin).to_string(),
                                !pandoc,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.set_export_backend(ExportBackendPreference::BuiltIn, cx);
                                }),
                            ),
                            preference_option_button(
                                app.tr(Msg::PrefExportBackendPandoc).to_string(),
                                pandoc,
                                palette,
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.set_export_backend(ExportBackendPreference::Pandoc, cx);
                                }),
                            ),
                        ]))
                        .child(preference_pandoc_availability_line(app, palette)),
                )
                // Pandoc-only options.
                .when(pandoc, |body| {
                    body.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(preference_section_header(
                                app.tr(Msg::PrefExportPandocSection),
                            ))
                            .child(preference_path_row(
                                app.tr(Msg::PrefExportPandocPath),
                                app.export_preferences
                                    .pandoc_path
                                    .as_deref()
                                    .map(str::to_string)
                                    .unwrap_or_else(|| {
                                        app.tr(Msg::PrefExportPandocPathAuto).to_string()
                                    }),
                                app.export_preferences.pandoc_path.is_some(),
                                palette,
                                app.language,
                                cx.listener(|app, _: &MouseUpEvent, window, cx| {
                                    app.choose_pandoc_path(window, cx);
                                }),
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.reset_pandoc_path(cx);
                                }),
                            ))
                            .child(preference_path_row(
                                app.tr(Msg::PrefExportReferenceDoc),
                                app.export_preferences
                                    .reference_doc
                                    .as_deref()
                                    .map(str::to_string)
                                    .unwrap_or_else(|| {
                                        app.tr(Msg::PrefExportReferenceDocBundled).to_string()
                                    }),
                                app.export_preferences.reference_doc.is_some(),
                                palette,
                                app.language,
                                cx.listener(|app, _: &MouseUpEvent, window, cx| {
                                    app.choose_reference_doc(window, cx);
                                }),
                                cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                    app.reset_reference_doc(cx);
                                }),
                            ))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_size(px(12.))
                                    .px_1()
                                    .py_1()
                                    .gap_3()
                                    .child(
                                        div()
                                            .text_color(palette.muted)
                                            .child(app.tr(Msg::PrefExportPdfEngine)),
                                    )
                                    .child(div().flex().items_center().gap_1().children(
                                        ["xelatex", "tectonic", "pdfroff", "lualatex"].map(
                                            |engine| {
                                                let active =
                                                    app.export_preferences.pdf_engine == engine;
                                                preference_option_button(
                                                    engine.to_string(),
                                                    active,
                                                    palette,
                                                    cx.listener(
                                                        move |app, _: &MouseUpEvent, _window, cx| {
                                                            app.set_pandoc_pdf_engine(engine, cx);
                                                        },
                                                    ),
                                                )
                                            },
                                        ),
                                    )),
                            ),
                    )
                })
                // Word (DOCX) options.
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(preference_section_header(
                            app.tr(Msg::PrefExportDocxSection),
                        ))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_size(px(12.))
                                .px_1()
                                .py_1()
                                .gap_3()
                                .child(
                                    div()
                                        .text_color(palette.muted)
                                        .child(app.tr(Msg::PrefExportDocxPageSize)),
                                )
                                .child(div().flex().items_center().gap_1().children([
                                    preference_option_button(
                                        "A4".to_string(),
                                        app.export_preferences.docx.page_size == DocxPageSize::A4,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_docx_page_size(DocxPageSize::A4, cx);
                                        }),
                                    ),
                                    preference_option_button(
                                        "Letter".to_string(),
                                        app.export_preferences.docx.page_size
                                            == DocxPageSize::Letter,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_docx_page_size(DocxPageSize::Letter, cx);
                                        }),
                                    ),
                                    preference_option_button(
                                        "Legal".to_string(),
                                        app.export_preferences.docx.page_size
                                            == DocxPageSize::Legal,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_docx_page_size(DocxPageSize::Legal, cx);
                                        }),
                                    ),
                                ])),
                        )
                        .child(preference_boolean_row(
                            if pandoc {
                                app.tr(Msg::PrefExportDocxToc)
                            } else {
                                markion::i18n::WordLabel::Contents.text(app.language)
                            },
                            app.export_preferences.docx.toc,
                            app.language,
                            palette,
                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                app.toggle_docx_toc(cx);
                            }),
                        ))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_size(px(12.))
                                .px_1()
                                .py_1()
                                .gap_3()
                                .child(
                                    div()
                                        .text_color(palette.muted)
                                        .child(app.tr(Msg::PrefExportDocxImages)),
                                )
                                .child(div().flex().items_center().gap_1().children([
                                    preference_option_button(
                                        app.tr(Msg::PrefExportDocxImagesEmbed).to_string(),
                                        app.export_preferences.docx.image_policy
                                            == DocxImagePolicy::Embed,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_docx_image_policy(DocxImagePolicy::Embed, cx);
                                        }),
                                    ),
                                    preference_option_button(
                                        app.tr(Msg::PrefExportDocxImagesText).to_string(),
                                        app.export_preferences.docx.image_policy
                                            == DocxImagePolicy::TextFallback,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_docx_image_policy(
                                                DocxImagePolicy::TextFallback,
                                                cx,
                                            );
                                        }),
                                    ),
                                ])),
                        ),
                )
                .when(!pandoc, |body| {
                    body.child(word_prefs::panel(app, palette, cx))
                })
                // PDF options.
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(preference_section_header(app.tr(Msg::PrefExportPdfSection)))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_size(px(12.))
                                .px_1()
                                .py_1()
                                .gap_3()
                                .child(
                                    div()
                                        .text_color(palette.muted)
                                        .child(app.tr(Msg::PrefExportPdfPageSize)),
                                )
                                .child(div().flex().items_center().gap_1().children([
                                    preference_option_button(
                                        "A4".to_string(),
                                        app.export_preferences.pdf.page_size == PdfPageSize::A4,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_pdf_page_size(PdfPageSize::A4, cx);
                                        }),
                                    ),
                                    preference_option_button(
                                        "Letter".to_string(),
                                        app.export_preferences.pdf.page_size == PdfPageSize::Letter,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_pdf_page_size(PdfPageSize::Letter, cx);
                                        }),
                                    ),
                                    preference_option_button(
                                        "Legal".to_string(),
                                        app.export_preferences.pdf.page_size == PdfPageSize::Legal,
                                        palette,
                                        cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                            app.set_pdf_page_size(PdfPageSize::Legal, cx);
                                        }),
                                    ),
                                ])),
                        )
                        .child(preference_numeric_row(
                            app.tr(Msg::PrefExportPdfMargin),
                            app.export_preferences.pdf.margin_mm as u16,
                            10,
                            50,
                            "mm",
                            palette,
                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                app.step_pdf_margin(-1, cx);
                            }),
                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                app.step_pdf_margin(1, cx);
                            }),
                        ))
                        .child(preference_boolean_row(
                            app.tr(Msg::PrefExportPdfToc),
                            app.export_preferences.pdf.toc,
                            app.language,
                            palette,
                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                app.toggle_pdf_toc(cx);
                            }),
                        ))
                        .child(preference_boolean_row(
                            app.tr(Msg::PrefExportPdfPageNumbers),
                            app.export_preferences.pdf.page_numbers,
                            app.language,
                            palette,
                            cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                                app.toggle_pdf_page_numbers(cx);
                            }),
                        )),
                ),
        )
        .child(pane_scrollbar_view(
            PaneScrollTarget::PreferencesExport,
            &app.preferences_export_scroll,
            palette,
            cx,
        ))
}

/// Muted section header used across the Preferences panel bodies.
pub(super) fn preference_section_header(label: &'static str) -> Div {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

/// Pandoc availability line: probing / found / not found, shown under the
/// backend choice. Only meaningful while the pandoc backend is selected.
fn preference_pandoc_availability_line(app: &MarkionApp, palette: ThemePalette) -> Div {
    let backend = app.export_preferences.backend;
    let text = match app.pandoc_available_cached {
        None => app.tr(Msg::PrefExportPandocProbing).to_string(),
        Some(true) => app.tr(Msg::PrefExportPandocFound).to_string(),
        Some(false) => app.tr(Msg::PrefExportPandocMissing).to_string(),
    };
    let color = match (backend, app.pandoc_available_cached) {
        (_, None) => palette.muted,
        (_, Some(true)) => palette.muted,
        (ExportBackendPreference::Pandoc, Some(false)) => rgb(0xd97706),
        (ExportBackendPreference::BuiltIn, Some(false)) => palette.muted,
    };
    div()
        .text_size(px(10.))
        .text_color(color)
        .when(backend == ExportBackendPreference::Pandoc, |line| {
            line.pl_1()
        })
        .child(text)
}

/// One labeled row with a value box and Browse…/Reset actions (pandoc path,
/// DOCX reference template). The action labels resolve from `language` so
/// every caller shares them.
pub(super) fn preference_path_row(
    label: &'static str,
    value: String,
    customized: bool,
    palette: ThemePalette,
    language: Language,
    browse: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    reset: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let browse_label: SharedString = t(language, Msg::PrefExportBrowseAction).into();
    let reset_label: SharedString = t(language, Msg::PrefExportResetAction).into();
    div().w_full().child(
        div().id(label).w_full().flex().flex_col().gap_1().child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(12.))
                .px_1()
                .py_1()
                .gap_3()
                .child(div().text_color(palette.muted).child(label))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .min_w(px(90.))
                                .max_w(px(220.))
                                .h(px(26.))
                                .px_2()
                                .rounded_sm()
                                .border_1()
                                .border_color(palette.border)
                                .bg(palette.surface_bg)
                                .flex()
                                .items_center()
                                .text_color(if customized {
                                    palette.text
                                } else {
                                    palette.muted
                                })
                                .overflow_hidden()
                                .child(div().w_full().truncate().child(value)),
                        )
                        .child(preference_font_action(browse_label, palette, browse))
                        .child(preference_font_action(reset_label, palette, reset)),
                ),
        ),
    )
}

fn preferences_shortcuts_body(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let language = app.language;
    let selected_platform = app.shortcut_platform;
    let selected_category = app.shortcut_category;
    let catalog = shortcut_catalog(language, app.heading_menu_max_level);
    let section = catalog
        .section(selected_category)
        .expect("shortcut catalog contains every category");

    div()
        .id("preferences-shortcuts-body")
        .flex_1()
        .min_h_0()
        .border_t_1()
        .border_color(palette.border)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div().px_4().py_3().flex_none().flex().items_center().child(
                div()
                    .p(px(2.))
                    .rounded_md()
                    .bg(palette.surface_bg)
                    .border_1()
                    .border_color(palette.border)
                    .flex()
                    .gap_1()
                    .children(ShortcutPlatform::ALL.into_iter().map(|platform| {
                        shortcut_platform_tab(
                            platform.label(language),
                            platform == selected_platform,
                            palette,
                            cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                                app.select_shortcut_platform(platform, cx);
                            }),
                        )
                    })),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .border_t_1()
                .border_color(palette.border)
                .overflow_hidden()
                .flex()
                .child(
                    div()
                        .relative()
                        .w(px(152.))
                        .flex_none()
                        .child(
                            div()
                                .id("preferences-shortcut-categories")
                                .size_full()
                                .py_2()
                                .border_r_1()
                                .border_color(palette.border)
                                .bg(palette.surface_bg)
                                .overflow_y_scroll()
                                .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                                .track_scroll(&app.preferences_categories_scroll)
                                .children(catalog.sections.iter().map(|section| {
                                    let category = section.category;
                                    shortcut_category_button(
                                        section.label,
                                        category == selected_category,
                                        palette,
                                        cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                                            app.select_shortcut_category(category, cx);
                                        }),
                                    )
                                })),
                        )
                        .child(pane_scrollbar_view(
                            PaneScrollTarget::PreferencesShortcutCategories,
                            &app.preferences_categories_scroll,
                            palette,
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .h(px(42.))
                                .px_4()
                                .flex_none()
                                .flex()
                                .items_center()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(13.))
                                .child(section.label),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .child(
                                    div()
                                        .id("preferences-shortcut-actions")
                                        .size_full()
                                        .overflow_y_scroll()
                                        .scrollbar_width(px(PANE_SCROLLBAR_RESERVED_WIDTH))
                                        .track_scroll(&app.preferences_actions_scroll)
                                        .border_t_1()
                                        .border_color(palette.border)
                                        .children(section.actions.iter().map(|action| {
                                            shortcut_action_row(
                                                app,
                                                action.label,
                                                action.ids(),
                                                action.combinations(selected_platform),
                                                selected_platform,
                                                palette,
                                                cx,
                                            )
                                        })),
                                )
                                .child(pane_scrollbar_view(
                                    PaneScrollTarget::PreferencesShortcutActions,
                                    &app.preferences_actions_scroll,
                                    palette,
                                    cx,
                                )),
                        ),
                ),
        )
}

fn shortcut_platform_tab(
    label: &'static str,
    active: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let background = if active {
        palette.active_bg
    } else {
        palette.surface_bg
    };
    let foreground = if active {
        palette.active_text
    } else {
        palette.text
    };

    div()
        .min_w(px(128.))
        .px_3()
        .py_1()
        .rounded_sm()
        .bg(background)
        .text_color(foreground)
        .text_size(px(12.))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .hover(move |style| {
            if !active {
                style.bg(palette.active_bg).text_color(palette.active_text)
            } else {
                style
            }
        })
        .on_mouse_up(MouseButton::Left, listener)
        .child(label)
}

fn shortcut_category_button(
    label: &'static str,
    active: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let background = if active {
        palette.active_bg
    } else {
        palette.surface_bg
    };
    let foreground = if active {
        palette.active_text
    } else {
        palette.text
    };

    div()
        .w_full()
        .min_h(px(38.))
        .px_4()
        .py_2()
        .bg(background)
        .text_color(foreground)
        .text_size(px(12.))
        .cursor_pointer()
        .flex()
        .items_center()
        .hover(move |style| {
            if !active {
                style.bg(palette.active_bg).text_color(palette.active_text)
            } else {
                style
            }
        })
        .on_mouse_up(MouseButton::Left, listener)
        .child(label)
}

#[allow(clippy::too_many_arguments)]
fn shortcut_action_row(
    app: &MarkionApp,
    label: &'static str,
    action_ids: &'static [&'static str],
    default_labels: &'static [&'static str],
    platform: ShortcutPlatform,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let feedback = app.shortcut_capture.as_ref().and_then(|capture| {
        if !action_ids.contains(&capture.action_id.as_str()) {
            return None;
        }
        capture.error.as_ref().map(|error| match error {
            ShortcutCaptureError::NotAssignable => {
                app.tr(Msg::ShortcutErrorNotAssignable).to_string()
            }
            ShortcutCaptureError::Conflict(target) => {
                app.trf(Msg::ShortcutErrorConflict, &[target]).to_string()
            }
        })
    });

    div()
        .w_full()
        .min_h(px(48.))
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(palette.border)
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .w_full()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .w(px(150.))
                        .flex_none()
                        .pt_1()
                        .text_size(px(13.))
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_wrap()
                        .justify_end()
                        .gap_1()
                        .children(action_ids.iter().enumerate().map(|(index, &action_id)| {
                            let default_label =
                                default_labels.get(index).copied().unwrap_or(action_id);
                            shortcut_binding_editor(
                                app,
                                action_id,
                                default_label,
                                platform,
                                palette,
                                cx,
                            )
                        })),
                ),
        )
        .when_some(feedback, |row, feedback| {
            row.child(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .text_size(px(11.))
                    .text_color(palette.active_bg)
                    .child(feedback),
            )
        })
}

fn shortcut_binding_editor(
    app: &MarkionApp,
    action_id: &'static str,
    default_label: &'static str,
    platform: ShortcutPlatform,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let capturing = app
        .shortcut_capture
        .as_ref()
        .is_some_and(|capture| capture.action_id == action_id);
    let overridden = app.shortcut_overrides.contains_key(action_id);
    let binding_label = if capturing {
        app.tr(Msg::ShortcutCapturePrompt).to_string()
    } else {
        shortcut_by_id(action_id)
            .map(|shortcut| app.shortcut_label(shortcut, platform))
            .unwrap_or_else(|| default_label.to_string())
    };

    div()
        .flex()
        .items_center()
        .gap_1()
        .when(overridden, |controls| {
            controls.child(
                div()
                    .text_color(palette.active_bg)
                    .text_size(px(12.))
                    .child("•"),
            )
        })
        .child(
            div()
                .min_h(px(26.))
                .min_w(px(if capturing { 168. } else { 72. }))
                .px_2()
                .py_1()
                .rounded_sm()
                .border_1()
                .border_color(if capturing || overridden {
                    palette.active_bg
                } else {
                    palette.border
                })
                .bg(if capturing {
                    palette.active_bg
                } else {
                    palette.surface_bg
                })
                .text_color(if capturing {
                    palette.active_text
                } else {
                    palette.text
                })
                .text_size(px(11.))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .hover(move |style| style.border_color(palette.active_bg))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |app, _: &MouseUpEvent, window, cx| {
                        app.begin_shortcut_capture(action_id, window, cx);
                    }),
                )
                .child(binding_label),
        )
        .when(overridden, |controls| {
            controls.child(
                div()
                    .min_h(px(26.))
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.panel_bg)
                    .text_color(palette.muted)
                    .text_size(px(11.))
                    .cursor_pointer()
                    .hover(move |style| style.border_color(palette.active_bg))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                            app.reset_shortcut(action_id, cx);
                        }),
                    )
                    .child(app.tr(Msg::ShortcutResetAction)),
            )
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn preference_numeric_row(
    label: &'static str,
    value: u16,
    min: u16,
    max: u16,
    unit: &'static str,
    palette: ThemePalette,
    decrement: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    increment: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div().w_full().child(
        div()
            .id(label)
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.))
            .px_1()
            .py_1()
            .gap_3()
            .child(div().text_color(palette.muted).child(label))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(preference_numeric_button(
                        "−",
                        value > min,
                        palette,
                        decrement,
                    ))
                    .child(
                        div()
                            .min_w(px(54.))
                            .h(px(26.))
                            .px_2()
                            .rounded_sm()
                            .border_1()
                            .border_color(palette.border)
                            .bg(palette.surface_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(palette.text)
                            .child(format!("{value} {unit}")),
                    )
                    .child(preference_numeric_button(
                        "+",
                        value < max,
                        palette,
                        increment,
                    )),
            ),
    )
}

pub(super) fn preference_step_value(value: u16, min: u16, max: u16, delta: i8) -> Option<u16> {
    let stepped = (value as i64 + delta as i64).clamp(min as i64, max as i64) as u16;
    (stepped != value).then_some(stepped)
}

/// Whether a family name resolves on this machine: either among the fonts the
/// text system reports (refreshed when the panel opens) or one of the magic /
/// default names the platform resolver always accepts.
fn font_family_installed(app: &MarkionApp, family: &str) -> bool {
    family == SYSTEM_UI_FONT_FAMILY
        || app
            .installed_font_names
            .iter()
            .any(|name| name.eq_ignore_ascii_case(family))
}

/// Font-family row for the Preferences panel: tri-state (follow theme /
/// explicit family), with the explicit name rendered in its own family as
/// live preview, an advisory warning for names not installed on this machine,
/// and a scrollable installed-font selection list while the picker is open.
pub(super) fn preference_font_row(
    app: &MarkionApp,
    slot: FontSlot,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let palette = app.palette();
    let label = app.font_slot_label(slot);
    let explicit: Option<&String> = match slot {
        FontSlot::Word => app.export_preferences.docx.layout.font.as_ref(),
        FontSlot::Editor => app.editor_font_family.as_ref(),
        FontSlot::Rendered => app.rendered_font_family.as_ref(),
        FontSlot::Code => app.code_font_family.as_ref(),
    };
    let effective = slot.select(&app.resolved_font_families).clone();
    let picker_open = app.font_picker == Some(slot);

    let control = if let Some(family) = explicit {
        let warning = (!font_family_installed(app, family)).then(|| {
            div()
                .text_size(px(10.))
                .text_color(rgb(0xd97706))
                .child(app.tr(Msg::PrefPanelFontNotInstalled))
        });
        div()
            .flex()
            .items_center()
            .gap_1()
            .when_some(warning, |row, warning| row.child(warning))
            .child(
                div()
                    .min_w(px(90.))
                    .max_w(px(180.))
                    .h(px(26.))
                    .px_2()
                    .rounded_sm()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.surface_bg)
                    .flex()
                    .items_center()
                    .text_color(palette.text)
                    // Live preview: the name renders in its own family.
                    .font_family(family.clone())
                    .child(family.clone()),
            )
    } else {
        div().flex().items_center().gap_1().child(
            div()
                .h(px(26.))
                .px_2()
                .rounded_sm()
                .border_1()
                .border_color(palette.border)
                .bg(palette.surface_bg)
                .flex()
                .items_center()
                .text_color(palette.muted)
                .child(if slot == FontSlot::Word {
                    markion::i18n::WordLabel::Auto.text(app.language).into()
                } else {
                    app.trf(Msg::PrefPanelFontFollowTheme, &[&effective])
                }),
        )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(12.))
                .px_1()
                .py_1()
                .gap_3()
                .child(div().text_color(palette.muted).child(label))
                .child(div().flex().items_center().gap_1().child(control).child(
                    preference_font_action(
                        app.tr(Msg::PrefPanelFontChangeAction).into(),
                        palette,
                        cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                            app.toggle_font_picker(slot, cx);
                        }),
                    ),
                )),
        )
        .when(picker_open, |column| {
            column.child(font_picker_list(app, slot, palette, cx))
        })
}

/// Scrollable installed-font selection list for one slot: a follow-theme
/// entry first, then every installed family sorted case-insensitively, each
/// rendered in its own family, with the current choice marked active.
fn font_picker_list(
    app: &MarkionApp,
    slot: FontSlot,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let explicit = match slot {
        FontSlot::Word => app.export_preferences.docx.layout.font.clone(),
        FontSlot::Editor => app.editor_font_family.clone(),
        FontSlot::Rendered => app.rendered_font_family.clone(),
        FontSlot::Code => app.code_font_family.clone(),
    };
    let mut names = app.installed_font_names.clone();
    names.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then_with(|| left.cmp(right))
    });

    let mut list = div()
        .id(SharedString::from(format!("font-picker-{slot:?}")))
        .w_full()
        .mt_1()
        .ml_1()
        .mr_1()
        .max_h(px(220.))
        .overflow_y_scroll()
        .rounded_md()
        .border_1()
        .border_color(palette.border)
        .bg(palette.surface_bg)
        // Occlude so wheel events over the list scroll only the list: gpui
        // scroll handlers don't stop propagation, so without a blocking
        // hitbox the scrollable panel body behind scrolls concurrently.
        .occlude()
        .child(font_picker_entry(
            if slot == FontSlot::Word {
                markion::i18n::WordLabel::Auto.text(app.language).into()
            } else {
                app.tr(Msg::PrefPanelFontFollowThemeAction).into()
            },
            None,
            explicit.is_none(),
            palette,
            cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                app.choose_font_family(slot, None, cx);
            }),
        ));
    for name in names {
        let active = explicit
            .as_deref()
            .is_some_and(|current| current.eq_ignore_ascii_case(name.trim()));
        list = list.child(font_picker_entry(
            SharedString::from(name.clone()),
            Some(name.clone()),
            active,
            palette,
            cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                app.choose_font_family(slot, Some(name.clone()), cx);
            }),
        ));
    }
    list
}

/// One entry row inside the font selection list. `font_family` renders the
/// entry in its own family as live preview.
fn font_picker_entry(
    label: SharedString,
    font_family: Option<String>,
    active: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        .py_1()
        .text_size(px(12.))
        .min_w_0()
        .when_some(font_family, |entry, family| entry.font_family(family))
        .text_color(if active {
            palette.active_text
        } else {
            palette.text
        })
        .when(active, |entry| entry.bg(palette.active_bg))
        .when(!active, move |entry| {
            entry
                .cursor_pointer()
                .hover(move |style| style.bg(palette.active_bg))
        })
        .on_mouse_up(MouseButton::Left, listener)
        .child(div().min_w_0().overflow_x_hidden().child(label))
        .when(active, |entry| {
            entry.child(div().text_color(palette.active_text).child("✓"))
        })
}

/// Small text action button for font rows (wider than the numeric stepper).
pub(super) fn preference_font_action(
    label: SharedString,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .h(px(26.))
        .px_2()
        .rounded_sm()
        .border_1()
        .border_color(palette.border)
        .bg(palette.surface_bg)
        .text_color(palette.text)
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |style| style.bg(palette.active_bg))
        .on_mouse_up(MouseButton::Left, listener)
        .child(label)
}

#[track_caller]
pub(super) fn preference_numeric_button(
    label: &'static str,
    enabled: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex_none()
        .child(setting_button(label.into(), false, enabled, palette, listener).w(px(30.)))
}

#[track_caller]
pub(super) fn preference_boolean_row(
    label: &'static str,
    enabled: bool,
    language: Language,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let value = t(language, if enabled { Msg::PrefOn } else { Msg::PrefOff });
    let name = SharedString::from(format!("{label} · {value}"));
    div().w_full().child(
        crate::ui::control::setting_row(palette.controls(), label)
            .id(label)
            .child(
                setting_button(value.into(), enabled, true, palette, listener)
                    .aria_label(name)
                    .px_2()
                    .min_w(px(54.))
                    .when(enabled, |v| {
                        v.child(icon(Icon::Check, 14., palette.active_text))
                    }),
            ),
    )
}

pub(super) fn preference_heading_menu_row(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let extended = app.heading_menu_max_level >= EXTENDED_HEADING_MENU_MAX_LEVEL;

    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(12.))
        .px_1()
        .py_1()
        .gap_3()
        .child(
            div()
                .text_color(palette.muted)
                .child(app.tr(Msg::PrefPanelHeadingMenu)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(preference_option_button(
                    app.tr(Msg::PrefPanelHeadingMenuThree).to_string(),
                    !extended,
                    palette,
                    cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                        app.set_heading_menu_max_level(DEFAULT_HEADING_MENU_MAX_LEVEL, cx);
                    }),
                ))
                .child(preference_option_button(
                    app.tr(Msg::PrefPanelHeadingMenuSix).to_string(),
                    extended,
                    palette,
                    cx.listener(|app, _: &MouseUpEvent, _window, cx| {
                        app.set_heading_menu_max_level(EXTENDED_HEADING_MENU_MAX_LEVEL, cx);
                    }),
                )),
        )
}

pub(super) fn preference_sidebar_row(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let language = app.language;

    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(12.))
        .px_1()
        .py_1()
        .gap_3()
        .child(
            div()
                .text_color(palette.muted)
                .child(app.tr(Msg::PrefPanelSidebar)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(preference_option_button(
                    t(
                        language,
                        if app.sidebars_visible() {
                            Msg::PrefOn
                        } else {
                            Msg::PrefOff
                        },
                    )
                    .to_string(),
                    app.sidebars_visible(),
                    palette,
                    cx.listener(|app, _: &MouseUpEvent, window, cx| {
                        app.toggle_sidebar(&ToggleSidebar, window, cx);
                    }),
                ))
                .child(
                    preference_option_button(
                        sidebar_tab_label(language, SidebarTab::Files).to_string(),
                        app.files_panel_visible(),
                        palette,
                        cx.listener(|app, _: &MouseUpEvent, window, cx| {
                            if app.outline_position == OutlinePosition::Right {
                                app.toggle_file_tree(&ToggleFileTree, window, cx);
                            } else {
                                app.select_preferences_sidebar_tab(SidebarTab::Files, window, cx);
                            }
                        }),
                    )
                    .debug_selector(|| "preferences-files-visible".to_string()),
                )
                .child(
                    preference_option_button(
                        sidebar_tab_label(language, SidebarTab::Outline).to_string(),
                        app.outline_panel_visible(),
                        palette,
                        cx.listener(|app, _: &MouseUpEvent, window, cx| {
                            if app.outline_position == OutlinePosition::Right {
                                app.toggle_outline(&ToggleOutline, window, cx);
                            } else {
                                app.select_preferences_sidebar_tab(SidebarTab::Outline, window, cx);
                            }
                        }),
                    )
                    .debug_selector(|| "preferences-outline-visible".to_string()),
                ),
        )
}

fn preference_outline_position_row(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(12.))
        .px_1()
        .py_1()
        .gap_3()
        .child(
            div()
                .text_color(palette.muted)
                .child(app.tr(Msg::PrefPanelOutlinePosition)),
        )
        .child(
            div().flex().items_center().gap_1().children(
                [
                    (OutlinePosition::Left, Msg::PrefPanelOutlineLeft),
                    (OutlinePosition::Right, Msg::PrefPanelOutlineRight),
                ]
                .into_iter()
                .map(|(position, label)| {
                    preference_option_button(
                        app.tr(label).to_string(),
                        app.outline_position == position,
                        palette,
                        cx.listener(move |app, _: &MouseUpEvent, _window, cx| {
                            app.set_outline_position(position, cx);
                        }),
                    )
                    .debug_selector(move || {
                        format!("preferences-outline-position-{}", position.config_value())
                    })
                }),
            ),
        )
}

fn preference_language_button(
    label: &'static str,
    active: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let background = if active {
        palette.active_bg
    } else {
        palette.surface_bg
    };
    let foreground = if active {
        palette.active_text
    } else {
        palette.text
    };
    let border = if active {
        palette.active_bg
    } else {
        palette.border
    };
    let marker = if active { "✓" } else { "" };

    div()
        .min_w(px(72.))
        .flex_none()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(border)
        .bg(background)
        .text_color(foreground)
        .text_size(px(12.))
        .whitespace_nowrap()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap_0p5()
        .hover(move |style| style.border_color(palette.active_bg))
        .on_mouse_up(MouseButton::Left, listener)
        .child(div().w(px(12.)).flex_none().text_center().child(marker))
        .child(label)
}

#[track_caller]
pub(super) fn preference_option_button(
    label: String,
    active: bool,
    palette: ThemePalette,
    listener: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div().flex_none().child(
        setting_button(label.into(), active, true, palette, listener)
            .min_w(px(48.))
            .px_2(),
    )
}
