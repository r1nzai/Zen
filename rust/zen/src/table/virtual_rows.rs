//! Rendering only the rows in view.

use std::ops::Range;

use gpui::{Pixels, ScrollHandle, Window, px};

/// Rows rendered above and below those in view, so quick scrolling doesn't show gaps.
const OVERSCAN: usize = 6;

/// See [`virtual_rows`].
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualRows {
    /// The rows to render.
    pub range: Range<usize>,
    /// The room the rows before them take: a [`TableRow::spacer`](super::TableRow::spacer)'s height.
    pub before: Pixels,
    pub after: Pixels,
}

/// Which of `count` rows, each `height` tall, are in the view `scroll` scrolls (see
/// [`TableContainer::track_scroll`](super::TableContainer::track_scroll)). For a list of thousands:
/// render these, with a spacer either side.
pub fn virtual_rows(
    scroll: &ScrollHandle,
    count: usize,
    height: Pixels,
    window: &Window,
) -> VirtualRows {
    let view = scroll.bounds().size.height;
    // Not laid out yet: ten rows, and measured in the next frame.
    let length = if view > px(0.0) {
        view
    } else {
        window.request_animation_frame();
        height * 10.0
    };
    let whole = height * count as f32;
    let top = (-scroll.offset().y).clamp(px(0.0), (whole - length).max(px(0.0)));
    let first = ((top / height).floor() as usize).saturating_sub(OVERSCAN);
    let last = (((top + length) / height).ceil() as usize + OVERSCAN).min(count);
    let first = first.min(last);
    VirtualRows {
        range: first..last,
        before: height * first as f32,
        after: whole - height * last as f32,
    }
}
