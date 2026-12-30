//! Presentation-only long-form settings. Uncommitted values never enter config.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct WritingDraft {
    size: u16,
    leading: u16,
    gap: u16,
    measure: u16,
}

impl WritingDraft {
    const LONG_FORM: Self = Self {
        size: 16,
        leading: 100,
        gap: 12,
        measure: 44,
    };
}

impl MarkionApp {
    pub(super) fn reading_width(&self) -> f32 {
        self.page_width()
            .measure
            .map_or(READ_MODE_PREVIEW_MAX_WIDTH, |em| {
                f32::from(em) * f32::from(self.rendered_font_size)
            })
    }

    pub(super) fn detailed_typography(&mut self, cx: &mut Context<Self>) {
        self.writing_draft = Some(WritingDraft {
            size: self.rendered_font_size,
            leading: self.line_spacing,
            gap: self.paragraph_spacing,
            measure: self.page_width().measure.unwrap_or(44),
        });
        cx.notify()
    }
    fn apply_writing_draft(&mut self, cx: &mut Context<Self>) {
        let Some(style) = self.writing_draft.take() else {
            return;
        };
        self.width_preview = None;
        let source_changed = self.line_spacing != style.leading;
        self.rendered_font_size = style.size;
        self.paragraph_spacing = style.gap;
        self.line_spacing = style.leading;
        self.reading_measure = Some(style.measure);
        self.preview_adaptive_width = false;
        self.refresh_typography_measurements(source_changed, true);
        self.center_cursor_if_typewriter();
        self.persist_preferences();
        cx.notify();
    }
}

