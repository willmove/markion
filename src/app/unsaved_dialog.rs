use super::*;
use gpui::{EventEmitter, PromptResponse};

const CHOICES: [(&str, Msg); 3] = [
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
        let palette = self.palette();
        let labels = CHOICES.map(|(_, message)| self.tr(message));
        let view = cx.new(|cx| UnsavedChangesPrompt {
            focus: cx.focus_handle(),
            palette,
            title,
            detail,
            labels,
            selected: CHOICES.len() - 1,
        });
        let answer = window.show_prompt_view(view, cx);
        async move { UnsavedChoice::from_prompt(answer.await) }
    }
}

struct UnsavedChangesPrompt {
    focus: FocusHandle,
    palette: ThemePalette,
    title: SharedString,
    detail: SharedString,
    labels: [&'static str; CHOICES.len()],
    selected: usize,
}

impl EventEmitter<PromptResponse> for UnsavedChangesPrompt {}

impl Focusable for UnsavedChangesPrompt {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for UnsavedChangesPrompt {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette;
        div()
            .id("unsaved-changes-overlay")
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
                let count = CHOICES.len();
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
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(
                div()
                    .debug_selector(|| "unsaved-changes-dialog".to_owned())
                    .w_full()
                    .max_w(px(450.))
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.panel_bg)
                    .text_color(palette.text)
                    .font_family(".SystemUIFont")
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title.clone()),
                    )
                    .child(div().text_sm().child(self.detail.clone()))
                    .child(div().flex().flex_wrap().justify_end().gap_2().children(
                        CHOICES.iter().enumerate().map(|(index, &(id, _))| {
                            div()
                                .id(id)
                                .debug_selector(move || id.to_owned())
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
                                .child(self.labels[index])
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    cx.emit(PromptResponse(index));
                                }))
                        }),
                    )),
            )
    }
}
