//! Search only the small, localized catalog. No user values or document text.
use super::*;
use PreferencesTab::*;
use ai_input::AiInput;

const TABS: [PreferencesTab; 7] = [General, Appearance, Images, Shortcuts, Export, Editor, Ai];

fn tab_name(lang: Language, tab: PreferencesTab) -> &'static str {
    match tab {
        General => t(lang, Msg::PrefPanelTabGeneral),
        Appearance => t(lang, Msg::PrefPanelTabAppearance),
        Images => image_t(lang, ImageMsg::Tab),
        Shortcuts => t(lang, Msg::PrefPanelTabShortcuts),
        Export => t(lang, Msg::PrefPanelTabExport),
        Editor => markion::code_format_t(lang, markion::CodeFormatMsg::PrefTabEditor),
        Ai => markion::ai_i18n::ai_t(lang, markion::ai_i18n::AiMsg::Tab),
    }
}

#[derive(Clone, Copy)]
struct Hit {
    tab: PreferencesTab,
    label: &'static str,
    section: usize,
    target: Option<Msg>,
}

fn matches(lang: Language, query: &str) -> Vec<Hit> {
    use Msg::*;
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut results = vec![];
    let mut add =
        |tab, section, label: &'static str, english: &'static str, alias: &str, target| {
            let name = tab_name(lang, tab);
            let keywords = format!("{name} {label} {english} {alias}").to_lowercase();
            if needle
                .split_whitespace()
                .all(|word| keywords.contains(word))
            {
                results.push(Hit {
                    tab,
                    label,
                    section,
                    target,
                });
            }
        };
    for (tab, section, labels) in [
        (General, 0, &[PrefPanelLanguageSection][..]),
        (General, 1, &[PrefPanelInterfaceZoom]),
        (General, 2, &[PrefPanelStartupSection]),
        (
            General,
            3,
            &[
                PrefPanelCompactInterface,
                PrefPanelCompactTranslucency,
                PrefPanelFocusMode,
                PrefPanelTypewriterMode,
                PrefPanelPreviewAdaptiveWidth,
                PrefPanelHeadingMenu,
                PrefPanelPunctuationAdjacentBold,
                PrefPanelSyncScroll,
                PrefPanelShowHiddenFiles,
                PrefPanelShowCodeFiles,
                PrefPanelStableVisualInline,
                PrefPanelSelectionToolbar,
                PrefPanelSlashCommands,
                PrefPanelSingleInstance,
                PrefPanelOpenInCurrentTab,
                PrefPanelMarkdownAutoPair,
                PrefPanelSidebar,
                PrefPanelOutlinePosition,
            ],
        ),
        (General, 4, &[PrefPanelSilentSave, PrefPanelAutoSaveDelay]),
        (General, 5, &[PrefPanelAutomaticUpdateDownloads]),
        (General, 6, &[PrefPanelGitSection]),
        (Appearance, 0, &[LongForm, Measure]),
        (
            Appearance,
            1,
            &[PrefPanelThemeSection, PrefPanelFollowSystemAppearance],
        ),
        (
            Appearance,
            2,
            &[
                PrefPanelEditorFontSize,
                PrefPanelRenderedFontSize,
                PrefPanelLineSpacing,
                PrefPanelParagraphSpacing,
                PrefCompactSpacing,
                PrefVisualSourceLines,
                PrefReadOutlineFollow,
                PrefPanelEditorFontFamily,
                PrefPanelRenderedFontFamily,
            ],
        ),
        (
            Appearance,
            3,
            &[
                PrefPanelCodeFontFamily,
                PrefPanelCodeFontSize,
                PrefPanelCodeLineNumbers,
                PrefPanelCodeTheme,
                PrefPanelCodeWrap,
                PrefPanelVisualCodeFolding,
            ],
        ),
        (
            Export,
            0,
            &[PrefExportEngineSection, PrefExportPandocSection],
        ),
        (Export, 1, &[PrefExportDocxSection]),
        (Export, 2, &[PrefExportPdfSection]),
        (Shortcuts, 0, &[PrefPanelTabShortcuts]),
    ] {
        for &msg in labels {
            let alias = match msg {
                LongForm => "CJK 中文 排版 長文 typography",
                Measure => "列宽 欄寬 行长 列寬 column measure",
                PrefPanelRenderedFontSize => "正文字号 正文字號 字体大小 文字大小 body size",
                PrefPanelLineSpacing => "行高 leading",
                PrefPanelParagraphSpacing => "段距",
                PrefPanelStableVisualInline => t(lang, ItemInlineMath),
                PrefPanelGitSection => "git backup sync",
                PrefPanelInterfaceZoom => "缩放 縮放 scale",
                PrefPanelSilentSave => t(lang, PrefPanelAutoSaveSection),
                PrefExportDocxSection => "Word DOCX",
                _ => "",
            };
            add(
                tab,
                section,
                t(lang, msg),
                t(Language::En, msg),
                alias,
                Some(msg),
            );
        }
    }
    for (i, msg) in [ImageMsg::Policies, ImageMsg::Resources, ImageMsg::Provider]
        .into_iter()
        .enumerate()
    {
        add(
            Images,
            i,
            image_t(lang, msg),
            image_t(Language::En, msg),
            match i {
                0 => "clipboard 粘贴 粘貼",
                1 => "folder 目录 目錄",
                _ => "PicGo upload 上传 上傳",
            },
            None,
        );
    }
    for msg in [
        markion::CodeFormatMsg::PrefFormatOnPaste,
        markion::CodeFormatMsg::PrefFormatterConfiguration,
    ] {
        add(
            Editor,
            0,
            markion::code_format_t(lang, msg),
            markion::code_format_t(Language::En, msg),
            "JSON Rust prettier",
            None,
        );
    }
    add(
        Ai,
        0,
        tab_name(lang, Ai),
        "AI Agent",
        "model provider api key 模型 密钥 金鑰",
        None,
    );
    results.sort_by_key(|hit| !hit.label.to_lowercase().contains(&needle));
    results
}

