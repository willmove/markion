//! Window-owned controls. Keep document scope, commands and translations here.
use super::*;
use crate::ui::{
    control,
    icon::{Icon, icon},
};

pub(super) fn mode_name(lang: Language, mode: ViewMode) -> &'static str {
    desktop_t(
        lang,
        match mode {
            ViewMode::VisualEdit => DesktopMsg::Visual,
            ViewMode::Edit => DesktopMsg::Source,
            ViewMode::Split => DesktopMsg::Split,
            ViewMode::Read => DesktopMsg::Read,
        },
    )
}

/// Captured only at a transition. Never holds the document or a rendered tree.
pub(super) struct ReadingOrigin {
    owner: (DocumentInstanceId, u64),
    mode: ViewMode,
    range: Range<usize>,
    reversed: bool,
    editor: Point<Pixels>,
    visual: Option<gpui::ListOffset>,
    split: Option<gpui::ListOffset>,
    navigated: bool,
    entry: Option<(usize, Pixels)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PageWidth {
    pub(super) full: bool,
    pub(super) measure: Option<u16>,
}

fn exact_prose_offset(source: &str, blocks: &[PreviewBlock], caret: PreviewCaret) -> Option<usize> {
    if caret.run_id != PreviewTextRunId::Body {
        return None;
    }
    let (range, text) = match blocks.get(caret.block_index)? {
        PreviewBlock::Paragraph {
            source_range, text, ..
        }
        | PreviewBlock::Heading {
            source_range, text, ..
        }
        | PreviewBlock::ListItem {
            source_range, text, ..
        } => (source_range, &text.text),
        _ => return None,
    };
    if text.is_empty() || !text.is_char_boundary(caret.offset) {
        return None;
    }
    let raw = source.get(range.clone())?;
    // Require one contiguous verbatim run. Never infer a byte offset from
    // rendered length across Markdown escapes, entities or emphasis.
    let start = raw.find(text.as_str())?;
    if raw.rfind(text.as_str())? != start {
        return None;
    }
    Some(range.start + start + caret.offset)
}

impl MarkionApp {
    pub(super) fn writing_controls(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let mode = self.rendered_view_mode();
        let width = f32::from(window_controls::content_viewport_size(window).width);
        let mut row = div().flex_none().flex().gap_1().items_center();
        if self.active_tab().is_image() {
            return row;
        }
        let p = self.palette();
        let colors = p.controls();
        let title = mode_name(self.language, mode);
        if self.active_document_kind().is_source_only() {
            return row.child(
                div()
                    .px_2()
                    .text_color(p.muted)
                    .text_size(px(12.))
                    .child(title),
            );
        }
        let open = Rc::new(cx.listener(|app, _: &(), _, cx| {
            if app.input_marked_len > 0
                || app
                    .active_tab()
                    .document_tab()
                    .is_some_and(|t| t.marked_range.is_some())
            {
                return;
            }
            let was = app.mode_panel;
            app.dismiss_application_menu();
            app.dismiss_visual_block_menu();
            if was {
                app.close_mode_panel()
            } else {
                app.mode_panel = true;
            }
            app.status_details_open = false;
            cx.notify()
        }));
        let open_click = open.clone();
        let open_access = open.clone();
        let trigger = control::button(
            "writing-mode",
            colors,
            title,
            markion_ui::State {
                selected: self.mode_panel,
                ..Default::default()
            },
        )
        .debug_selector(|| "writing-mode".into())
        .aria_expanded(self.mode_panel)
        .focusable()
        .tab_stop(true)
        .focus_visible(move |s| s.border_1().border_color(colors.focus))
        .px_2()
        .h(px(if self.compact_interface { 30. } else { 24. }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, w, cx| open_click(&(), w, cx))
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
            open_access(&(), w, cx)
        })
        .on_key_down(move |e, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space" | "down") {
                open(&(), w, cx);
                cx.stop_propagation()
            }
        })
        .when(width >= 500., |v| v.child(title))
        .child(icon(Icon::ChevronDown, 14., p.text));
        row = row.child(trigger);
        if width >= if self.compact_interface { 740. } else { 990. } {
            let label = desktop_t(
                self.language,
                if mode == ViewMode::Read {
                    DesktopMsg::Resume
                } else {
                    DesktopMsg::Read
                },
            );
            let switch = Rc::new(cx.listener(|app, _: &(), w, cx| {
                app.toggle_direct_read(cx);
                w.focus(&app.focus_handle, cx);
            }));
            let switch_click = switch.clone();
            let switch_access = switch.clone();
            row = row.child(
                control::button("writing-read", colors, label, Default::default())
                    .debug_selector(|| "writing-read".into())
                    .px_2()
                    .h(px(if self.compact_interface { 30. } else { 24. }))
                    .bg(p.control_bg)
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_1().border_color(colors.focus))
                    .child(label)
                    .on_click(move |_, w, cx| switch_click(&(), w, cx))
                    .on_key_down(move |e, w, cx| {
                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            switch(&(), w, cx);
                            cx.stop_propagation()
                        }
                    })
                    .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
                        switch_access(&(), w, cx)
                    }),
            );
        }
        row
    }

    pub(super) fn toggle_direct_read(&mut self, cx: &mut Context<Self>) {
        if self.rendered_view_mode() != ViewMode::Read {
            let entry = self
                .active_tab()
                .document_tab()
                .and_then(|tab| tab.reading_entry(self.rendered_view_mode()));
            self.set_view_mode(ViewMode::Read, cx);
            if self.rendered_view_mode() == ViewMode::Read
                && let Some(origin) = &mut self.reading_origin
            {
                origin.entry = entry;
            }
            return;
        }
        if self.active_tab().is_image() {
            return;
        }
        let fallback = if self.active_document_kind().is_diagram() {
            ViewMode::Edit
        } else {
            ViewMode::VisualEdit
        };
        let origin = self
            .reading_origin
            .take()
            .filter(|saved| saved.owner == self.active_document_target());
        let mode = origin.as_ref().map_or(fallback, |saved| saved.mode);
        self.set_view_mode(mode, cx);
        if self.rendered_view_mode() != mode {
            self.reading_origin = origin;
            return;
        }
        if let Some(saved) = origin
            && !saved.navigated
            && !self.search_visible
        {
            let tab = self.active_tab_mut();
            tab.selected_range = saved.range;
            tab.selection_reversed = saved.reversed;
            tab.visual_cursor_reveal_pending = false;
            tab.clear_visual_navigation_intent();
            if matches!(mode, ViewMode::Edit | ViewMode::Split) {
                tab.editor_scroll.set_offset(saved.editor);
            }
            if let Some(top) = saved.visual {
                tab.visual_list.scroll_to(top);
            }
            if let Some(top) = saved.split {
                tab.preview_list.scroll_to(top);
            }
            tab.sync_scroll_state.reset();
        }
    }
    pub(super) fn prepare_mode_change(&mut self, to: ViewMode) {
        let mode = self.rendered_view_mode();
        if mode == to {
            return;
        }
        if mode == ViewMode::Read {
            self.remember_reading();
        }
        self.reading_origin = if to == ViewMode::Read {
            let tab = self.active_tab();
            Some(ReadingOrigin {
                owner: self.active_document_target(),
                mode,
                range: tab.safe_selected_range(),
                reversed: tab.selection_reversed,
                editor: tab.editor_scroll.offset(),
                visual: (mode == ViewMode::VisualEdit && tab.visual_list.item_count() > 0)
                    .then(|| tab.visual_list.logical_scroll_top()),
                split: (mode == ViewMode::Split && tab.preview_list.item_count() > 0)
                    .then(|| tab.preview_list.logical_scroll_top()),
                navigated: false,
                entry: None,
            })
        } else {
            None
        };
    }
    pub(super) fn note_read_navigation(&mut self) {
        if self.rendered_view_mode() == ViewMode::Read
            && let Some(origin) = &mut self.reading_origin
        {
            origin.navigated = true;
        }
    }

    pub(super) fn cancel_read_entry(&mut self) {
        if let Some(origin) = &mut self.reading_origin {
            origin.entry = None;
        }
    }

    /// The first frame can still hold the preceding debounced parse. Consume
    /// the source anchor exactly once, after syncing the matching list.
    pub(super) fn align_read_entry(&mut self) {
        let Some(origin) = self.reading_origin.as_ref() else {
            return;
        };
        let Some((offset, inset)) = origin.entry else {
            return;
        };
        if origin.owner != self.active_document_target() || origin.navigated || self.search_visible
        {
            self.cancel_read_entry();
            return;
        }
        if self.active_tab().preview_reflects_version != Some(origin.owner.1) {
            return;
        }
        self.cancel_read_entry();
        let tab = self.active_tab();
        let blocks = &tab.preview_list_blocks;
        let item_ix =
            match preview_anchor_for_source_offset(blocks, offset, tab.document.text().len()) {
                Some(PreviewScrollAnchor::Start) => 0,
                Some(PreviewScrollAnchor::End) => blocks.len() - 1,
                Some(PreviewScrollAnchor::Block { item_ix }) => item_ix,
                None => return,
            };
        let offset_in_item = if blocks[item_ix].source_range().start == offset {
            inset
        } else {
            px(0.)
        };
        tab.preview_list.scroll_to(gpui::ListOffset {
            item_ix,
            offset_in_item,
        });
    }
    pub(super) fn set_read_edit_target(&mut self, caret: PreviewCaret) {
        if self.rendered_view_mode() != ViewMode::Read
            || self.active_tab().is_image()
            || self.active_document_kind().is_diagram()
        {
            return;
        }
        let tab = self.active_tab();
        if tab.preview_reflects_version != Some(tab.document.version()) {
            return;
        }
        let offset = exact_prose_offset(tab.document.text(), &tab.preview_list_blocks, caret);
        if let Some(menu) = &mut self.preview_context_menu {
            menu.here = offset;
        }
    }
    pub(super) fn edit_here(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.preview_context_menu.take() else {
            return;
        };
        cx.notify();
        let Some(offset) = menu.here else { return };
        if self.active_tab().is_image()
            || self.rendered_view_mode() != ViewMode::Read
            || menu.owner != self.active_document_target()
            || self.active_tab().preview_selection != menu.selection
            || self.active_tab().marked_range.is_some()
        {
            return;
        }
        self.note_read_navigation();
        self.toggle_direct_read(cx);
        if self.rendered_view_mode() != ViewMode::Read {
            self.jump_to_offset(offset, cx);
            w.focus(&self.focus_handle, cx);
        }
    }
    pub(super) fn close_mode_panel(&mut self) {
        if self.mode_panel {
            self.mode_panel = false;
            self.writing_draft = None;
            if self.width_preview.take().is_some() {
                self.refresh_typography_measurements(false, true);
            }
        }
    }
    pub(super) fn page_width(&self) -> PageWidth {
        self.width_preview.unwrap_or(PageWidth {
            full: self.preview_adaptive_width,
            measure: self.reading_measure,
        })
    }
    fn preview_width(&mut self, width: PageWidth, cx: &mut Context<Self>) {
        self.width_preview = Some(width);
        self.writing_draft = None;
        self.refresh_typography_measurements(false, true);
        cx.notify();
    }
    fn apply_width(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.width_preview.take() {
            self.preview_adaptive_width = next.full;
            self.reading_measure = next.measure;
            self.persist_preferences();
        }
        self.close_mode_panel();
        cx.notify();
    }

    pub(super) fn mode_overlay(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let viewport = window_controls::content_viewport_size(window);
        let top = if self.compact_interface {
            markion_ui::BAR + 4.
        } else {
            32.
        };
        let mut panel = control::popup(p.controls())
            .id("writing-modes")
            .debug_selector(|| "writing-modes".into())
            .role(gpui::Role::Menu)
            .aria_label(self.tr(Msg::MenuView))
            .absolute()
            .right(px(8.))
            .top(px(top))
            .p_2()
            .w(px(if self.writing_draft.is_some() {
                440.
            } else {
                304.
            })
            .min(viewport.width - px(16.)))
            .max_h((viewport.height - px(top + 8.)).max(px(40.)))
            .overflow_y_scroll()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        if self.rendered_view_mode() == ViewMode::Read
            && viewport.width < px(if self.compact_interface { 740. } else { 990. })
        {
            panel = panel
                .child(
                    root_view::menu_action_button(
                        None,
                        desktop_t(self.language, DesktopMsg::Resume),
                        None,
                        p,
                        cx.listener(|app, _, w, cx| {
                            app.toggle_direct_read(cx);
                            w.focus(&app.focus_handle, cx);
                        }),
                    )
                    .debug_selector(|| "writing-resume-overflow".into()),
                )
                .child(root_view::menu_separator(p));
        }
        for (i, mode) in [
            ViewMode::VisualEdit,
            ViewMode::Edit,
            ViewMode::Split,
            ViewMode::Read,
        ]
        .into_iter()
        .enumerate()
        {
            if self.active_document_kind().is_diagram() && mode == ViewMode::VisualEdit {
                continue;
            }
            let active = mode == self.rendered_view_mode();
            let label = mode_name(self.language, mode);
            let choose = Rc::new(cx.listener(move |app, _: &(), w, cx| {
                if mode == ViewMode::Read && app.rendered_view_mode() != ViewMode::Read {
                    app.toggle_direct_read(cx);
                } else {
                    app.set_view_mode(mode, cx);
                }
                w.focus(&app.focus_handle, cx);
            }));
            let choose_click = choose.clone();
            let choose_access = choose.clone();
            panel = panel.child(
                control::menu_row(
                    ("mode", i),
                    p.controls(),
                    label.into(),
                    markion_ui::State {
                        selected: active,
                        ..Default::default()
                    },
                )
                .debug_selector(move || format!("writing-mode-{i}"))
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_color(p.controls().focus))
                .on_click(move |_, w, cx| choose_click(&(), w, cx))
                .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
                    choose_access(&(), w, cx)
                })
                .on_key_down(move |e, w, cx| match e.keystroke.key.as_str() {
                    "enter" | "space" => {
                        choose(&(), w, cx);
                        cx.stop_propagation()
                    }
                    "down" => {
                        w.focus_next(cx);
                        cx.stop_propagation()
                    }
                    "up" => {
                        w.focus_prev(cx);
                        cx.stop_propagation()
                    }
                    _ => {}
                })
                .child(label)
                .child(div().flex_1())
                .when(active, |v| v.child(icon(Icon::Check, 16., p.active_text))),
            );
        }
        if matches!(
            self.rendered_view_mode(),
            ViewMode::VisualEdit | ViewMode::Read
        ) && !self.active_document_kind().is_diagram()
        {
            let lang = self.language;
            panel = panel
                .child(root_view::menu_separator(p))
                .child(root_view::menu_muted_label(
                    desktop_t(lang, DesktopMsg::Width),
                    p,
                ));
            if self.writing_draft.is_some() {
                panel = panel.child(writing::style_preview(self, p, cx)).child(
                    root_view::menu_muted_label(desktop_t(lang, DesktopMsg::Scope), p),
                );
            } else {
                let mut widths = vec![
                    PageWidth {
                        full: false,
                        measure: None,
                    },
                    PageWidth {
                        full: false,
                        measure: Some(44),
                    },
                ];
                if let Some(em) = self.reading_measure
                    && em != 44
                {
                    widths.push(PageWidth {
                        full: false,
                        measure: Some(em),
                    });
                }
                widths.push(PageWidth {
                    full: true,
                    measure: self.reading_measure,
                });
                let mut choices = div().flex().flex_wrap().gap_1().px_1();
                for (i, width) in widths.into_iter().enumerate() {
                    let title = if width.full {
                        desktop_t(lang, DesktopMsg::Full).to_string()
                    } else {
                        width
                            .measure
                            .map_or("800 px".into(), |em| format!("{em} em"))
                    };
                    let selected = self.page_width() == width;
                    let choose =
                        Rc::new(cx.listener(move |a, _: &(), _, cx| a.preview_width(width, cx)));
                    let click = choose.clone();
                    let access = choose.clone();
                    choices = choices.child(
                        control::button(
                            ("page-width", i),
                            p.controls(),
                            title.clone(),
                            markion_ui::State {
                                selected,
                                ..Default::default()
                            },
                        )
                        .debug_selector(move || format!("page-width-{i}"))
                        .px_2()
                        .child(title)
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(move |s| s.border_1().border_color(p.controls().focus))
                        .when(selected, |v| v.child(icon(Icon::Check, 12., p.active_text)))
                        .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
                            access(&(), w, cx)
                        })
                        .on_click(move |_, w, cx| click(&(), w, cx))
                        .on_key_down(move |e, w, cx| {
                            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                choose(&(), w, cx);
                                cx.stop_propagation()
                            }
                        }),
                    );
                }
                panel = panel.child(choices).child(root_view::menu_action_button(
                    None,
                    desktop_t(lang, DesktopMsg::Typography),
                    None,
                    p,
                    cx.listener(|a, _, _, cx| a.detailed_typography(cx)),
                ));
                if self.width_preview.is_some() {
                    panel = panel
                        .child(
                            root_view::menu_action_button(
                                None,
                                p0_t(lang, P0Msg::Apply),
                                None,
                                p,
                                cx.listener(|a, _, w, cx| {
                                    a.apply_width(cx);
                                    w.focus(&a.focus_handle, cx)
                                }),
                            )
                            .debug_selector(|| "apply-page-width".into()),
                        )
                        .child(root_view::menu_action_button(
                            None,
                            self.tr(Msg::DialogButtonCancel),
                            None,
                            p,
                            cx.listener(|a, _, w, cx| {
                                a.close_mode_panel();
                                w.focus(&a.focus_handle, cx);
                                cx.notify()
                            }),
                        ));
                }
            }
        }
        if self.compact_interface && viewport.width < px(620.) {
            panel = panel
                .child(root_view::menu_separator(p))
                .child(root_view::menu_action_button(
                    None,
                    self.tr(Msg::Immersive),
                    None,
                    p,
                    cx.listener(|app, _, w, cx| {
                        app.close_mode_panel();
                        app.toggle_immersion(&ToggleImmersion, w, cx)
                    }),
                ))
                .child(root_view::menu_action_button(
                    None,
                    self.tr(Msg::ItemPreferences),
                    None,
                    p,
                    cx.listener(|app, _, w, cx| {
                        app.close_mode_panel();
                        app.show_preferences(&ShowPreferences, w, cx)
                    }),
                ));
        }
        panel
    }
}

