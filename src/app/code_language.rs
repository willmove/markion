//! Language choices for the source-backed Visual Edit fence header.
use super::*;
use crate::ui::icon::{Icon, icon};
use ai_input::{AiInput, InputDown, InputEnter, InputUp};

/// Grammar names can include spaces, but a fence field owns only one token.
/// The empty choice represents plain text.
fn languages() -> &'static [&'static str] {
    static LANGUAGES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    LANGUAGES.get_or_init(|| {
        let mut choices = markion::supported_highlight_languages()
            .iter()
            .copied()
            .filter(|name| !name.contains(['`', '~']) && !name.contains(char::is_whitespace))
            .chain(["", "mermaid"])
            .collect::<Vec<_>>();
        choices.sort_unstable();
        choices.dedup();
        choices
    })
}

#[derive(Clone)]
pub(super) struct LanguageTarget {
    document: (DocumentInstanceId, u64),
    block_id: VisualBlockId,
    range: Range<usize>,
}

impl LanguageTarget {
    pub(super) fn new(
        app: &MarkionApp,
        block_id: VisualBlockId,
        field: &VisualEditorField,
    ) -> Self {
        Self {
            document: app.active_document_target(),
            block_id,
            range: field.source_range.clone(),
        }
    }

    fn current(&self, app: &MarkionApp) -> bool {
        !app.active_tab().is_image()
            && app.rendered_view_mode() == ViewMode::VisualEdit
            && app.active_document_target() == self.document
    }

    fn edit(&self, app: &MarkionApp, token: &str) -> Option<BlockEdit> {
        if !self.current(app) {
            return None;
        }
        let doc = &app.active_tab().document;
        let text = doc.text();
        // Removing just the first token would promote an option to language.
        let token = if token.is_empty()
            && text[self.range.end..]
                .lines()
                .next()
                .is_some_and(|tail| !tail.trim().is_empty())
        {
            "text"
        } else {
            token
        };
        let edit = doc.direct_visual_block_edit(self.range.clone(), token)?;
        if edit.block_id != self.block_id
            || edit.field.kind != VisualEditorFieldKind::CodeInfo
            || edit.field.source_range != self.range
            || edit.replacement == text[self.range.clone()]
            || !doc.validate_visual_block_edit(&edit)
        {
            return None;
        }
        Some(BlockEdit {
            document_version: edit.document_version,
            range: edit.range,
            replacement: edit.replacement,
            selection_after: edit.selection_after,
        })
    }
}

pub(super) struct LanguageMenu {
    target: LanguageTarget,
    anchor: Bounds<Pixels>,
    input: Entity<AiInput>,
    rows: gpui::UniformListScrollHandle,
    current_token: SharedString,
    query: String,
    choices: Vec<SharedString>,
    selected: usize,
}

impl LanguageMenu {
    pub(super) fn belongs_to(&self, block_id: VisualBlockId) -> bool {
        self.target.block_id == block_id
    }

    pub(super) fn current(&self, app: &MarkionApp) -> bool {
        self.target.current(app)
    }

    fn filter(&mut self, query: &str) {
        self.query = query.to_owned();
        let token = query.trim();
        self.choices.clear();
        if token.is_empty() {
            self.choices
                .extend(languages().iter().copied().map(SharedString::from));
            // Enter with no query preserves custom names and authored casing.
            self.selected = match self
                .choices
                .iter()
                .position(|name| self.current_token.eq_ignore_ascii_case(name))
            {
                Some(index) => {
                    self.choices[index] = self.current_token.clone();
                    index
                }
                None => {
                    self.choices.insert(1, self.current_token.clone());
                    1
                }
            };
            self.rows
                .scroll_to_item(self.selected, gpui::ScrollStrategy::Center);
            return;
        }
        let needle = token.to_lowercase();
        // Enter accepts the typed identifier even for custom syntax and aliases.
        if !token.contains(char::is_whitespace) && !token.contains('`') && !token.starts_with('~') {
            self.choices.push(token.to_owned().into());
        }
        self.choices.extend(
            languages()
                .iter()
                .copied()
                .filter(|name| name.contains(&needle) && *name != needle)
                .map(SharedString::from),
        );
        self.selected = 0;
        if !self.choices.is_empty() {
            self.rows.scroll_to_item(0, gpui::ScrollStrategy::Top);
        }
    }
}

