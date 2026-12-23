use super::*;
use gpui::ContentMask;

/// Keep a single copy of the header, including its editors and hit targets.
/// Both grids supply ordinary rows in document order.
pub(super) fn sticky_table_rows(mut rows: impl Iterator<Item = Div>) -> AnyElement {
    let Some(header) = rows.next() else {
        return div().into_any_element();
    };
    StickyTableRows {
        header: header.into_any_element(),
        body: div().children(rows).into_any_element(),
    }
    .into_any_element()
}

struct StickyTableRows {
    header: AnyElement,
    body: AnyElement,
}

struct RowMasks {
    header: ContentMask<Pixels>,
    body: ContentMask<Pixels>,
}

impl RowMasks {
    fn new(table: Bounds<Pixels>, height: Pixels, viewport: Bounds<Pixels>) -> Self {
        // Leave at least half the pane for data, even with wrapped labels or images.
        let top = if height * 2. <= viewport.size.height {
            viewport.top().min(table.bottom() - height).max(table.top())
        } else {
            table.top()
        };
        let header = Bounds::new(point(table.left(), top), size(table.size.width, height));
        let body = Bounds::from_corners(header.bottom_left(), table.bottom_right());
        Self {
            header: ContentMask { bounds: header },
            body: ContentMask { bounds: body },
        }
    }
}

impl Element for StickyTableRows {
    type RequestLayoutState = LayoutId;
    type PrepaintState = RowMasks;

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
    ) -> (LayoutId, LayoutId) {
        let header = self.header.request_layout(window, cx);
        let body = self.body.request_layout(window, cx);
        (
            window.request_layout(Style::default(), [header, body], cx),
            header,
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        header_id: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) -> RowMasks {
        let header = window.layout_bounds(*header_id);
        let masks = RowMasks::new(bounds, header.size.height, window.content_mask().bounds);
        let offset = masks.header.bounds.origin - header.origin;
        window.with_content_mask(Some(masks.header), |window| {
            window.with_element_offset(offset, |window| self.header.prepaint(window, cx))
        });
        // Apply the same clip to hitboxes and paint so covered cells cannot
        // intercept pointer events, even in the header's empty padding.
        window.with_content_mask(Some(masks.body), |window| self.body.prepaint(window, cx));
        masks
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        masks: &mut RowMasks,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(masks.header), |window| self.header.paint(window, cx));
        window.with_content_mask(Some(masks.body), |window| self.body.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticky_table_header_stays_within_its_grid() {
        let viewport = Bounds::new(point(px(0.), px(80.)), size(px(640.), px(300.)));
        let table = |top, height| Bounds::new(point(px(20.), px(top)), size(px(600.), px(height)));
        for (grid, height, expected) in [
            (table(100., 600.), 40., 100.),    // below the top edge
            (table(-100., 600.), 64., 80.),    // wrapped header
            (table(-100., 200.), 40., 60.),    // pushed off by the table end
            (table(55., 40.), 40., 55.),       // header only
            (table(-100., 600.), 170., -100.), // oversized header
        ] {
            let masks = RowMasks::new(grid, px(height), viewport);
            assert_eq!(masks.header.bounds, table(expected, height));
            assert_eq!(masks.body.bounds.top(), masks.header.bounds.bottom());
            assert_eq!(masks.body.bounds.bottom(), grid.bottom());
        }
    }
}