/// For short blocks GPUI retains the logical top item and pixel inset. Inside
/// a tall paragraph keep the byte at the start of the first visible line
/// instead. No block scan, text allocation or deferred work on ordinary input.
#[derive(Clone, Copy)]
pub(super) struct ProseAnchor {
    version: u64,
    top: gpui::ListOffset,
    run: usize,
    offset: usize,
    y: Pixels,
    size: Size<Pixels>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn track_prose_anchor(
    entity: &Entity<MarkionApp>,
    index: usize,
    run: usize,
    preview: bool,
    bounds: Bounds<Pixels>,
    layout: &gpui::TextLayout,
    w: &mut Window,
    cx: &mut App,
) {
    let app = entity.read(cx);
    let Some(tab) = app.active_tab().document_tab() else {
        return;
    };
    let list = if preview {
        &tab.preview_list
    } else {
        &tab.visual_list
    };
    let viewport = list.viewport_bounds();
    if bounds.top() > viewport.top()
        || bounds.bottom() <= viewport.top()
        || bounds.size.height < px(40.)
    {
        return;
    }
    let top = list.logical_scroll_top();
    if top.item_ix != index
        || top.offset_in_item <= px(1.)
        || tab.marked_range.is_some()
        || tab.visual_cursor_reveal_pending
    {
        return;
    }
    let store = &tab.reflow[usize::from(preview)];
    let owner = app.active_document_target();
    let offset = preview::preview_index_for_position(
        layout,
        point(bounds.left() + px(0.1), viewport.top() + px(1.)),
    );
    let Some(pos) = layout.position_for_index(offset) else {
        return;
    };
    let old = store.replace(Some(ProseAnchor {
        version: owner.1,
        top,
        run,
        offset,
        y: pos.y - viewport.top(),
        size: bounds.size,
    }));
    let Some(old) = old.filter(|old| {
        old.version == owner.1 && old.run == run && old.top == top && old.size != bounds.size
    }) else {
        return;
    };
    let Some(point) = layout.position_for_index(old.offset) else {
        return;
    };
    let correction = point.y - viewport.top() - old.y;
    if correction.abs() <= px(1.) {
        return;
    }
    let mode = app.rendered_view_mode();
    let entity = entity.downgrade();
    // Commit after paint, before the next frame is requested. Waiting for
    // another frame can leave a settled (especially idle) window uncorrected.
    w.defer(cx, move |_, cx| {
        let _ = entity.update(cx, |app, cx| {
            if app.active_tab().is_image()
                || app.active_document_target() != owner
                || app.rendered_view_mode() != mode
            {
                return;
            }
            let tab = app.active_tab();
            let list = if preview {
                &tab.preview_list
            } else {
                &tab.visual_list
            };
            if list.logical_scroll_top() == top
                && tab.marked_range.is_none()
                && !tab.visual_cursor_reveal_pending
                && tab.reflow[usize::from(preview)]
                    .get()
                    .is_some_and(|a| a.size == bounds.size && a.run == run && a.top == top)
            {
                list.scroll_to(gpui::ListOffset {
                    item_ix: index,
                    offset_in_item: (top.offset_in_item + correction).max(px(0.)),
                });
                cx.notify()
            }
        });
    });
}
/// Shared host adapter for operations owned by a secondary panel. The
/// renderer never sees the command or decides whether an operation is safe.
pub(super) fn panel_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    state: markion_ui::State,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
    run: impl Fn(&mut MarkionApp, &mut Window, &mut Context<MarkionApp>) + 'static,
) -> Stateful<Div> {
    let colors = palette.controls();
    let callback = Rc::new(cx.listener(move |a, _: &(), w, cx| {
        if !state.disabled {
            run(a, w, cx);
        }
        cx.stop_propagation();
    }));
    let access = callback.clone();
    let key = callback.clone();
    let enter = callback.clone();
    control::button(id, colors, label, state)
        .px_2()
        .border_1()
        .border_color(colors.edge)
        .when(!state.disabled, |v| {
            v.focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_color(colors.focus))
                .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
                    access(&(), w, cx)
                })
                .on_mouse_up(MouseButton::Left, move |_, w, cx| callback(&(), w, cx))
                .on_action(move |_: &InsertNewline, w, cx| enter(&(), w, cx))
                .on_action(|_: &Indent, w, cx| {
                    w.focus_next(cx);
                    cx.stop_propagation()
                })
                .on_action(|_: &Outdent, w, cx| {
                    w.focus_prev(cx);
                    cx.stop_propagation()
                })
                .on_key_down(move |e, w, cx| match e.keystroke.key.as_str() {
                    "space" | "enter" => key(&(), w, cx),
                    "tab" => {
                        if e.keystroke.modifiers.shift {
                            w.focus_prev(cx)
                        } else {
                            w.focus_next(cx)
                        }
                        cx.stop_propagation()
                    }
                    _ => {}
                })
        })
}