pub(super) struct PreferenceSearch {
    input: Entity<AiInput>,
    selected: usize,
    results: ScrollHandle,
    pub(super) tabs: ScrollHandle,
    query: String,
    target: Option<(Msg, gpui::ScrollAnchor)>,
}

impl PreferenceSearch {
    pub(super) fn new(cx: &mut Context<MarkionApp>) -> Self {
        let input = cx.new(|cx| AiInput::new("", false, false, cx));
        cx.observe(&input, |app, input, cx| {
            let search = &mut app.preference_search;
            let query = input.read(cx).text();
            if search.query != query {
                search.query = query.to_owned();
                search.selected = 0;
                search.results.set_offset(Point::default());
                cx.notify();
            }
        })
        .detach();
        Self {
            input,
            selected: 0,
            results: ScrollHandle::new(),
            tabs: ScrollHandle::new(),
            query: String::new(),
            target: None,
        }
    }

    pub(super) fn is_active(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub(super) fn reset(&mut self, cx: &mut Context<MarkionApp>) {
        self.target = None;
        self.selected = 0;
        self.query.clear();
        self.input.update(cx, |i, cx| i.set("", cx));
    }
}

impl MarkionApp {
    pub(super) fn locate_preference(&self, key: Msg, row: Div) -> AnyElement {
        if let Some((target, anchor)) = &self.preference_search.target
            && *target == key
        {
            row.id("located-setting")
                .anchor_scroll(Some(anchor.clone()))
                .debug_selector(|| "located-setting".into())
                .bg(self.palette().active_bg)
                .rounded_md()
                .into_any_element()
        } else {
            row.into_any_element()
        }
    }

    pub(super) fn focus_preference_search(&self, w: &mut Window, cx: &mut Context<Self>) {
        w.focus(&self.preference_search.input.read(cx).focus.clone(), cx);
        cx.notify();
    }
    pub(super) fn dismiss_preference_search(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self
            .preference_search
            .input
            .read(cx)
            .field
            .marked_range
            .is_some()
        {
            return true;
        }
        if self.preference_search.query.is_empty() {
            return false;
        }
        self.preference_search.reset(cx);
        self.focus_preference_search(w, cx);
        true
    }

