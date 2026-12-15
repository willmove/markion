use super::*;
use gpui::{EventEmitter, PromptResponse};

const UNSAVED_CHOICES: &[(&str, Msg)] = &[
    ("unsaved-dialog-save", Msg::DialogButtonSave),
    ("unsaved-dialog-discard", Msg::DialogButtonDontSave),
    ("unsaved-dialog-cancel", Msg::DialogButtonCancel),
];

impl MarkionApp {
    pub(super) fn show_unsaved_changes_prompt(
        &self,
        title: SharedString,
        detail: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl std::future::Future<Output = UnsavedChoice> + use<> {
        let answer = self.show_themed_prompt(
            "unsaved-changes-dialog",
            title,
            detail,
            UNSAVED_CHOICES,
            window,
            cx,
        );
        async move { UnsavedChoice::from_prompt(answer.await) }
    }

    pub(super) fn show_themed_prompt(
        &self,
        id: &'static str,
        title: SharedString,
        detail: SharedString,
        choices: &'static [(&'static str, Msg)],
        window: &mut Window,
        cx: &mut App,
    ) -> impl std::future::Future<Output = Option<usize>> + use<> {
        let choices = choices
            .iter()
            .map(|&(id, msg)| (id, t(self.language, msg).into()))
            .collect();
        self.show_labeled_prompt(id, title, detail, choices, window, cx)
    }

    pub(super) fn show_labeled_prompt(
        &self,
        id: &'static str,
        title: SharedString,
        detail: SharedString,
        choices: Vec<(&'static str, SharedString)>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl std::future::Future<Output = Option<usize>> + use<> {
        let view = cx.new(|cx| ThemedPrompt {
            id,
            focus: cx.focus_handle(),
            palette: self.palette(),
            title,
            detail,
            selected: choices.len() - 1,
            choices,
            details_scroll: ScrollHandle::new(),
        });
        let answer = window.show_prompt_view(view, cx);
        async move { answer.await.ok() }
    }
}

struct ThemedPrompt {
    id: &'static str,
    focus: FocusHandle,
    palette: ThemePalette,
    title: SharedString,
    detail: SharedString,
    choices: Vec<(&'static str, SharedString)>,
    selected: usize,
    details_scroll: ScrollHandle,
}

impl EventEmitter<PromptResponse> for ThemedPrompt {}

impl Focusable for ThemedPrompt {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ThemedPrompt {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette;
        let id = self.id;
        div()
            .id(id)
            .size_full()
            .occlude()
            .cursor(CursorStyle::Arrow)
            .track_focus(&self.focus)
            .bg(rgba(0x00000066))
            .p_4()
            .flex()
            .items_center()
            .justify_center()
            .on_key_down(cx.listener(|prompt, event: &KeyDownEvent, _, cx| {
                let count = prompt.choices.len();
                match event.keystroke.key.as_str() {
                    "escape" => cx.emit(PromptResponse(count - 1)),
                    "enter" | "space" => cx.emit(PromptResponse(prompt.selected)),
                    "tab" | "left" | "right" => {
                        let backwards = event.keystroke.key == "left"
                            || (event.keystroke.key == "tab" && event.keystroke.modifiers.shift);
                        let step = if backwards { count - 1 } else { 1 };
                        prompt.selected = (prompt.selected + step) % count;
                        cx.notify();
                    }
                    "pageup" | "pagedown" => {
                        let scroll = &prompt.details_scroll;
                        let direction = if event.keystroke.key == "pageup" {
                            1.
                        } else {
                            -1.
                        };
                        let y = (scroll.offset().y + scroll.bounds().size.height * direction)
                            .clamp(-scroll.max_offset().y, px(0.));
                        scroll.set_offset(point(px(0.), y));
                        cx.notify();
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(
                div()
                    .debug_selector(move || id.to_owned())
                    .w_full()
                    .max_w(px(450.))
                    .max_h_full()
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.panel_bg)
                    .text_color(palette.text)
                    .whitespace_normal()
                    .font_family(".SystemUIFont")
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title.clone()),
                    )
                    .child(
                        div()
                            .id("themed-dialog-detail-scroll")
                            .debug_selector(|| "themed-dialog-detail-scroll".to_owned())
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.details_scroll)
                            .child(
                                div()
                                    .debug_selector(|| "themed-dialog-detail".to_owned())
                                    .text_sm()
                                    .child(self.detail.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .flex_wrap()
                            .justify_end()
                            .gap_2()
                            .children(self.choices.iter().enumerate().map(
                                |(index, &(id, ref label))| {
                                    div()
                                        .id(id)
                                        .debug_selector(move || id.to_owned())
                                        .max_w_full()
                                        .min_w_0()
                                        .px_3()
                                        .py_1()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(palette.control_border)
                                        .bg(palette.control_bg)
                                        .text_color(palette.control_text)
                                        .text_sm()
                                        .cursor_pointer()
                                        .when(index == self.selected, |button| {
                                            button
                                                .border_color(palette.control_hover_text)
                                                .bg(palette.control_hover_bg)
                                                .text_color(palette.control_hover_text)
                                        })
                                        .hover(move |button| {
                                            button
                                                .bg(palette.control_hover_bg)
                                                .text_color(palette.control_hover_text)
                                        })
                                        .child(label.clone())
                                        .on_click(cx.listener(move |_, _, _, cx| {
                                            cx.emit(PromptResponse(index));
                                        }))
                                },
                            )),
                    ),
            )
    }
}