pub(super) fn style_preview(
    app: &MarkionApp,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let head = div().flex().items_center().flex_wrap().gap_2().child(
        div()
            .flex_1()
            .font_weight(FontWeight::SEMIBOLD)
            .child(app.tr(Msg::LongForm)),
    );
    let base = div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .text_size(px(12.))
        .gap_2();
    let Some(draft) = app.writing_draft else {
        return base.child(
            head.when_some(app.reading_measure, |row, measure| {
                row.child(format!("{measure} em"))
                    .child(preference_option_button(
                        app.tr(Msg::PrefPanelFontChangeAction).into(),
                        false,
                        palette,
                        cx.listener(move |app, _, _, cx| {
                            app.writing_draft = Some(WritingDraft {
                                size: app.rendered_font_size,
                                leading: app.line_spacing,
                                gap: app.paragraph_spacing,
                                measure,
                            });
                            cx.notify();
                        }),
                    ))
                    .child(preference_option_button(
                        app.tr(Msg::OriginalWidth).into(),
                        false,
                        palette,
                        cx.listener(|app, _, _, cx| {
                            app.reading_measure = None;
                            app.refresh_typography_measurements(false, true);
                            app.center_cursor_if_typewriter();
                            app.persist_preferences();
                            cx.notify();
                        }),
                    ))
            })
            .child(
                preference_option_button(
                    app.tr(Msg::TryStyle).into(),
                    false,
                    palette,
                    cx.listener(|app, _, _, cx| {
                        app.writing_draft = Some(WritingDraft::LONG_FORM);
                        cx.notify();
                    }),
                )
                .debug_selector(|| "try-long-form".into()),
            ),
        );
    };
    let metrics = DocumentTypographyMetrics::new_with_line_spacing(
        app.editor_font_size,
        draft.size,
        draft.gap,
        app.code_font_size,
        draft.leading,
    );
    let (first, second) = app
        .tr(Msg::WritingSample)
        .split_once('\n')
        .unwrap_or((app.tr(Msg::WritingSample), ""));
    let sample = div()
        .rounded_md()
        .bg(palette.surface_bg)
        .p_3()
        .flex()
        .justify_center()
        .child(
            div()
                .w_full()
                .min_w_0()
                .max_w(px(f32::from(draft.measure) * metrics.rendered_font_size))
                .font_family(app.resolved_font_families.rendered.clone())
                .text_size(px(metrics.rendered_font_size))
                .line_height(px(metrics.paragraph_line_height))
                .child(div().mb(px(metrics.paragraph_spacing)).child(first))
                .child(div().child(second)),
        );
    let mut body = base
        .child(
            head.child(div().text_color(palette.muted).child(format!(
                "{} px × {:.1} px",
                draft.size as u32 * draft.measure as u32,
                metrics.paragraph_line_height
            )))
            .child(
                preference_option_button(
                    app.tr(Msg::DialogButtonCancel).into(),
                    false,
                    palette,
                    cx.listener(|app, _, _, cx| {
                        app.writing_draft = None;
                        cx.notify();
                    }),
                )
                .debug_selector(|| "cancel-long-form".into()),
            )
            .child(
                preference_option_button(
                    p0_t(app.language, P0Msg::Apply).into(),
                    true,
                    palette,
                    cx.listener(|app, _, _, cx| app.apply_writing_draft(cx)),
                )
                .debug_selector(|| "apply-long-form".into()),
            ),
        )
        .child(sample);
    type Field = fn(&mut WritingDraft) -> &mut u16;
    let rows: [(Msg, Field, u16, u16, &str, i8); 4] = [
        (
            Msg::PrefPanelRenderedFontSize,
            |d| &mut d.size,
            MIN_RENDERED_FONT_SIZE,
            MAX_RENDERED_FONT_SIZE,
            "px",
            1,
        ),
        (
            Msg::PrefPanelLineSpacing,
            |d| &mut d.leading,
            MIN_LINE_SPACING,
            MAX_LINE_SPACING,
            "%",
            5,
        ),
        (
            Msg::PrefPanelParagraphSpacing,
            |d| &mut d.gap,
            MIN_PARAGRAPH_SPACING,
            MAX_PARAGRAPH_SPACING,
            "px",
            1,
        ),
        (Msg::Measure, |d| &mut d.measure, 32, 60, "em", 1),
    ];
    let mut draft = draft;
    for (msg, field, min, max, unit, step) in rows {
        let change = |delta| {
            cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                if let Some(current) = app.writing_draft.as_mut() {
                    let value = field(current);
                    if let Some(next) = preference_step_value(*value, min, max, delta) {
                        *value = next;
                        cx.notify();
                    }
                }
            })
        };
        body = body.child(preference_numeric_row(
            app.tr(msg),
            *field(&mut draft),
            min,
            max,
            unit,
            palette,
            change(-step),
            change(step),
        ));
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn draft_preview_cancel_and_apply_are_presentation_only(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                "采用**“实拍”**素材 [link](url) $x$",
            ))];
            app.preferences_panel_open = true;
            app.preferences_tab = PreferencesTab::Appearance;
            app.rendered_font_size = 19;
            app.preview_adaptive_width = true;
            app.active_tab_mut().selected_range = 0..6;
            app
        });
        cx.simulate_resize(size(px(800.), px(620.)));
        cx.run_until_parked();
        let (blocks, version) = app.update(cx, |app, _| {
            let doc = &app.active_tab().document;
            (doc.visual_blocks_shared(), doc.version())
        });
        for step in [
            "try-long-form",
            "cancel-long-form",
            "try-long-form",
            "apply-long-form",
        ] {
            let pos = cx.debug_bounds(step).unwrap().center();
            cx.simulate_click(pos, gpui::Modifiers::none());
            cx.run_until_parked();
            app.update(cx, |app, _| {
                let applied = step == "apply-long-form";
                assert_eq!(app.writing_draft.is_some(), step == "try-long-form");
                assert_eq!(app.rendered_font_size, if applied { 16 } else { 19 });
                assert_eq!(app.preview_adaptive_width, !applied);
                assert_eq!(app.reading_width(), if applied { 704. } else { 800. });
                assert_eq!(app.active_tab().selected_range, 0..6);
                assert_eq!(app.active_tab().document.version(), version);
                assert!(Arc::ptr_eq(
                    &blocks,
                    &app.active_tab().document.visual_blocks_shared()
                ));
            });
        }
    }
}

/// Short-lived window state. Keep the saved layout and tab objects in place.
pub(super) struct Immersion {
    document: DocumentInstanceId,
    version: u64,
    mode: ViewMode,
    focus: Option<FocusHandle>,
    overlay: Option<SidebarPane>,
    tree_focus: bool,
    selected: Range<usize>,
    reversed: bool,
    structured: Option<markion::selection::SelectionState>,
    preview_selection: Option<PreviewSelection>,
    affinity: Option<VisualCaretAffinity>,
    editor: Point<Pixels>,
    visual: Option<gpui::ListOffset>,
    preview: Option<gpui::ListOffset>,
}

