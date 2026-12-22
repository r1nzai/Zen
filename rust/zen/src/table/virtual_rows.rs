//! Rendering only the rows and columns in view.

use std::ops::Range;

use gpui::{Along, Axis, Pixels, ScrollHandle, Window, px};

/// Rows rendered above and below those in view, so quick scrolling doesn't show gaps.
const ROWS_OVER: usize = 6;
/// Columns rendered either side of those in view.
const COLUMNS_OVER: usize = 2;

/// See [`virtual_rows`] and [`virtual_columns`].
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualList {
    /// The ones to render.
    pub range: Range<usize>,
    /// The room those before them take: for [`TableRow::spacer`](super::TableRow::spacer) or
    /// [`TableCell::spacer`](super::TableCell::spacer).
    pub before: Pixels,
    pub after: Pixels,
    count: usize,
    length: Pixels,
}

impl VirtualList {
    fn new(
        axis: Axis,
        scroll: &ScrollHandle,
        count: usize,
        length: Pixels,
        over: usize,
        window: &Window,
    ) -> Self {
        let view = scroll.bounds().size.along(axis);
        // Not laid out yet: ten of them, and measured in the next frame.
        let view = if view > px(0.0) {
            view
        } else {
            window.request_animation_frame();
            length * 10.0
        };
        let whole = length * count as f32;
        let from = (-scroll.offset().along(axis)).clamp(px(0.0), (whole - view).max(px(0.0)));
        let first = ((from / length).floor() as usize).saturating_sub(over);
        let last = (((from + view) / length).ceil() as usize + over).min(count);
        Self::of(first.min(last)..last, count, length)
    }

    fn of(range: Range<usize>, count: usize, length: Pixels) -> Self {
        Self {
            before: length * range.start as f32,
            after: length * (count - range.end) as f32,
            range,
            count,
            length,
        }
    }

    /// Renders this one even out of view, as one being dragged (see
    /// [`Sortable::moved`](crate::Sortable::moved)) or edited; those between come too.
    pub fn keep(self, index: Option<usize>) -> Self {
        let Some(index) = index.filter(|index| *index < self.count) else {
            return self;
        };
        let range = self.range.start.min(index)..self.range.end.max(index + 1);
        Self::of(range, self.count, self.length)
    }
}

/// Which of `count` rows, each `height` tall, are in the view `scroll` scrolls (see
/// [`TableContainer::track_scroll`](super::TableContainer::track_scroll)). For a list of thousands:
/// render these, with a spacer either side.
pub fn virtual_rows(
    scroll: &ScrollHandle,
    count: usize,
    height: Pixels,
    window: &Window,
) -> VirtualList {
    VirtualList::new(Axis::Vertical, scroll, count, height, ROWS_OVER, window)
}

/// As [`virtual_rows`], for columns of one `width`: every row has a spacer either side of these.
pub fn virtual_columns(
    scroll: &ScrollHandle,
    count: usize,
    width: Pixels,
    window: &Window,
) -> VirtualList {
    VirtualList::new(Axis::Horizontal, scroll, count, width, COLUMNS_OVER, window)
}
