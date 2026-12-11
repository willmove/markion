use super::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use markion::FileTreeFileKind;

fn small_file_tree(root: &Path) -> FileTree {
    FileTree {
        root: root.to_path_buf(),
        show_hidden: false,
        show_code_files: false,
        entries: (0..3)
            .map(|index| FileTreeEntry {
                path: root.join(format!("note-{index}.md")),
                name: format!("note-{index}.md"),
                depth: 0,
                kind: FileTreeEntryKind::File,
                file_kind: Some(FileTreeFileKind::Markdown),
            })
            .collect(),
    }
}

#[gpui::test]
fn sidebars_compress_collapse_and_restore_during_window_resize(cx: &mut TestAppContext) {
    let config = tempfile::tempdir().unwrap();
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.preferences_path = config.path().join("config.toml");
        app.session_path = config.path().join("session.toml");
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("# Document\n"))];
        app.sidebar_visible = true;
        app.sidebar_tab = SidebarTab::Outline;
        app.outline_position = OutlinePosition::Right;
        app.outline_visible = true;
        app.sidebar_width = 290.;
        app.outline_width = 260.;
        app
    });
    let (version, blocks) = app.update(cx, |app, _| {
        let doc = &app.active_tab().document;
        (doc.version(), doc.preview_blocks_shared())
    });

    for compact in [true, false] {
        app.update(cx, |app, cx| {
            app.compact_interface = compact;
            cx.notify();
        });
        for (width, left, right) in [
            (1200., Some(290.), Some(260.)),
            (940., Some(268.), Some(150.)),
            (820., Some(290.), None),
            (700., Some(179.), None),
            (660., None, None),
            (1200., Some(290.), Some(260.)),
        ] {
            cx.simulate_resize(size(px(width), px(600.)));
            cx.run_until_parked();
            // Bounds can outlive the element in GPUI's test frames. Check
            // the drawn background before measuring either sidebar.
            for (pane, expected) in [("workspace-sidebar", left), ("workspace-outline", right)] {
                let painted_width = cx
                    .debug_quad_colors(pane)
                    .and_then(|_| cx.debug_bounds(pane))
                    .map(|bounds| bounds.size.width);
                assert_eq!(painted_width, expected.map(px), "{pane} at {width}px");
            }
            let document = cx.debug_bounds("document-workspace-column").unwrap();
            let occupied = [left, right]
                .into_iter()
                .flatten()
                .map(|width| width + SIDEBAR_DIVIDER_WIDTH)
                .sum::<f32>();
            assert_eq!(document.size.width, px(width - occupied));
        }
    }

    let outline_toggle = cx.debug_bounds("outline-toggle-button").unwrap().center();
    cx.simulate_click(outline_toggle, Modifiers::none());
    cx.simulate_resize(size(px(660.), px(600.)));
    cx.simulate_resize(size(px(1200.), px(600.)));
    cx.run_until_parked();
    assert!(cx.debug_quad_colors("workspace-outline").is_none());
    app.update(cx, |app, _| {
        app.flush_layout();
        let doc = &app.active_tab().document;
        assert_eq!(doc.version(), version);
        assert!(Arc::ptr_eq(&doc.preview_blocks_shared(), &blocks));
        assert_eq!(app.session.layout.sidebar_width, Some(290.));
        assert_eq!(app.session.layout.outline_width, Some(260.));
        assert_eq!(app.sidebar_tab, SidebarTab::Outline);
        assert!(app.sidebar_visible);
        assert!(!app.current_preferences().outline_visible);
    });
}