impl MarkionApp {
    pub(super) fn toggle_immersion(
        &mut self,
        _: &ToggleImmersion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_application_menu();
        if self.immersion.is_some() {
            self.exit_immersion(window, cx);
            return;
        }
        if self.preferences_panel_open
            || (self.has_text_input_focus() && !self.file_tree_query_focused)
            || self.input_marked_len > 0
            || self.active_tab().is_image()
            || self.active_tab().marked_range.is_some()
        {
            return;
        }
        let mode = self.rendered_view_mode();
        let tab = self.active_tab();
        self.immersion = Some(Immersion {
            document: tab.document.instance_id(),
            version: tab.document.version(),
            mode,
            focus: window.focused(cx),
            overlay: self.sidebar_overlay,
            tree_focus: self.file_tree_query_focused,
            selected: tab.selected_range.clone(),
            reversed: tab.selection_reversed,
            structured: tab.structured_selection.clone(),
            preview_selection: tab.preview_selection.clone(),
            affinity: tab.visual_caret_affinity,
            editor: tab.editor_scroll.offset(),
            // A zero offset on an empty GPUI list becomes an end anchor
            // when the first blocks are spliced in. Leave unseen panes alone.
            visual: (mode == ViewMode::VisualEdit && tab.visual_list.item_count() > 0)
                .then(|| tab.visual_list.logical_scroll_top()),
            preview: (matches!(mode, ViewMode::Split | ViewMode::Read)
                && tab.preview_list.item_count() > 0)
                .then(|| tab.preview_list.logical_scroll_top()),
        });
        self.sidebar_overlay = None;
        self.file_tree_query_focused = false;
        self.status_details_open = false;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn exit_immersion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = self.immersion.take() else {
            return;
        };
        self.sidebar_overlay = saved.overlay;
        self.file_tree_query_focused = saved.tree_focus;
        if self.rendered_view_mode() == saved.mode
            && let Some(tab) = self.active_tab_mut().document_tab_mut()
            && tab.document.instance_id() == saved.document
            && tab.document.version() == saved.version
            && tab.marked_range.is_none()
        {
            tab.selected_range = saved.selected;
            tab.selection_reversed = saved.reversed;
            tab.preview_selection = saved.preview_selection;
            tab.structured_selection = saved.structured;
            tab.set_visual_caret_affinity(saved.affinity);
            tab.clear_visual_navigation_intent();
            tab.visual_cursor_reveal_pending = false;
            if matches!(saved.mode, ViewMode::Edit | ViewMode::Split) {
                tab.editor_scroll.set_offset(saved.editor);
            }
            if let Some(top) = saved.visual {
                tab.visual_list.scroll_to(top);
            }
            if let Some(top) = saved.preview {
                tab.preview_list.scroll_to(top);
            }
            tab.sync_scroll_state.reset();
        }
        window.focus(saved.focus.as_ref().unwrap_or(&self.focus_handle), cx);
        cx.notify();
    }
}

pub(super) fn exit_row(
    app: &MarkionApp,
    drag: Option<Stateful<Div>>,
    controls: Option<Div>,
    cx: &mut Context<MarkionApp>,
) -> Div {
    let p = app.palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(30.))
        .bg(p.app_bg)
        .pl_2()
        .child(
            div()
                .id("exit-immersion")
                .role(gpui::Role::Button)
                .aria_label(app.tr(Msg::ExitImmersive))
                .debug_selector(|| "exit-immersion".into())
                .flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_1()
                .rounded_md()
                .text_size(px(12.))
                .text_color(p.muted)
                .hover(move |s| s.bg(p.active_bg).text_color(p.active_text))
                .cursor_pointer()
                .child(app.tr(Msg::ExitImmersive))
                .child("Esc")
                .on_click(cx.listener(|app, _, w, cx| app.exit_immersion(w, cx))),
        )
        .when_some(drag, |row, drag| row.child(drag.flex_1()))
        .when_some(controls, |row, controls| row.child(controls))
}

#[cfg(test)]
mod immersion_tests {
    use super::*;

