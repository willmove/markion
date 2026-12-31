use super::*;
use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, VisualTestContext};

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    cx.simulate_click(bounds.center(), Modifiers::none());
    cx.run_until_parked();
}

fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_mouse_move(bounds.center(), None, Modifiers::none());
    cx.run_until_parked();
}

fn accessible_control(cx: &mut VisualTestContext, label: &str, role: &str) -> serde_json::Value {
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["label"] == label && node["aria"]["role"] == role)
        .unwrap_or_else(|| panic!("missing {role} {label} in {tree}"))
        .clone()
}

fn run_accessible_action(
    cx: &mut VisualTestContext,
    node: &serde_json::Value,
    action: gpui::AccessibleAction,
) {
    let id = node["accesskit_id"].as_str().unwrap().parse().unwrap();
    cx.simulate_accessibility_action(id, action);
}

#[gpui::test]
fn workspace_and_preferences_expose_named_focus_targets(cx: &mut TestAppContext) {
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.language = Language::ZhHans;
        app
    });
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.simulate_accessibility_activation();
    let focus = |cx: &mut VisualTestContext| {
        let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        tree["nodes"][tree["gpui_focus"].as_str().unwrap()]["aria"].clone()
    };
    let workspace = focus(cx);
    assert_eq!(workspace["role"], "Group");
    assert_eq!(
        workspace["label"],
        app.read_with(cx, |app, _| app.active_tab().title())
    );
    cx.dispatch_action(ShowPreferences);
    cx.run_until_parked();
    let dialog = focus(cx);
    assert_eq!(dialog["role"], "Dialog");
    assert_eq!(dialog["label"], t(Language::ZhHans, Msg::ItemPreferences));
}

#[gpui::test]
fn accessible_view_mode_controls_and_document_tabs_share_desktop_actions(cx: &mut TestAppContext) {
    use gpui::AccessibleAction::{Click, Collapse, Expand};

    let language = Language::ZhHans;
    for compact in [false, true] {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.language = language;
            app.compact_interface = compact;
            app.view_mode = ViewMode::VisualEdit;
            app.tabs = [
                ("alpha.md", "First document"),
                ("beta.md", "Second document"),
            ]
            .into_iter()
            .map(|(name, text)| {
                EditorTab::new(MarkdownDocument::recovered(text, Some(name.into())))
            })
            .collect();
            app.active_tab = 0;
            app
        });
        cx.update(|window, cx| {
            window.focus(&app.read(cx).focus_handle.clone(), cx);
            window.activate_window();
        });
        cx.simulate_accessibility_activation();

        let second_tab = accessible_control(cx, "beta.md", "Tab");
        assert_eq!(second_tab["aria"]["selected"], false);
        run_accessible_action(cx, &second_tab, Click);
        assert_eq!(app.read_with(cx, |app, _| app.active_tab), 1);
        assert_eq!(
            accessible_control(cx, "beta.md", "Tab")["aria"]["selected"],
            true
        );

        if compact {
            let menu = accessible_control(cx, t(language, Msg::CompactApplicationMenu), "Button");
            run_accessible_action(cx, &menu, Expand);
        }
        let view = accessible_control(
            cx,
            t(language, Msg::MenuView),
            if compact { "MenuItem" } else { "Button" },
        );
        run_accessible_action(cx, &view, Expand);
        assert_eq!(
            app.read_with(cx, |app, _| app.active_menu),
            Some(AppMenu::View)
        );
        run_accessible_action(cx, &view, Collapse);
        assert_eq!(
            app.read_with(cx, |app, _| app.active_menu),
            compact.then_some(AppMenu::All)
        );
        run_accessible_action(cx, &view, Expand);
        let visual = accessible_control(cx, t(language, Msg::ItemVisualEditMode), "MenuItemRadio");
        assert_eq!(visual["aria"]["toggled"], "True");
        let read = accessible_control(cx, t(language, Msg::ItemReadMode), "MenuItemRadio");
        run_accessible_action(cx, &read, Click);
        assert_eq!(app.read_with(cx, |app, _| app.view_mode), ViewMode::Read);

        // Closing the dirty tab through its accessibility action uses the
        // same prompt as its close icon.
        let beta = accessible_control(cx, "beta.md", "Tab");
        let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let close = beta["children"]
            .as_array()
            .unwrap()
            .iter()
            .map(|child| &tree["nodes"][child.as_str().unwrap()])
            .find(|child| child["aria"]["label"] == t(language, Msg::ItemCloseTab))
            .unwrap();
        run_accessible_action(cx, close, Click);
        assert!(cx.update(|window, _| window.has_active_prompt()));
        cx.simulate_keystrokes("escape");
        assert_eq!(app.read_with(cx, |app, _| app.tabs.len()), 2);
    }
}