type MenuHandler = Rc<dyn Fn(&mut Window, &mut App)>;
struct NavigationRow {
    parent: bool,
    activate: MenuHandler,
    bounds: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
}
/// Only the frontmost application menu registers commands. The render pass
/// replaces closures and bounds, retaining just the current item per layer.
#[derive(Default)]
pub(super) struct MenuNavigation {
    rows: RefCell<Vec<NavigationRow>>,
    layer: (Option<AppMenu>, u8),
    selected: Option<usize>,
    previous: Option<usize>,
    pub(super) scroll: ScrollHandle,
    pub(super) viewport: Size<Pixels>,
}
impl MenuNavigation {
    pub(super) fn register(
        &self,
        parent: bool,
        activate: MenuHandler,
        bounds: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    ) -> bool {
        let mut rows = self.rows.borrow_mut();
        let index = rows.len();
        rows.push(NavigationRow {
            parent,
            activate,
            bounds,
        });
        self.selected == Some(index)
    }
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }
}
impl MarkionApp {
    pub(super) fn menu_depth(&self) -> u8 {
        if self.open_recent_submenu_open {
            1
        } else if self.backup_sync_submenu_open {
            2
        } else if self.advanced_git_submenu_open {
            3
        } else if self.format_images_submenu_open {
            4
        } else {
            0
        }
    }
    pub(super) fn begin_menu_frame(&mut self, viewport: Size<Pixels>) {
        self.menu_navigation.viewport = viewport;
        let layer = (self.active_menu, self.menu_depth());
        let nav = &mut self.menu_navigation;
        if layer != nav.layer {
            if layer.1 > 0 && nav.layer.1 == 0 {
                nav.previous = nav.selected;
            }
            nav.selected = if layer.1 == 0 && layer.0 == nav.layer.0 {
                nav.previous.take()
            } else {
                None
            };
            nav.layer = layer;
            nav.scroll = ScrollHandle::new();
        }
        nav.rows.get_mut().clear();
    }
    pub(super) fn menu_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.active_menu else {
            return false;
        };
        let depth = self.menu_depth();
        if matches!(key, "left" | "escape") {
            if depth > 0 {
                self.close_file_submenus(cx);
                self.format_images_submenu_open = false;
            } else if key == "left" && self.compact_interface && menu != AppMenu::All {
                self.active_menu = Some(AppMenu::All);
            } else if key == "left" && menu != AppMenu::All {
                self.hover_menu(MENU_BAR_CATEGORIES[(menu.index() + 6) % 7].0, cx);
            } else {
                self.dismiss_application_menu();
                w.focus(&self.focus_handle, cx);
            }
            cx.notify();
            return true;
        }
        let nav = &mut self.menu_navigation;
        if nav.layer != (Some(menu), depth) {
            return true;
        }
        let rows = nav.rows.borrow();
        if rows.is_empty() {
            return true;
        }
        if matches!(key, "up" | "down") {
            let forward = key == "down";
            nav.selected = markion_ui::menu::next(
                &rows,
                nav.selected
                    .unwrap_or(if forward { rows.len() - 1 } else { 0 }),
                forward,
                |_| true,
            );
            if let Some(bounds) = nav.selected.and_then(|i| rows[i].bounds.get()) {
                let viewport = nav.scroll.bounds();
                let offset = nav.scroll.offset();
                let y = f32::from(bounds.top() - viewport.top() - offset.y);
                let target = markion_ui::menu::reveal(
                    f32::from(-offset.y),
                    viewport.size.height.into(),
                    y - 7. ..y + f32::from(bounds.size.height) + 7.,
                );
                nav.scroll.set_offset(point(offset.x, -px(target)));
            }
            cx.notify();
        } else if let Some(row) = nav.selected.and_then(|i| rows.get(i)) {
            if key == "right" && !row.parent {
                drop(rows);
                if depth == 0 && menu != AppMenu::All {
                    self.hover_menu(MENU_BAR_CATEGORIES[(menu.index() + 1) % 7].0, cx);
                }
            } else {
                let run = row.activate.clone();
                let owner = cx.weak_entity();
                w.defer(cx, move |w, cx| {
                    if owner.upgrade().is_some_and(|app| {
                        app.read(cx).active_menu == Some(menu) && app.read(cx).menu_depth() == depth
                    }) {
                        run(w, cx);
                    }
                });
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn direct_read_aligns_once_and_manual_scroll_wins_over_a_late_parse(cx: &mut TestAppContext) {
        let source = "春天 morning\n\n".repeat(180);
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut a = MarkionApp::new(cx);
            a.tabs = vec![EditorTab::new(MarkdownDocument::from_text(&source))];
            a.active_tab = 0;
            a.view_mode = ViewMode::VisualEdit;
            a
        });
        cx.simulate_resize(size(px(920.), px(580.)));
        cx.run_until_parked();
        app.update(cx, |a, cx| {
            a.active_tab().visual_list.scroll_to(gpui::ListOffset {
                item_ix: 62,
                offset_in_item: px(4.),
            });
            cx.notify();
        });
        cx.run_until_parked();
        let expected = app.update(cx, |a, cx| {
            let tab = a.active_tab();
            let top = tab.visual_list.logical_scroll_top();
            let offset = tab.visual_list_blocks[top.item_ix].source_range.start;
            assert!(offset > 0);
            a.toggle_direct_read(cx);
            offset
        });
        cx.run_until_parked();
        app.update(cx, |a, cx| {
            let tab = a.active_tab();
            let top = tab.preview_list.logical_scroll_top();
            assert_eq!(
                tab.preview_list_blocks[top.item_ix].source_range().start,
                expected
            );
            assert!(a.reading_origin.as_ref().unwrap().entry.is_none());
            a.toggle_direct_read(cx);
            a.toggle_direct_read(cx);
            let v = a.active_tab().document.version();
            a.active_tab_mut().preview_reflects_version = None;
            a.align_read_entry();
            assert!(a.reading_origin.as_ref().unwrap().entry.is_some());
            a.mark_sync_scroll_driver(PaneScrollTarget::Preview);
            a.active_tab()
                .preview_list
                .scroll_to(gpui::ListOffset::default());
            a.active_tab_mut().preview_reflects_version = Some(v);
            a.align_read_entry();
            assert_eq!(a.active_tab().preview_list.logical_scroll_top().item_ix, 0);
            a.toggle_direct_read(cx);
            let tab = a.active_tab();
            let top = tab.visual_list.logical_scroll_top();
            assert_eq!(
                tab.visual_list_blocks[top.item_ix].source_range.start,
                expected
            );
            assert_eq!(tab.document.text(), source);
            assert!(tab.undo_stack.is_empty());
        });
    }