    pub(super) fn preference_tab_changed(&mut self) {
        self.preference_search.target = None;
        if let Some(index) = TABS.iter().position(|&tab| tab == self.preferences_tab) {
            self.preference_search.tabs.scroll_to_item(index);
        }
    }

    pub(super) fn preference_tab_key(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preference_search.is_active() {
            self.step_result(forward, cx);
        } else if self.preferences_panel_focus.is_focused(window) {
            if forward {
                self.focus_preference_search(window, cx);
            } else {
                self.step_preference_tab(false, cx);
            }
        } else {
            window.focus(&self.preferences_panel_focus, cx);
            cx.notify();
        }
        cx.stop_propagation();
    }

    pub(super) fn step_preference_tab(&mut self, forward: bool, cx: &mut Context<Self>) {
        let index = TABS
            .iter()
            .position(|&tab| tab == self.preferences_tab)
            .unwrap_or_default();
        self.select_preferences_tab(
            TABS[(index + if forward { 1 } else { TABS.len() - 1 }) % TABS.len()],
            cx,
        );
    }

    fn step_result(&mut self, forward: bool, cx: &mut Context<Self>) {
        let search = &mut self.preference_search;
        let n = matches(self.language, &search.query).len();
        if n > 0 && search.input.read(cx).field.marked_range.is_none() {
            search.selected = (search.selected + if forward { 1 } else { n - 1 }) % n;
            search.results.scroll_to_item(search.selected);
            cx.notify();
        }
    }

    fn open_result(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self
            .preference_search
            .input
            .read(cx)
            .field
            .marked_range
            .is_some()
        {
            return;
        }
        let Some(hit) = matches(self.language, &self.preference_search.query)
            .get(index)
            .copied()
        else {
            return;
        };
        self.preference_search.reset(cx);
        self.select_preferences_tab(hit.tab, cx);
        w.focus(&self.preferences_panel_focus, cx);
        cx.notify();
        if self.preferences_tab != hit.tab {
            return;
        }
        let scroll = match hit.tab {
            General => &self.preferences_general_scroll,
            Appearance => &self.preferences_appearance_scroll,
            Images => &self.preferences_images_scroll,
            Export => &self.preferences_export_scroll,
            Editor => &self.preferences_editor_scroll,
            _ => return,
        };
        let section = if hit.tab == Export && hit.section > 0 {
            if hit.section == 2 {
                scroll.scroll_to_bottom();
                return;
            }
            hit.section
                + usize::from(self.export_preferences.backend == ExportBackendPreference::Pandoc)
        } else {
            hit.section
        };
        scroll.scroll_to_top_of_item(section);
        if let Some(target) = hit.target
            && matches!((hit.tab, hit.section), (General, 3) | (Appearance, 2))
        {
            let anchor = gpui::ScrollAnchor::for_handle(scroll.clone());
            self.preference_search.target = Some((target, anchor.clone()));
            // The target is mounted on the next paint. ScrollAnchor writes its
            // offset one frame later without invalidating an idle window.
            w.on_next_frame(move |w, cx| {
                anchor.scroll_to(w, cx);
                w.on_next_frame(|w, _| w.refresh());
            });
        }
    }
}

pub(super) fn field(app: &MarkionApp, w: &Window, cx: &mut Context<MarkionApp>) -> Stateful<Div> {
    let p = app.palette();
    let input = &app.preference_search.input;
    let focused = input.read(cx).focus.is_focused(w);
    div()
        .id("preference-query")
        .debug_selector(|| "preference-query".into())
        .flex()
        .gap_2()
        .items_center()
        .min_w_0()
        .flex_1()
        .mx_3()
        .px_2()
        .rounded_md()
        .bg(p.surface_bg)
        .border_1()
        .border_color(if focused { p.active_text } else { p.border })
        .hover(move |s| s.border_color(p.active_text))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, _, w, cx| app.focus_preference_search(w, cx)),
        )
        .text_size(px(12.))
        .child(
            div()
                .flex_shrink_0()
                .text_color(p.muted)
                .child(app.tr(Msg::FindPreference)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .h(px(36.))
                .overflow_hidden()
                .pt(px(8.))
                .child(input.clone()),
        )
        .when(app.preference_search.is_active(), |row| {
            row.child(div().text_color(p.muted).child("↑ ↓  ↵  Esc"))
        })
        .capture_action(cx.listener(|app, _: &ai_input::InputDown, _, cx| {
            cx.stop_propagation();
            app.step_result(true, cx);
        }))
        .capture_action(cx.listener(|app, _: &ai_input::InputUp, _, cx| {
            cx.stop_propagation();
            app.step_result(false, cx);
        }))
        .capture_action(cx.listener(|app, _: &ai_input::InputEnter, w, cx| {
            cx.stop_propagation();
            app.open_result(app.preference_search.selected, w, cx);
        }))
}

