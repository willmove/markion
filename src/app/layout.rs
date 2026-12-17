use super::*;

const LAYOUT_PERSIST_DEBOUNCE: Duration = Duration::from_millis(300);
const MIN_DOCUMENT_WORKSPACE_WIDTH: f32 = 520.;

pub(super) struct SidebarLayout {
    pub left: Option<Pixels>,
    pub right: Option<Pixels>,
}

impl SidebarLayout {
    pub(super) fn width(&self, pane: SidebarPane) -> Option<Pixels> {
        match pane {
            SidebarPane::Left => self.left,
            SidebarPane::RightOutline => self.right,
        }
    }
}

/// Map a session `[layout]` table onto GPUI window bounds for `open_window`.
///
/// A recorded origin that no longer intersects any display is discarded and
/// the (clamped) size is centered on the primary display as a windowed window.
pub(super) fn startup_window_bounds(layout: &SessionLayout, cx: &App) -> WindowBounds {
    let (width, height) = layout.normalized_window_size();
    let size = size(px(width), px(height));
    let displays = current_display_rects(cx);
    let visible_origin = match (layout.x, layout.y) {
        (Some(x), Some(y)) if layout_rect_is_visible((x, y, width, height), &displays) => {
            Some(point(px(x), px(y)))
        }
        _ => None,
    };

    match visible_origin {
        Some(origin) => {
            let bounds = Bounds { origin, size };
            if layout.maximized {
                WindowBounds::Maximized(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            }
        }
        None => WindowBounds::Windowed(Bounds::centered(None, size, cx)),
    }
}

fn current_display_rects(cx: &App) -> Vec<(f32, f32, f32, f32)> {
    cx.displays()
        .into_iter()
        .map(|display| {
            let bounds = display.bounds();
            (
                f32::from(bounds.origin.x),
                f32::from(bounds.origin.y),
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
            )
        })
        .collect()
}

impl MarkionApp {
    pub(super) fn docked_ai_width(&self, viewport_width: Pixels) -> Option<Pixels> {
        (self.immersion.is_none() && self.ai_ui.open && viewport_width >= px(900.))
            .then(|| px(self.ai_ui.width))
    }

    pub(super) fn sidebar_layout(&self, workspace_width: Pixels) -> SidebarLayout {
        if self.immersion.is_some() {
            return SidebarLayout {
                left: None,
                right: None,
            };
        }
        let budget = f32::from(workspace_width) - MIN_DOCUMENT_WORKSPACE_WIDTH;
        let minimum = SIDEBAR_MIN_WIDTH + SIDEBAR_DIVIDER_WIDTH;
        let left = self.sidebar_requested(SidebarPane::Left) && budget >= minimum;
        let right = self.sidebar_requested(SidebarPane::RightOutline)
            && budget >= if left { 2. * minimum } else { minimum };

        // Reserve the right pane's minimum first, then give Files priority
        // over the space above that minimum while both panes are docked.
        let left_budget = budget - if right { minimum } else { 0. };
        let left_width = left.then(|| self.sidebar_width.min(left_budget - SIDEBAR_DIVIDER_WIDTH));
        let right_budget = budget - left_width.map_or(0., |width| width + SIDEBAR_DIVIDER_WIDTH);
        let right_width =
            right.then(|| self.outline_width.min(right_budget - SIDEBAR_DIVIDER_WIDTH));

        SidebarLayout {
            left: left_width.map(px),
            right: right_width.map(px),
        }
    }

    pub(super) fn window_sidebar_layout(&self, window: &Window) -> SidebarLayout {
        let width = window_controls::content_viewport_size(window).width;
        self.sidebar_layout(width - self.docked_ai_width(width).unwrap_or(px(0.)))
    }

    pub(super) fn sidebar_requested(&self, pane: SidebarPane) -> bool {
        match pane {
            SidebarPane::Left => self.sidebar_visible,
            SidebarPane::RightOutline => {
                self.outline_position == OutlinePosition::Right && self.outline_visible
            }
        }
    }

    pub(super) fn sidebar_is_open(&self, pane: SidebarPane, window: &Window) -> bool {
        self.sidebar_requested(pane)
            && (self.sidebar_overlay == Some(pane)
                || self.window_sidebar_layout(window).width(pane).is_some())
    }

    pub(super) fn reveal_sidebar_if_collapsed(&mut self, pane: SidebarPane, window: &Window) {
        if self.window_sidebar_layout(window).width(pane).is_none() {
            self.sidebar_overlay = Some(pane);
        }
    }

    pub(super) fn install_layout_persistence(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.capture_window_layout(window);
        let subscription = cx.observe_window_bounds(window, |app, window, cx| {
            app.capture_window_layout(window);
            app.schedule_persist_layout(cx);
        });
        self.layout_bounds_subscription = Some(subscription);
    }

    pub(super) fn capture_window_layout(&mut self, window: &Window) {
        self.apply_window_bounds(window.window_bounds());
    }

    pub(super) fn apply_window_bounds(&mut self, bounds: WindowBounds) {
        match bounds {
            WindowBounds::Fullscreen(_) => {}
            WindowBounds::Maximized(bounds) => {
                self.session.layout.maximized = true;
                write_layout_bounds(&mut self.session.layout, bounds);
            }
            WindowBounds::Windowed(bounds) => {
                self.session.layout.maximized = false;
                write_layout_bounds(&mut self.session.layout, bounds);
            }
        }
    }

    pub(super) fn sync_layout_panes(&mut self) {
        self.session.layout.sidebar_width = Some(self.sidebar_width);
        self.session.layout.outline_width = Some(self.outline_width);
        self.session.layout.editor_split_ratio = Some(self.editor_split_ratio);
    }

    pub(super) fn schedule_persist_layout(&mut self, cx: &mut Context<Self>) {
        self.layout_persist_generation = self.layout_persist_generation.wrapping_add(1);
        let generation = self.layout_persist_generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(LAYOUT_PERSIST_DEBOUNCE)
                .await;
            let _ = this.update(cx, |app, _| {
                if app.layout_persist_generation != generation {
                    return;
                }
                app.flush_layout();
            });
        })
        .detach();
    }

    pub(super) fn flush_layout(&mut self) {
        self.sync_layout_panes();
        self.persist_session();
    }
}

fn write_layout_bounds(layout: &mut SessionLayout, bounds: Bounds<Pixels>) {
    layout.x = Some(f32::from(bounds.origin.x));
    layout.y = Some(f32::from(bounds.origin.y));
    layout.width = Some(f32::from(bounds.size.width));
    layout.height = Some(f32::from(bounds.size.height));
}