    #[gpui::test]
    fn read_roundtrip_respects_origin_navigation_and_stale_versions(cx: &mut TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update_in(cx, |app, window, cx| {
            let source = "春天 morning\n\n## Second\n\n**rich** words";
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(source))];
            app.active_tab = 0;
            for mode in [ViewMode::VisualEdit, ViewMode::Edit, ViewMode::Split] {
                app.set_view_mode(mode, cx);
                app.active_tab_mut().selected_range = 0..6;
                app.active_tab_mut().selection_reversed = true;
                let version = app.active_tab().document.version();
                app.toggle_direct_read(cx);
                assert_eq!(app.rendered_view_mode(), ViewMode::Read);
                app.toggle_direct_read(cx);
                assert_eq!(app.rendered_view_mode(), mode);
                assert_eq!(app.active_tab().selected_range, 0..6);
                assert!(app.active_tab().selection_reversed);
                app.toggle_direct_read(cx);
                let heading = source.find("##").unwrap();
                app.navigate_to_outline_heading(heading, cx);
                app.toggle_direct_read(cx);
                assert_eq!(app.active_tab().cursor_offset(), heading);
                app.toggle_direct_read(cx);
                let blocks = app.active_tab().document.preview_blocks_shared();
                app.active_tab_mut().sync_preview_list(&blocks);
                app.active_tab_mut().preview_reflects_version = Some(version);
                let caret = PreviewCaret {
                    block_index: 0,
                    run_id: PreviewTextRunId::Body,
                    offset: 6,
                };
                assert_eq!(exact_prose_offset(source, &blocks, caret), Some(6));
                assert_eq!(
                    exact_prose_offset(source, &blocks, PreviewCaret { offset: 1, ..caret }),
                    None
                );
                let last = blocks.len() - 1;
                assert_eq!(
                    exact_prose_offset(
                        source,
                        &blocks,
                        PreviewCaret {
                            block_index: last,
                            ..caret
                        }
                    ),
                    None
                );
                app.show_preview_context_menu(point(px(20.), px(80.)), None, cx);
                app.set_read_edit_target(caret);
                app.edit_here(window, cx);
                assert_eq!(app.rendered_view_mode(), mode);
                assert_eq!(app.active_tab().selected_range, 6..6);
                assert!(app.active_tab().undo_stack.is_empty());
                assert_eq!(version, app.active_tab().document.version());
            }
            app.toggle_direct_read(cx);
            app.show_preview_context_menu(point(px(20.), px(80.)), None, cx);
            app.set_read_edit_target(PreviewCaret {
                block_index: 0,
                run_id: PreviewTextRunId::Body,
                offset: 6,
            });
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("other"))];
            app.edit_here(window, cx);
            assert_eq!(app.rendered_view_mode(), ViewMode::Read);
            assert_eq!(app.active_tab().selected_range, 0..0);
        })
    }

    #[gpui::test]
    fn page_width_preview_is_isolated_and_full_retains_custom(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |a, cx| {
            a.preferences_path = dir.path().join("config.toml");
            a.mode_panel = true;
            a.reading_measure = Some(47);
            a.preview_adaptive_width = false;
            let source_size = a.editor_font_size;
            let rendered = a.rendered_font_size;
            a.preview_width(
                PageWidth {
                    full: false,
                    measure: None,
                },
                cx,
            );
            assert_eq!(a.reading_width(), 800.);
            a.preview_width(
                PageWidth {
                    full: false,
                    measure: Some(44),
                },
                cx,
            );
            assert_eq!(a.reading_width(), 44. * f32::from(rendered));
            a.close_mode_panel();
            assert!(!a.preferences_path.exists());
            assert_eq!(a.reading_width(), 47. * f32::from(rendered));
            a.mode_panel = true;
            a.preview_width(
                PageWidth {
                    full: true,
                    measure: Some(47),
                },
                cx,
            );
            a.apply_width(cx);
            assert!(a.preferences_path.exists());
            assert_eq!(a.reading_measure, Some(47));
            assert!(a.preview_adaptive_width);
            assert_eq!(
                (a.editor_font_size, a.rendered_font_size),
                (source_size, rendered)
            );
        })
    }
}

