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
        self.reading_measure
            .map_or(READ_MODE_PREVIEW_MAX_WIDTH, |em| {
                f32::from(em) * f32::from(self.rendered_font_size)
            })
    }

    fn apply_writing_draft(&mut self, cx: &mut Context<Self>) {
        let Some(style) = self.writing_draft.take() else {
            return;
        };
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
                .child(
                    div()
                        .mb(px(metrics.paragraph_spacing))
                        .child(app.tr(Msg::WritingSample)),
                )
                .child(div().child("Markdown · 2026　「山川与湖泊」")),
        );
    let mut body = base
        .child(
            head.child(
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
                assert_eq!(app.reading_width(), if applied { 704. } else { 860. });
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