pub(super) fn results(app: &MarkionApp, cx: &mut Context<MarkionApp>) -> Stateful<Div> {
    let p = app.palette();
    let hits = matches(app.language, &app.preference_search.query);
    div()
        .id("preference-hits")
        .flex_1()
        .min_h_0()
        .px_4()
        .overflow_y_scroll()
        .track_scroll(&app.preference_search.results)
        .when(hits.is_empty(), |list| {
            list.child(
                div()
                    .py_3()
                    .text_color(p.muted)
                    .child(app.tr(Msg::NoPreference)),
            )
        })
        .children(hits.into_iter().enumerate().map(|(ix, hit)| {
            let selected = app.preference_search.selected == ix;
            div()
                .id(("preference-hit", ix))
                .role(gpui::Role::Button)
                .aria_label(hit.label)
                .debug_selector(move || format!("preference-hit-{ix}"))
                .rounded_md()
                .flex()
                .gap_3()
                .items_center()
                .px_3()
                .py_2()
                .text_size(px(13.))
                .cursor_pointer()
                .when(selected, |row| {
                    row.bg(p.active_bg).text_color(p.active_text)
                })
                .hover(move |s| s.bg(p.active_bg).text_color(p.active_text))
                .child(
                    div()
                        .text_color(p.muted)
                        .child(tab_name(app.language, hit.tab)),
                )
                .child(div().flex_1().child(hit.label))
                .when(selected, |row| row.child("↵"))
                .on_click(cx.listener(move |app, _, w, cx| app.open_result(ix, w, cx)))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_results_span_languages_and_tabs() {
        for &lang in Language::all() {
            for tab in TABS {
                assert!(
                    matches(lang, tab_name(lang, tab))
                        .iter()
                        .any(|item| item.tab == tab)
                );
            }
            for msg in [
                Msg::LongForm,
                Msg::PrefPanelRenderedFontSize,
                Msg::PrefPanelLanguageSection,
            ] {
                assert!(
                    matches(lang, t(lang, msg))
                        .iter()
                        .any(|hit| hit.target == Some(msg))
                );
            }
        }
        for query in ["字号", "行宽", "同步", "公式", "FoNt SiZe"] {
            assert!(!matches(Language::ZhHans, query).is_empty(), "{query}");
        }
        assert!(matches(Language::En, "unknown-setting-123").is_empty());
    }

    #[gpui::test]
    fn keyboard_search_routes_without_editing_markdown(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.preferences_panel_open = true;
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("keep"))];
            app
        });
        cx.simulate_resize(size(px(800.), px(600.)));
        cx.update(|w, cx| {
            bind_app_keys(cx, &BTreeMap::new());
            w.focus(&app.read(cx).preferences_panel_focus.clone(), cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
        cx.update(|w, cx| {
            assert!(
                app.read(cx)
                    .preference_search
                    .input
                    .read(cx)
                    .focus
                    .is_focused(w)
            )
        });
        cx.simulate_keystrokes("f o n t");
        cx.run_until_parked();
        assert!(cx.debug_bounds("preference-hit-0").is_some());
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        app.update(cx, |app, _| assert_eq!(app.preference_search.selected, 1));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.preferences_tab, Appearance);
            assert!(!app.preference_search.is_active());
            assert_eq!(app.active_tab().document.text(), "keep");
        });
        assert!(cx.debug_bounds("located-setting").is_some());
        cx.simulate_keystrokes("tab z z z escape");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(app.preferences_panel_open);
            assert!(!app.preference_search.is_active());
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(!app.preferences_panel_open);
            assert_eq!(app.active_tab().document.text(), "keep");
        });
    }
}