#[gpui::test]
fn interface_zoom_keeps_preference_buttons_clickable_at_their_scaled_positions(
    cx: &mut TestAppContext,
) {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.toml");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.preferences_path = config.clone();
        app
    });
    cx.simulate_resize(size(px(760.), px(430.)));
    let (native_bounds, viewport) = cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
        (window.bounds(), window.viewport_size())
    });
    cx.dispatch_action(ShowPreferences);
    click(cx, "interface-zoom-125");
    assert_eq!(load_app_preferences(&config).unwrap().interface_zoom, 125);
    cx.update(|window, _| {
        assert_eq!(window.bounds(), native_bounds);
        assert_eq!(window.viewport_size(), viewport.map(|length| length * 0.8));
    });

    let reset_bounds = cx.debug_bounds("interface-zoom-100").unwrap();
    cx.simulate_click(reset_bounds.center() * 1.25, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(load_app_preferences(&config).unwrap().interface_zoom, 100);
    cx.update(|window, _| assert_eq!(window.viewport_size(), viewport));
}

#[test]
fn github_dark_active_controls_meet_text_contrast() {
    let theme = builtin_theme_definitions()
        .into_iter()
        .find(|theme| theme.name == "GitHub Dark")
        .unwrap();
    let palette = theme_palette_from_definition(&theme);
    assert!(contrast_ratio(palette.active_text, palette.active_bg) >= 4.5);
    assert!(contrast_ratio(palette.text, palette.active_bg) >= 4.5);
}

