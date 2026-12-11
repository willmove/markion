use std::path::PathBuf;
use std::time::{Duration, Instant};

use gpui::{Modifiers, MouseButton, MouseExitEvent, MouseMoveEvent, MouseUpEvent, TestAppContext};

use super::scrollbar::{
    PANE_SCROLLBAR_DRAG_ALPHA, PANE_SCROLLBAR_HIDDEN_ALPHA, PANE_SCROLLBAR_HOVER_ALPHA,
    PANE_SCROLLBAR_SUBTLE_ALPHA, PaneScrollbarVisualState, SCROLLBAR_HIDE_DURATION,
    SCROLLBAR_SHOW_DURATION, ScrollbarVisualTier,
};
use super::*;

#[test]
fn scrollbar_visual_state_transitions_and_interruptible_animation() {
    let t0 = Instant::now();
    let mut state = PaneScrollbarVisualState::new(t0);
    assert_eq!(state.tier(), ScrollbarVisualTier::Hidden);
    let initial = state.sample(t0);
    assert_eq!(initial.width, PANE_SCROLLBAR_HIDDEN_WIDTH);
    assert_eq!(initial.alpha, PANE_SCROLLBAR_HIDDEN_ALPHA);
    assert!(!initial.animating);

    // Hidden -> Subtle smoothly expands width and fades in from zero.
    assert!(state.set_tier(ScrollbarVisualTier::Subtle, t0));
    let mid_show = state.sample(t0 + SCROLLBAR_SHOW_DURATION / 2);
    assert!(mid_show.animating);
    assert!(
        mid_show.width > PANE_SCROLLBAR_HIDDEN_WIDTH && mid_show.width < PANE_SCROLLBAR_IDLE_WIDTH
    );
    assert!(
        mid_show.alpha > PANE_SCROLLBAR_HIDDEN_ALPHA
            && mid_show.alpha < PANE_SCROLLBAR_SUBTLE_ALPHA
    );

    let settled_subtle = state.sample(t0 + SCROLLBAR_SHOW_DURATION);
    assert!(!settled_subtle.animating);
    assert_eq!(settled_subtle.width, PANE_SCROLLBAR_IDLE_WIDTH);
    assert_eq!(settled_subtle.alpha, PANE_SCROLLBAR_SUBTLE_ALPHA);

    // Subtle -> Expanded grows from slim to thicker and becomes more prominent.
    let t1 = t0 + SCROLLBAR_SHOW_DURATION + Duration::from_millis(10);
    assert!(state.set_tier(ScrollbarVisualTier::Expanded, t1));
    let mid_expand = state.sample(t1 + SCROLLBAR_SHOW_DURATION / 2);
    assert!(mid_expand.animating);
    assert!(
        mid_expand.width > PANE_SCROLLBAR_IDLE_WIDTH
            && mid_expand.width < PANE_SCROLLBAR_HOVER_WIDTH
    );
    assert!(
        mid_expand.alpha > PANE_SCROLLBAR_SUBTLE_ALPHA
            && mid_expand.alpha < PANE_SCROLLBAR_HOVER_ALPHA
    );

    // Interrupt mid-expansion back to Hidden: starts from the current mid-flight sample without jump.
    let t2 = t1 + SCROLLBAR_SHOW_DURATION / 2;
    assert!(state.set_tier(ScrollbarVisualTier::Hidden, t2));
    let start_hide = state.sample(t2);
    assert!((start_hide.width - mid_expand.width).abs() < 1e-4);
    assert!((start_hide.alpha - mid_expand.alpha).abs() < 1e-4);
    assert!(start_hide.animating);

    let settled_hidden = state.sample(t2 + SCROLLBAR_HIDE_DURATION);
    assert!(!settled_hidden.animating);
    assert_eq!(settled_hidden.width, PANE_SCROLLBAR_HIDDEN_WIDTH);
    assert_eq!(settled_hidden.alpha, PANE_SCROLLBAR_HIDDEN_ALPHA);

    // Dragging deepens prominence above Expanded.
    let t3 = t2 + SCROLLBAR_HIDE_DURATION + Duration::from_millis(10);
    assert!(state.set_tier(ScrollbarVisualTier::Dragging, t3));
    let settled_drag = state.sample(t3 + Duration::from_millis(150));
    assert!(!settled_drag.animating);
    assert_eq!(settled_drag.width, PANE_SCROLLBAR_HOVER_WIDTH);
    assert_eq!(settled_drag.alpha, PANE_SCROLLBAR_DRAG_ALPHA);
    assert!(settled_drag.alpha > PANE_SCROLLBAR_HOVER_ALPHA);
}