#[gpui::test]
fn responsive_sidebar_commands_reveal_a_collapsed_pane_and_redock_it(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.preferences_path = root.path().join("config.toml");
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("# Document\n"))];
        app.workspace_root = root.path().to_path_buf();
        app.file_tree = Some(small_file_tree(root.path()));
        app.sidebar_visible = true;
        app.sidebar_tab = SidebarTab::Files;
        app.outline_position = OutlinePosition::Right;
        app.outline_visible = true;
        app
    });
    cx.update(|window, cx| window.focus(&app.read(cx).focus_handle.clone(), cx));
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    let document = cx.debug_bounds("document-workspace-column").unwrap();
    let outline_toggle = cx.debug_bounds("outline-toggle-button").unwrap().center();
    cx.simulate_click(outline_toggle, Modifiers::none());
    cx.run_until_parked();
    let outline = cx.debug_bounds("workspace-outline").unwrap();
    assert!(outline.left() < document.right());
    assert_eq!(outline.right(), document.right());
    assert_eq!(cx.debug_bounds("document-workspace-column"), Some(document));

    cx.dispatch_action(ClearFileTreeSearch);
    cx.run_until_parked();
    assert!(cx.debug_quad_colors("workspace-outline").is_none());
    assert!(app.update(cx, |app, _| app.outline_visible));

    cx.simulate_click(outline_toggle, Modifiers::none());
    cx.simulate_resize(size(px(1200.), px(600.)));
    cx.run_until_parked();
    let document = cx.debug_bounds("document-workspace-column").unwrap();
    let outline = cx.debug_bounds("workspace-outline").unwrap();
    assert_eq!(outline.left(), document.right() + px(SIDEBAR_DIVIDER_WIDTH));
    assert!(app.update(cx, |app, _| app.sidebar_overlay.is_none()));

    cx.dispatch_action(FocusFileTreeSearch);
    cx.simulate_resize(size(px(660.), px(600.)));
    cx.run_until_parked();
    assert!(cx.debug_quad_colors("workspace-sidebar").is_none());
    assert!(app.update(cx, |app, _| !app.file_tree_query_focused));

    let document = cx.debug_bounds("document-workspace-column").unwrap();
    cx.dispatch_action(FocusFileTreeSearch);
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("document-workspace-column"), Some(document));
    assert!(cx.debug_bounds("file-tree-workspace-root").is_some());
    assert!(app.update(cx, |app, _| app.file_tree_query_focused));

    cx.dispatch_action(ClearFileTreeSearch);
    cx.run_until_parked();
    app.update(cx, |app, cx| {
        app.pending_name_input = Some(PendingNameInput::new(
            PendingNameKind::Rename,
            root.path().to_path_buf(),
            Some(root.path().join("note-0.md")),
            "note-0.md",
        ));
        cx.notify();
    });
    cx.run_until_parked();
    let name_prompt = cx.debug_bounds("document-name-prompt").unwrap();
    assert!(name_prompt.left() >= document.left() && name_prompt.right() <= document.right());
    cx.dispatch_action(ClearFileTreeSearch);

    cx.update(|window, _| window.set_content_zoom(1.5));
    cx.simulate_resize(size(px(1200.), px(600.)));
    cx.run_until_parked();
    assert!(cx.debug_quad_colors("workspace-sidebar").is_some());
    assert!(cx.debug_quad_colors("workspace-outline").is_none());
}

#[gpui::test]
fn sidebar_tab_bar_keeps_content_gap_across_themes_widths_and_tabs(cx: &mut TestAppContext) {
    let root = PathBuf::from("/tmp/markion-sidebar-tab-gap");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
            "# Root\n\n## Child\n",
        ))];
        app.workspace_root = root.clone();
        app.file_tree = Some(small_file_tree(&root));
        app.sidebar_visible = true;
        app.sidebar_tab = SidebarTab::Files;
        app
    });

    for theme in [AppTheme::Paper, AppTheme::Ink] {
        for width in [680., 1000.] {
            cx.simulate_resize(size(px(width), px(500.)));
            app.update(cx, |app, cx| {
                app.set_theme_selection(theme.name());
                cx.notify();
            });
            cx.run_until_parked();

            for (tab, content_selector) in [
                (SidebarTab::Files, "file-tree-workspace-root"),
                (SidebarTab::Outline, "outline-heading-row-0"),
            ] {
                app.update(cx, |app, cx| app.set_sidebar_tab(tab, cx));
                cx.run_until_parked();

                let tab_bar = cx
                    .debug_bounds("sidebar-tab-bar")
                    .expect("sidebar tab bar should render");
                let content = cx
                    .debug_bounds(content_selector)
                    .unwrap_or_else(|| panic!("{content_selector} should render"));
                let actual_gap = f32::from(content.top()) - f32::from(tab_bar.bottom());
                assert!(
                    (actual_gap - SIDEBAR_TAB_CONTENT_GAP).abs() < 0.01,
                    "{tab:?} content should stay {SIDEBAR_TAB_CONTENT_GAP}px below the tab bar in {} at {width}px, got {actual_gap}px",
                    theme.name()
                );
            }
        }
    }
}

