//! The picker is a sibling of the document's action scope. Text input,
//! composition, undo and shortcuts inside the picker never target the source.
use super::*;
use ai_input::{AiInput, InputDown, InputEnter, InputUp};

#[derive(Clone)]
enum Target {
    Action(Rc<dyn gpui::Action>),
}

struct Entry {
    title: String,
    detail: String,
    keywords: String,
    target: Target,
}

impl Entry {
    fn new(title: String, detail: String, target: Target) -> Self {
        let keywords = format!("{title} {detail}").to_lowercase();
        Self {
            title,
            detail,
            keywords,
            target,
        }
    }
}

pub(super) struct Picker {
    pub(super) open: bool,
    input: Entity<AiInput>,
    previous: Option<FocusHandle>,
    rows: gpui::UniformListScrollHandle,
    query: String,
    commands: Vec<Entry>,
    matches: Vec<usize>,
    selected: usize,
}

impl Picker {
    pub(super) fn new(cx: &mut Context<MarkionApp>) -> Self {
        let input = cx.new(|cx| AiInput::new("", false, false, cx));
        cx.observe(&input, |app, input, cx| {
            let query = input.read(cx).text();
            if app.picker.open && query != app.picker.query {
                app.picker.query = query.to_owned();
                app.filter_picker();
                cx.notify();
            }
        })
        .detach();
        Self {
            open: false,
            input,
            previous: None,
            rows: gpui::UniformListScrollHandle::new(),
            query: String::new(),
            commands: Vec::new(),
            matches: Vec::new(),
            selected: 0,
        }
    }

    fn composing(&self, cx: &App) -> bool {
        self.input.read(cx).field.marked_range.is_some()
    }
    fn entries(&self) -> &[Entry] {
        &self.commands
    }
    fn entry(&self, index: usize) -> Option<&Entry> {
        self.entries().get(*self.matches.get(index)?)
    }
    fn select(&mut self, index: usize) {
        if !self.matches.is_empty() {
            self.selected = index.min(self.matches.len() - 1);
            self.rows
                .scroll_to_item(self.selected, gpui::ScrollStrategy::Center);
        }
    }
}

impl MarkionApp {
    fn collect_commands(&self, menu: Menu, w: &Window, cx: &App, entries: &mut Vec<Entry>) {
        if menu.disabled {
            return;
        }
        for item in menu.items {
            match item {
                MenuItem::Submenu(sub) => self.collect_commands(sub, w, cx, entries),
                MenuItem::Action {
                    name,
                    action,
                    disabled: false,
                    ..
                } if !action.partial_eq(&QuickOpen)
                    && (!action.partial_eq(&CancelDocxImport) || self.docx_import.is_running())
                    && w.is_action_available_in(action.as_ref(), &self.focus_handle, cx) =>
                {
                    let key = w
                        .bindings_for_action_in(action.as_ref(), &self.focus_handle)
                        .first()
                        .and_then(|b| b.keystrokes().first())
                        .map(|k| k.display(cx.platform_info().os).to_string())
                        .unwrap_or_default();
                    let detail = if key.is_empty() {
                        menu.name.to_string()
                    } else {
                        format!("{}   {key}", menu.name)
                    };
                    let alias = action.name().to_lowercase();
                    let mut entry =
                        Entry::new(name.to_string(), detail, Target::Action(Rc::from(action)));
                    entry.keywords.push(' ');
                    entry.keywords.push_str(&alias);
                    entries.push(entry);
                }
                _ => {}
            }
        }
    }

    pub(super) fn quick_open(&mut self, _: &QuickOpen, w: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_application_menu();
        if self.picker.open
            || self.preferences_panel_open
            || self.has_text_input_focus()
            || self.input_marked_len > 0
            || self.search_visible
            || self.confirming_close
            || self
                .active_tab()
                .document_tab()
                .is_some_and(|tab| tab.marked_range.is_some())
            || self.recovery_manager.is_some()
            || self.about_dialog_open
            || self.markdown_reference_open
            || self.examples_gallery.is_some()
            || self.diagram_zoom.is_some()
            || self.slash_commands.is_some()
            || self.emoji_completer.is_some()
            || self.git_ui.onboarding.is_some()
            || self.git_ui.inspection.is_some()
            || self.git_ui.conflict_surface_open
            || self.block_menu.is_some()
            || self.visual_table_menu.is_some()
        {
            return;
        }
        let mut commands = Vec::new();
        for menu in bootstrap::application_menus(self.language, self.heading_menu_max_level) {
            self.collect_commands(menu, w, cx, &mut commands);
        }
        self.close_workspace_switcher();
        self.picker.commands = commands;
        self.picker.previous = w.focused(cx);
        self.picker.open = true;
        self.picker.query = ">".into();
        self.picker.input.update(cx, |input, cx| input.set(">", cx));
        self.filter_picker();
        w.focus(&self.picker.input.read(cx).focus.clone(), cx);
        cx.notify();
    }

