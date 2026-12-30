//! Same input and end conditions in both disposable GPUI test windows.
//! The runner substitutes just the two version-specific read gestures.
use super::*;
use gpui::TestAppContext;
use std::time::Instant;

#[gpui::test]
fn desktop_task_replay(cx: &mut TestAppContext) {
    let source = include_str!("../../review-sample.md");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut a = MarkionApp::new(cx);
        a.sidebar_visible = false;
        a.outline_visible = false;
        a
    });
    cx.simulate_resize(size(px(1180.), px(760.)));
    cx.update(|w, cx| {
        w.focus(&app.read(cx).focus_handle.clone(), cx);
        w.activate_window();
    });
    let mut rows = Vec::new();
    let start = source.find("最后一班渡船").unwrap();
    for round in 0..10 {
        for task in ["read", "copy", "convert", "table", "find"] {
            app.update(cx, |a, cx| {
                a.search_visible = false;
                a.search_focus = None;
                a.tabs = vec![EditorTab::new(MarkdownDocument::from_text(source))];
                a.active_tab = 0;
                a.view_mode = ViewMode::VisualEdit;
                a.active_tab_mut().selected_range = start..start + "最后一班渡船".len();
                cx.notify();
            });
            cx.run_until_parked();
            let now = Instant::now();
            app.update_in(cx, |a, w, cx| {
                let doc = &a.active_tab().document;
                let blocks = doc.visual_blocks_shared();
                let block = blocks
                    .iter()
                    .find(|b| b.source_range.contains(&start))
                    .unwrap();
                let target = BlockTarget::from_block(doc.version(), block);
                let pos = point(px(308.), px(136.));
                match task {
                    "read" => { /* ENTER_READ */ }
                    "convert" => a.open_visual_block_grip_menu(target, pos, cx),
                    "copy" | "table" => a.open_visual_edit_context_menu(target, pos, cx),
                    _ => a.show_find(&ShowFind, w, cx),
                }
            });
            cx.run_until_parked();
            let first = now.elapsed().as_micros();
            if task == "table" {
                app.update(cx, |a, cx| {
                    a.open_visual_context_submenu(BlockContextSubmenu::Insertion, true, cx);
                });
                cx.run_until_parked();
            }
            let mut correct = true;
            app.update_in(cx, |a, w, cx| {
                let item = match task {
                    "read" => {
                        correct = a.rendered_view_mode() == ViewMode::Read; /* RETURN_EDIT */
                        None
                    }
                    "copy" => Some(BlockMenuItem::CopySelection),
                    "convert" => Some(BlockMenuItem::Transform(BlockTransform::Heading(2))),
                    "table" => Some(BlockMenuItem::Insert(SlashPaletteCommand::Block(
                        SlashCommand::Table,
                    ))),
                    _ => None,
                };
                if let Some(item) = item {
                    correct = a.block_menu.as_ref().is_some_and(|m| m.offers(item));
                    a.activate_visual_block_menu_item(item, Some(w), cx);
                }
            });
            cx.run_until_parked();
            let complete = now.elapsed().as_micros();
            app.update(cx, |a, cx| {
                let text = a.active_tab().document.text();
                correct &= match task {
                    "read" => a.rendered_view_mode() == ViewMode::VisualEdit && text == source,
                    "find" => a.search_visible && text == source,
                    "convert" => {
                        text.contains("## 九月的第一个清晨") && a.active_tab().undo_stack.len() == 1
                    }
                    "table" => {
                        text.contains("最后一班渡船")
                            && text.matches('|').count() > source.matches('|').count()
                            && a.active_tab().undo_stack.len() == 1
                    }
                    _ => {
                        text == source
                            && cx.read_from_clipboard().and_then(|i| i.text()).as_deref()
                                == Some("最后一班渡船")
                    }
                };
            });
            rows.push(serde_json::json!({"task":task,"round":round,"first_us":first,"complete_us":complete,"correct":correct}));
        }
    }
    std::fs::write("flow-results.json", serde_json::to_vec(&rows).unwrap()).unwrap();
    assert!(rows.iter().all(|r| r["correct"] == true));
}

#[gpui::test]
fn desktop_image_replay(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic.png");
    image::RgbaImage::from_pixel(1024, 768, image::Rgba([26, 60, 92, 255]))
        .save(&path)
        .unwrap();
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut a = MarkionApp::new(cx);
        a.preferences_path = dir.path().join("config.toml");
        a
    });
    let mut rows = Vec::new();
    for round in 0..20 {
        let key = app.update(cx, |a, cx| {
            a.open_supported_path(path.clone(), OpenPathIntent::OpenInNewTab, cx)
                .unwrap();
            a.active_tab().image().unwrap().key.clone()
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("image-tab-ready").is_some());
        for open in [true, false] {
            if !open {
                app.update_in(cx, |a, w, cx| a.close_tab(&CloseTab, w, cx));
                cx.run_until_parked();
            }
            let claims = app.update(cx, |a, _| {
                assert_eq!(a.tabs.len(), if open { 2 } else { 1 });
                a.preview_image_cache.claim_count(&key)
            });
            assert_eq!(claims, usize::from(open));
            let mem = super::process_memory::ProcessFootprint::sample();
            rows.push(serde_json::json!({
                "round": round, "claims":claims, "open":open,
                "resident":mem.resident_current, "commit":mem.commit_current,
                "resident_peak":mem.resident_peak, "commit_peak":mem.commit_peak
            }));
        }
    }
    std::fs::write("image-results.json", serde_json::to_vec(&rows).unwrap()).unwrap();
}
