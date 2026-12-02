use std::time::{Duration, Instant};

use gpui::{MouseExitEvent, ScrollWheelEvent};

use super::*;

pub(super) const PANE_SCROLLBAR_HIDDEN_ALPHA: f32 = 0.0;
pub(super) const PANE_SCROLLBAR_SUBTLE_ALPHA: f32 = 0.26;
pub(super) const PANE_SCROLLBAR_HOVER_ALPHA: f32 = 0.58;
pub(super) const PANE_SCROLLBAR_DRAG_ALPHA: f32 = 0.76;

pub(super) const SCROLLBAR_SHOW_DURATION: Duration = Duration::from_millis(150);
pub(super) const SCROLLBAR_HIDE_DURATION: Duration = Duration::from_millis(200);
pub(super) const SCROLLBAR_DRAG_DURATION: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScrollbarVisualTier {
    Hidden,
    Subtle,
    Expanded,
    Dragging,
}

impl ScrollbarVisualTier {
    pub(super) fn target_metrics(self) -> (f32, f32) {
        match self {
            Self::Hidden => (PANE_SCROLLBAR_HIDDEN_WIDTH, PANE_SCROLLBAR_HIDDEN_ALPHA),
            Self::Subtle => (PANE_SCROLLBAR_IDLE_WIDTH, PANE_SCROLLBAR_SUBTLE_ALPHA),
            Self::Expanded => (PANE_SCROLLBAR_HOVER_WIDTH, PANE_SCROLLBAR_HOVER_ALPHA),
            Self::Dragging => (PANE_SCROLLBAR_HOVER_WIDTH, PANE_SCROLLBAR_DRAG_ALPHA),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ScrollbarSample {
    pub(super) width: f32,
    pub(super) alpha: f32,
    pub(super) animating: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct PaneScrollbarVisualState {
    pane_hovered: bool,
    track_hovered: bool,
    tier: ScrollbarVisualTier,
    from_width: f32,
    from_alpha: f32,
    to_width: f32,
    to_alpha: f32,
    started_at: Instant,
    duration: Duration,
}

impl PaneScrollbarVisualState {
    pub(super) fn new(now: Instant) -> Self {
        let (width, alpha) = ScrollbarVisualTier::Hidden.target_metrics();
        Self {
            pane_hovered: false,
            track_hovered: false,
            tier: ScrollbarVisualTier::Hidden,
            from_width: width,
            from_alpha: alpha,
            to_width: width,
            to_alpha: alpha,
            started_at: now,
            duration: Duration::ZERO,
        }
    }

    #[cfg(test)]
    pub(super) fn tier(&self) -> ScrollbarVisualTier {
        self.tier
    }

    pub(super) fn has_hover(&self) -> bool {
        self.pane_hovered || self.track_hovered
    }

    pub(super) fn sample(&self, now: Instant) -> ScrollbarSample {
        if self.duration.is_zero() {
            return ScrollbarSample {
                width: self.to_width,
                alpha: self.to_alpha,
                animating: false,
            };
        }
        let elapsed = now.saturating_duration_since(self.started_at);
        if elapsed >= self.duration {
            return ScrollbarSample {
                width: self.to_width,
                alpha: self.to_alpha,
                animating: false,
            };
        }
        let raw_t = (elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0., 1.);
        // Cubic ease-out for snappy expansion and calm fade-out.
        let inv = 1. - raw_t;
        let eased = 1. - inv * inv * inv;
        ScrollbarSample {
            width: self.from_width + (self.to_width - self.from_width) * eased,
            alpha: self.from_alpha + (self.to_alpha - self.from_alpha) * eased,
            animating: true,
        }
    }

    pub(super) fn set_tier(&mut self, next: ScrollbarVisualTier, now: Instant) -> bool {
        if self.tier == next {
            return false;
        }
        let current = self.sample(now);
        let (to_width, to_alpha) = next.target_metrics();
        let duration = match next {
            ScrollbarVisualTier::Dragging => SCROLLBAR_DRAG_DURATION,
            ScrollbarVisualTier::Hidden => SCROLLBAR_HIDE_DURATION,
            ScrollbarVisualTier::Subtle
                if matches!(
                    self.tier,
                    ScrollbarVisualTier::Expanded | ScrollbarVisualTier::Dragging
                ) =>
            {
                SCROLLBAR_HIDE_DURATION
            }
            ScrollbarVisualTier::Subtle | ScrollbarVisualTier::Expanded => SCROLLBAR_SHOW_DURATION,
        };
        self.tier = next;
        self.from_width = current.width;
        self.from_alpha = current.alpha;
        self.to_width = to_width;
        self.to_alpha = to_alpha;
        self.started_at = now;
        self.duration = duration;
        true
    }
}

fn desired_tier(pane_hovered: bool, track_hovered: bool, dragging: bool) -> ScrollbarVisualTier {
    if dragging {
        ScrollbarVisualTier::Dragging
    } else if track_hovered {
        ScrollbarVisualTier::Expanded
    } else if pane_hovered {
        ScrollbarVisualTier::Subtle
    } else {
        ScrollbarVisualTier::Hidden
    }
}

impl MarkionApp {
    pub(super) fn scrollbar_sample(&self, target: PaneScrollTarget, now: Instant) -> ScrollbarSample {
        self.pane_scrollbars
            .get(&target)
            .map(|state| state.sample(now))
            .unwrap_or(ScrollbarSample {
                width: PANE_SCROLLBAR_HIDDEN_WIDTH,
                alpha: PANE_SCROLLBAR_HIDDEN_ALPHA,
                animating: false,
            })
    }

    #[cfg(test)]
    pub(super) fn scrollbar_tier(&self, target: PaneScrollTarget) -> ScrollbarVisualTier {
        self.pane_scrollbars
            .get(&target)
            .map(PaneScrollbarVisualState::tier)
            .unwrap_or(ScrollbarVisualTier::Hidden)
    }

    pub(super) fn scrollbar_has_hover(&self, target: PaneScrollTarget) -> bool {
        self.pane_scrollbars
            .get(&target)
            .is_some_and(PaneScrollbarVisualState::has_hover)
    }

    pub(super) fn update_scrollbar_hover(
        &mut self,
        target: PaneScrollTarget,
        pane_hovered: bool,
        track_hovered: bool,
        now: Instant,
    ) -> bool {
        let dragging = self
            .pane_scrollbar_drag
            .is_some_and(|drag| drag.target == target);
        let next_tier = desired_tier(pane_hovered, track_hovered, dragging);
        if next_tier == ScrollbarVisualTier::Hidden
            && !pane_hovered
            && !track_hovered
            && !self.pane_scrollbars.contains_key(&target)
        {
            return false;
        }
        let state = self
            .pane_scrollbars
            .entry(target)
            .or_insert_with(|| PaneScrollbarVisualState::new(now));
        state.pane_hovered = pane_hovered;
        state.track_hovered = track_hovered;
        state.set_tier(next_tier, now)
    }

    pub(super) fn begin_scrollbar_drag(
        &mut self,
        target: PaneScrollTarget,
        thumb_grab_offset_y: Pixels,
        now: Instant,
    ) {
        self.pane_scrollbar_drag = Some(PaneScrollbarDrag {
            target,
            thumb_grab_offset_y,
        });
        let state = self
            .pane_scrollbars
            .entry(target)
            .or_insert_with(|| PaneScrollbarVisualState::new(now));
        state.pane_hovered = true;
        state.track_hovered = true;
        state.set_tier(ScrollbarVisualTier::Dragging, now);
    }

    pub(super) fn end_scrollbar_drag(
        &mut self,
        target: PaneScrollTarget,
        pane_hovered: bool,
        track_hovered: bool,
        now: Instant,
    ) -> bool {
        if !self
            .pane_scrollbar_drag
            .is_some_and(|drag| drag.target == target)
        {
            return false;
        }
        self.pane_scrollbar_drag = None;
        let state = self
            .pane_scrollbars
            .entry(target)
            .or_insert_with(|| PaneScrollbarVisualState::new(now));
        state.pane_hovered = pane_hovered;
        state.track_hovered = track_hovered;
        state.set_tier(desired_tier(pane_hovered, track_hovered, false), now);
        true
    }

    pub(super) fn clear_stale_scrollbar_hover(
        &mut self,
        target: PaneScrollTarget,
        now: Instant,
    ) -> bool {
        if self
            .pane_scrollbar_drag
            .is_some_and(|drag| drag.target == target)
        {
            return false;
        }
        let Some(state) = self.pane_scrollbars.get_mut(&target) else {
            return false;
        };
        if !state.has_hover() && state.tier == ScrollbarVisualTier::Hidden {
            return false;
        }
        state.pane_hovered = false;
        state.track_hovered = false;
        state.set_tier(ScrollbarVisualTier::Hidden, now)
    }
}

#[derive(Clone)]
enum OverlayScrollBackend {
    Handle(ScrollHandle),
    List {
        list_state: ListState,
        mark_sync_driver: bool,
    },
}

impl OverlayScrollBackend {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        match self {
            Self::Handle(handle) => handle.bounds(),
            Self::List { list_state, .. } => list_state.viewport_bounds(),
        }
    }

    fn max_scroll(&self) -> Pixels {
        match self {
            Self::Handle(handle) => handle.max_offset().height.max(px(0.)),
            Self::List { list_state, .. } => list_state.max_offset_for_scrollbar().height.max(px(0.)),
        }
    }

    fn offset_y(&self, max_scroll: Pixels) -> Pixels {
        match self {
            Self::Handle(handle) => (-handle.offset().y).clamp(px(0.), max_scroll),
            Self::List { list_state, .. } => {
                (-list_state.scroll_px_offset_for_scrollbar().y).clamp(px(0.), max_scroll)
            }
        }
    }

    fn drag_started(&self) {
        if let Self::List { list_state, .. } = self {
            list_state.scrollbar_drag_started();
        }
    }

    fn drag_ended(&self) {
        if let Self::List { list_state, .. } = self {
            list_state.scrollbar_drag_ended();
        }
    }

    fn marks_sync_driver(&self) -> bool {
        match self {
            Self::Handle(_) => true,
            Self::List {
                mark_sync_driver, ..
            } => *mark_sync_driver,
        }
    }

    fn set_scroll_y(&self, scroll_y: Pixels) {
        match self {
            Self::Handle(handle) => handle.set_offset(point(handle.offset().x, -scroll_y)),
            Self::List { list_state, .. } => {
                list_state.set_offset_from_scrollbar(point(px(0.), -scroll_y))
            }
        }
    }
}

fn compute_thumb_geometry(
    viewport_height: Pixels,
    max_scroll: Pixels,
    offset_y: Pixels,
) -> Option<(Pixels, Pixels)> {
    if viewport_height <= px(0.) || max_scroll <= px(1.) {
        return None;
    }
    let track_inset = px(PANE_SCROLLBAR_EDGE_INSET);
    let track_height = (viewport_height - track_inset - track_inset).max(px(0.));
    if track_height <= px(0.) {
        return None;
    }
    let content_height = viewport_height + max_scroll;
    let thumb_height = (track_height * (viewport_height / content_height))
        .clamp(px(PANE_SCROLLBAR_MIN_THUMB_HEIGHT), track_height);
    let thumb_travel = (track_height - thumb_height).max(px(0.));
    let thumb_top = track_inset + thumb_travel * (offset_y / max_scroll);
    Some((thumb_top, thumb_height))
}

fn overlay_scrollbar_view(
    id: &'static str,
    target: PaneScrollTarget,
    backend: OverlayScrollBackend,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    let viewport_bounds = backend.viewport_bounds();
    let viewport_height = viewport_bounds.size.height;
    let max_scroll = backend.max_scroll();
    let offset_y = backend.offset_y(max_scroll);
    let Some((thumb_top, thumb_height)) =
        compute_thumb_geometry(viewport_height, max_scroll, offset_y)
    else {
        return div().id(id).hidden();
    };

    let entity = cx.entity();

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .absolute()
        .top(px(0.))
        .right(px(0.))
        .w(px(PANE_SCROLLBAR_HIT_WIDTH))
        .h_full()
        .child(
            canvas(
                move |track_bounds, window, _| {
                    let pane_hover_bounds = Bounds {
                        origin: point(
                            viewport_bounds.left().min(track_bounds.left()),
                            viewport_bounds.top().min(track_bounds.top()),
                        ),
                        size: size(
                            viewport_bounds
                                .right()
                                .max(track_bounds.right())
                                - viewport_bounds.left().min(track_bounds.left()),
                            viewport_bounds
                                .bottom()
                                .max(track_bounds.bottom())
                                - viewport_bounds.top().min(track_bounds.top()),
                        ),
                    };
                    let pane_hitbox =
                        window.insert_hitbox(pane_hover_bounds, HitboxBehavior::Normal);
                    let track_hitbox = window.insert_hitbox(track_bounds, HitboxBehavior::Normal);
                    let thumb_hit_bounds = Bounds {
                        origin: point(track_bounds.left(), viewport_bounds.top() + thumb_top),
                        size: size(track_bounds.size.width, thumb_height),
                    };
                    let thumb_hitbox = window.insert_hitbox(
                        thumb_hit_bounds,
                        HitboxBehavior::BlockMouseExceptScroll,
                    );
                    (pane_hitbox, track_hitbox, thumb_hitbox, thumb_hit_bounds)
                },
                move |track_bounds, (pane_hitbox, track_hitbox, thumb_hitbox, thumb_hit_bounds), window, cx| {
                    window.set_cursor_style(CursorStyle::Arrow, &thumb_hitbox);

                    let now = Instant::now();
                    let stale_hover = {
                        let app = entity.read(cx);
                        let is_dragging = app
                            .pane_scrollbar_drag
                            .is_some_and(|drag| drag.target == target);
                        !is_dragging
                            && app.scrollbar_has_hover(target)
                            && !pane_hitbox.is_hovered(window)
                            && !track_hitbox.is_hovered(window)
                            && !thumb_hitbox.is_hovered(window)
                    };
                    if stale_hover {
                        let entity = entity.clone();
                        window.on_next_frame(move |_, cx| {
                            entity.update(cx, |app, cx| {
                                if app.clear_stale_scrollbar_hover(target, Instant::now()) {
                                    cx.notify();
                                }
                            });
                        });
                    }

                    let sample = entity.read(cx).scrollbar_sample(target, now);
                    if sample.animating {
                        let entity = entity.clone();
                        window.on_next_frame(move |_, cx| {
                            cx.notify(entity.entity_id());
                        });
                    }
                    if sample.alpha > 0.004 && sample.width > 0.5 {
                        let pill_width = px(sample.width);
                        let pill_right = track_bounds.right() - px(PANE_SCROLLBAR_RIGHT_INSET);
                        let pill_bounds = Bounds {
                            origin: point(
                                pill_right - pill_width,
                                viewport_bounds.top() + thumb_top,
                            ),
                            size: size(pill_width, thumb_height),
                        };
                        let thumb_color = Rgba {
                            a: sample.alpha,
                            ..palette.muted
                        };
                        window.paint_quad(
                            fill(pill_bounds, thumb_color).corner_radii(pill_width * 0.5),
                        );
                    }

                    window.on_mouse_event({
                        let entity = entity.clone();
                        let backend = backend.clone();
                        let thumb_hitbox = thumb_hitbox.clone();
                        move |event: &MouseDownEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble
                                || event.button != MouseButton::Left
                                || !thumb_hit_bounds.contains(&event.position)
                                || !thumb_hitbox.is_hovered(window)
                            {
                                return;
                            }
                            backend.drag_started();
                            entity.update(cx, |app, cx| {
                                app.begin_scrollbar_drag(
                                    target,
                                    event.position.y - thumb_hit_bounds.top(),
                                    Instant::now(),
                                );
                                if backend.marks_sync_driver() {
                                    app.mark_sync_scroll_driver(target);
                                }
                                cx.notify();
                            });
                        }
                    });

                    window.on_mouse_event({
                        let entity = entity.clone();
                        let backend = backend.clone();
                        let pane_hitbox = pane_hitbox.clone();
                        let track_hitbox = track_hitbox.clone();
                        let thumb_hitbox = thumb_hitbox.clone();
                        move |_: &MouseUpEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            let track_hovered =
                                thumb_hitbox.is_hovered(window) || track_hitbox.is_hovered(window);
                            let pane_hovered = track_hovered || pane_hitbox.is_hovered(window);
                            entity.update(cx, |app, cx| {
                                if app.end_scrollbar_drag(
                                    target,
                                    pane_hovered,
                                    track_hovered,
                                    Instant::now(),
                                ) {
                                    backend.drag_ended();
                                    cx.notify();
                                }
                            });
                        }
                    });

                    window.on_mouse_event({
                        let entity = entity.clone();
                        let backend = backend.clone();
                        let pane_hitbox = pane_hitbox.clone();
                        let track_hitbox = track_hitbox.clone();
                        let thumb_hitbox = thumb_hitbox.clone();
                        move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            let drag = entity
                                .read(cx)
                                .pane_scrollbar_drag
                                .filter(|drag| drag.target == target);
                            if event.dragging()
                                && let Some(drag) = drag
                            {
                                let current_bounds = backend.viewport_bounds();
                                let viewport_height = current_bounds.size.height;
                                let max_scroll = backend.max_scroll();
                                if viewport_height <= px(0.) || max_scroll <= px(1.) {
                                    return;
                                }
                                let track_inset = px(PANE_SCROLLBAR_EDGE_INSET);
                                let track_height =
                                    (viewport_height - track_inset - track_inset).max(px(0.));
                                if track_height <= px(0.) {
                                    return;
                                }
                                let content_height = viewport_height + max_scroll;
                                let thumb_height =
                                    (track_height * (viewport_height / content_height))
                                        .clamp(px(PANE_SCROLLBAR_MIN_THUMB_HEIGHT), track_height);
                                let thumb_travel = (track_height - thumb_height).max(px(0.));
                                if thumb_travel <= px(0.) {
                                    return;
                                }
                                let local_y = event.position.y
                                    - current_bounds.top()
                                    - track_inset
                                    - drag.thumb_grab_offset_y;
                                let percentage = (local_y / thumb_travel).clamp(0., 1.);
                                let scroll_y = max_scroll * percentage;
                                backend.set_scroll_y(scroll_y);
                                entity.update(cx, |app, _| {
                                    if backend.marks_sync_driver() {
                                        app.mark_sync_scroll_driver(target);
                                    }
                                });
                                cx.notify(entity.entity_id());
                                return;
                            }

                            let track_hovered =
                                thumb_hitbox.is_hovered(window) || track_hitbox.is_hovered(window);
                            let pane_hovered = track_hovered || pane_hitbox.is_hovered(window);
                            entity.update(cx, |app, cx| {
                                if app.update_scrollbar_hover(
                                    target,
                                    pane_hovered,
                                    track_hovered,
                                    Instant::now(),
                                ) {
                                    cx.notify();
                                }
                            });
                        }
                    });

                    window.on_mouse_event({
                        let entity = entity.clone();
                        let pane_hitbox = pane_hitbox.clone();
                        let track_hitbox = track_hitbox.clone();
                        let thumb_hitbox = thumb_hitbox.clone();
                        move |_: &ScrollWheelEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            if pane_hitbox.should_handle_scroll(window) {
                                let track_hovered = thumb_hitbox.is_hovered(window)
                                    || track_hitbox.is_hovered(window);
                                entity.update(cx, |app, cx| {
                                    if app.update_scrollbar_hover(
                                        target,
                                        true,
                                        track_hovered,
                                        Instant::now(),
                                    ) {
                                        cx.notify();
                                    }
                                });
                            }
                        }
                    });

                    window.on_mouse_event({
                        let entity = entity.clone();
                        move |_: &MouseExitEvent, phase, _, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            entity.update(cx, |app, cx| {
                                if app.update_scrollbar_hover(target, false, false, Instant::now())
                                {
                                    cx.notify();
                                }
                            });
                        }
                    });
                },
            )
            .size_full(),
        )
}

pub(super) fn render_handle_scrollbar_view(
    id: &'static str,
    target: PaneScrollTarget,
    scroll_handle: &ScrollHandle,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    overlay_scrollbar_view(
        id,
        target,
        OverlayScrollBackend::Handle(scroll_handle.clone()),
        palette,
        cx,
    )
}

pub(super) fn render_list_scrollbar_view(
    id: &'static str,
    list_state: &ListState,
    target: PaneScrollTarget,
    mark_sync_driver: bool,
    palette: ThemePalette,
    cx: &mut Context<MarkionApp>,
) -> Stateful<Div> {
    overlay_scrollbar_view(
        id,
        target,
        OverlayScrollBackend::List {
            list_state: list_state.clone(),
            mark_sync_driver,
        },
        palette,
        cx,
    )
}