#[gpui::test]
fn compact_interface_shares_one_row_and_keeps_sidebar_and_preferences_reachable(
    cx: &mut TestAppContext,
) {
    let config_dir = tempfile::tempdir().unwrap();
    let config = config_dir.path().join("config.toml");
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        assert!(app.compact_interface);
        app.preferences_path = config.clone();
        app.compact_interface = false;
        app.sidebar_visible = true;
        app.outline_position = OutlinePosition::Right;
        app.outline_visible = true;
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("# Test\n"))];
        app.active_tab = 0;
        app
    });
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| app.sidebar_visible
        && !app.outline_panel_visible()));
    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| app.sidebar_visible
        && app.outline_panel_visible()));
    cx.dispatch_action(ShowPreferences);
    cx.run_until_parked();
    let row = cx.debug_bounds("preference-compact-interface").unwrap();
    cx.simulate_click(
        point(row.right() - px(24.), row.center().y),
        Modifiers::none(),
    );
    cx.run_until_parked();
    let saved = load_app_preferences(&config).unwrap();
    assert!(saved.compact_interface && saved.compact_translucency);
    #[cfg(windows)]
    app.update(cx, |app, _| {
        assert!(!app.compact_uses_window_backdrop());
        assert_eq!(app.secondary_panel_background(app.palette()).a, 1.);
    });
    let row = cx.debug_bounds("preference-compact-translucency").unwrap();
    cx.simulate_click(
        point(row.right() - px(24.), row.center().y),
        Modifiers::none(),
    );
    cx.run_until_parked();
    assert!(!load_app_preferences(&config).unwrap().compact_translucency);
    cx.dispatch_action(ClearFileTreeSearch);
    cx.run_until_parked();

    let chrome = cx.debug_bounds("compact-chrome-row").unwrap();
    let menu = cx.debug_bounds("compact-menu-button").unwrap();
    let tabs = cx.debug_bounds("document-tab-scroll-strip").unwrap();
    let new_tab = cx.debug_bounds("new-tab-button").unwrap();
    let preferences = cx.debug_bounds("compact-preferences-button").unwrap();
    assert!(menu.right() < tabs.left() && tabs.right() <= new_tab.left());
    assert!(new_tab.right() < preferences.left());
    for bounds in [menu, tabs, new_tab, preferences] {
        assert!(bounds.top() >= chrome.top() && bounds.bottom() <= chrome.bottom());
    }
    let workspace = cx.debug_bounds("document-workspace-column").unwrap();
    click(cx, "compact-sidebar-button");
    assert!(cx.debug_bounds("document-workspace-column").unwrap().left() < workspace.left());
    assert!(app.update(cx, |app, _| !app.sidebar_visible && app.outline_visible));
    click(cx, "compact-sidebar-button");
    assert_eq!(
        cx.debug_bounds("document-workspace-column").unwrap(),
        workspace
    );

    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| app.sidebar_visible
        && !app.outline_panel_visible()));
    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| app.sidebar_visible
        && app.outline_panel_visible()));
    app.update(cx, |app, cx| {
        app.set_outline_position(OutlinePosition::Left, cx)
    });
    cx.run_until_parked();
    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| app.outline_panel_visible()));
    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| !app.sidebar_visible));
    click(cx, "outline-toggle-button");
    assert!(app.update(cx, |app, _| app.outline_panel_visible()));
    click(cx, "new-tab-button");
    click(cx, "compact-preferences-button");
    app.update(cx, |app, _| {
        assert_eq!(app.tabs.len(), 2);
        assert!(app.preferences_panel_open);
        assert_eq!(app.preferences_tab, PreferencesTab::General);
        assert_eq!(app.secondary_panel_background(app.palette()).a, 1.);
        assert!(!app.compact_uses_window_backdrop());
        assert_eq!(app.palette().app_bg.a, 1.);
        assert_eq!(app.palette().surface_bg.a, 1.);
        let theme = app.palette();
        let solid = app.chrome_item_palette(theme);
        assert_eq!(solid.panel_bg.a, 1.);
        assert_eq!(solid.active_bg.a, 1.);

        // Test windows have no native backdrop. Model the successful
        // composition state to check the fills used by the rows and tabs.
        let old_backdrop = app.compact_backdrop_applied.replace(true);
        let old_blurred = std::mem::replace(&mut app.compact_backdrop_blurred, true);
        let items = app.chrome_item_palette(theme);
        assert_eq!(
            app.secondary_panel_background(theme).a,
            compact_chrome::SECONDARY_PANEL_BACKDROP_ALPHA
        );
        #[cfg(target_os = "macos")]
        assert!(
            app.secondary_panel_background(theme).a > 0.82
                && app.secondary_panel_background(theme).a < 0.90
        );
        #[cfg(target_os = "linux")]
        {
            assert!(
                app.secondary_panel_background(theme).a > 0.85
                    && app.secondary_panel_background(theme).a < 1.0
            );
            app.compact_backdrop_blurred = false;
            let unblurred_bg = app.secondary_panel_background(theme);
            let unblurred_items = app.chrome_item_palette(theme);
            assert_eq!(
                unblurred_bg.a,
                compact_chrome::SECONDARY_PANEL_UNBLURRED_BACKDROP_ALPHA
            );
            assert!(unblurred_bg.a > compact_chrome::SECONDARY_PANEL_BACKDROP_ALPHA);
            assert_eq!(
                unblurred_items.surface_bg.a,
                compact_chrome::CHROME_ITEM_UNBLURRED_SURFACE_ALPHA
            );
            assert_eq!(
                unblurred_items.active_bg.a,
                compact_chrome::CHROME_ITEM_UNBLURRED_ACTIVE_ALPHA
            );
            assert!(unblurred_items.surface_bg.a > compact_chrome::CHROME_ITEM_SURFACE_ALPHA);
            assert!(unblurred_items.active_bg.a > compact_chrome::CHROME_ITEM_ACTIVE_ALPHA);
        }
        assert_eq!(items.panel_bg.a, 0.);
        assert!(items.surface_bg.a > 0. && items.surface_bg.a < 1.);
        assert!(items.active_bg.a > 0. && items.active_bg.a < 1.);
        assert_eq!(items.text, theme.text);
        assert_eq!(items.active_text, theme.active_text);
        app.compact_backdrop_blurred = old_blurred;
        app.compact_backdrop_applied = old_backdrop;
    });
}

