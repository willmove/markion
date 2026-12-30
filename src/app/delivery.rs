//! Native review is shared by the file and local browser handoffs. A sheet
//! cannot act on offsets from a different revision, tab or saved location.
use super::*;
use markion::{
    delivery::{Review, Risk},
    i18n::delivery::{Label::*, label},
};

pub(super) struct Sheet {
    pub title: String,
    pub summary: String,
    pub locations: Vec<(usize, String)>,
}

fn file_sheet(
    l: Language,
    doc: &MarkdownDocument,
    format: ExportFormat,
    settings: &markion::ExportPreferences,
    r: Review,
) -> Sheet {
    let d = |key| label(l, key);
    let pdf = format == ExportFormat::Pdf;
    let kind = if pdf { "PDF" } else { "Word" };
    let backend = if settings.backend == markion::ExportBackendPreference::Pandoc {
        d(PandocFallback).to_owned()
    } else {
        d(Builtin).to_owned()
    };
    let state = if doc.is_dirty() || doc.path().is_none() {
        d(Dirty)
    } else {
        t(l, Msg::StatusSavedLocally)
    };
    let check = |b| if b { "✓" } else { "–" };
    let toc = t(l, Msg::PrefExportPdfToc);
    let layout = if pdf {
        let p = &settings.pdf;
        let fonts = if settings.backend == markion::ExportBackendPreference::Pandoc {
            let names = [
                settings.pdf_mainfont.as_deref(),
                settings.pdf_cjk_font.as_deref(),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
            if names.is_empty() {
                settings.pdf_engine.clone()
            } else {
                names
            }
        } else {
            d(SystemFonts).to_owned()
        };
        format!(
            "{:?} · {} mm · {toc} {} · {} {}\n{fonts}",
            p.page_size,
            p.margin_mm,
            check(p.toc),
            t(l, Msg::PrefExportPdfPageNumbers),
            check(p.page_numbers)
        )
    } else {
        let o = &settings.docx;
        let policy = if o.image_policy == DocxImagePolicy::TextFallback {
            d(TextOnly)
        } else {
            d(Images)
        };
        format!("{:?} · {toc} {} · {policy}", o.page_size, check(o.toc))
    };
    let summary = format!(
        "{state} · {backend}\n{layout}\n{} {} · {} {} · {} {}\n{} {} · {} {} · Mermaid {}\n{}",
        d(Headings),
        r.headings,
        d(Tables),
        r.tables,
        d(Images),
        r.images,
        d(Math),
        r.equations,
        d(Notes),
        r.notes,
        r.diagrams,
        if pdf { d(Pdf) } else { d(Word) }
    );
    let locations = r
        .findings
        .into_iter()
        .map(|f| {
            let text = d(match f.risk {
                Risk::MissingImage => Missing,
                Risk::RemoteImage => Remote,
                Risk::InvalidImage => Invalid,
                Risk::HeadingGap => Gap,
                Risk::LargeTable => Wide,
            });
            (f.offset, format!("{text} · {}", f.detail))
        })
        .collect();
    Sheet {
        title: format!("{kind} · {}", d(Check)),
        summary,
        locations,
    }
}

impl MarkionApp {
    pub(super) fn matches_review(&self, doc: &MarkdownDocument) -> bool {
        self.active_tab().is_document()
            && self.active_document_target() == (doc.instance_id(), doc.version())
            && self.active_tab().path() == doc.path()
            && self.active_tab().marked_range.is_none()
    }

    pub(super) fn review_snapshot(
        &mut self,
        doc: MarkdownDocument,
        sheet: Sheet,
        window: &mut Window,
        cx: &mut Context<Self>,
        accepted: impl FnOnce(&mut Self, MarkdownDocument, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let l = self.language;
        let d = move |key| label(l, key);
        if !self.matches_review(&doc) {
            self.status = d(Changed).into();
            cx.notify();
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            let mut index = 0;
            loop {
                let mut buttons = vec![("review-continue", PromptButton::ok(d(Ready)))];
                // Show the reviewed snapshot's identity, even if the active
                // tab changes while the background check is completing.
                let subject = title_from_path(doc.path());
                let mut detail = format!("{subject}\n{}", sheet.summary);
                if let Some((offset, issue)) = sheet.locations.get(index) {
                    let line = doc.text()[..*offset]
                        .bytes()
                        .filter(|&b| b == b'\n')
                        .count()
                        + 1;
                    detail.push_str(&format!(
                        "\n\n{}/{} · L{line} · {issue}",
                        index + 1,
                        sheet.locations.len()
                    ));
                    buttons.push(("review-locate", PromptButton::new(d(Locate))));
                    if sheet.locations.len() > 1 {
                        buttons.push(("review-next", PromptButton::new(d(Next))));
                    }
                }
                buttons.push((
                    "review-cancel",
                    PromptButton::cancel(t(l, Msg::DialogButtonCancel)),
                ));
                // The fixed-width Linux fallback clips long localized review
                // text. Keep the choices outside the scrolling details.
                let Ok(answer) = this.update_in(cx, |app, w, cx| {
                    #[cfg(target_os = "linux")]
                    {
                        app.show_labeled_prompt(
                            "delivery-review",
                            sheet.title.clone().into(),
                            detail.into(),
                            buttons
                                .into_iter()
                                .map(|(id, button)| (id, button.label().clone()))
                                .collect(),
                            w,
                            cx,
                        )
                    }
                    #[cfg(not(target_os = "linux"))]
                    {
                        let _ = app;
                        let buttons = buttons
                            .into_iter()
                            .map(|(_, button)| button)
                            .collect::<Vec<_>>();
                        let response =
                            w.prompt(PromptLevel::Info, &sheet.title, Some(&detail), &buttons, cx);
                        async move { response.await.ok() }
                    }
                }) else {
                    return;
                };
                let Some(answer) = answer.await else { return };
                if answer == 2 && sheet.locations.len() > 1 {
                    index = (index + 1) % sheet.locations.len();
                    continue;
                }
                let _ = this.update_in(cx, |app, w, cx| {
                    if !app.matches_review(&doc) {
                        app.status = d(Changed).into();
                    } else if answer == 0 {
                        accepted(app, doc, w, cx);
                    } else if answer == 1 && !sheet.locations.is_empty() {
                        let offset = sheet.locations[index].0;
                        app.navigate_to_outline_heading(offset, cx);
                        if app.rendered_view_mode() == ViewMode::Read {
                            let tab = app.active_tab();
                            if !tab.preview_list_blocks.is_empty() {
                                let item_ix = tab
                                    .preview_list_blocks
                                    .partition_point(|b| b.source_range().start <= offset)
                                    .saturating_sub(1);
                                tab.preview_list.scroll_to(gpui::ListOffset {
                                    item_ix,
                                    offset_in_item: px(0.),
                                });
                            }
                        }
                        w.focus(&app.focus_handle, cx);
                        app.status = sheet.locations[index].1.clone().into();
                    } else {
                        app.status = t(l, Msg::StatusExportCanceled).into();
                    }
                    cx.notify();
                });
                break;
            }
        })
        .detach();
    }

    pub(super) fn review_file(
        &mut self,
        format: ExportFormat,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_application_menu();
        if !self.active_tab().is_document() || self.active_tab().marked_range.is_some() {
            return;
        }
        let doc = self.active_tab().document.clone();
        let settings = self.export_preferences.clone();
        let l = self.language;
        self.status = label(l, Check).into();
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            let (doc, sheet, settings) = cx
                .background_spawn(async move {
                    let result = markion::delivery::inspect(&doc);
                    let sheet = file_sheet(l, &doc, format, &settings, result);
                    (doc, sheet, settings)
                })
                .await;
            let _ = this.update_in(cx, |app, w, cx| {
                app.review_snapshot(doc, sheet, w, cx, move |app, doc, w, cx| {
                    app.export_reviewed(doc, settings, format, w, cx);
                })
            });
        })
        .detach();
    }

    pub(super) fn delivery_result(
        &mut self,
        format: ExportFormat,
        path: PathBuf,
        success: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let l = self.language;
        let d = |key| label(l, key);
        let buttons = if success {
            vec![
                PromptButton::ok(t(l, Msg::ItemOpen)),
                PromptButton::new(d(Reveal)),
                PromptButton::cancel(t(l, Msg::DialogButtonOk)),
            ]
        } else {
            vec![
                PromptButton::ok(d(Retry)),
                PromptButton::cancel(t(l, Msg::DialogButtonCancel)),
            ]
        };
        let title = if format == ExportFormat::Pdf {
            "PDF"
        } else {
            "Word"
        };
        let answer = window.prompt(
            if success {
                PromptLevel::Info
            } else {
                PromptLevel::Warning
            },
            title,
            Some(&self.status),
            &buttons,
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else { return };
            let _ = this.update_in(cx, |app, w, cx| match (success, choice) {
                (true, 0) => cx.open_with_system(&path),
                (true, 1) => cx.reveal_path(&path),
                (false, 0) => app.review_file(format, w, cx),
                _ => {}
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn delivery_cancel_next_locate_and_stale_snapshot(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.language = Language::En;
            app.view_mode = ViewMode::Edit;
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                "one\nsecond\nthird",
            ))];
            app
        });
        #[cfg(target_os = "linux")]
        cx.simulate_resize(gpui::size(px(360.), px(300.)));
        let answer = |cx: &mut gpui::VisualTestContext, label: &str| {
            #[cfg(not(target_os = "linux"))]
            cx.simulate_prompt_answer(label);
            #[cfg(target_os = "linux")]
            {
                let id = match label {
                    "Cancel" => "review-cancel",
                    "Go to source" => "review-locate",
                    "Next issue" => "review-next",
                    "Continue" => "review-continue",
                    _ => unreachable!(),
                };
                let dialog = cx.debug_bounds("delivery-review").unwrap();
                let viewport = cx.debug_bounds("themed-dialog-detail-scroll").unwrap();
                let detail = cx.debug_bounds("themed-dialog-detail").unwrap();
                assert!(detail.size.width <= viewport.size.width && viewport.size.height > px(0.));
                assert!(detail.size.height > viewport.size.height);
                let button = cx.debug_bounds(id).unwrap();
                assert!(button.left() >= dialog.left() && button.right() <= dialog.right());
                assert!(button.top() >= viewport.bottom() && button.bottom() <= dialog.bottom());
                cx.simulate_click(button.center(), gpui::Modifiers::none());
            }
        };
        for action in ["Cancel", "Go to source", "Continue"] {
            cx.update(|w, cx| {
                app.update(cx, |app, cx| {
                    let sheet = Sheet {
                        title: "Test".into(),
                        summary: "Snapshot · 导出摘要与排版检查\n".repeat(16),
                        locations: vec![(4, "II".into()), (11, "III".into())],
                    };
                    let doc = app.active_tab().document.clone();
                    app.review_snapshot(doc, sheet, w, cx, |_, _, _, _| {
                        panic!("stale review continued")
                    });
                })
            });
            cx.run_until_parked();
            if action == "Go to source" {
                answer(cx, "Next issue");
                cx.run_until_parked();
            }
            if action == "Continue" {
                app.update(cx, |app, _| {
                    app.active_tab_mut().document.insert(0, "draft ");
                });
            }
            answer(cx, action);
            cx.run_until_parked();
            app.update(cx, |app, _| {
                let tab = app.active_tab();
                if action == "Continue" {
                    assert!(tab.document.text().starts_with("draft "));
                } else {
                    assert_eq!(tab.cursor_offset(), if action == "Cancel" { 0 } else { 11 });
                    assert_eq!(tab.document.text(), "one\nsecond\nthird");
                }
            });
        }
    }
}
