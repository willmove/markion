use std::{cell::RefCell, sync::LazyLock};

use super::*;
use crate::ui::icon::{Icon, icon};
use gpui::{RenderImage, Size};
use markion_diagram::{DiagramError, DiagramErrorKind, DiagramRender, DiagramTheme};

mod fonts;

pub(super) const DIAGRAM_CACHE_CAPACITY: usize = 128;
/// Completed diagram raster budget (mirrors MathCache's byte bound).
pub(super) const DIAGRAM_CACHE_MAX_BYTES: usize = 32 * 1024 * 1024;

/// Diagrams are rasterized above one device pixel per SVG unit and presented at
/// their intrinsic size, because `RenderImage::scale_factor` is `pub(crate)` and
/// cannot tell GPUI these pixels are supersampled. Matches the factor GPUI uses
/// for its own SVG resources.
const DIAGRAM_SUPERSAMPLE: f32 = 2.0;

/// `usvg::Options::default()` carries an empty font database, and usvg converts
/// text to paths at parse time — every `<text>` node would be dropped without a
/// diagnostic, leaving diagrams as unlabelled boxes and arrows.
pub(super) static DIAGRAM_FONT_DB: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    Arc::new(db)
});

fn raster_failure(detail: impl Into<String>) -> DiagramError {
    DiagramError::new(DiagramErrorKind::RenderFailed, detail)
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
) -> Result<(Arc<RenderImage>, Size<Pixels>), DiagramError> {
    let intrinsic = render.intrinsic_size();
    let fontdb = DIAGRAM_FONT_DB.clone();
    let options = usvg::Options {
        font_resolver: fonts::resolver(fontdb.clone()),
        fontdb,
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_data(render.svg().as_bytes(), &options)
        .map_err(|error| raster_failure(format!("diagram SVG could not be parsed: {error}")))?;

    let tree_size = tree.size();
    let width = (tree_size.width() * DIAGRAM_SUPERSAMPLE).ceil() as u32;
    let height = (tree_size.height() * DIAGRAM_SUPERSAMPLE).ceil() as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or_else(|| {
        raster_failure(format!("diagram raster size {width}x{height} is not valid"))
    })?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(DIAGRAM_SUPERSAMPLE, DIAGRAM_SUPERSAMPLE),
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
        self.entries.insert(key, DiagramCacheEntry::Pending);
        true
    }

    pub(super) fn complete(
        &mut self,
        key: &DiagramCacheKey,
        result: Result<(Arc<RenderImage>, Size<Pixels>), DiagramError>,
    ) -> Vec<Arc<RenderImage>> {
        let mut dropped = Vec::new();
        if !matches!(self.entries.get(key), Some(DiagramCacheEntry::Pending)) {
            return dropped;
        }
        let entry = match result {
            Ok((image, size)) => {
                let byte_len = render_image_byte_len(&image);
                if byte_len > self.max_completed_bytes {
                    DiagramCacheEntry::Error(Arc::new(raster_failure(
                        "diagram raster exceeds the total diagram cache memory bound",
                    )))
                } else if !self.make_raster_space(byte_len, &mut dropped) {
                    DiagramCacheEntry::NeedsSpace(byte_len)
                } else {
                    self.completed_bytes += byte_len;
                    DiagramCacheEntry::Ready(image, size)
                }
            }
            Err(error) => DiagramCacheEntry::Error(Arc::new(error)),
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
            if !self
                .diagram_cache
                .reserve_pending(key.clone(), &mut dropped)
            {
                continue;
            }
            let registry = builtin_diagram_registry();
            let render_key = key.clone();
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_spawn(async move {
                        registry
                            .render(&render_key.backend_id, &render_key.source, render_key.theme)
                            .and_then(rasterize_diagram)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    for image in app.diagram_cache.complete(&key, result) {
                        cx.drop_image(image, None);
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        for image in dropped {
            cx.drop_image(image, None);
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
        let mut registry = markion_diagram::DiagramRegistry::new();
        registry
            .register(StubBackend(svg.to_string()))
            .expect("stub backend registers");
        let render = registry
            .render("stub", "source", DiagramTheme::Light)
            .expect("stub SVG sanitizes");
        rasterize_diagram(render).expect("stub SVG rasterizes")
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
}