#[gpui::test]
fn outline_position_docks_beside_every_document_mode_and_keeps_files_left(cx: &mut TestAppContext) {
    let root = PathBuf::from("/tmp/markion-separated-sidebar-layout");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.tabs = vec![
            EditorTab::new(MarkdownDocument::from_text("# Root\n\n## Child\n")),
            EditorTab::new(MarkdownDocument::from_text("# Second\n")),
        ];
        app.sidebar_visible = true;
        app.sidebar_tab = SidebarTab::Outline;
        app.workspace_root = root.clone();
        app.file_tree = Some(small_file_tree(&root));
        app
    });
    cx.simulate_resize(size(px(1200.), px(620.)));

    for theme in [AppTheme::Paper, AppTheme::Ink] {
        for position in [OutlinePosition::Left, OutlinePosition::Right] {
            for mode in [
                ViewMode::Edit,
                ViewMode::VisualEdit,
                ViewMode::Split,
                ViewMode::Read,
            ] {
                app.update(cx, |app, cx| {
                    app.theme = theme;
                    app.view_mode = mode;
                    app.set_sidebar_tab(SidebarTab::Outline, cx);
                    app.set_outline_position(position, cx);
                    cx.notify();
                });
                cx.run_until_parked();
                let sidebar = cx.debug_bounds("workspace-sidebar").unwrap();
                let document = cx.debug_bounds("document-workspace-column").unwrap();
                let divider = cx.debug_bounds("sidebar-resize-container").unwrap();
                assert_eq!(sidebar.top(), document.top());
                assert_eq!(sidebar.bottom(), document.bottom());
                assert_eq!(sidebar.right(), divider.left());
                assert_eq!(divider.right(), document.left());
                if position == OutlinePosition::Right {
                    let outline = cx.debug_bounds("workspace-outline").unwrap();
                    let outline_divider = cx.debug_bounds("outline-resize-container").unwrap();
                    let file_row = cx
                        .debug_bounds(Box::leak(
                            format!("file-tree-row:{}", root.join("note-0.md").display())
                                .into_boxed_str(),
                        ))
                        .unwrap();
                    let heading = cx.debug_bounds("outline-heading-label-1").unwrap();
                    assert_eq!(document.right(), outline_divider.left());
                    assert_eq!(outline_divider.right(), outline.left());
                    assert!(
                        file_row.left() >= sidebar.left() && file_row.right() <= sidebar.right()
                    );
                    assert!(heading.left() >= outline.left() && heading.right() <= outline.right());
                    assert_eq!(
                        cx.debug_bounds("files-pane-header").unwrap().top(),
                        cx.debug_bounds("outline-pane-header").unwrap().top()
                    );
                }
                assert!(cx.debug_bounds("outline-heading-label-1").is_some());
            }
        }
    }

    app.update(cx, |app, cx| {
        app.set_outline_position(OutlinePosition::Right, cx);
        app.set_sidebar_tab(SidebarTab::Files, cx);
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("workspace-sidebar").unwrap().right()
            < cx.debug_bounds("document-workspace-column").unwrap().left()
    );

    // The docked AI panel reserves space outside the complete workspace,
    // including a right-side outline, so neither panel covers the other.
    app.update(cx, |app, cx| {
        app.set_sidebar_tab(SidebarTab::Outline, cx);
        app.ai_ui.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_quad_colors("workspace-outline").is_none());
    assert!(
        cx.debug_bounds("document-workspace-column")
            .unwrap()
            .right()
            <= cx.debug_bounds("ai-panel").unwrap().left()
    );

    cx.simulate_resize(size(px(1400.), px(620.)));
    cx.run_until_parked();
    assert!(cx.debug_quad_colors("workspace-outline").is_some());
    assert!(
        cx.debug_bounds("workspace-outline").unwrap().right()
            <= cx.debug_bounds("ai-panel").unwrap().left()
    );
}

fn click_general_preference(
    app: &Entity<MarkionApp>,
    cx: &mut VisualTestContext,
    selector: &'static str,
) {
    let button_center = |cx: &mut VisualTestContext| {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} should render"))
            .center()
    };
    let center = button_center(cx);
    let viewport = app.update(cx, |app, _| app.preferences_general_scroll.bounds());
    // GPUI also reports debug bounds for controls clipped by the scroll viewport.
    if !viewport.contains(&center) {
        app.update(cx, |app, cx| {
            let scroll = &app.preferences_general_scroll;
            let mut offset = scroll.offset();
            offset.y =
                (offset.y + viewport.center().y - center.y).clamp(-scroll.max_offset().y, px(0.));
            scroll.set_offset(offset);
            cx.notify();
        });
        cx.run_until_parked();
    }
    let center = button_center(cx);
    let viewport = app.update(cx, |app, _| app.preferences_general_scroll.bounds());
    assert!(viewport.contains(&center), "{selector} should be visible");
    cx.simulate_click(center, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn right_outline_and_files_have_independent_visibility_controls(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let preferences_path = dir.path().join("config.toml");
    let root = dir.path().join("workspace");
    std::fs::create_dir(&root).unwrap();
    for index in 0..3 {
        std::fs::write(
            root.join(format!("note-{index}.md")),
            "# Root\n\n## Child\n",
        )
        .unwrap();
    }
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.preferences_path = preferences_path.clone();
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
            "# Root\n\n## Child\n",
        ))];
        app.outline_position = OutlinePosition::Right;
        app.workspace_root = root.clone();
        app.file_tree = Some(small_file_tree(&root));
        app
    });
    cx.simulate_resize(size(px(1200.), px(760.)));
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("sidebar-tab-bar").is_none(),
        "detached panes have no shared tab switch"
    );
    // GPUI's test query requires a static selector, including for temp paths.
    let file_selector: &'static str =
        Box::leak(format!("file-tree-row:{}", root.join("note-0.md").display()).into_boxed_str());
    let file_before = cx.debug_bounds(file_selector).unwrap();
    let outline_before = cx.debug_bounds("workspace-outline").unwrap();
    cx.simulate_click(file_before.center(), Modifiers::none());
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert!(app.files_panel_visible() && app.outline_panel_visible());
        assert_eq!(
            app.active_tab().document.path(),
            Some(root.join("note-0.md").as_path())
        );
    });

    cx.dispatch_action(ToggleOutline);
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert!(app.files_panel_visible());
        assert!(!app.outline_panel_visible());
    });
    assert_eq!(cx.debug_bounds(file_selector).unwrap(), file_before);
    assert_eq!(
        cx.debug_bounds("document-workspace-column")
            .unwrap()
            .right(),
        cx.debug_bounds("workspace-row").unwrap().right()
    );
    cx.dispatch_action(ToggleOutline);
    cx.dispatch_action(ToggleFileTree);
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert!(!app.files_panel_visible());
        assert!(app.outline_panel_visible());
    });
    assert_eq!(
        cx.debug_bounds("workspace-outline").unwrap(),
        outline_before
    );
    assert_eq!(
        cx.debug_bounds("document-workspace-column").unwrap().left(),
        cx.debug_bounds("workspace-row").unwrap().left()
    );

    cx.dispatch_action(ToggleSidebar);
    app.update(cx, |app, _| assert!(!app.sidebars_visible()));
    cx.dispatch_action(ToggleSidebar);
    app.update(cx, |app, _| {
        assert!(app.files_panel_visible() && app.outline_panel_visible())
    });

    app.update(cx, |app, cx| {
        app.preferences_panel_open = true;
        cx.notify();
    });
    cx.run_until_parked();
    for (selector, outline_visible) in [
        ("preferences-files-visible", true),
        ("preferences-outline-visible", false),
    ] {
        click_general_preference(&app, cx, selector);
        let saved = markion::load_app_preferences(&preferences_path).unwrap();
        assert_eq!(saved.sidebar_visible, Some(false));
        assert_eq!(saved.outline_visible, outline_visible);
    }
    app.update_in(cx, |app, window, cx| {
        app.set_outline_position(OutlinePosition::Left, cx);
        app.set_outline_position(OutlinePosition::Right, cx);
        assert!(!app.sidebars_visible());
        app.select_preferences_sidebar_tab(SidebarTab::Outline, window, cx);
        assert!(!app.sidebar_visible && app.outline_visible);
        app.set_outline_position(OutlinePosition::Left, cx);
        assert!(app.sidebar_visible);
        assert_eq!(app.sidebar_tab, SidebarTab::Outline);
    });
}

