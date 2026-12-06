use std::{cell::RefCell, sync::LazyLock};

use super::*;
use crate::ui::icon::{Icon, icon};
use gpui::{RenderImage, Size};
use markion_diagram::{DiagramError, DiagramErrorKind, DiagramRender, DiagramTheme};

mod fonts;

pub(super) const DIAGRAM_CACHE_CAPACITY: usize = 128;
/// Completed diagram raster budget (mirrors MathCache's byte bound).
pub(super) const DIAGRAM_CACHE_MAX_BYTES: usize = 32 * 1024 * 1024;

/// Diagrams are rasterized above one device pixel per SVG unit when the result
/// fits inside the raster byte budget and texture edge cap, and presented at
/// their intrinsic size, because `RenderImage::scale_factor` is `pub(crate)` and
/// cannot tell GPUI these pixels are supersampled. Matches the factor GPUI uses
/// for its own SVG resources.
const DIAGRAM_SUPERSAMPLE: f32 = 2.0;

/// Upper bound for either rasterized axis in device pixels, matching
/// `math_render::MAX_RASTER_EDGE` and staying within common GPU texture limits.
const DIAGRAM_MAX_RASTER_EDGE: u32 = 8_192;

/// Maximum simultaneous background diagram renders. Serializing diagram work
/// prevents parallel background threads from retaining separate multi-megabyte
/// allocator arenas while scrolling across diagram-heavy documents.
pub(super) const DIAGRAM_RENDER_CONCURRENCY: usize = 1;

/// `usvg::Options::default()` carries an empty font database, and usvg converts
/// text to paths at parse time — every `<text>` node would be dropped without a
/// diagnostic, leaving diagrams as unlabelled boxes and arrows. Shares the
/// single system font database (with resolved generic families) used by export.
pub(super) static DIAGRAM_FONT_DB: LazyLock<Arc<usvg::fontdb::Database>> =
    LazyLock::new(markion::system_fontdb);

pub(super) fn system_svg_font_resolver() -> usvg::FontResolver<'static> {
    fonts::system_resolver()
}

fn raster_failure(detail: impl Into<String>) -> DiagramError {
    DiagramError::new(DiagramErrorKind::RenderFailed, detail)
}

/// Computes the raster pixel dimensions and uniform scale factor for an SVG
/// tree within `max_raster_bytes` and [`DIAGRAM_MAX_RASTER_EDGE`].
///
/// Uses [`DIAGRAM_SUPERSAMPLE`] whenever the supersampled raster fits; for
/// larger diagrams (for example, flowcharts widened by platform fallback
/// fonts), clamps scale uniformly so the raster still fits the cache budget
/// instead of failing to render.
fn diagram_raster_geometry(
    tree_size: usvg::Size,
    max_raster_bytes: usize,
) -> Result<(u32, u32, f32), DiagramError> {
    let tree_w = f64::from(tree_size.width());
    let tree_h = f64::from(tree_size.height());
    if !tree_w.is_finite() || !tree_h.is_finite() || tree_w <= 0.0 || tree_h <= 0.0 {
        return Err(raster_failure(format!(
            "diagram intrinsic size {}x{} is not valid",
            tree_size.width(),
            tree_size.height()
        )));
    }
    let max_pixels = (max_raster_bytes / 4) as u64;
    if max_pixels == 0 {
        return Err(raster_failure(
            "diagram raster exceeds the total diagram cache memory bound",
        ));
    }

    let max_edge = f64::from(DIAGRAM_MAX_RASTER_EDGE);
    let target_scale = f64::from(DIAGRAM_SUPERSAMPLE);

    // Fast path: full supersampling fits within both edge and byte limits.
    let ideal_w = (tree_w * target_scale).ceil();
    let ideal_h = (tree_h * target_scale).ceil();
    if ideal_w >= 1.0
        && ideal_h >= 1.0
        && ideal_w <= max_edge
        && ideal_h <= max_edge
        && (ideal_w as u64).saturating_mul(ideal_h as u64) <= max_pixels
    {
        return Ok((ideal_w as u32, ideal_h as u32, DIAGRAM_SUPERSAMPLE));
    }

    let edge_scale = (max_edge / tree_w).min(max_edge / tree_h);
    let area_scale = (max_pixels as f64 / (tree_w * tree_h)).sqrt();
    let initial_scale = target_scale.min(edge_scale).min(area_scale);
    if !initial_scale.is_finite() || initial_scale <= 0.0 {
        return Err(raster_failure(
            "diagram raster exceeds the total diagram cache memory bound",
        ));
    }

    let mut width = (tree_w * initial_scale).floor().clamp(1.0, max_edge) as u32;
    let mut height = (tree_h * initial_scale).floor().clamp(1.0, max_edge) as u32;

    if u64::from(width) * u64::from(height) > max_pixels {
        if width >= height {
            width = (max_pixels / u64::from(height)).clamp(1, u64::from(DIAGRAM_MAX_RASTER_EDGE))
                as u32;
        } else {
            height =
                (max_pixels / u64::from(width)).clamp(1, u64::from(DIAGRAM_MAX_RASTER_EDGE)) as u32;
        }
    }

    // Derive the largest uniform f32 scale that fits the full SVG inside
    // `width x height` without clipping either axis.
    let mut scale = (f64::from(width) / tree_w)
        .min(f64::from(height) / tree_h)
        .min(target_scale) as f32;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(raster_failure(
            "diagram raster exceeds the total diagram cache memory bound",
        ));
    }
    if f64::from(scale) * tree_w > f64::from(width) || f64::from(scale) * tree_h > f64::from(height)
    {
        let next = scale.next_down();
        if next > 0.0 {
            scale = next;
        }
    }

    width = ((tree_w * f64::from(scale)).ceil().max(1.0) as u32).min(width);
    height = ((tree_h * f64::from(scale)).ceil().max(1.0) as u32).min(height);

    debug_assert!(width <= DIAGRAM_MAX_RASTER_EDGE && height <= DIAGRAM_MAX_RASTER_EDGE);
    debug_assert!(u64::from(width) * u64::from(height) <= max_pixels);
    Ok((width, height, scale))
}