#[gpui::test]
fn compact_menus_fit_the_viewport_and_keep_nested_actions_reachable(cx: &mut TestAppContext) {
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.compact_interface = true;
        app.sidebar_visible = false;
        app.outline_visible = false;
        app
    });
    cx.simulate_resize(size(px(320.), px(360.)));
    cx.update(|window, cx| {
        bind_app_keys(cx, &BTreeMap::new());
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.run_until_parked();

    click(cx, "compact-menu-button");
    let categories = cx.debug_bounds("compact-menu-categories").unwrap();
    let menu_button = cx.debug_bounds("compact-menu-button").unwrap();
    assert_eq!(categories.left(), menu_button.left());

    hover(cx, "compact-menu-category-4");
    assert!(app.update(cx, |app, _| app.active_menu == Some(AppMenu::Format)));
    let format = cx.debug_bounds("application-menu-panel").unwrap();
    assert!(format.left() >= categories.right() && format.right() <= px(320.));
    click(cx, "format-menu-images");
    let images = cx.debug_bounds("app-submenu-format-images").unwrap();
    assert!(images.right() <= px(320.) && images.bottom() <= px(360.));
    click(cx, "compact-menu-back");
    assert!(app.update(cx, |app, _| {
        app.active_menu == Some(AppMenu::Format) && !app.format_images_submenu_open
    }));

    hover(cx, "compact-menu-category-3");
    assert!(app.update(cx, |app, _| app.active_menu == Some(AppMenu::Paragraph)));
    let paragraph = cx.debug_bounds("application-menu-panel").unwrap();
    assert!(paragraph.bottom() <= px(360.));
    let first = cx.debug_bounds("paragraph-menu-first-command").unwrap();
    cx.simulate_event(ScrollEvent {
        source: gpui::ScrollSource::Pointer,
        position: paragraph.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-14.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("paragraph-menu-first-command")
            .unwrap()
            .top()
            < first.top()
    );
    cx.simulate_keystrokes("escape");
    assert!(app.update(cx, |app, _| app.active_menu.is_none()));

    click(cx, "compact-menu-button");
    click(cx, "compact-menu-button");
    assert!(app.update(cx, |app, _| app.active_menu.is_none()));
    click(cx, "compact-menu-button");
    cx.simulate_click(point(px(310.), px(340.)), Modifiers::none());
    cx.run_until_parked();
    assert!(app.update(cx, |app, _| app.active_menu.is_none()));
}

#[gpui::test]
fn exit_is_below_help_only_in_compact_mode_and_preserves_unsaved_changes(cx: &mut TestAppContext) {
    for compact in [true, false] {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.compact_interface = compact;
            app.language = Language::ZhHans;
            app
        });
        cx.simulate_resize(size(px(900.), px(800.)));
        cx.update(|window, cx| {
            window.focus(&app.read(cx).focus_handle.clone(), cx);
            window.activate_window();
        });
        cx.run_until_parked();
        cx.simulate_input("draft");
        cx.run_until_parked();
        assert!(app.read_with(cx, |app, _| app.active_tab().is_dirty()));

        if compact {
            click(cx, "compact-menu-button");
            let help = cx.debug_bounds("compact-menu-category-6").unwrap();
            let exit = cx.debug_bounds("compact-menu-exit").unwrap();
            assert_eq!(exit.left(), help.left());
            assert!(exit.top() >= help.bottom());

            hover(cx, "compact-menu-category-0");
            assert_eq!(
                app.read_with(cx, |app, _| app.active_menu),
                Some(AppMenu::File)
            );
            assert!(cx.debug_bounds("file-menu-exit").is_none());
            hover(cx, "compact-menu-exit");
            assert!(cx.debug_bounds("application-menu-panel").is_none());
            assert!(!cx.update(|window, _| window.has_active_prompt()));
            click(cx, "compact-menu-exit");
        } else {
            click(cx, "standard-menu-title-0");
            assert!(cx.debug_bounds("compact-menu-exit").is_none());
            click(cx, "file-menu-exit");
        }

        assert!(app.read_with(cx, |app, _| app.active_menu.is_none()
            && app.confirming_close));
        assert!(cx.update(|window, _| window.has_active_prompt()));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        app.read_with(cx, |app, _| {
            assert!(!app.confirming_close);
            assert!(app.active_tab().is_dirty());
            assert_eq!(app.active_tab().document.text(), "draft");
        });
    }
}

#[gpui::test]
fn format_actions_use_the_document_undo_history(cx: &mut TestAppContext) {
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.view_mode = ViewMode::Edit;
        let mut tab = EditorTab::new(MarkdownDocument::from_text("plain 世界"));
        tab.selected_range = "plain ".len().."plain 世界".len();
        app.tabs = vec![tab];
        app.active_tab = 0;
        app
    });
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.dispatch_action(Underline);
    app.update(cx, |app, _| {
        assert_eq!(app.active_tab().document.text(), "plain <u>世界</u>");
    });
    cx.dispatch_action(ClearFormatting);
    app.update(cx, |app, _| {
        assert_eq!(app.active_tab().document.text(), "plain 世界");
    });
    cx.dispatch_action(Undo);
    app.update(cx, |app, _| {
        assert_eq!(app.active_tab().document.text(), "plain <u>世界</u>");
    });
    cx.dispatch_action(Undo);
    app.update(cx, |app, _| {
        assert_eq!(app.active_tab().document.text(), "plain 世界");
    });
}