#[gpui::test]
fn outline_position_controls_persist_and_preserve_document_state(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.preferences_path = path.clone();
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
            "# Root\n\n## Child\n\n## Sibling\n",
        ))];
        app.sidebar_tab = SidebarTab::Outline;
        app.preferences_panel_open = true;
        app.language = Language::ZhHans;
        app.active_tab_mut().selected_range = 2..6;
        app.active_tab_mut().push_undo_snapshot();
        app
    });
    cx.simulate_resize(size(px(1200.), px(760.)));
    cx.run_until_parked();
    let (version, text, preview, visual, selected, undo_len, dirty) = app.update(cx, |app, _| {
        let tab = app.active_tab_mut();
        let headings = tab.document.outline();
        let projection = tab.outline_projection(&headings, None);
        tab.toggle_outline_node(projection.rows[0].key.clone());
        (
            tab.document.version(),
            tab.document.text().to_string(),
            tab.document.preview_blocks_shared(),
            tab.document.visual_blocks_shared(),
            tab.selected_range.clone(),
            tab.undo_stack.len(),
            tab.document.is_dirty(),
        )
    });
    for (position, selector) in [
        (OutlinePosition::Right, "preferences-outline-position-right"),
        (OutlinePosition::Left, "preferences-outline-position-left"),
    ] {
        click_general_preference(&app, cx, selector);
        assert_eq!(
            markion::load_app_preferences(&path)
                .unwrap()
                .outline_position,
            position
        );
        app.update(cx, |app, _| {
            assert_eq!(app.current_preferences().outline_position, position);
            let tab = app.active_tab();
            assert_eq!(tab.document.version(), version);
            assert_eq!(tab.document.text(), text);
            assert_eq!(tab.document.is_dirty(), dirty);
            assert_eq!(tab.selected_range, selected);
            assert_eq!(tab.undo_stack.len(), undo_len);
            assert_eq!(tab.outline_folding.borrow().collapsed_keys().len(), 1);
            assert!(Arc::ptr_eq(&preview, &tab.document.preview_blocks_shared()));
            assert!(Arc::ptr_eq(&visual, &tab.document.visual_blocks_shared()));
        });
    }
    app.update(cx, |app, cx| {
        app.preferences_panel_open = false;
        app.sidebar_visible = false;
        app.set_outline_position(OutlinePosition::Right, cx);
        assert!(!app.sidebar_visible);
        cx.notify();
    });
    cx.run_until_parked();
    let workspace = cx.debug_bounds("workspace-row").unwrap();
    let document = cx.debug_bounds("document-workspace-column").unwrap();
    assert_eq!(document.left(), workspace.left());
    assert_eq!(document.right(), workspace.right());
    app.update_in(cx, |app, window, cx| {
        app.select_preferences_sidebar_tab(SidebarTab::Outline, window, cx);
    });
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(app.outline_position, OutlinePosition::Right);
        assert!(app.outline_visible);
        assert!(
            !app.sidebar_visible,
            "showing Outline must leave hidden Files alone"
        );
    });
}

