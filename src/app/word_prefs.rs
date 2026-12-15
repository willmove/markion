//! Built-in Word export controls. These fields are independent of the editor.
use super::ai_input::AiInput;
use super::root_view::{
    preference_boolean_row, preference_font_row, preference_numeric_button,
    preference_option_button, preference_path_row, preference_section_header,
};
use super::*;
use markion::{WordLayout, WordPreset, i18n::WordLabel as L};

pub(super) fn cover_inputs(
    layout: &WordLayout,
    cx: &mut Context<MarkionApp>,
) -> [Entity<AiInput>; 3] {
    let mut index = 0;
    [
        &layout.cover_title,
        &layout.cover_subtitle,
        &layout.cover_details,
    ]
    .map(|value| {
        let field = index;
        index += 1;
        let input = cx.new(|cx| {
            let mut input = AiInput::new(value.clone(), false, false, cx);
            input.set_max_bytes(512);
            input
        });
        cx.observe(&input, move |app, input, cx| {
            let value = input.read(cx);
            if value.field.marked_range.is_some() {
                return;
            }
            let layout = &mut app.export_preferences.docx.layout;
            let dest = match field {
                0 => &mut layout.cover_title,
                1 => &mut layout.cover_subtitle,
                _ => &mut layout.cover_details,
            };
            if dest != value.text() {
                *dest = value.text().to_owned();
                app.persist_preferences();
            }
        })
        .detach();
        input
    })
}

fn choose_background(app: &mut MarkionApp, window: &mut Window, cx: &mut Context<MarkionApp>) {
    let label = L::Template.text(app.language);
    let picked = super::save_dialog::prompt_for_open_file_titled(
        window,
        label,
        Some((label, &["docx", "png", "jpg", "jpeg"])),
    );
    cx.spawn(async move |this, cx| {
        if let Some(path) = picked.await {
            let _ = this.update(cx, |app, cx| {
                app.export_preferences.docx.layout.cover_template =
                    Some(path.display().to_string());
                app.persist_preferences();
                cx.notify();
            });
        }
    })
    .detach();
}

pub(super) fn panel(app: &MarkionApp, palette: ThemePalette, cx: &mut Context<MarkionApp>) -> Div {
    let layout = &app.export_preferences.docx.layout;
    let lang = app.language;
    let label = |l: L| l.text(lang);
    macro_rules! toggle {
        ($id:ident, $field:ident) => {
            preference_boolean_row(
                label(L::$id),
                layout.$field,
                lang,
                palette,
                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                    let opt = &mut app.export_preferences.docx.layout;
                    opt.$field = !opt.$field;
                    app.persist_preferences();
                    cx.notify();
                }),
            )
        };
    }
    macro_rules! number {
        ($id:ident, $field:ident, $min:expr, $max:expr, $step:expr, $unit:expr) => {{
            let v = layout.$field;
            let display = if matches!(L::$id, L::FontSize) {
                format!("{} pt", v as f32 / 2.)
            } else {
                format!("{v}{}", $unit)
            };
            let button = |symbol, next, cx: &mut Context<MarkionApp>| {
                preference_numeric_button(
                    symbol,
                    v != next,
                    palette,
                    cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                        app.export_preferences.docx.layout.$field = next;
                        app.persist_preferences();
                        cx.notify();
                    }),
                )
            };
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(12.))
                .px_1()
                .py_1()
                .child(div().text_color(palette.muted).child(label(L::$id)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(button("−", v.saturating_sub($step).max($min), cx))
                        .child(div().w(px(70.)).text_center().child(display))
                        .child(button("+", (v + $step).min($max), cx)),
                )
        }};
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_2()
        .child(preference_section_header(label(L::Layout)))
        .child(
            div().flex().flex_wrap().gap_2().children(
                [
                    (WordPreset::Standard, L::Standard),
                    (WordPreset::Report, L::Report),
                    (WordPreset::Compact, L::Compact),
                ]
                .map(|(preset, key)| {
                    preference_option_button(
                        label(key).to_owned(),
                        layout.preset == preset,
                        palette,
                        cx.listener(move |app, _: &MouseUpEvent, _, cx| {
                            app.export_preferences.docx.apply_preset(preset);
                            app.persist_preferences();
                            cx.notify();
                        }),
                    )
                }),
            ),
        )
        .child(toggle!(Cover, cover))
        .when(layout.cover, |mut panel| {
            panel = panel.child(preference_path_row(
                label(L::Template),
                layout
                    .cover_template
                    .clone()
                    .unwrap_or_else(|| label(L::Auto).to_owned()),
                layout.cover_template.is_some(),
                palette,
                lang,
                cx.listener(|app, _: &MouseUpEvent, window, cx| choose_background(app, window, cx)),
                cx.listener(|app, _: &MouseUpEvent, _, cx| {
                    app.export_preferences.docx.layout.cover_template = None;
                    app.persist_preferences();
                    cx.notify();
                }),
            ));
            for (key, input) in [L::Title, L::Subtitle, L::Details]
                .into_iter()
                .zip(&app.word_cover_inputs)
            {
                panel = panel.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .text_size(px(12.))
                        .child(
                            div()
                                .w(px(145.))
                                .text_color(palette.muted)
                                .child(label(key)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .rounded_md()
                                .bg(palette.surface_bg)
                                .border_1()
                                .border_color(palette.border)
                                .child(input.clone()),
                        ),
                );
            }
            panel.when(layout.cover_template.is_none(), |p| {
                p.child(toggle!(CoverQuote, cover_quote))
            })
        })
        .child(preference_section_header(label(L::Typography)))
        .child(preference_font_row(app, FontSlot::Word, cx))
        .child(number!(FontSize, font_half_points, 16, 40, 1, ""))
        .child(number!(Line, line_percent, 100, 220, 5, "%"))
        .child(number!(Before, paragraph_before_pt, 0, 36, 1, " pt"))
        .child(number!(After, paragraph_after_pt, 0, 36, 1, " pt"))
        .child(toggle!(Indent, indent))
        .child(preference_section_header(label(L::Navigation)))
        .when(app.export_preferences.docx.toc, |p| {
            p.child(number!(Depth, toc_depth, 1, 3, 1, ""))
        })
        .child(toggle!(PageNumbers, page_numbers))
        .child(toggle!(RunningTitle, running_title))
        .child(toggle!(Chapter, chapter_breaks))
        .child(toggle!(Landscape, landscape))
        .child(toggle!(Captions, captions))
        .child(toggle!(Equations, equation_numbers))
        .child(preference_section_header(label(L::Tables)))
        .child(toggle!(HeaderFill, header_fill))
        .child(toggle!(Repeat, repeat_header))
        .child(toggle!(Banded, banded))
        .child(number!(PadX, cell_x_pt, 1, 18, 1, " pt"))
        .child(number!(PadY, cell_y_pt, 0, 12, 1, " pt"))
}