#[gpui::test]
fn standard_menu_titles_switch_an_open_dropdown_on_hover(cx: &mut TestAppContext) {
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.compact_interface = false;
        app
    });
    cx.simulate_resize(size(px(850.), px(600.)));
    cx.run_until_parked();
    for (menu, _) in MENU_BAR_CATEGORIES {
        let selector = Box::leak(format!("standard-menu-title-{}", menu.index()).into_boxed_str());
        let bounds = cx.debug_bounds(selector).unwrap();
        cx.simulate_mouse_move(bounds.center(), None, Modifiers::none());
        assert!(app.update(cx, |app, _| app.active_menu.is_none()));
        click(cx, selector);
        assert_eq!(app.update(cx, |app, _| app.active_menu), Some(menu));
        let panel = cx.debug_bounds("application-menu-panel").unwrap();
        assert_eq!(panel.left(), bounds.left(), "{menu:?} dropdown anchor");
        let other = if menu == AppMenu::Paragraph {
            AppMenu::Format
        } else {
            AppMenu::Paragraph
        };
        let other_selector =
            Box::leak(format!("standard-menu-title-{}", other.index()).into_boxed_str());
        let other_bounds = cx.debug_bounds(other_selector).unwrap();
        cx.simulate_mouse_move(other_bounds.center(), None, Modifiers::none());
        assert_eq!(app.update(cx, |app, _| app.active_menu), Some(other));
        click(cx, other_selector);
        assert!(app.update(cx, |app, _| app.active_menu.is_none()));
    }
}

/// Each native test owns a separate GPUI application. Dropping a GPUI window
/// schedules DestroyWindow on the foreground executor. Keep the loop alive
/// until that work finishes so AccessKit sees focus loss before TLS teardown.
#[cfg(windows)]
async fn close_native_test_windows(cx: &mut gpui::AsyncApp) -> anyhow::Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::time::{Duration, Instant};
    use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::IsWindow};

    for handle in cx.update(|cx| cx.windows()) {
        let raw = handle.update(cx, |_, window, _| {
            let raw = HasWindowHandle::window_handle(window).map(|h| h.as_raw());
            window.remove_window();
            raw
        })?;
        let Ok(RawWindowHandle::Win32(raw)) = raw else {
            anyhow::bail!("could not identify native test window: {raw:?}");
        };
        let hwnd = HWND(raw.hwnd.get() as _);
        let deadline = Instant::now() + Duration::from_secs(5);
        // SAFETY: IsWindow only queries the handle. GPUI owns destruction.
        while unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            anyhow::ensure!(
                Instant::now() < deadline,
                "native test window {hwnd:?} still live after 5s"
            );
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
        }
    }
    Ok(())
}

