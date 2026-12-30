//! Pure keyboard/pointer rules. Indexes describe presentation, never command identity.
use std::ops::Range;

pub fn next<T>(
    items: &[T],
    current: usize,
    forward: bool,
    enabled: impl Fn(&T) -> bool,
) -> Option<usize> {
    let n = items.len();
    if n == 0 {
        return None;
    }
    let start = current.min(n - 1);
    (1..=n)
        .map(|i| {
            if forward {
                (start + i) % n
            } else {
                (start + n - i) % n
            }
        })
        .find(|&i| enabled(&items[i]))
}

/// Smallest logical scroll needed to reveal a row. Top-align oversized rows.
pub fn reveal(offset: f32, height: f32, row: Range<f32>) -> f32 {
    offset.max(row.end - height).min(row.start).max(0.)
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Placement {
    Beside(f32),
    Replace,
}
pub fn flyout(parent: Range<f32>, width: f32, viewport: Range<f32>) -> Placement {
    if parent.end + width <= viewport.end {
        Placement::Beside(parent.end)
    } else if parent.start - width >= viewport.start {
        Placement::Beside(parent.start - width)
    } else {
        Placement::Replace
    }
}

/// Only defer switching parent if the line from the previous position to the
/// pointer intersects the near edge of the existing child (either side).
pub fn towards_child(from: (f32, f32), to: (f32, f32), edge: f32, span: Range<f32>) -> bool {
    let dx = to.0 - from.0;
    if dx.abs() < 0.5 {
        return false;
    }
    let fraction = (edge - from.0) / dx;
    fraction >= 1. && span.contains(&(from.1 + fraction * (to.1 - from.1)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    Parent,
    Dismiss,
}
pub fn back(in_child: bool) -> Back {
    if in_child {
        Back::Parent
    } else {
        Back::Dismiss
    }
}

/// The issuer owns the live generation and discards it after accepting one
/// intent. Reopening a panel must use a new generation even for the same item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intent<K> {
    pub generation: u64,
    pub key: K,
}
impl<K> Intent<K> {
    pub fn accept(self, live: &mut Option<u64>, enabled: bool) -> Option<K> {
        if enabled && *live == Some(self.generation) {
            *live = None;
            Some(self.key)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation() {
        let rows = [Some("cut"), None, Some("disabled"), Some("copy")];
        let eligible = |row: &Option<&str>| matches!(row, Some("cut" | "copy"));
        assert_eq!(next(&rows, 0, true, eligible), Some(3));
        assert_eq!(next(&rows, 0, false, eligible), Some(3));
        assert_eq!(next(&rows, 3, true, eligible), Some(0));
        assert_eq!(next(&rows, 8, true, |_| false), None);
        assert_eq!(next(&[], 0, true, eligible), None);
        assert_eq!(back(true), Back::Parent);
        assert_eq!(back(false), Back::Dismiss);
    }
    #[test]
    fn fit_both_sides_or_replace() {
        assert_eq!(flyout(10.0..250., 240., 0.0..500.), Placement::Beside(250.));
        assert_eq!(flyout(250.0..490., 240., 0.0..500.), Placement::Beside(10.));
        assert_eq!(flyout(30.0..270., 240., 0.0..300.), Placement::Replace);
        assert_eq!(reveal(0., 100., 96.0..128.), 28.);
        assert_eq!(reveal(100., 100., 32.0..64.), 32.);
        assert!(towards_child((90., 40.), (80., 44.), 0., 5.0..120.));
        assert!(!towards_child((90., 40.), (95., 44.), 0., 5.0..120.));
    }
    #[test]
    fn one_shot() {
        let mut live = Some(8);
        let request = Intent {
            generation: 8,
            key: "copy",
        };
        assert_eq!(
            Intent {
                generation: 7,
                ..request
            }
            .accept(&mut live, true),
            None
        );
        assert_eq!(request.accept(&mut live, false), None);
        assert_eq!(request.accept(&mut live, true), Some("copy"));
        assert_eq!(request.accept(&mut live, true), None);
    }
}
