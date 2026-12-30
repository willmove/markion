// Injected into an exported test copy of native_smoke.rs only.
// No clipboard access, external input or file edits.
async fn replay(
    this: &gpui::WeakEntity<MarkionApp>,
    cx: &mut gpui::AsyncWindowContext,
    directory: &Path,
    observations: &mut Vec<serde_json::Value>,
) -> SmokeResult {
    let start = Instant::now();
    settle(this, cx).await?;
    observations.push(serde_json::json!({"first_settle_us":start.elapsed().as_micros()}));
    for kb in [100usize, 1024] {
        let para = "A quiet morning 清晨的海湾，木船缓缓靠岸。 Read and write Markdown.\n\n";
        let mut source = para.repeat(kb * 1024 / para.len());
        while source.len() < kb * 1024 {
            source.push('a');
        }
        for pos in ["start", "middle", "end"] {
            for case in ["single", "continuous", "dense"] {
                for round in 0..3 {
                    let offset = this
                        .update_in(cx, |app, window, cx| {
                            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(&source))];
                            app.active_tab = 0;
                            app.outline_visible = false;
                            window.focus(&app.focus_handle, cx);
                            let list = app.active_tab().document.visual_blocks_shared();
                            let index = match pos {
                                "start" => 0,
                                "middle" => list.len() / 2,
                                _ => list.len() - 1,
                            };
                            let offset = list[index].source_range.start;
                            app.move_to(offset, cx);
                            app.active_tab().visual_list.scroll_to_reveal_item(index);
                            cx.notify();
                            offset
                        })
                        .map_err(|e| e.to_string())?;
                    settle(this, cx).await?;
                    super::performance::take_samples();
                    let mut callback = Vec::new();
                    for _ in 0..34 {
                        let elapsed = this
                            .update_in(cx, |app, window, cx| {
                                let at = Instant::now();
                                EntityInputHandler::replace_text_in_range(
                                    app, None, "x", window, cx,
                                );
                                at.elapsed().as_micros()
                            })
                            .map_err(|e| e.to_string())?;
                        callback.push(elapsed);
                        match case {
                            "single" => settle(this, cx).await?,
                            _ => {
                                cx.background_executor()
                                    .timer(Duration::from_millis(if case == "dense" {
                                        5
                                    } else {
                                        20
                                    }))
                                    .await
                            }
                        }
                    }
                    settle(this, cx).await?;
                    let mut expected = source.clone();
                    expected.insert_str(offset, &"x".repeat(34));
                    let exact = this
                        .update_in(cx, |app, _, _| app.active_tab().document.text() == expected)
                        .map_err(|e| e.to_string())?;
                    observations.push(serde_json::json!({"kb":kb,"position":pos,"case":case,"round":round,
                        "callback_us":callback,"paints":super::performance::take_samples(),"exact":exact}));
                    ensure(exact, "replay byte mismatch")?;
                }
            }
        }
        fs::write(
            directory.join("progress.json"),
            serde_json::to_vec(&observations).unwrap(),
        )
        .map_err(|e| e.to_string())?;
    }
    this.update_in(cx, |app, _, cx| {
        app.move_to(0, cx);
        app.active_tab().visual_list.scroll_to_reveal_item(0);
        cx.notify();
    })
    .map_err(|e| e.to_string())?;
    settle(this, cx).await?;
    for cmd in ["context", "grip", "quick"] {
        let mut us = Vec::new();
        for _ in 0..100 {
            let now = Instant::now();
            let opened = this
                .update_in(cx, |app, w, cx| {
                    let doc = &app.active_tab().document;
                    let target =
                        BlockTarget::from_block(doc.version(), &doc.visual_blocks_shared()[0]);
                    let anchor = point(px(60.), px(100.));
                    if cmd == "quick" {
                        app.quick_open(&QuickOpen, w, cx);
                        return app.picker.open;
                    }
                    if cmd == "grip" {
                        app.open_visual_block_grip_menu(target, anchor, cx);
                    } else {
                        app.active_tab_mut().selected_range = 0..1;
                        app.open_visual_edit_context_menu(target, anchor, cx);
                    }
                    app.block_menu.is_some()
                })
                .map_err(|e| e.to_string())?;
            ensure(opened, "menu did not open")?;
            frame(this, cx).await?;
            us.push(now.elapsed().as_micros());
            this.update_in(cx, |app, w, cx| {
                if cmd == "quick" {
                    app.leave_picker(true, w, cx);
                } else {
                    app.close_visual_block_menu(cx);
                }
            })
            .map_err(|e| e.to_string())?;
            frame(this, cx).await?;
        }
        observations.push(serde_json::json!({"menu":cmd,"frame_us":us}));
    }
    for step in [12., 64.] {
        let mut us = Vec::new();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(30) {
            let now = Instant::now();
            this.update_in(cx, |app, _, cx| {
                app.active_tab().visual_list.scroll_by(px(step));
                cx.notify();
            })
            .map_err(|e| e.to_string())?;
            frame(this, cx).await?;
            us.push(now.elapsed().as_micros());
        }
        observations.push(serde_json::json!({"scroll_px":step,"frame_us":us}));
    }
    for count in [1, 10, 30] {
        this.update_in(cx, |app, _, cx| {
            while app.tabs.len() < count {
                app.tabs.push(EditorTab::new(MarkdownDocument::from_text(
                    &"Background 文稿\n\n".repeat(5000),
                )));
            }
            cx.notify();
        })
        .map_err(|e| e.to_string())?;
        settle(this, cx).await?;
        let mut memory = Vec::new();
        for _ in 0..6 {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let sample = ProcessFootprint::sample();
            memory.push(serde_json::json!([
                sample.resident_current,
                sample.commit_current
            ]));
        }
        observations.push(serde_json::json!({"tabs":count,"resident_commit":memory}));
    }
    Ok(())
}