impl MarkionApp {
    pub(super) fn toggle_language_menu(
        &mut self,
        target: LanguageTarget,
        anchor: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .code_language_menu
            .as_ref()
            .is_some_and(|m| m.belongs_to(target.block_id))
        {
            self.close_language_menu(window, cx);
            return;
        }
        if !target.current(self) || self.active_tab().marked_range.is_some() {
            return;
        }
        self.dismiss_visual_block_menu();
        self.dismiss_application_menu();
        self.search_focus = None;
        self.search_control_focus = None;
        self.file_tree_query_focused = false;
        let input = cx.new(|cx| AiInput::new("", false, false, cx));
        cx.observe(&input, |app, input, cx| {
            let query = input.read(cx).text();
            if let Some(menu) = &mut app.code_language_menu
                && menu.input == input
                && query != menu.query
            {
                menu.filter(query);
                cx.notify();
            }
        })
        .detach();
        window.focus(&input.focus_handle(cx), cx);
        let mut menu = LanguageMenu {
            current_token: self.active_tab().document.text()[target.range.clone()]
                .to_owned()
                .into(),
            target,
            anchor,
            input,
            rows: gpui::UniformListScrollHandle::new(),
            choices: Vec::new(),
            query: String::new(),
            selected: 0,
        };
        menu.filter("");
        self.code_language_menu = Some(menu);
        cx.notify();
    }