#[gpui::test]
fn overlay_scrollbars_hide_at_rest_reveal_on_hover_and_expand_on_track_hover(
    cx: &mut TestAppContext,
) {
    let root = PathBuf::from("/tmp/markion-overlay-scrollbar-test");
    let mut markdown = String::new();
    for index in 0..80 {
        markdown.push_str(&format!(
            "# Heading {index}\n\nParagraph content for section {index}.\n\n"
        ));
    }
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(&markdown))];
        app.workspace_root = root.clone();
        app.file_tree = Some(tests::overflowing_flat_file_tree(&root, 80));
        app.sidebar_visible = true;
        app.sidebar_tab = SidebarTab::Files;
        app.outline_position = OutlinePosition::Right;
        app.outline_visible = true;
        app.view_mode = ViewMode::VisualEdit;
        app
    });
    cx.simulate_resize(size(px(1000.), px(360.)));
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.run_until_parked();
    app.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();

    // All overflowing panes stay hidden at rest when the pointer is not hovering.
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Outline),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_sample(PaneScrollTarget::FileTree, Instant::now())
                .alpha,
            0.
        );
    });

    let (files_bounds, visual_bounds, outline_bounds) = app.update(cx, |app, _| {
        (
            app.file_tree_scroll.bounds(),
            app.active_tab().visual_list.viewport_bounds(),
            app.outline_scroll.bounds(),
        )
    });
    assert!(files_bounds.size.height > px(0.));
    assert!(visual_bounds.size.height > px(0.));
    assert!(outline_bounds.size.height > px(0.));

    // Hover inside Files pane -> slim subtle reveal; other panes remain hidden.
    cx.simulate_mouse_move(
        point(files_bounds.left() + px(24.), files_bounds.center().y),
        None,
        Modifiers::none(),
    );
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Subtle
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Outline),
            ScrollbarVisualTier::Hidden
        );
    });

    // Hover Files right-side scrollbar gutter -> expands width and prominence.
    let files_track_x = files_bounds.right() - px(4.);
    cx.simulate_mouse_move(
        point(files_track_x, files_bounds.top() + px(16.)),
        None,
        Modifiers::none(),
    );
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Expanded
        );
    });

    // Grab and drag the Files thumb horizontally outside the sidebar -> holds Dragging and scrolls.
    let grab_y = files_bounds.top() + px(PANE_SCROLLBAR_EDGE_INSET + 12.);
    cx.simulate_mouse_down(
        point(files_track_x, grab_y),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Dragging
        );
    });
    cx.simulate_event(MouseMoveEvent {
        position: point(visual_bounds.center().x, files_bounds.center().y),
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::none(),
    });
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Dragging
        );
        assert!(app.file_tree_scroll.offset().y < px(0.));
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: point(visual_bounds.center().x, files_bounds.center().y),
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Hidden
        );
    });

    // Hover main Visual Edit pane, then its right-edge track, then move to right Outline pane.
    cx.simulate_mouse_move(visual_bounds.center(), None, Modifiers::none());
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Subtle
        );
    });
    let visual_track = cx
        .debug_bounds("visual-pane-scrollbar")
        .expect("visual scrollbar bounds");
    assert!(visual_track.left() >= visual_bounds.right() - px(1.));
    cx.simulate_mouse_move(visual_track.center(), None, Modifiers::none());
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Expanded
        );
    });

    cx.simulate_mouse_move(outline_bounds.center(), None, Modifiers::none());
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Outline),
            ScrollbarVisualTier::Subtle
        );
    });
    cx.simulate_mouse_move(
        point(outline_bounds.right() - px(4.), outline_bounds.center().y),
        None,
        Modifiers::none(),
    );
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Outline),
            ScrollbarVisualTier::Expanded
        );
    });

    // Leaving the window hides any hovered scrollbar cleanly.
    cx.simulate_event(MouseExitEvent {
        position: point(px(-10.), px(-10.)),
        pressed_button: None,
        modifiers: Modifiers::none(),
    });
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::FileTree),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Hidden
        );
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Outline),
            ScrollbarVisualTier::Hidden
        );
    });
}

#[gpui::test]
fn overlay_scrollbar_hides_when_modal_occludes_hovered_pane(cx: &mut TestAppContext) {
    let mut markdown = String::new();
    for index in 0..80 {
        markdown.push_str(&format!(
            "# Section {index}\n\nBody text for section {index}.\n\n"
        ));
    }
    let (app, cx) = cx.add_window_view(|_, cx| {
        let mut app = MarkionApp::new(cx);
        app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(&markdown))];
        app.sidebar_visible = false;
        app.outline_visible = false;
        app.view_mode = ViewMode::VisualEdit;
        app
    });
    cx.simulate_resize(size(px(900.), px(420.)));
    cx.update(|window, cx| {
        window.focus(&app.read(cx).focus_handle.clone(), cx);
        window.activate_window();
    });
    cx.run_until_parked();
    app.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();

    let visual_bounds = app.update(cx, |app, _| app.active_tab().visual_list.viewport_bounds());
    cx.simulate_mouse_move(visual_bounds.center(), None, Modifiers::none());
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Subtle
        );
    });

    // Open Preferences modal directly over the cursor without moving the pointer.
    cx.dispatch_action(ShowPreferences);
    cx.run_until_parked();
    // Moving the pointer on the modal verifies occlusion hides the pane scrollbar behind it.
    cx.simulate_mouse_move(
        visual_bounds.center() + point(px(1.), px(0.)),
        None,
        Modifiers::none(),
    );
    cx.run_until_parked();
    app.update(cx, |app, _| {
        assert_eq!(
            app.scrollbar_tier(PaneScrollTarget::Visual),
            ScrollbarVisualTier::Hidden
        );
    });
}