    fn filter_picker(&mut self) {
        let needle = self
            .picker
            .query
            .trim_start()
            .trim_start_matches('>')
            .to_lowercase();
        let terms: Vec<_> = needle.split_whitespace().collect();
        self.picker.matches = self
            .picker
            .entries()
            .iter()
            .enumerate()
            .filter(|(_, row)| terms.iter().all(|s| row.keywords.contains(s)))
            .map(|(i, _)| i)
            .collect();
        self.picker.selected = 0;
        self.picker.select(0);
    }

    fn leave_picker(&mut self, cancel: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.picker.open = false;
        let previous = self.picker.previous.take();
        let focus = if cancel {
            previous.as_ref().unwrap_or(&self.focus_handle)
        } else {
            &self.focus_handle
        };
        w.focus(focus, cx);
        self.picker.query.clear();
        self.picker.commands.clear();
        self.picker.matches.clear();
        self.picker.input.update(cx, |input, cx| input.set("", cx));
        cx.notify();
    }

    fn picker_move(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.picker.matches.len();
        if n > 0 && !self.picker.composing(cx) {
            let next = (self.picker.selected as isize + delta).rem_euclid(n as isize);
            self.picker.select(next as usize);
            cx.notify();
        }
        cx.stop_propagation();
    }

    fn confirm_picker(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if !self.picker.open || self.picker.composing(cx) {
            return;
        }
        let Some(choice) = self.picker.entry(index).map(|e| e.target.clone()) else {
            return;
        };
        self.leave_picker(false, w, cx);
        match choice {
            Target::Action(action) => {
                if w.is_action_available_in(action.as_ref(), &self.focus_handle, cx) {
                    w.dispatch_action(action.boxed_clone(), cx);
                }
            }
        }
    }

    fn picker_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let item = self.chrome_item_palette(p);
        let selected = self.picker.selected == index;
        let mut row = div()
            .id(("quick-result", index))
            .w_full()
            .h(px(40.))
            .px_3()
            .flex()
            .items_center()
            .gap_3()
            .rounded_md()
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(if selected { item.active_text } else { p.text })
            .when(selected, |s| s.bg(item.active_bg))
            .hover(move |s| s.bg(item.active_bg).text_color(item.active_text));
        if let Some(entry) = self.picker.entry(index) {
            row = row
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .child(entry.title.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .max_w(gpui::relative(0.55))
                        .truncate()
                        .text_size(px(11.))
                        .when(!selected, |s| s.text_color(p.muted))
                        .child(entry.detail.clone()),
                )
                .child(if selected { "↵" } else { "" })
                .on_click(cx.listener(move |app, _, w, cx| app.confirm_picker(index, w, cx)));
        }
        row
    }
}