#[cfg(test)]
mod reflow_tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn tall_paragraph_keeps_the_first_visible_line_during_resize(cx: &mut TestAppContext) {
        let source = "潮汐 tide and time 123 ".repeat(500);
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut a = MarkionApp::new(cx);
            a.tabs = vec![EditorTab::new(MarkdownDocument::from_text(&source))];
            a.active_tab = 0;
            a.sidebar_visible = false;
            a.outline_visible = false;
            a.view_mode = ViewMode::VisualEdit;
            a.preview_adaptive_width = true;
            a
        });
        cx.simulate_resize(size(px(990.), px(550.)));
        cx.run_until_parked();
        app.update(cx, |a, cx| {
            a.active_tab().visual_list.scroll_to(gpui::ListOffset {
                item_ix: 0,
                offset_in_item: px(450.),
            });
            cx.notify();
        });
        cx.run_until_parked();
        let read = |a: &MarkionApp| a.active_tab().reflow[0].get().expect("first painted line");
        let before = app.read_with(cx, |a, _| read(a));
        cx.simulate_resize(size(px(620.), px(550.)));
        cx.run_until_parked();
        let after = app.read_with(cx, |a, _| read(a));
        assert!(
            after.offset.abs_diff(before.offset) <= 92,
            "before={} after={} top {:?} to {:?}",
            before.offset,
            after.offset,
            before.top,
            after.top
        );
        app.update(cx, |a, cx| {
            a.active_tab().visual_list.scroll_to(gpui::ListOffset {
                item_ix: 0,
                offset_in_item: px(1000.),
            });
            cx.notify();
        });
        cx.run_until_parked();
        app.read_with(cx, |a, _| {
            assert_eq!(
                a.active_tab()
                    .visual_list
                    .logical_scroll_top()
                    .offset_in_item,
                px(1000.)
            )
        });
    }
}