fn drag_sidebar(cx: &mut VisualTestContext, selector: &'static str, delta: f32) {
    let start = cx.debug_bounds(selector).unwrap().center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        cx.simulate_mouse_move(
            point(start.x + px(delta * step as f32 / 4.), start.y),
            MouseButton::Left,
            Modifiers::none(),
        );
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(
        point(start.x + px(delta), start.y),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.run_until_parked();
}

#[gpui::test]
fn outline_position_resize_uses_inner_edge_and_preserves_width_limits(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.session_path = dir.path().join("session.toml");
        app.sidebar_tab = SidebarTab::Outline;
        app.outline_position = OutlinePosition::Right;
        app
    });
    cx.simulate_resize(size(px(1400.), px(620.)));
    for right_outline in [false, true] {
        let selector = if right_outline {
            "outline-resize-handle"
        } else {
            "sidebar-resize-handle"
        };
        app.update(cx, |app, cx| {
            app.sidebar_width = DEFAULT_SIDEBAR_WIDTH;
            app.outline_width = DEFAULT_SIDEBAR_WIDTH;
            cx.notify();
        });
        cx.run_until_parked();
        let direction = if right_outline { -1. } else { 1. };
        drag_sidebar(cx, selector, 60. * direction);
        app.update(cx, |app, _| {
            let (width, other) = if right_outline {
                (app.outline_width, app.sidebar_width)
            } else {
                (app.sidebar_width, app.outline_width)
            };
            assert!((width - (DEFAULT_SIDEBAR_WIDTH + 60.)).abs() <= 1.);
            assert_eq!(other, DEFAULT_SIDEBAR_WIDTH);
        });
        drag_sidebar(cx, selector, 400. * direction);
        app.update(cx, |app, _| {
            assert_eq!(
                if right_outline {
                    app.outline_width
                } else {
                    app.sidebar_width
                },
                SIDEBAR_MAX_WIDTH
            )
        });
        drag_sidebar(cx, selector, -400. * direction);
        app.update(cx, |app, _| {
            assert_eq!(
                if right_outline {
                    app.outline_width
                } else {
                    app.sidebar_width
                },
                SIDEBAR_MIN_WIDTH
            )
        });

        app.update(cx, |app, cx| {
            if right_outline {
                app.sidebar_width = 310.;
            } else {
                app.outline_width = 310.;
            }
            cx.notify();
        });
        cx.run_until_parked();
        let handle = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_event(MouseDownEvent {
            position: handle,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            position: handle,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count: 2,
        });
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(
                if right_outline {
                    app.outline_width
                } else {
                    app.sidebar_width
                },
                DEFAULT_SIDEBAR_WIDTH
            );
            assert_eq!(
                if right_outline {
                    app.sidebar_width
                } else {
                    app.outline_width
                },
                310.
            );
            app.flush_layout();
            // App session writes are disabled in GPUI tests; exercise the
            // storage adapter explicitly against this test's temporary file.
            markion::save_session_state(&app.session_path, &app.session).unwrap();
            let saved = markion::load_session_state(&app.session_path).unwrap();
            assert_eq!(saved.layout.sidebar_width, Some(app.sidebar_width));
            assert_eq!(saved.layout.outline_width, Some(app.outline_width));
        });
    }
}

#[gpui::test]
fn outline_position_reset_restores_left_and_keeps_saved_width(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.preferences_path = path.clone();
        app.outline_position = OutlinePosition::Right;
        app.sidebar_width = 310.;
        app.outline_width = 270.;
        app.sync_layout_panes();
        app
    });
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.dispatch_action(ResetPreferences);
    cx.simulate_prompt_answer(t(Language::En, Msg::DialogButtonReset));
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(app.outline_position, OutlinePosition::Left);
        assert_eq!(app.sidebar_width, 310.);
        assert_eq!(app.session.layout.sidebar_width, Some(310.));
        assert_eq!(app.session.layout.outline_width, Some(270.));
    });
    assert_eq!(
        markion::load_app_preferences(&path)
            .unwrap()
            .outline_position,
        OutlinePosition::Left
    );
}