    pub(super) fn close_language_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = self.code_language_menu.take() {
            if menu.input.focus_handle(cx).is_focused(window) {
                window.focus(&self.focus_handle, cx);
            }
            cx.notify();
        }
    }

    fn step_language(&mut self, delta: isize, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if let Some(menu) = &mut self.code_language_menu
            && !menu.choices.is_empty()
            && menu.input.read(cx).field.marked_range.is_none()
        {
            menu.selected =
                (menu.selected as isize + delta).rem_euclid(menu.choices.len() as isize) as usize;
            menu.rows
                .scroll_to_item(menu.selected, gpui::ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    fn choose_language(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &self.code_language_menu else {
            return;
        };
        let Some(token) = menu.choices.get(index) else {
            return;
        };
        if menu.input.read(cx).field.marked_range.is_some() {
            return;
        }
        let edit = menu.target.edit(self, token);
        self.close_language_menu(window, cx);
        if let Some(edit) = edit {
            self.apply_exact_block_edit(edit, self.tr(Msg::StatusEditing).into(), cx);
        }
    }

    fn language_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let menu = self.code_language_menu.as_ref().unwrap();
        let token = &menu.choices[index];
        let label = if token.is_empty() {
            self.tr(Msg::CodePlainText).into()
        } else if index == 0 && languages().binary_search(&token.as_ref()).is_err() {
            tf(self.language, Msg::CodeUseLanguage, &[token]).into()
        } else {
            token.clone()
        };
        let palette = self.chrome_item_palette(self.palette());
        let selected = index == menu.selected;
        div()
            .id(("code-language-option", index))
            .debug_selector(move || format!("code-language-option-{index}"))
            .w_full()
            .h(px(26.))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded_sm()
            .cursor_pointer()
            .when(selected, |s| {
                s.bg(palette.active_bg).text_color(palette.active_text)
            })
            .hover(move |s| {
                s.bg(palette.control_hover_bg)
                    .text_color(palette.control_hover_text)
            })
            .child(div().min_w_0().flex_1().truncate().child(label))
            .when(menu.current_token.eq_ignore_ascii_case(token), |row| {
                row.child(icon(
                    Icon::Check,
                    14.,
                    if selected {
                        palette.active_text
                    } else {
                        palette.text
                    },
                ))
            })
            .on_click(cx.listener(move |app, _, window, cx| {
                cx.stop_propagation();
                app.choose_language(index, window, cx);
            }))
    }
}

pub(super) fn overlay(
    menu: &LanguageMenu,
    app: &MarkionApp,
    window: &Window,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let entity = cx.entity();
    let anchor = menu.anchor;
    let count = menu.choices.len();
    let height = (window.viewport_size().height * 0.45)
        .min(px(260.))
        .min(px(26. * count as f32));
    let panel = palette_controls::panel(palette, "code-language-menu")
        .w(px(232.))
        .p_1()
        .gap_1()
        .text_size(px(13.))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down_out(cx.listener(move |app, event: &MouseDownEvent, window, cx| {
            if !anchor.contains(&event.position) {
                app.close_language_menu(window, cx);
            }
        }))
        .capture_action(cx.listener(|app, _: &InputDown, _, cx| app.step_language(1, cx)))
        .capture_action(cx.listener(|app, _: &InputUp, _, cx| app.step_language(-1, cx)))
        .capture_action(cx.listener(|app, _: &InputEnter, window, cx| {
            cx.stop_propagation();
            if let Some(menu) = &app.code_language_menu {
                app.choose_language(menu.selected, window, cx);
            }
        }))
        .on_action(cx.listener(|app, _: &ClearFileTreeSearch, window, cx| {
            cx.stop_propagation();
            if app
                .code_language_menu
                .as_ref()
                .is_some_and(|m| m.input.read(cx).field.marked_range.is_none())
            {
                app.close_language_menu(window, cx);
            }
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .h(px(36.))
                .rounded_sm()
                .bg(palette.surface_bg)
                .child(icon(Icon::Search, 14., palette.muted))
                .child(
                    div()
                        .relative()
                        .min_w_0()
                        .flex_1()
                        .h(px(36.))
                        .pt(px(8.))
                        .overflow_hidden()
                        .when(menu.query.is_empty(), |field| {
                            field.child(
                                div()
                                    .absolute()
                                    .top(px(8.))
                                    .left(px(3.))
                                    .right_0()
                                    .truncate()
                                    .line_height(px(20.))
                                    .text_color(palette.muted)
                                    .child(app.tr(Msg::CodeLanguageHint)),
                            )
                        })
                        .child(menu.input.clone()),
                ),
        )
        .when(count > 0, |panel| {
            panel.child(
                gpui::uniform_list("code-language-list", count, move |range, _, cx| {
                    entity.update(cx, |app, cx| {
                        range.map(|i| app.language_row(i, cx)).collect::<Vec<_>>()
                    })
                })
                .track_scroll(&menu.rows)
                .w_full()
                .h(height),
            )
        });
    anchored()
        .anchor(gpui::Anchor::TopRight)
        .attach(anchor, gpui::Anchor::BottomRight)
        .offset(point(px(0.), px(3.)))
        .snap_to_window_with_margin(px(6.))
        .child(panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext};

    fn setup<'a>(
        source: &str,
        cx: &'a mut TestAppContext,
    ) -> (Entity<MarkionApp>, &'a mut VisualTestContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(source))];
            app.view_mode = ViewMode::VisualEdit;
            app.sidebar_visible = false;
            app.active_tab_mut().selected_range = 3..3;
            app
        });
        cx.update(|window, cx| {
            bind_app_keys(cx, &BTreeMap::new());
            window.focus(&app.read(cx).focus_handle.clone(), cx);
            window.activate_window();
        });
        cx.run_until_parked();
        (app, cx)
    }

    fn click(cx: &mut VisualTestContext, id: &'static str) {
        let bounds = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(bounds.center(), Modifiers::none());
        cx.run_until_parked();
    }

    #[test]
    fn choices_are_unique_single_tokens() {
        let tokens = languages();
        assert_eq!(tokens[0], "");
        assert!(tokens.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(
            tokens
                .iter()
                .all(|name| !name.contains(char::is_whitespace) && !name.contains('`'))
        );
        for token in ["c++", "python", "javascript", "rust", "mermaid", "mmd"] {
            assert!(tokens.contains(&token), "{token}");
        }
    }

    #[gpui::test]
    fn menu_replaces_only_the_token_and_rejects_stale_targets(cx: &mut TestAppContext) {
        let source = "~~~~  rust  title=图表\r\n  flowchart TD\r\n  A --> B\r\n~~~~";
        let (app, cx) = setup(source, cx);
        click(cx, "visual-code-languages-0");
        let target = app.update(cx, |app, _| {
            let target = app.code_language_menu.as_ref().unwrap().target.clone();
            assert_eq!(target.edit(app, "").unwrap().replacement, "text");
            assert!(target.edit(app, "rust").is_none());
            target
        });
        cx.simulate_input("merm");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), source);
            assert_eq!(
                app.code_language_menu.as_ref().unwrap().choices[1].as_ref(),
                "mermaid"
            );
        });
        click(cx, "code-language-option-1");
        app.update(cx, |app, _| {
            assert!(app.code_language_menu.is_none());
            assert!(target.edit(app, "json").is_none());
            let tab = app.active_tab();
            assert_eq!(tab.document.text(), source.replace("rust", "mermaid"));
            assert_eq!(tab.undo_stack.len(), 1);
            let blocks = tab.document.visual_blocks_shared();
            let VisualBlockKind::CodeBlock { language, .. } = &blocks[0].kind else {
                panic!()
            };
            assert!(diagram_backend_id(language.as_deref()).is_some());
        });
        cx.dispatch_action(Undo);
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), source);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(source))];
            assert!(target.edit(app, "json").is_none());
        });
    }

    #[gpui::test]
    fn bare_fence_supports_direct_input_and_custom_menu_input(cx: &mut TestAppContext) {
        let source = "```\nhello\n```";
        let (app, cx) = setup(source, cx);
        click(cx, "visual-code-languages-0");
        cx.simulate_input("my-dsl");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), "```my-dsl\nhello\n```");
            assert!(app.code_language_menu.is_none());
        });
        click(cx, "visual-code-languages-0");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), "```my-dsl\nhello\n```");
            assert_eq!(app.active_tab().undo_stack.len(), 1);
        });
        cx.dispatch_action(Undo);
        cx.run_until_parked();
        click(cx, "visual-code-info-chip-0");
        cx.simulate_input("j`s on");
        app.update(cx, |app, _| {
            assert!(app.code_language_menu.is_none());
            assert_eq!(app.active_tab().document.text(), "```json\nhello\n```");
        });
    }

    #[gpui::test]
    fn keyboard_picks_filtered_languages_and_clears_a_label(cx: &mut TestAppContext) {
        let source = "```\nexample\n```";
        let (app, cx) = setup(source, cx);
        click(cx, "visual-code-languages-0");
        cx.simulate_input("pyth");
        cx.simulate_keystrokes("down enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), "```python\nexample\n```");
        });
        click(cx, "visual-code-languages-0");
        let menu = cx.debug_bounds("code-language-menu").unwrap();
        cx.simulate_event(ScrollEvent {
            source: gpui::ScrollSource::Pointer,
            position: menu.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(10000.))),
            ..Default::default()
        });
        cx.run_until_parked();
        click(cx, "code-language-option-0");
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), source)
        });
    }

    #[gpui::test]
    fn scrolling_and_dismissal_do_not_edit_the_document(cx: &mut TestAppContext) {
        let source = "```\nexample\n```\n\nafter";
        let (app, cx) = setup(source, cx);
        let (version, blocks) = app.update(cx, |app, _| {
            (
                app.active_document_target(),
                app.active_tab().document.visual_blocks_shared(),
            )
        });
        click(cx, "visual-code-languages-0");
        let menu = cx.debug_bounds("code-language-menu").unwrap();
        cx.simulate_event(ScrollEvent {
            source: gpui::ScrollSource::Pointer,
            position: menu.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-500.))),
            ..Default::default()
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("code-language-menu").is_some());
        assert!(cx.debug_bounds("code-language-option-0").is_none());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.debug_bounds("code-language-menu").is_none());
        click(cx, "visual-code-languages-0");
        click(cx, "visual-code-surface-0");
        assert!(cx.debug_bounds("code-language-menu").is_none());
        click(cx, "visual-code-languages-0");
        for mode in [ViewMode::Read, ViewMode::Split] {
            app.update(cx, |app, cx| {
                assert_eq!(app.active_document_target(), version);
                assert!(Arc::ptr_eq(
                    &app.active_tab().document.visual_blocks_shared(),
                    &blocks
                ));
                assert!(app.active_tab().undo_stack.is_empty());
                app.view_mode = mode;
                cx.notify();
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds("visual-code-languages-0").is_none());
            assert!(cx.debug_bounds("code-language-menu").is_none());
        }
    }
}