    #[gpui::test]
    fn immersion_restores_selection_panels_viewport_and_focus_after_find(
        cx: &mut gpui::TestAppContext,
    ) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                &"混排 text\n\n".repeat(90),
            ))];
            app.sidebar_visible = true;
            app.outline_position = OutlinePosition::Right;
            app.outline_visible = true;
            app.focus_mode = true;
            app.compact_interface = true;
            app.view_mode = ViewMode::VisualEdit;
            app
        });
        cx.simulate_resize(size(px(1280.), px(620.)));
        cx.update(|w, cx| {
            bind_app_keys(cx, &BTreeMap::new());
            app.update(cx, |app, cx| {
                w.focus(&app.focus_handle, cx);
                app.active_tab_mut().selected_range = 0..6;
                app.active_tab_mut().selection_reversed = true;
                app.active_tab().visual_list.scroll_to(gpui::ListOffset {
                    item_ix: 8,
                    offset_in_item: px(0.),
                });
                cx.notify();
            });
        });
        cx.run_until_parked();
        let top = app.update(cx, |app, _| {
            app.active_tab().visual_list.logical_scroll_top()
        });
        assert!(top.item_ix > 0);
        cx.update(|w, cx| app.update(cx, |app, cx| app.toggle_immersion(&ToggleImmersion, w, cx)));
        cx.run_until_parked();
        assert!(cx.debug_bounds("exit-immersion").is_some());
        cx.update(|w, cx| {
            app.update(cx, |app, cx| {
                assert!(app.window_sidebar_layout(w).left.is_none());
                assert!(app.window_sidebar_layout(w).right.is_none());
                app.show_find(&ShowFind, w, cx);
            })
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(!app.search_visible && app.immersion.is_some());
            app.active_tab_mut().selected_range = 3..3;
            app.active_tab()
                .visual_list
                .scroll_to(gpui::ListOffset::default());
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.update(|w, cx| {
            app.update(cx, |app, _| {
                assert!(app.immersion.is_none());
                assert!(
                    app.window_sidebar_layout(w).left.is_some()
                        && app.window_sidebar_layout(w).right.is_some()
                );
                assert_eq!(app.active_tab().visual_list.logical_scroll_top(), top);
                assert_eq!(app.active_tab().selected_range, 0..6);
                assert!(app.active_tab().selection_reversed);
                assert!(app.focus_handle.is_focused(w));
                assert!(app.focus_mode && !app.typewriter_mode);
            })
        });
    }

    #[gpui::test]
    fn immersion_leaves_first_split_preview_at_the_heading(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(&format!(
                "# Heading\n\n{}",
                "混排 text\n\n".repeat(90)
            )))];
            app.view_mode = ViewMode::VisualEdit;
            app
        });
        cx.update(|w, cx| {
            app.update(cx, |app, cx| {
                assert_eq!(app.active_tab().preview_list.item_count(), 0);
                app.toggle_immersion(&ToggleImmersion, w, cx);
                app.exit_immersion(w, cx);
                app.set_view_mode(ViewMode::Split, cx);
                let tab = app.active_tab_mut();
                let blocks = tab.document.preview_blocks_shared();
                tab.sync_preview_list(&blocks);
                assert!(tab.preview_list.item_count() > 1);
                assert_eq!(tab.preview_list.logical_scroll_top().item_ix, 0);
            });
        });
    }

    #[gpui::test]
    fn immersion_defers_to_marked_text_and_preserves_new_work(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        cx.update(|w, cx| {
            app.update(cx, |app, cx| {
                app.toggle_immersion(&ToggleImmersion, w, cx);
                EntityInputHandler::replace_and_mark_text_in_range(app, None, "ni", None, w, cx);
                app.clear_file_tree_search(&ClearFileTreeSearch, w, cx);
                assert!(app.immersion.is_some());
                EntityInputHandler::replace_text_in_range(app, None, "你", w, cx);
                app.exit_immersion(w, cx);
                assert_eq!(app.active_tab().document.text(), "你");
                assert_eq!(app.cursor_offset(), 3);
                app.toggle_immersion(&ToggleImmersion, w, cx);
                app.open_in_new_tab(MarkdownDocument::from_text("other"), cx);
                app.active_tab_mut().selected_range = 1..4;
                app.exit_immersion(w, cx);
                assert_eq!(app.active_tab().selected_range, 1..4);
            })
        });
    }
}