/// Rasterizes sanitized diagram SVG into a GPUI-ready image and the size it
/// should be presented at.
///
/// Markion rasterizes rather than handing GPUI `Image::from_bytes(Svg, ..)`:
/// that path uploads `tiny_skia`'s premultiplied-RGBA pixmap as BGRA without
/// swapping channels, and rasterizes at 1x. GPUI exports no way to reuse or
/// configure the renderer it uses for its own SVG resources.
fn rasterize_diagram(
    render: DiagramRender,
    max_raster_bytes: usize,
) -> Result<(Arc<RenderImage>, Size<Pixels>), DiagramError> {
    let intrinsic = render.intrinsic_size();
    let fontdb = DIAGRAM_FONT_DB.clone();
    let options = usvg::Options {
        font_resolver: fonts::system_resolver(),
        fontdb,
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_data(render.svg().as_bytes(), &options)
        .map_err(|error| raster_failure(format!("diagram SVG could not be parsed: {error}")))?;

    let tree_size = tree.size();
    let (width, height, scale) = diagram_raster_geometry(tree_size, max_raster_bytes)?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or_else(|| {
        raster_failure(format!("diagram raster size {width}x{height} is not valid"))
    })?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    // `RenderImage` is BGRA; `tiny_skia` produces premultiplied RGBA.
    let mut pixels = pixmap.take();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let buffer = image::ImageBuffer::from_raw(width, height, pixels)
        .ok_or_else(|| raster_failure("diagram raster buffer does not match its dimensions"))?;

    // The sanitized intrinsic size is authoritative; fall back to the parsed
    // tree so a backend that omits width/height still presents at 1x.
    let presentation = intrinsic.map_or_else(
        || size(px(tree_size.width()), px(tree_size.height())),
        |intrinsic| size(px(intrinsic.width), px(intrinsic.height)),
    );
    Ok((
        Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])),
        presentation,
    ))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct DiagramCacheKey {
    pub(super) backend_id: String,
    pub(super) source: String,
    pub(super) theme: DiagramTheme,
}

impl DiagramCacheKey {
    fn new(language: Option<&str>, source: &str, theme: DiagramTheme) -> Option<Self> {
        Some(Self {
            backend_id: diagram_backend_id(language)?,
            source: source.to_owned(),
            theme,
        })
    }
}

#[derive(Debug, Clone)]
pub(super) enum DiagramCacheEntry {
    Pending,
    /// The rasterized diagram and the size it is presented at, which is the
    /// sanitized intrinsic size rather than the supersampled pixel count.
    Ready(Arc<RenderImage>, Size<Pixels>),
    Error(Arc<DiagramError>),
    /// Fits the total budget, but other visible rasters are using the space.
    NeedsSpace(usize),
}

pub(super) struct DiagramCache {
    capacity: usize,
    pub(super) max_completed_bytes: usize,
    pub(super) completed_bytes: usize,
    pub(super) entries: HashMap<DiagramCacheKey, DiagramCacheEntry>,
    completed_order: VecDeque<DiagramCacheKey>,
    visible: HashSet<DiagramCacheKey>,
    painted: Rc<RefCell<Vec<DiagramCacheKey>>>,
    in_flight: HashSet<DiagramCacheKey>,
    render_queue: VecDeque<DiagramCacheKey>,
}

impl DiagramCache {
    pub(super) fn new(capacity: usize) -> Self {
        Self::with_limits(capacity, DIAGRAM_CACHE_MAX_BYTES)
    }

    fn with_limits(capacity: usize, max_completed_bytes: usize) -> Self {
        Self {
            capacity,
            max_completed_bytes,
            completed_bytes: 0,
            entries: HashMap::new(),
            completed_order: VecDeque::new(),
            visible: HashSet::new(),
            painted: Rc::default(),
            in_flight: HashSet::new(),
            render_queue: VecDeque::new(),
        }
    }

    /// Deduplicates in-flight work and retries a blocked key once it can fit.
    pub(super) fn reserve_pending(
        &mut self,
        key: DiagramCacheKey,
        dropped: &mut Vec<Arc<RenderImage>>,
    ) -> bool {
        match self.entries.get(&key) {
            Some(DiagramCacheEntry::NeedsSpace(bytes)) if self.fits_with_visible(*bytes) => {
                self.completed_order.retain(|completed| completed != &key);
            }
            Some(_) => return false,
            None => {
                if self.entries.len() >= self.capacity && !self.evict_oldest_completed(dropped) {
                    return false;
                }
            }
        }
        self.entries.insert(key.clone(), DiagramCacheEntry::Pending);
        if !self.in_flight.contains(&key) && !self.render_queue.contains(&key) {
            self.render_queue.push_back(key);
        }
        true
    }

    /// Pops the next queued pending render if an in-flight slot is available,
    /// prioritizing keys currently visible in the viewport.
    pub(super) fn pop_next_render(&mut self) -> Option<DiagramCacheKey> {
        if self.in_flight.len() >= DIAGRAM_RENDER_CONCURRENCY {
            return None;
        }
        loop {
            let next_index = self
                .render_queue
                .iter()
                .position(|key| self.visible.contains(key))
                .unwrap_or(0);
            let key = self.render_queue.remove(next_index)?;
            if matches!(self.entries.get(&key), Some(DiagramCacheEntry::Pending))
                && !self.in_flight.contains(&key)
            {
                self.in_flight.insert(key.clone());
                return Some(key);
            }
        }
    }

    pub(super) fn complete(
        &mut self,
        key: &DiagramCacheKey,
        result: Result<(Arc<RenderImage>, Size<Pixels>), DiagramError>,
    ) -> Vec<Arc<RenderImage>> {
        self.in_flight.remove(key);
        let mut dropped = Vec::new();
        if !matches!(self.entries.get(key), Some(DiagramCacheEntry::Pending)) {
            return dropped;
        }
        let entry = match result {
            Ok((image, size)) => {
                let byte_len = render_image_byte_len(&image);
                if byte_len > self.max_completed_bytes {
                    tracing::warn!(
                        backend = %key.backend_id,
                        bytes = byte_len,
                        budget = self.max_completed_bytes,
                        "diagram raster exceeds cache byte budget"
                    );
                    DiagramCacheEntry::Error(Arc::new(raster_failure(
                        "diagram raster exceeds the total diagram cache memory bound",
                    )))
                } else if !self.make_raster_space(byte_len, &mut dropped) {
                    tracing::warn!(
                        backend = %key.backend_id,
                        bytes = byte_len,
                        budget = self.max_completed_bytes,
                        "diagram raster deferred; visible rasters fill cache budget"
                    );
                    DiagramCacheEntry::NeedsSpace(byte_len)
                } else {
                    self.completed_bytes += byte_len;
                    DiagramCacheEntry::Ready(image, size)
                }
            }
            Err(error) => {
                tracing::warn!(
                    backend = %key.backend_id,
                    kind = ?error.kind(),
                    detail = %error,
                    "diagram render failed"
                );
                DiagramCacheEntry::Error(Arc::new(error))
            }
        };
        self.entries.insert(key.clone(), entry);
        self.completed_order.push_back(key.clone());
        dropped
    }

    fn make_raster_space(&mut self, bytes: usize, dropped: &mut Vec<Arc<RenderImage>>) -> bool {
        if self.completed_bytes + bytes <= self.max_completed_bytes {
            return true;
        }
        if !self.fits_with_visible(bytes) {
            return false;
        }
        while self.completed_bytes + bytes > self.max_completed_bytes {
            if !self.evict_oldest_completed(dropped) {
                return false;
            }
        }
        true
    }

    fn fits_with_visible(&self, bytes: usize) -> bool {
        let visible_bytes: usize = self
            .visible
            .iter()
            .filter_map(|key| match self.entries.get(key) {
                Some(DiagramCacheEntry::Ready(image, _)) => Some(render_image_byte_len(image)),
                _ => None,
            })
            .sum();
        bytes <= self.max_completed_bytes.saturating_sub(visible_bytes)
    }

