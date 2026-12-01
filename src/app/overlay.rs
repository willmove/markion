use gpui::{Bounds, Pixels, Point};

pub(super) fn overlay_anchor(
    caret: Option<Bounds<Pixels>>,
    block: Option<Bounds<Pixels>>,
    input: Option<Bounds<Pixels>>,
) -> Option<Point<Pixels>> {
    caret
        .map(|bounds| bounds.bottom_left())
        .or_else(|| block.map(|bounds| bounds.bottom_left()))
        .or_else(|| input.map(|bounds| bounds.origin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn bounds(x: f32, y: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(20.), px(10.)))
    }

    #[test]
    fn anchor_prefers_caret_then_block_then_input() {
        let caret = bounds(10., 20.);
        let block = bounds(30., 40.);
        let input = bounds(50., 60.);
        assert_eq!(
            overlay_anchor(Some(caret), Some(block), Some(input)),
            Some(point(px(10.), px(30.)))
        );
        assert_eq!(
            overlay_anchor(None, Some(block), Some(input)),
            Some(point(px(30.), px(50.)))
        );
        assert_eq!(
            overlay_anchor(None, None, Some(input)),
            Some(point(px(50.), px(60.)))
        );
    }
}