pub(super) fn overlay(app: &MarkionApp, w: &Window, cx: &mut Context<MarkionApp>) -> Div {
    let p = app.palette();
    let n = app.picker.matches.len();
    let entity = cx.entity();
    let height = (f32::from(w.viewport_size().height) - 180.).clamp(80., 360.);
    let input = app.picker.input.clone();
    div()
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000052))
        .px_4()
        .pt(px(56.))
        .flex()
        .items_start()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, _, w, cx| {
                if !app.picker.composing(cx) {
                    app.leave_picker(true, w, cx);
                }
                cx.stop_propagation();
            }),
        )
        .child(
            div()
                .id("quick-open-panel")
                .debug_selector(|| "quick-open-panel".into())
                .role(gpui::Role::Dialog)
                .aria_label(app.tr(Msg::QuickOpen))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .w_full()
                .max_w(px(610.))
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded_lg()
                .shadow_lg()
                .bg(p.panel_bg)
                .border_1()
                .border_color(p.border)
                .text_color(p.text)
                .capture_action(cx.listener(|app, _: &InputDown, _, cx| app.picker_move(1, cx)))
                .capture_action(cx.listener(|app, _: &InputUp, _, cx| app.picker_move(-1, cx)))
                .on_action(cx.listener(|app, _: &Indent, _, cx| app.picker_move(1, cx)))
                .on_action(cx.listener(|app, _: &Outdent, _, cx| app.picker_move(-1, cx)))
                .on_action(cx.listener(|app, _: &PageDown, _, cx| app.picker_move(6, cx)))
                .on_action(cx.listener(|app, _: &PageUp, _, cx| app.picker_move(-6, cx)))
                .capture_action(cx.listener(|app, _: &InputEnter, w, cx| {
                    app.confirm_picker(app.picker.selected, w, cx)
                }))
                .on_action(cx.listener(|app, _: &ClearFileTreeSearch, w, cx| {
                    if !app.picker.composing(cx) {
                        app.leave_picker(true, w, cx);
                    }
                    cx.stop_propagation();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .rounded_md()
                        .border_1()
                        .border_color(p.active_text)
                        .bg(p.surface_bg)
                        .child(
                            div()
                                .text_color(p.muted)
                                .text_size(px(12.))
                                .child(app.tr(Msg::QuickOpen)),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .h(px(38.))
                                .pt(px(8.))
                                .overflow_hidden()
                                .child(input),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(p.muted)
                                .child(n.to_string()),
                        ),
                )
                .when(n == 0, |panel| {
                    panel.child(
                        div()
                            .p_3()
                            .text_size(px(13.))
                            .text_color(p.muted)
                            .child(app.tr(Msg::QuickNoMatches)),
                    )
                })
                .when(n > 0, |panel| {
                    panel.child(
                        gpui::uniform_list("quick-results", n, move |range, _, cx| {
                            entity.update(cx, |app, cx| {
                                range
                                    .map(|index| app.picker_row(index, cx))
                                    .collect::<Vec<_>>()
                            })
                        })
                        .track_scroll(&app.picker.rows)
                        .w_full()
                        .h(px(height.min(40. * n as f32))),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1()
                        .text_size(px(11.))
                        .text_color(p.muted)
                        .child(format!("> {}", app.tr(Msg::QuickCommands)))
                        .child("↑ ↓   ↵   Esc"),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn quick_open_keeps_ime_and_cancel_out_of_document(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                "中文 unchanged",
            ))];
            app.language = Language::En;
            app.view_mode = ViewMode::Edit;
            app
        });
        cx.update(|w, cx| {
            bind_app_keys(cx, &BTreeMap::new());
            w.activate_window();
            app.update(cx, |app, cx| {
                app.active_tab_mut().selected_range = 0..6;
                app.active_tab_mut().selection_reversed = true;
                w.focus(&app.focus_handle, cx);
                cx.notify();
            });
        });
        cx.run_until_parked();
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-p"
        } else {
            "ctrl-p"
        });
        cx.run_until_parked();
        let input = app.update(cx, |app, _| {
            assert!(app.picker.open);
            app.picker.input.clone()
        });
        cx.update(|w, cx| {
            input.update(cx, |i, cx| {
                EntityInputHandler::replace_and_mark_text_in_range(i, None, "zhong", None, w, cx)
            });
            app.update(cx, |app, cx| {
                app.confirm_picker(0, w, cx);
                assert!(app.picker.open);
            });
            input.update(cx, |i, cx| {
                EntityInputHandler::replace_text_in_range(i, None, "中", w, cx)
            });
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.update(|w, cx| {
            app.update(cx, |app, cx| {
                assert!(!app.picker.open);
                assert!(app.focus_handle.is_focused(w));
                assert_eq!(app.active_tab().selected_range, 0..6);
                assert!(app.active_tab().selection_reversed);
                app.quick_open(&QuickOpen, w, cx);
            });
            input.update(cx, |i, cx| i.set(">read mode", cx));
        });
        cx.run_until_parked();
        app.update(cx, |app, _| assert!(!app.picker.matches.is_empty()));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(!app.picker.open);
            assert_eq!(app.view_mode, ViewMode::Read);
            assert_eq!(app.active_tab().document.text(), "中文 unchanged");
        });
    }
}
