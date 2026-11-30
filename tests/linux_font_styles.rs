#![cfg(target_os = "linux")]

use gpui::{
    Application, Font, FontFallbacks, FontFeatures, FontStyle, FontWeight, SharedString, TextRun,
    WindowTextSystem, black, font, px,
};
use markion::{
    DEFAULT_CODE_FONT_FAMILY, HtmlPreviewPart, MarkdownDocument, PreviewBlock,
    SYSTEM_UI_FONT_FAMILY, html_preview_parts,
};

#[test]
fn linux_system_ui_and_code_font_fallbacks_preserve_styles() {
    Application::headless().run(|cx| {
        let ts = cx.text_system();
        let make = |family: &str, weight: FontWeight, style: FontStyle| Font {
            family: SharedString::from(family.to_string()),
            features: FontFeatures::default(),
            fallbacks: None,
            weight,
            style,
        };

        let regular = ts.resolve_font(&make(
            SYSTEM_UI_FONT_FAMILY,
            FontWeight::NORMAL,
            FontStyle::Normal,
        ));
        let bold = ts.resolve_font(&make(
            SYSTEM_UI_FONT_FAMILY,
            FontWeight::BOLD,
            FontStyle::Normal,
        ));
        let italic = ts.resolve_font(&make(
            SYSTEM_UI_FONT_FAMILY,
            FontWeight::NORMAL,
            FontStyle::Italic,
        ));
        let bold_italic = ts.resolve_font(&make(
            SYSTEM_UI_FONT_FAMILY,
            FontWeight::BOLD,
            FontStyle::Italic,
        ));

        assert_ne!(
            regular, bold,
            ".SystemUIFont must resolve a distinct bold FontId"
        );
        assert_ne!(
            regular, italic,
            ".SystemUIFont must resolve a distinct italic FontId"
        );
        assert_ne!(
            bold, bold_italic,
            ".SystemUIFont must resolve a distinct bold-italic FontId"
        );

        // Normal-only fonts (such as CJK faces or DejaVu Sans without an italic cut)
        // must still produce a distinct synthetic-italic FontId so upright and slanted
        // glyphs do not alias in the glyph atlas.
        let available = ts.all_font_names();
        for normal_only_candidate in ["Noto Sans CJK SC", "Source Han Sans SC", "DejaVu Sans"] {
            if available
                .iter()
                .any(|installed| installed == normal_only_candidate)
            {
                let upright = ts.resolve_font(&make(
                    normal_only_candidate,
                    FontWeight::NORMAL,
                    FontStyle::Normal,
                ));
                let slanted = ts.resolve_font(&make(
                    normal_only_candidate,
                    FontWeight::NORMAL,
                    FontStyle::Italic,
                ));
                assert_ne!(
                    upright, slanted,
                    "synthetic italic for {normal_only_candidate} must use a distinct FontId"
                );
            }
        }

        if ["DejaVu Sans Mono", "Liberation Mono", "Noto Sans Mono"]
            .iter()
            .any(|mono| available.iter().any(|installed| installed == mono))
        {
            let code_font = Font {
                family: SharedString::from(DEFAULT_CODE_FONT_FAMILY),
                features: FontFeatures::default(),
                fallbacks: Some(FontFallbacks::from_fonts(vec![
                    "Cascadia Code".to_string(),
                    "Consolas".to_string(),
                    "SFMono-Regular".to_string(),
                    "Menlo".to_string(),
                    "DejaVu Sans Mono".to_string(),
                    "Liberation Mono".to_string(),
                    "Noto Sans Mono".to_string(),
                ])),
                weight: FontWeight::NORMAL,
                style: FontStyle::Normal,
            };
            let code_id = ts.resolve_font(&code_font);
            let adv_i = ts.advance(code_id, px(14.), 'i').expect("advance for 'i'");
            let adv_w = ts.advance(code_id, px(14.), 'W').expect("advance for 'W'");
            assert_eq!(
                adv_i.width, adv_w.width,
                "code slot fallback must resolve to a monospace font on Linux"
            );
        }

        cx.spawn(async move |cx| {
            let _ = cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

#[test]
fn html_emphasis_uses_chinese_fallback_with_a_native_latin_italic() {
    Application::headless().run(|cx| {
        cx.spawn(async move |cx| {
            let _ = cx.update(|cx| cx.quit());
        })
        .detach();

        let ts = cx.text_system();
        let available = ts.all_font_names();
        if !available.iter().any(|name| name == "Liberation Sans")
            || !available.iter().any(|name| name == "Noto Sans CJK SC")
        {
            // The Linux CI job installs both font families for this test.
            return;
        }

        let doc =
            MarkdownDocument::from_text(include_str!("../assets/examples/03-tables-and-html.md"));
        let example = doc
            .preview_blocks()
            .iter()
            .filter_map(|block| match block {
                PreviewBlock::Html { html, .. } => Some(html_preview_parts(html)),
                _ => None,
            })
            .flatten()
            .find_map(|part| match part {
                HtmlPreviewPart::Text { text, .. } if text.text.contains("斜体补充") => {
                    Some(text)
                }
                _ => None,
            })
            .expect("HTML emphasis example");
        let style_for = |label: &str| {
            &example
                .spans
                .iter()
                .find(|span| span.text == label)
                .expect("styled span in the HTML preview")
                .style
        };
        assert!(style_for("斜体补充").italic);
        assert!(style_for("粗体结论").bold);
        assert!(style_for("下划线").underline);
        assert!(style_for("过期内容").strikethrough);

        let upright = font("Liberation Sans");
        let italic = Font {
            style: FontStyle::Italic,
            ..upright.clone()
        };
        let text = "Italic 斜体补充";
        let layout = WindowTextSystem::new_for_test(ts.clone());
        let shape = |font: Font| {
            layout.shape_line(
                SharedString::from(text),
                px(24.),
                &[TextRun {
                    len: text.len(),
                    font,
                    color: black(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            )
        };
        let regular_line = shape(upright);
        let italic_line = shape(italic.clone());
        let native_italic = ts.resolve_font(&italic);
        assert_eq!(italic_line.runs[0].font_id, native_italic);
        assert!(ts.advance(native_italic, px(24.), '斜').is_err());

        for (index, ch) in text.char_indices().filter(|(_, ch)| !ch.is_ascii()) {
            let font_at = |line: &gpui::ShapedLine| {
                line.runs
                    .iter()
                    .find(|run| run.glyphs.iter().any(|glyph| glyph.index == index))
                    .expect("shaped glyph at the original byte index")
                    .font_id
            };
            let fallback = font_at(&italic_line);
            assert_ne!(fallback, native_italic, "CJK fallback for {ch}");
            assert_ne!(fallback, font_at(&regular_line), "slanted variant for {ch}");
            assert!(ts.advance(fallback, px(24.), ch).is_ok(), "glyph for {ch}");
        }
    });
}