    pub(super) fn get(&self, key: &DiagramCacheKey) -> Option<DiagramCacheEntry> {
        self.entries.get(key).cloned()
    }

    fn evict_oldest_completed(&mut self, dropped: &mut Vec<Arc<RenderImage>>) -> bool {
        let Some(index) = self
            .completed_order
            .iter()
            .position(|key| !self.visible.contains(key))
        else {
            return false;
        };
        let key = self.completed_order.remove(index).unwrap();
        if let Some(DiagramCacheEntry::Ready(image, _)) = self.entries.remove(&key) {
            self.completed_bytes -= render_image_byte_len(&image);
            dropped.push(image);
        }
        true
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub(super) fn completed_bytes(&self) -> usize {
        self.completed_bytes
    }
}

fn render_image_byte_len(image: &RenderImage) -> usize {
    let mut total = 0usize;
    for frame in 0..image.frame_count() {
        if let Some(bytes) = image.as_bytes(frame) {
            total = total.saturating_add(bytes.len());
        } else {
            let size = image.size(frame);
            let w: i32 = size.width.into();
            let h: i32 = size.height.into();
            total = total.saturating_add((w.max(0) as usize).saturating_mul(h.max(0) as usize) * 4);
        }
    }
    total
}

pub(super) struct DiagramZoom {
    key: DiagramCacheKey,
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    scroll: ScrollHandle,
    pan_pointer: Option<Point<Pixels>>,
}

fn diagram_zoom_pan_surface(
    zoom: &DiagramZoom,
    cx: &Context<MarkionApp>,
) -> impl IntoElement + use<> {
    let scroll = zoom.scroll.clone();
    let panning = zoom.pan_pointer.is_some();
    let begin_pan = cx.listener(|app, event: &MouseDownEvent, _, cx| {
        if let Some(zoom) = app.diagram_zoom.as_mut() {
            zoom.pan_pointer = Some(event.position);
            cx.notify();
        }
    });
    let pan = cx.listener(|app, event: &MouseMoveEvent, _, cx| {
        let Some(zoom) = app.diagram_zoom.as_mut() else {
            return;
        };
        let Some(previous) = zoom.pan_pointer.take() else {
            return;
        };
        if !event.dragging() {
            cx.notify();
            return;
        }
        zoom.pan_pointer = Some(event.position);
        let current = zoom.scroll.offset();
        let next = current + (event.position - previous);
        let max = zoom.scroll.max_offset();
        let next = point(
            next.x.clamp(-max.width, px(0.)),
            next.y.clamp(-max.height, px(0.)),
        );
        if next != current {
            zoom.scroll.set_offset(next);
            cx.notify();
        }
    });
    let end_pan = cx.listener(|app, _: &MouseUpEvent, _, cx| {
        if app
            .diagram_zoom
            .as_mut()
            .and_then(|zoom| zoom.pan_pointer.take())
            .is_some()
        {
            cx.notify();
        }
    });

    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            let can_pan = scroll.max_offset() != Size::default();
            if panning {
                window.set_window_cursor_style(CursorStyle::ClosedHand);
            } else if can_pan {
                window.set_cursor_style(CursorStyle::OpenHand, &hitbox);
            } else {
                return;
            }
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && event.button == MouseButton::Left
                    && can_pan
                    && hitbox.is_hovered(window)
                {
                    begin_pan(event, window, cx);
                }
            });
            // Follow the drag across the dialog header and backdrop as well as the viewport.
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    pan(event, window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                    end_pan(event, window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

pub(super) fn diagram_inline_view(
    key: DiagramCacheKey,
    image: Arc<RenderImage>,
    intrinsic: Size<Pixels>,
    block_index: usize,
    app: &MarkionApp,
    cx: &mut Context<MarkionApp>,
) -> impl IntoElement {
    let palette = app.palette();
    let label: SharedString = app.tr(Msg::DiagramZoomHint).into();
    let hover_group = format!("diagram-zoom-{block_index}");
    let zoom_trigger = div()
        .id(("diagram-zoom-trigger", block_index))
        .debug_selector(move || format!("diagram-zoom-trigger-{block_index}"))
        .absolute()
        .inset_0()
        .group(hover_group.clone())
        .cursor_pointer()
        .tooltip(move |_, cx| {
            cx.new(|_| SearchTooltip {
                palette,
                label: label.clone(),
            })
            .into()
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _: &MouseDownEvent, _, cx| cx.stop_propagation()),
        )
        .on_click(cx.listener(move |app, _: &ClickEvent, window, cx| {
            app.open_diagram_zoom(&key, window, cx);
        }))
        .child(
            div()
                .id(("diagram-zoom-icon", block_index))
                .absolute()
                .top_2()
                .left_2()
                .p_1()
                .bg(palette.control_bg)
                .border_1()
                .border_color(palette.control_border)
                .rounded_md()
                .opacity(0.)
                .group_hover(hover_group, |style| style.opacity(1.))
                .child(icon(Icon::ZoomIn, 16., palette.control_text)),
        )
        .into_any_element();

    InlineDiagram {
        image,
        intrinsic,
        block_index,
        zoom_trigger: Some(zoom_trigger),
    }
}

struct InlineDiagram {
    image: Arc<RenderImage>,
    intrinsic: Size<Pixels>,
    block_index: usize,
    zoom_trigger: Option<AnyElement>,
}

impl IntoElement for InlineDiagram {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for InlineDiagram {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // Keep height automatic so a narrower column constrains both
        // dimensions. Img's own layout fills in a fixed height too early.
        let mut frame = div().w(self.intrinsic.width).max_w_full();
        frame.style().aspect_ratio = Some(self.intrinsic.width / self.intrinsic.height);
        (frame.into_any_element().request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let block_index = self.block_index;
        let mut frame = div()
            .relative()
            .size_full()
            .child(
                img(ImageSource::Render(self.image.clone()))
                    .debug_selector(move || format!("diagram-inline-image-{block_index}"))
                    .size_full(),
            )
            .when(
                bounds.size.width + px(0.5) < self.intrinsic.width,
                |frame| frame.children(self.zoom_trigger.take()),
            )
            .into_any_element();
        frame.prepaint_as_root(
            bounds.origin,
            size(bounds.size.width.into(), bounds.size.height.into()),
            window,
            cx,
        );
        frame
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        frame: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        frame.paint(window, cx);
    }
}

impl MarkionApp {
    fn open_diagram_zoom(
        &mut self,
        key: &DiagramCacheKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.diagram_zoom.is_some()
            || !matches!(
                self.diagram_cache.get(key),
                Some(DiagramCacheEntry::Ready(_, _))
            )
        {
            return;
        }
        let focus = cx.focus_handle();
        let previous_focus = window.focused(cx);
        window.focus(&focus);
        self.diagram_zoom = Some(DiagramZoom {
            key: key.clone(),
            focus,
            previous_focus,
            scroll: ScrollHandle::new(),
            pan_pointer: None,
        });
        cx.notify();
    }

    pub(super) fn close_diagram_zoom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(zoom) = self.diagram_zoom.take() {
            window.focus(zoom.previous_focus.as_ref().unwrap_or(&self.focus_handle));
            cx.notify();
        }
    }

    pub(super) fn diagram_zoom_view(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let zoom = self.diagram_zoom.as_ref()?;
        let DiagramCacheEntry::Ready(image, intrinsic) = self.diagram_cache.get(&zoom.key)? else {
            return None;
        };
        let palette = self.palette();
        Some(
            div()
                .absolute()
                .inset_0()
                .id("diagram-zoom-overlay")
                .debug_selector(|| "diagram-zoom-overlay".into())
                .occlude()
                .bg(rgba(0x00000055))
                .p_4()
                .child(
                    div()
                        .id("diagram-zoom-backdrop")
                        .absolute()
                        .inset_0()
                        .on_click(cx.listener(|app, _: &ClickEvent, window, cx| {
                            app.close_diagram_zoom(window, cx);
                        })),
                )
                .child(
                    div()
                        .id("diagram-zoom-panel")
                        .debug_selector(|| "diagram-zoom-panel".into())
                        .track_focus(&zoom.focus)
                        .occlude()
                        .size_full()
                        .rounded_lg()
                        .border_1()
                        .border_color(palette.border)
                        .bg(palette.panel_bg)
                        .shadow_lg()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            div().flex().flex_none().justify_end().p_2().child(
                                div()
                                    .id("diagram-zoom-close")
                                    .debug_selector(|| "diagram-zoom-close".into())
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .rounded_md()
                                    .px_2()
                                    .py_1()
                                    .text_size(px(12.))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(palette.control_hover_bg))
                                    .child(icon(Icon::Close, 14., palette.control_text))
                                    .child(self.tr(Msg::ExamplesGalleryClose))
                                    .on_click(cx.listener(|app, _: &ClickEvent, window, cx| {
                                        app.close_diagram_zoom(window, cx);
                                    })),
                            ),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .min_w_0()
                                .child(
                                    div()
                                        .id("diagram-zoom-scroll")
                                        .debug_selector(|| "diagram-zoom-scroll".into())
                                        .size_full()
                                        .overflow_scroll()
                                        .track_scroll(&zoom.scroll)
                                        .bg(palette.surface_bg)
                                        .child(
                                            div()
                                                .min_w_full()
                                                .min_h_full()
                                                .w(intrinsic.width)
                                                .h(intrinsic.height)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    img(ImageSource::Render(image))
                                                        .debug_selector(|| {
                                                            "diagram-zoom-image".into()
                                                        })
                                                        .flex_none()
                                                        .w(intrinsic.width)
                                                        .h(intrinsic.height),
                                                ),
                                        ),
                                )
                                .child(diagram_zoom_pan_surface(zoom, cx)),
                        ),
                ),
        )
    }

    pub(super) fn diagram_theme(&self) -> DiagramTheme {
        if self.active_theme_definition().is_dark {
            DiagramTheme::Dark
        } else {
            DiagramTheme::Light
        }
    }

    pub(super) fn diagram_presentation(
        &self,
        language: Option<&str>,
        source: &str,
    ) -> Option<(
        (DiagramCacheKey, DiagramCacheEntry),
        impl IntoElement + use<>,
    )> {
        let key = DiagramCacheKey::new(language, source, self.diagram_theme())?;
        let entry = self
            .diagram_cache
            .get(&key)
            .unwrap_or(DiagramCacheEntry::Pending);
        let painted = self.diagram_cache.painted.clone();
        let painted_key = key.clone();
        // List layout also builds offscreen rows for measurement. Only paint
        // inside the list's content mask contributes to the working set.
        let marker = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if bounds.intersects(&window.content_mask().bounds) {
                    painted.borrow_mut().push(painted_key);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        Some(((key, entry), marker))
    }

    pub(super) fn finish_diagram_viewport_after_draw(&self, cx: &mut Context<Self>) {
        let app = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = app.update(cx, |app, cx| {
                let keys = std::mem::take(&mut *app.diagram_cache.painted.borrow_mut());
                app.diagram_cache.visible = keys.iter().cloned().collect();
                if let Some(zoom) = &app.diagram_zoom {
                    app.diagram_cache.visible.insert(zoom.key.clone());
                }
                app.schedule_diagram_renders(keys, cx);
            });
        });
    }

    #[cfg(test)]
    pub(super) fn diagram_entry(
        &self,
        language: Option<&str>,
        source: &str,
    ) -> Option<DiagramCacheEntry> {
        let key = DiagramCacheKey::new(language, source, self.diagram_theme())?;
        Some(
            self.diagram_cache
                .get(&key)
                .unwrap_or(DiagramCacheEntry::Pending),
        )
    }

    #[cfg(test)]
    pub(super) fn warm_diagram_renders(
        &mut self,
        blocks: &[PreviewBlock],
        visual: &[VisualBlock],
        cx: &mut Context<Self>,
    ) {
        let theme = self.diagram_theme();
        let mut missing = Vec::new();
        for block in blocks {
            let PreviewBlock::CodeBlock { language, code, .. } = block else {
                continue;
            };
            if let Some(key) = DiagramCacheKey::new(language.as_deref(), code, theme) {
                missing.push(key);
            }
        }
        for block in visual {
            let VisualBlockKind::CodeBlock {
                language,
                diagram_source: Some(source),
            } = &block.kind
            else {
                continue;
            };
            if let Some(key) = DiagramCacheKey::new(language.as_deref(), source, theme) {
                missing.push(key);
            }
        }

        self.schedule_diagram_renders(missing, cx);
    }

    fn schedule_diagram_renders(&mut self, keys: Vec<DiagramCacheKey>, cx: &mut Context<Self>) {
        let mut dropped = Vec::new();
        for key in keys {
            let _ = self.diagram_cache.reserve_pending(key, &mut dropped);
        }
        for image in dropped {
            cx.drop_image(image, None);
        }
        self.drain_diagram_render_queue(cx);
    }

    fn drain_diagram_render_queue(&mut self, cx: &mut Context<Self>) {
        let max_raster_bytes = self.diagram_cache.max_completed_bytes;
        while let Some(key) = self.diagram_cache.pop_next_render() {
            let registry = builtin_diagram_registry();
            let render_key = key.clone();
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_spawn(async move {
                        registry
                            .render(&render_key.backend_id, &render_key.source, render_key.theme)
                            .and_then(|render| rasterize_diagram(render, max_raster_bytes))
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    for image in app.diagram_cache.complete(&key, result) {
                        cx.drop_image(image, None);
                    }
                    app.drain_diagram_render_queue(cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub(super) fn diagram_error_message(&self, entry: &DiagramCacheEntry) -> &'static str {
        let message = match entry {
            DiagramCacheEntry::Error(error) => match error.kind() {
                DiagramErrorKind::UnsupportedBackend => Msg::DiagramUnsupported,
                DiagramErrorKind::InputTooLarge => Msg::DiagramInputTooLarge,
                DiagramErrorKind::InvalidSource => Msg::DiagramInvalidSource,
                DiagramErrorKind::UnsafeOutput => Msg::DiagramUnsafeOutput,
                DiagramErrorKind::RenderFailed => Msg::DiagramRenderFailed,
            },
            DiagramCacheEntry::NeedsSpace(_) => Msg::DiagramRenderFailed,
            _ => unreachable!("only failed diagram states have an error message"),
        };
        t(self.language, message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext};

    fn key(source: &str, theme: DiagramTheme) -> DiagramCacheKey {
        DiagramCacheKey {
            backend_id: "mermaid".into(),
            source: source.into(),
            theme,
        }
    }

    fn image(seed: u8) -> (Arc<RenderImage>, Size<Pixels>) {
        let buffer = image::ImageBuffer::from_raw(1, 1, vec![seed, seed, seed, 255])
            .expect("1x1 BGRA buffer");
        (
            Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])),
            size(px(1.), px(1.)),
        )
    }

    #[gpui::test]
    fn enlarged_diagram_pans_to_both_edges_and_releases_outside_viewport(cx: &mut TestAppContext) {
        cx.update(|cx| bind_app_keys(cx, &BTreeMap::new()));
        let body = "flowchart LR\nA --> B";
        let source = format!("```mermaid\n{body}\n```\n");
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(source))];
            app.view_mode = ViewMode::Read;
            // Use a cached raster of known size to overflow both axes at this window size.
            let key = DiagramCacheKey::new(Some("mermaid"), body, app.diagram_theme()).unwrap();
            let image = RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(720, 550))]);
            app.diagram_cache
                .reserve_pending(key.clone(), &mut Vec::new());
            app.diagram_cache
                .complete(&key, Ok((Arc::new(image), size(px(720.), px(550.)))));
            app
        });
        cx.update(|window, cx| {
            window.focus(&app.read(cx).focus_handle);
            window.activate_window();
        });
        cx.simulate_resize(size(px(600.), px(440.)));
        cx.run_until_parked();
        let trigger = cx.debug_bounds("diagram-zoom-trigger-0").unwrap().center();
        cx.simulate_click(trigger, Modifiers::none());
        cx.run_until_parked();

        let viewport = cx.debug_bounds("diagram-zoom-scroll").unwrap();
        let initial = cx.debug_bounds("diagram-zoom-image").unwrap();
        assert!(initial.right() > viewport.right() && initial.bottom() > viewport.bottom());
        let start = viewport.center();
        let delta = point(px(30.), px(40.));
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(start - delta, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        let panned = cx.debug_bounds("diagram-zoom-image").unwrap();
        assert_eq!(panned.origin, initial.origin - delta);

        let outside = viewport.origin - point(px(8.), px(8.));
        cx.simulate_mouse_move(outside, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        let far_edges = cx.debug_bounds("diagram-zoom-image").unwrap();
        assert_eq!(far_edges.right(), viewport.right());
        assert_eq!(far_edges.bottom(), viewport.bottom());

        let header = point(start.x, viewport.top() - px(6.));
        cx.simulate_mouse_down(header, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(start, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(start, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("diagram-zoom-image").unwrap(), far_edges);

        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.update(|_, cx| assert!(app.read(cx).diagram_zoom.is_none()));
        cx.simulate_click(trigger, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("diagram-zoom-image").unwrap(), initial);
    }

    fn rasterize(svg: &str) -> (Arc<RenderImage>, Size<Pixels>) {
        rasterize_with_budget(svg, DIAGRAM_CACHE_MAX_BYTES).expect("stub SVG rasterizes")
    }

    fn rasterize_with_budget(
        svg: &str,
        max_raster_bytes: usize,
    ) -> Result<(Arc<RenderImage>, Size<Pixels>), DiagramError> {
        let mut registry = markion_diagram::DiagramRegistry::new();
        registry
            .register(StubBackend(svg.to_string()))
            .expect("stub backend registers");
        let render = registry
            .render("stub", "source", DiagramTheme::Light)
            .expect("stub SVG sanitizes");
        rasterize_diagram(render, max_raster_bytes)
    }

    /// Feeds fixed SVG through the real sanitize boundary, so these tests cover
    /// the bytes rasterization actually receives.
    struct StubBackend(String);

    impl markion_diagram::DiagramBackend for StubBackend {
        fn id(&self) -> &'static str {
            "stub"
        }

        fn aliases(&self) -> &'static [&'static str] {
            &["stub"]
        }

        fn render(
            &self,
            _request: &markion_diagram::DiagramRenderRequest,
        ) -> Result<markion_diagram::RawDiagramRender, DiagramError> {
            Ok(markion_diagram::RawDiagramRender::svg(self.0.clone()))
        }
    }

    /// GPUI renders `RenderImage` bytes as BGRA, so a red fill must reach it as
    /// B=0, G=0, R=255. Uploading `tiny_skia`'s RGBA unswapped — as GPUI's own
    /// `Image::from_bytes(Svg, ..)` path does — would present red as blue.
    #[test]
    fn rasterized_diagram_pixels_are_bgra() {
        let (image, _) = rasterize(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4" fill="#FF0000"/></svg>"##,
        );
        let pixels = image.as_bytes(0).expect("frame 0 has bytes");
        assert_eq!(&pixels[0..4], &[0, 0, 255, 255]);
    }

    /// `usvg::Options::default()` has an empty font database and drops every
    /// `<text>` node without an error, which would render diagrams unlabelled.
    #[test]
    fn rasterized_diagram_draws_text_labels() {
        // Name a family this machine actually has, so the test exercises the
        // font database rather than the host's font inventory. Generic families
        // ("sans-serif") are deliberately avoided: fontdb maps them to names
        // like "FreeSans" that a system need not have installed.
        let Some(family) = DIAGRAM_FONT_DB
            .faces()
            .next()
            .and_then(|face| face.families.first().map(|(name, _)| name.clone()))
        else {
            return; // No fonts installed; nothing to assert about glyph ink.
        };

        // The fixture holds no shapes, so any opaque pixel can only be glyph ink.
        let (image, _) = rasterize(&format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><text x="4" y="24" font-family="{family}" font-size="16" fill="#000000">Hi</text></svg>"##
        ));
        let ink = image
            .as_bytes(0)
            .expect("frame 0 has bytes")
            .chunks_exact(4)
            .filter(|pixel| pixel[3] > 0)
            .count();
        assert!(
            ink > 0,
            "text labels must survive rasterization; an empty fontdb silently drops them"
        );
    }

    /// The raster is supersampled but must still be presented at 1x, since
    /// `RenderImage::scale_factor` is `pub(crate)` and cannot carry the factor.
    #[test]
    fn rasterized_diagram_is_supersampled_but_presented_at_intrinsic_size() {
        let (image, size) = rasterize(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="10"><rect width="30" height="10" fill="#00FF00"/></svg>"##,
        );
        assert_eq!(size.width, px(30.));
        assert_eq!(size.height, px(10.));
        let pixels = image.size(0);
        assert_eq!(pixels.width.0, (30. * DIAGRAM_SUPERSAMPLE) as i32);
        assert_eq!(pixels.height.0, (10. * DIAGRAM_SUPERSAMPLE) as i32);
    }

    #[test]
    fn diagram_raster_geometry_clamps_to_budget_and_edge_limits() {
        let size_of = |w: f32, h: f32| usvg::Size::from_wh(w, h).expect("positive SVG size");

        // Normal diagram uses exact 2x supersampling.
        assert_eq!(
            diagram_raster_geometry(size_of(30.0, 10.0), DIAGRAM_CACHE_MAX_BYTES).unwrap(),
            (60, 20, DIAGRAM_SUPERSAMPLE)
        );

        // Diagram whose 2x raster slightly exceeds 32 MiB (e.g. Linux DejaVu Sans
        // metrics on a dense flowchart: 1716.98x1222.4 -> 32.03 MiB at 2x) clamps
        // cleanly inside the 32 MiB bound while staying supersampled.
        let (w, h, scale) =
            diagram_raster_geometry(size_of(1716.9756, 1222.4), DIAGRAM_CACHE_MAX_BYTES).unwrap();
        assert!(scale > 1.9 && scale < DIAGRAM_SUPERSAMPLE);
        assert!(w <= DIAGRAM_MAX_RASTER_EDGE && h <= DIAGRAM_MAX_RASTER_EDGE);
        assert!((w as usize) * (h as usize) * 4 <= DIAGRAM_CACHE_MAX_BYTES);
        assert!(f64::from(scale) * 1716.9756 <= f64::from(w));
        assert!(f64::from(scale) * 1222.4 <= f64::from(h));

        // Giant diagram that exceeds 32 MiB even at 1x scales down uniformly.
        let (w, h, scale) =
            diagram_raster_geometry(size_of(4000.0, 3000.0), DIAGRAM_CACHE_MAX_BYTES).unwrap();
        assert!(scale > 0.8 && scale < 1.0);
        assert!((w as usize) * (h as usize) * 4 <= DIAGRAM_CACHE_MAX_BYTES);
        assert!(((w as f64 / h as f64) - (4000.0 / 3000.0)).abs() < 0.01);

        // Very wide diagram is bounded by DIAGRAM_MAX_RASTER_EDGE.
        let (w, h, scale) =
            diagram_raster_geometry(size_of(5000.0, 300.0), DIAGRAM_CACHE_MAX_BYTES).unwrap();
        assert!(w <= DIAGRAM_MAX_RASTER_EDGE && h <= DIAGRAM_MAX_RASTER_EDGE);
        assert!(scale > 1.6 && scale < DIAGRAM_SUPERSAMPLE);
        assert!((w as usize) * (h as usize) * 4 <= DIAGRAM_CACHE_MAX_BYTES);

        // Extreme aspect ratio with tiny budget still obeys the byte limit.
        let (w, h, scale) = diagram_raster_geometry(size_of(100.0, 1.0), 16).unwrap();
        assert_eq!((w, h), (4, 1));
        assert!(scale > 0.0 && f64::from(scale) * 100.0 <= 4.0);

        // Sub-pixel budget fails cleanly.
        let err = diagram_raster_geometry(size_of(10.0, 10.0), 3).unwrap_err();
        assert_eq!(err.kind(), DiagramErrorKind::RenderFailed);
    }

    #[test]
    fn oversized_diagram_clamps_raster_to_budget_and_preserves_intrinsic_size() {
        // 400x300 at 2x = 800x600x4 = 1,920,000 bytes, above this 1,000,000-byte budget.
        let budget = 1_000_000;
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="300"><rect width="400" height="300" fill="#FF0000"/></svg>"##;
        let (image, presentation) = rasterize_with_budget(svg, budget).unwrap();

        assert_eq!(presentation.width, px(400.));
        assert_eq!(presentation.height, px(300.));
        let byte_len = render_image_byte_len(&image);
        assert!(byte_len <= budget, "clamped raster {byte_len} > {budget}");
        let px_size = image.size(0);
        assert!(px_size.width.0 > 400 && px_size.width.0 < 800);
        assert!(px_size.height.0 > 300 && px_size.height.0 < 600);
        let bytes = image.as_bytes(0).expect("frame 0 has bytes");
        assert_eq!(&bytes[0..4], &[0, 0, 255, 255]);
        // Bottom-right corner of the scaled SVG rectangle is also rendered
        // (unclipped; fractional edge coverage produces premultiplied red).
        let bottom_right = &bytes[bytes.len() - 4..];
        assert_eq!(bottom_right[0], 0);
        assert_eq!(bottom_right[1], 0);
        assert!(bottom_right[2] > 0 && bottom_right[2] == bottom_right[3]);

        let mut cache = DiagramCache::with_limits(4, budget);
        let k = key("oversized", DiagramTheme::Light);
        assert!(cache.reserve_pending(k.clone(), &mut Vec::new()));
        cache.complete(&k, Ok((image, presentation)));
        assert!(matches!(
            cache.get(&k),
            Some(DiagramCacheEntry::Ready(_, _))
        ));
    }

    #[gpui::test]
    fn visual_edit_renders_budget_clamped_diagram_end_to_end(cx: &mut TestAppContext) {
        let body = "flowchart LR\nA[Planning and request collection] --> B[Processing and validation] --> C[Review and final delivery]";
        let source = format!("```mermaid\n{body}\n```\n");
        let full_render = builtin_diagram_registry()
            .render("mermaid", body, DiagramTheme::Light)
            .expect("mermaid diagram renders");
        let (full_image, intrinsic) =
            rasterize_diagram(full_render, DIAGRAM_CACHE_MAX_BYTES).expect("full 2x raster");
        let full_bytes = render_image_byte_len(&full_image);
        // Set a cache budget strictly below the 2x raster so the async Visual Edit
        // pipeline must clamp raster scale instead of failing admission.
        let tight_budget = full_bytes / 2;
        assert!(tight_budget >= 4096);

        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.diagram_cache.max_completed_bytes = tight_budget;
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(source.clone()))];
            app.view_mode = ViewMode::VisualEdit;
            app
        });
        cx.update(|window, cx| {
            window.focus(&app.read(cx).focus_handle);
            window.activate_window();
        });
        cx.run_until_parked();

        app.update(cx, |app, _| {
            let Some(DiagramCacheEntry::Ready(image, presentation)) =
                app.diagram_entry(Some("mermaid"), body)
            else {
                panic!(
                    "budget-clamped diagram should become Ready in Visual Edit, got {:?}",
                    app.diagram_entry(Some("mermaid"), body)
                );
            };
            let clamped_bytes = render_image_byte_len(&image);
            assert!(
                clamped_bytes <= tight_budget,
                "clamped raster {clamped_bytes} exceeded tight budget {tight_budget}"
            );
            assert_eq!(presentation, intrinsic);
        });
        cx.update(|window, cx| {
            window.refresh();
            let _ = window.draw(cx);
        });
        assert!(
            cx.debug_bounds("visual-diagram-ready-0").is_some(),
            "Visual Edit should paint the budget-clamped diagram"
        );
    }

    #[test]
    fn large_multigroup_mermaid_flowchart_fits_default_diagram_cache_budget() {
        let source = r#"flowchart TB
    subgraph INFRA["底层：硬件与基础设施集群层 (算力节点、高速互联与存储网络)"]
        H1["通用加速节点与高速互联计算集群<br/>Node-A200 / Node-B200 / Node-C40 / Node-D5090 / Interconnect-Fabric"]
        H2["异构计算与专用硬件加速计算阵列<br/>Cluster-910B / Cluster-910C / Unit-C500 / Unit-M5000 / Tensor-Engine"]
        H3["私有化一体机与本地多卡推理节点<br/>预置并行调度加速引擎 + 本地资产微调舱 + 高速全闪存NVMe缓存池"]
    end

    subgraph PLAT["中层：模型、工作流与分发服务层 (生态编排、路由与调度中枢)"]
        P1["核心多模态基座与在线创作工作台<br/>Engine-Alpha (Version 2.0) / Studio-3.0 / Engine-Q3 / Director-Pro"]
        P2["开放权重模型与社区插件运行生态<br/>OpenModel-2.2 (MoE) / Community-Runtime-Pro / LoRA-Hub"]
        P3["模型路由中间商与工业画布工作流<br/>Canvas-Hub (Workflow) / Enterprise-Pipeline-Cloud / Agent-API"]
        P4["内容分发渠道与商业化结算终端层<br/>Channel-A / Channel-B / Channel-C / Global-Store / Ad-Exchange"]
    end

    subgraph APP["上层：垂直业务团队与生产管线层 (工业化内容交付与商业变现)"]
        A1["标准化动画与系列内容制作工作组<br/>脚本结构化拆解 / 动态分镜生成 / 长周期千集系列连载"]
        A2["混合实拍与视觉特效制作核心团队<br/>实拍人物面部特写 + 合成视觉奇观特效 / 多区域海外本地化"]
        A3["跨境商品展示与多语种运营矩阵组<br/>商品图转动态裂变素材 / 7x24h自动化数字人播流 / 多语种适配"]
    end

    H1 & H2 --> P1 & P3
    H1 & H2 --> H3
    P2 --> H3 & P3
    H3 --> A1 & A2 & A3
    P1 & P3 --> A1 & A2 & A3
    A1 & A2 --> P4
    A3 --> P4
    P4 -- "渠道广告分账 / 订阅会员分成 / 交易服务佣金" --> A1 & A2 & A3
    A1 & A2 & A3 -- "算力积分充值 / SaaS团队订阅 / 流量采买预算" --> P1 & P3 & P4
    A1 & A2 & A3 -- "私有化硬件与一体机采购CapEx" --> H3"#;

        let registry = builtin_diagram_registry();
        for theme in [DiagramTheme::Light, DiagramTheme::Dark] {
            let render = registry
                .render("mermaid", source, theme)
                .expect("dense Mermaid flowchart renders to sanitized SVG");
            let intrinsic = render.intrinsic_size().expect("intrinsic SVG size");
            let unclamped_2x_bytes = ((intrinsic.width * DIAGRAM_SUPERSAMPLE).ceil() as usize)
                * ((intrinsic.height * DIAGRAM_SUPERSAMPLE).ceil() as usize)
                * 4;
            assert!(
                unclamped_2x_bytes > DIAGRAM_CACHE_MAX_BYTES,
                "regression fixture should exercise clamping (2x size was {unclamped_2x_bytes} bytes, intrinsic={intrinsic:?})"
            );
            let (image, presentation) = rasterize_diagram(render, DIAGRAM_CACHE_MAX_BYTES)
                .expect("dense Mermaid flowchart rasterizes within cache budget");

            assert_eq!(presentation.width, px(intrinsic.width));
            assert_eq!(presentation.height, px(intrinsic.height));
            let byte_len = render_image_byte_len(&image);
            assert!(
                byte_len <= DIAGRAM_CACHE_MAX_BYTES,
                "raster byte_len {byte_len} exceeded budget {DIAGRAM_CACHE_MAX_BYTES}"
            );
            let px_size = image.size(0);
            assert!(px_size.width.0 > 0 && px_size.width.0 <= DIAGRAM_MAX_RASTER_EDGE as i32);
            assert!(px_size.height.0 > 0 && px_size.height.0 <= DIAGRAM_MAX_RASTER_EDGE as i32);

            let mut cache = DiagramCache::new(DIAGRAM_CACHE_CAPACITY);
            let k = key(source, theme);
            assert!(cache.reserve_pending(k.clone(), &mut Vec::new()));
            cache.complete(&k, Ok((image, presentation)));
            assert!(
                matches!(cache.get(&k), Some(DiagramCacheEntry::Ready(_, _))),
                "flowchart must be admitted into default DiagramCache for {theme:?}"
            );
        }
    }

    #[test]
    fn identical_pending_and_completed_keys_are_shared() {
        let key = key("A --> B", DiagramTheme::Light);
        let mut cache = DiagramCache::new(2);
        assert!(cache.reserve_pending(key.clone(), &mut Vec::new()));
        assert!(!cache.reserve_pending(key.clone(), &mut Vec::new()));
        cache.complete(&key, Ok(image(1)));
        assert!(!cache.reserve_pending(key.clone(), &mut Vec::new()));
        assert!(matches!(
            cache.get(&key),
            Some(DiagramCacheEntry::Ready(_, _))
        ));
    }

    #[test]
    fn completed_eviction_is_fifo_and_never_evicts_pending() {
        let pending = key("pending", DiagramTheme::Light);
        let completed = key("completed", DiagramTheme::Light);
        let replacement = key("replacement", DiagramTheme::Light);
        let mut cache = DiagramCache::new(2);
        assert!(cache.reserve_pending(pending.clone(), &mut Vec::new()));
        assert!(cache.reserve_pending(completed.clone(), &mut Vec::new()));
        cache.complete(&completed, Ok(image(2)));
        assert!(cache.reserve_pending(replacement.clone(), &mut Vec::new()));
        assert_eq!(cache.len(), 2);
        assert!(matches!(
            cache.get(&pending),
            Some(DiagramCacheEntry::Pending)
        ));
        assert!(cache.get(&completed).is_none());
    }

    #[test]
    fn themes_use_independent_keys_and_switching_back_reuses_the_result() {
        let light = key("A --> B", DiagramTheme::Light);
        let dark = key("A --> B", DiagramTheme::Dark);
        let mut cache = DiagramCache::new(2);
        assert!(cache.reserve_pending(light.clone(), &mut Vec::new()));
        cache.complete(&light, Ok(image(1)));
        assert!(cache.reserve_pending(dark, &mut Vec::new()));
        assert!(!cache.reserve_pending(light, &mut Vec::new()));
    }

    #[test]
    fn byte_budget_evicts_ready_but_never_pending() {
        let pending = key("pending", DiagramTheme::Light);
        let old = key("old", DiagramTheme::Light);
        let newer = key("newer", DiagramTheme::Light);
        let mut cache = DiagramCache::with_limits(8, 4);
        assert!(cache.reserve_pending(pending.clone(), &mut Vec::new()));
        assert!(cache.reserve_pending(old.clone(), &mut Vec::new()));
        cache.complete(&old, Ok(image(1)));
        assert_eq!(cache.completed_bytes(), 4);
        assert!(cache.reserve_pending(newer.clone(), &mut Vec::new()));
        cache.complete(&newer, Ok(image(2)));
        assert!(matches!(
            cache.get(&pending),
            Some(DiagramCacheEntry::Pending)
        ));
        assert!(cache.get(&old).is_none());
        assert!(matches!(
            cache.get(&newer),
            Some(DiagramCacheEntry::Ready(_, _))
        ));
        assert_eq!(cache.completed_bytes(), 4);
    }

    #[test]
    fn visible_raster_survives_pressure_and_waiting_key_retries_when_space_opens() {
        let first = key("first", DiagramTheme::Light);
        let second = key("second", DiagramTheme::Light);
        let third = key("third", DiagramTheme::Light);
        let mut cache = DiagramCache::with_limits(2, 4);
        let mut dropped = Vec::new();
        cache.visible = HashSet::from([first.clone(), second.clone()]);
        assert!(cache.reserve_pending(first.clone(), &mut dropped));
        assert!(cache.reserve_pending(second.clone(), &mut dropped));

        let (raster, size) = image(1);
        cache.complete(&first, Ok((raster.clone(), size)));
        assert!(cache.complete(&second, Ok(image(2))).is_empty());
        assert!(matches!(
            cache.get(&second),
            Some(DiagramCacheEntry::NeedsSpace(4))
        ));
        assert!(!cache.reserve_pending(second.clone(), &mut dropped));
        assert!(!cache.reserve_pending(third, &mut dropped));
        assert!(
            matches!(cache.get(&first), Some(DiagramCacheEntry::Ready(image, _))
            if Arc::ptr_eq(&image, &raster))
        );

        cache.visible.remove(&first);
        assert!(cache.reserve_pending(second.clone(), &mut dropped));
        let evicted = cache.complete(&second, Ok(image(3)));
        assert!(Arc::ptr_eq(&evicted[0], &raster));
        assert!(cache.get(&first).is_none());
        assert!(matches!(
            cache.get(&second),
            Some(DiagramCacheEntry::Ready(_, _))
        ));
        assert_eq!(cache.completed_bytes(), 4);
    }

    #[test]
    fn single_raster_larger_than_budget_becomes_error() {
        let oversized = key("huge", DiagramTheme::Light);
        let mut cache = DiagramCache::with_limits(8, 2);
        assert!(cache.reserve_pending(oversized.clone(), &mut Vec::new()));
        // 1x1 BGRA = 4 bytes > 2-byte budget.
        cache.complete(&oversized, Ok(image(9)));
        assert!(matches!(
            cache.get(&oversized),
            Some(DiagramCacheEntry::Error(_))
        ));
        assert_eq!(cache.completed_bytes(), 0);
    }

    #[test]
    fn late_completion_is_key_scoped_and_cannot_mutate_document_state() {
        let old = key("A --> B", DiagramTheme::Light);
        let edited = key("A --> C", DiagramTheme::Light);
        let mut cache = DiagramCache::new(4);
        assert!(cache.reserve_pending(old.clone(), &mut Vec::new()));
        assert!(cache.reserve_pending(edited.clone(), &mut Vec::new()));

        let closed_tab = EditorTab::new(MarkdownDocument::from_text("```mermaid\nA --> B\n```"));
        let mut live_tab = EditorTab::new(MarkdownDocument::from_text("# Live\n\nbody"));
        live_tab.push_undo_snapshot();
        live_tab.document.replace_range(8..12, "edited");
        let version = live_tab.document.version();
        let dirty = live_tab.document.is_dirty();
        let text = live_tab.document.text().to_string();
        let undo_len = live_tab.undo_stack.len();
        let preview = live_tab.document.preview_blocks_shared();
        let outline = live_tab.document.outline();
        let stats = live_tab.document.stats();
        let display_text = live_tab.shared_document_text();
        let line_offsets = live_tab.shared_line_offsets();

        // A render may outlive the tab that requested it. Completion only
        // updates the shared cache entry selected by its immutable key.
        drop(closed_tab);

        cache.complete(&old, Ok(image(3)));

        assert!(matches!(
            cache.get(&edited),
            Some(DiagramCacheEntry::Pending)
        ));
        assert_eq!(live_tab.document.version(), version);
        assert_eq!(live_tab.document.is_dirty(), dirty);
        assert_eq!(live_tab.document.text(), text);
        assert_eq!(live_tab.undo_stack.len(), undo_len);
        assert_eq!(live_tab.document.outline(), outline);
        assert_eq!(live_tab.document.stats(), stats);
        assert!(Arc::ptr_eq(
            &preview,
            &live_tab.document.preview_blocks_shared()
        ));
        assert_eq!(
            display_text.as_ptr(),
            live_tab.shared_document_text().as_ptr()
        );
        assert!(Rc::ptr_eq(&line_offsets, &live_tab.shared_line_offsets()));
    }

    #[test]
    fn generic_sans_serif_svg_text_renders_with_system_fontdb() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="60"><rect width="160" height="60" fill="#ffffff"/><text x="16" y="38" font-family='"Arial", "Helvetica", sans-serif' font-size="22" fill="#000000">SVG Test</text></svg>"##;
        let (image, _) = rasterize(svg);
        let bytes = image.as_bytes(0).expect("BGRA frame bytes");
        let dark_pixels = bytes
            .chunks_exact(4)
            .filter(|px| px[0] < 128 && px[1] < 128 && px[2] < 128 && px[3] > 128)
            .count();
        assert!(
            dark_pixels > 20,
            "expected visible SVG <text> pixels for generic sans-serif, got {dark_pixels}"
        );
    }

    #[test]
    fn diagram_cache_bounds_in_flight_renders_and_prioritizes_visible_queue() {
        let mut cache = DiagramCache::new(8);
        let k1 = key("A --> B", DiagramTheme::Light);
        let k2 = key("B --> C", DiagramTheme::Light);
        let k3 = key("C --> D", DiagramTheme::Light);

        assert!(cache.reserve_pending(k1.clone(), &mut Vec::new()));
        assert!(cache.reserve_pending(k2.clone(), &mut Vec::new()));
        assert!(cache.reserve_pending(k3.clone(), &mut Vec::new()));
        // Mark k3 visible so it jumps ahead of offscreen k2 once k1 finishes.
        cache.visible.insert(k1.clone());
        cache.visible.insert(k3.clone());

        let first = cache.pop_next_render().expect("first render slot");
        assert_eq!(first, k1);
        assert!(
            cache.pop_next_render().is_none(),
            "in-flight concurrency cap must block second simultaneous render"
        );

        let _ = cache.complete(&k1, Ok(image(1)));
        let second = cache
            .pop_next_render()
            .expect("visible queued key runs next");
        assert_eq!(second, k3);
        assert!(cache.pop_next_render().is_none());

        let _ = cache.complete(&k3, Ok(image(3)));
        let third = cache.pop_next_render().expect("remaining queued key runs");
        assert_eq!(third, k2);
        let _ = cache.complete(&k2, Ok(image(2)));
        assert!(cache.pop_next_render().is_none());
    }
}
