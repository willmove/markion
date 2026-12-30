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
            app.mode_panel = !was;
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
        let mode = if self.rendered_view_mode() == ViewMode::Read {
            if self.active_document_kind().is_diagram() {
                ViewMode::Edit
            } else {
                ViewMode::VisualEdit
            }
        } else {
            ViewMode::Read
        };
        self.set_view_mode(mode, cx);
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
            .w(px(280.).min(viewport.width - px(16.)))
            .max_h((viewport.height - px(top + 8.)).max(px(40.)))
            .overflow_y_scroll()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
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
        if self.compact_interface && viewport.width < px(620.) {
            panel = panel
                .child(root_view::menu_separator(p))
                .child(root_view::menu_action_button(
                    self.tr(Msg::Immersive),
                    None,
                    p,
                    cx.listener(|app, _, w, cx| {
                        app.mode_panel = false;
                        app.toggle_immersion(&ToggleImmersion, w, cx)
                    }),
                ))
                .child(root_view::menu_action_button(
                    self.tr(Msg::ItemPreferences),
                    None,
                    p,
                    cx.listener(|app, _, w, cx| {
                        app.mode_panel = false;
                        app.show_preferences(&ShowPreferences, w, cx)
                    }),
                ));
        }
        panel
    }
}