/// Run once normally and once with GPUI_DISABLE_DIRECT_COMPOSITION=1.
/// Set MARKION_TEST_REQUIRE_A11Y=1 with a UI Automation client to exercise
/// AccessKit focus changes during shutdown, even on a fast renderer.
/// The native render target catches an opaque clear underneath translucent quads.
#[cfg(windows)]
#[test]
#[ignore = "requires a Windows desktop with Desktop Acrylic and D3D11"]
fn windows_compact_backdrop_native_alpha() {
    let (tx, rx) = std::sync::mpsc::channel();
    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::Explicit)
        .with_assets(crate::ui::icon::IconAssets)
        .run(move |cx| {
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1000.), px(640.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|cx| {
                        let mut app = MarkionApp::new(cx);
                        app.sidebar_visible = true;
                        app.outline_visible = false;
                        app
                    })
                },
            );
            cx.spawn(async move |cx| {
                let result = async {
                    let handle = opening.await?;
                    if env::var("MARKION_TEST_REQUIRE_A11Y").as_deref() == Ok("1") {
                        use std::time::{Duration, Instant};
                        let deadline = Instant::now() + Duration::from_secs(10);
                        while !handle.update(cx, |_, window, _| window.is_a11y_active())? {
                            anyhow::ensure!(
                                Instant::now() < deadline,
                                "no accessibility client activated the alpha test window"
                            );
                            cx.background_executor()
                                .timer(Duration::from_millis(25))
                                .await;
                        }
                        eprintln!("AccessKit active before alpha sampling");
                    }
                    let mut samples = Vec::new();
                    for (compact, enabled) in
                        [(true, true), (true, false), (true, true), (false, true)]
                    {
                        handle.update(cx, |app, _, cx| {
                            app.compact_interface = compact;
                            app.compact_translucency = enabled;
                            cx.notify();
                        })?;
                        let sample = gpui::AnyWindowHandle::from(handle).update(
                            cx,
                            |_, window, cx| {
                                window.refresh();
                                window.draw(cx).clear(cx);
                                let image = window.render_to_image()?;
                                let (w, h) = image.dimensions();
                                // Avoid text and borders by sampling a short run in each region.
                                let alpha = |x, y| {
                                    (x..x + 32).map(|i| image.get_pixel(i, y)[3]).min().unwrap()
                                };
                                Ok::<_, anyhow::Error>([
                                    alpha(w / 2, 6),
                                    alpha(10, h / 2),
                                    alpha(w / 2, h - 6),
                                    alpha(w / 2, h / 2),
                                ])
                            },
                        )??;
                        samples.push(sample);
                    }
                    Ok::<_, anyhow::Error>(samples)
                }
                .await;
                let closed = close_native_test_windows(cx).await;
                let _ = tx.send(result.and_then(|samples| closed.map(|()| samples)));
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    let samples = rx.recv().unwrap().unwrap();
    let fallback = matches!(
        env::var("GPUI_DISABLE_DIRECT_COMPOSITION").as_deref(),
        Ok("1" | "true")
    );
    let solid = [255; 4];
    let tinted = if fallback {
        solid
    } else {
        [209, 209, 209, 255]
    };
    eprintln!("toolbar, sidebar, status, document alpha = {samples:?}");
    assert_eq!(samples, [tinted, solid, tinted, solid]);
}

#[test]
fn macos_translucency_wires_transparent_titlebar_and_under_window_blur() {
    let bootstrap = include_str!("bootstrap.rs");
    let compact_chrome = include_str!("compact_chrome.rs");
    let root_view = include_str!("root_view.rs");
    let mac_window = include_str!("../../vendor/gpui/crates/gpui_platform_macos/src/window.rs");

    assert!(bootstrap.contains("appears_transparent: true"));
    assert!(root_view.contains("self.macos_titlebar_row("));
    assert!(compact_chrome.contains("pub(super) fn macos_titlebar_row("));
    assert!(compact_chrome.contains(".bg(self.secondary_panel_background(palette))"));
    assert!(mac_window.contains("NSVisualEffectMaterial::UnderWindowBackground"));
    assert!(mac_window.contains("NSVisualEffectBlendingMode::BehindWindow"));
}

#[test]
fn linux_translucency_wires_x11_blur_and_deepin_integrated_titlebar() {
    let bootstrap = include_str!("bootstrap.rs");
    let compact_chrome = include_str!("compact_chrome.rs");
    let root_view = include_str!("root_view.rs");
    let window_controls = include_str!("window_controls.rs");
    let x11_window =
        include_str!("../../vendor/gpui/crates/gpui_platform_linux/src/linux/x11/window.rs");

    assert!(bootstrap.contains("appears_transparent: true"));
    assert!(x11_window.contains("_KDE_NET_WM_BLUR_BEHIND_REGION"));
    assert!(x11_window.contains("_DEEPIN_NO_TITLEBAR"));
    assert!(x11_window.contains("fn backdrop_blur_supported("));
    assert!(x11_window.contains("fn uses_integrated_titlebar("));
    assert!(root_view.contains("self.linux_titlebar_row(linux_titlebar_height, window, cx)"));
    assert!(compact_chrome.contains("pub(super) fn linux_titlebar_row("));
    assert!(window_controls.contains("pub(super) fn linux_titlebar_inset("));
    assert!(window_controls.contains("pub(super) fn top_titlebar_inset("));
}

#[gpui::test]
fn mode_actions_follow_available_width_and_save_errors_follow_tabs(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut a = MarkionApp::new(cx);
        a.preferences_path = dir.path().join("config.toml");
        a.tabs = vec![
            EditorTab::new(MarkdownDocument::from_text("one")),
            EditorTab::new(MarkdownDocument::from_text("two")),
        ];
        a.active_tab = 0;
        a.view_mode = ViewMode::VisualEdit;
        a
    });
    cx.update(|w, cx| {
        w.focus(&app.read(cx).focus_handle.clone(), cx);
        w.activate_window()
    });
    cx.simulate_resize(size(px(1180.), px(760.)));
    for compact in [true, false] {
        app.update(cx, |a, cx| {
            a.compact_interface = compact;
            cx.notify()
        });
        cx.run_until_parked();
        click(cx, "writing-read");
        assert_eq!(
            app.read_with(cx, |a, _| a.rendered_view_mode()),
            ViewMode::Read
        );
        click(cx, "writing-mode");
        click(cx, "writing-mode-2");
        assert_eq!(
            app.read_with(cx, |a, _| a.rendered_view_mode()),
            ViewMode::Split
        );
    }
    app.update(cx, |a, cx| {
        a.compact_interface = true;
        let _ = a
            .active_tab_mut()
            .save_explicitly(|_| Err(std::io::Error::other("offline")));
        a.status = "ok".into();
        cx.notify();
    });
    cx.simulate_resize(size(px(480.), px(420.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("writing-mode").is_some());
    assert!(cx.debug_bounds("writing-read").is_none());
    assert!(cx.debug_bounds("retry-save").is_some());
    app.update(cx, |a, cx| {
        a.active_tab = 1;
        cx.notify()
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("retry-save").is_none());
}

/// Run separately on a Windows desktop. Only synthetic content is rendered.
/// The normal application does not contain sample documents or gallery routes.
#[cfg(target_os = "windows")]
#[test]
#[ignore = "requires native GPUI rendering and an isolated configuration"]
fn windows_desktop_review_gallery() {
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/review/gallery");
    std::fs::create_dir_all(&out).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::Explicit)
        .with_assets(crate::ui::icon::IconAssets)
        .run(move |cx| {
            let opening = cx.open_window(
                WindowOptions {
                    focus: false,
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1180.), px(760.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|cx| {
                        let mut app = MarkionApp::new(cx);
                        app.sidebar_visible = false;
                        app.outline_visible = true;
                        app.outline_position = OutlinePosition::Right;
                        app.compact_translucency = false;
                        app.language = Language::ZhHans;
                        let source = include_str!("../../docs/verification/desktop-ui/sample.md");
                        let mut first = EditorTab::new(MarkdownDocument::from_text(source));
                        first.draft_title = Some("海岸观察.md".to_owned());
                        let mut second = EditorTab::new(MarkdownDocument::from_text("# Tides"));
                        second.draft_title = Some("潮汐表.md".to_owned());
                        app.tabs = vec![first, second];
                        app.active_tab = 0;
                        app.view_mode = ViewMode::VisualEdit;
                        app
                    })
                },
            );
            cx.spawn(async move |cx| {
                let result = async {
                    let handle = opening.await?;
                    for scenario in [
                        "writing",
                        "heading-start",
                        "selection",
                        "object",
                        "grip",
                        "reading",
                        "layout",
                        "standard",
                        "dark",
                        "structures-dark",
                        "structures-light",
                        "zoom",
                        "immersion",
                    ] {
                        handle.update(cx, |app, w, cx| {
                            let doc = &app.active_tab().document;
                            let start = doc.text().find("最后一班渡船").unwrap();
                            let blocks = doc.visual_blocks_shared();
                            let block = blocks
                                .iter()
                                .find(|b| b.source_range.contains(&start))
                                .unwrap();
                            let target = BlockTarget::from_block(
                                doc.version(),
                                if scenario == "grip" {
                                    &blocks[0]
                                } else {
                                    block
                                },
                            );
                            let title = blocks[0]
                                .block_prefix
                                .as_ref()
                                .map_or(0, |p| p.source_range.end);
                            let position = point(px(445.), px(184.));
                            app.dismiss_visual_block_menu();
                            app.close_mode_panel();
                            match scenario {
                                "heading-start" => {
                                    app.active_tab_mut().selected_range = title..title;
                                    w.focus(&app.focus_handle, cx);
                                }
                                "selection" | "object" => {
                                    app.active_tab_mut().selected_range =
                                        start..start + "最后一班渡船".len();
                                    app.open_visual_edit_context_menu(target, position, cx);
                                    if scenario == "object" {
                                        app.open_visual_context_submenu(
                                            BlockContextSubmenu::Object,
                                            true,
                                            cx,
                                        );
                                    }
                                }
                                "grip" => app.open_visual_block_grip_menu(
                                    target,
                                    point(px(180.), px(150.)),
                                    cx,
                                ),
                                "reading" => {
                                    app.active_tab_mut().selected_range = 0..0;
                                    app.set_view_mode(ViewMode::Read, cx);
                                    let blocks = app.active_tab().document.preview_blocks_shared();
                                    app.active_tab_mut().sync_preview_list(&blocks);
                                }
                                "layout" => app.mode_panel = true,
                                "standard" => {
                                    app.compact_interface = false;
                                    app.language = Language::En;
                                    app.status = "".into();
                                }
                                "structures-light" | "structures-dark" | "zoom" | "immersion" => {
                                    if scenario == "structures-light" {
                                        app.set_theme_selection("Paper");
                                    }
                                    if scenario == "zoom" {
                                        w.set_content_zoom(2.);
                                    }
                                    if scenario == "immersion" {
                                        w.set_content_zoom(1.);
                                        app.toggle_immersion(&ToggleImmersion, w, cx);
                                    }
                                    let tab = app.active_tab();
                                    let index = tab
                                        .preview_list_blocks
                                        .iter()
                                        .position(|b| {
                                            tab.document.text()[b.source_range().clone()]
                                                .contains("潮汐记录")
                                        })
                                        .unwrap();
                                    tab.preview_list.scroll_to(gpui::ListOffset {
                                        item_ix: index,
                                        offset_in_item: px(0.),
                                    });
                                }
                                "dark" => {
                                    app.compact_interface = true;
                                    app.set_theme_selection("GitHub Dark");
                                    app.language = Language::ZhHans;
                                }
                                _ => {
                                    app.set_theme_selection("Paper");
                                    app.status = "".into();
                                }
                            }
                            w.focus(&app.focus_handle, cx);
                            cx.notify()
                        })?;
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(180))
                            .await;
                        gpui::AnyWindowHandle::from(handle).update(cx, |_, window, cx| {
                            window.refresh();
                            window.draw(cx).clear(cx);
                            let image = window.render_to_image()?;
                            image.save(out.join(format!("{scenario}.png")))?;
                            Ok::<(), anyhow::Error>(())
                        })??;
                    }
                    Ok::<(), anyhow::Error>(())
                }
                .await;
                let closed = close_native_test_windows(cx).await;
                let _ = tx.send(result.and(closed));
                cx.update(|cx| cx.quit());
            })
            .detach()
        });
    rx.recv().unwrap().unwrap()
}
#[gpui::test]
fn application_menu_arrows_and_enter_keep_selection(cx: &mut TestAppContext) {
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut a = MarkionApp::new(cx);
        a.tabs = vec![EditorTab::new(MarkdownDocument::from_text("Sea mist"))];
        a.active_tab = 0;
        a.view_mode = ViewMode::Edit;
        a.active_tab_mut().selected_range = 0..3;
        a
    });
    cx.update(|w, cx| {
        w.focus(&app.read(cx).focus_handle.clone(), cx);
        w.activate_window();
    });
    cx.simulate_resize(size(px(740.), px(364.)));
    app.update(cx, |a, cx| a.toggle_menu(AppMenu::All, cx));
    cx.run_until_parked();
    for key in ["down", "down", "right"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    assert_eq!(app.read_with(cx, |a, _| a.active_menu), Some(AppMenu::Edit));
    for key in ["up", "up", "up", "up", "enter"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    app.update(cx, |a, _| {
        assert!(a.search_visible);
        assert_eq!(a.active_tab().document.text(), "Sea mist");
        assert_eq!(a.active_menu, None);
    })
}

#[gpui::test]
fn writing_actions_remain_reachable_in_eight_languages(cx: &mut TestAppContext) {
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut a = MarkionApp::new(cx);
        a.tabs = (0..10)
            .map(|i| {
                let mut tab = EditorTab::new(MarkdownDocument::from_text("# Hello"));
                tab.draft_title = Some(format!("A long file name with 中文 and spaces {i}.md"));
                tab
            })
            .collect();
        a.active_tab = 3;
        a
    });
    cx.update(|w, cx| {
        w.focus(&app.read(cx).focus_handle.clone(), cx);
        w.activate_window()
    });
    for lang in [
        Language::ZhHans,
        Language::En,
        Language::ZhHant,
        Language::Ja,
        Language::Fr,
        Language::De,
        Language::Es,
        Language::Ko,
    ] {
        for (compact, width) in [(true, 1180.), (false, 1180.), (true, 560.)] {
            app.update(cx, |a, cx| {
                a.language = lang;
                a.compact_interface = compact;
                cx.notify()
            });
            cx.simulate_resize(size(px(width), px(720.)));
            cx.run_until_parked();
            let mode = cx.debug_bounds("writing-mode").unwrap();
            assert!(
                mode.left() >= px(0.) && mode.right() <= px(width),
                "{mode:?} {lang:?}"
            );
            if width >= 1000. {
                let read = cx.debug_bounds("writing-read").unwrap();
                assert!(
                    mode.right() <= read.left() && read.right() <= px(width),
                    "{lang:?} {read:?}"
                );
            } else {
                let quick = cx.debug_bounds("writing-quick-open").unwrap();
                assert!(!quick.intersects(&mode));
            }
        }
    }
}
