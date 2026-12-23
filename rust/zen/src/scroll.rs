//! Scrolling: thin, quiet scrollbars where scrolling is real, as the web library's.

use std::{cell::Cell, time::Instant};

use gpui::{
    AbsoluteLength, Along, AnyElement, App, Axis, Bounds, Corners, DispatchPhase, Edges, ElementId,
    HitboxBehavior, Hsla, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PathBuilder, Pixels, Point, RenderOnce, ScrollHandle, StyleRefinement, Window, canvas, div,
    fill, point, prelude::*, px, size,
};

use crate::{ActiveTheme, ease, macros::styled_parent, rounded_clip, styles::corners};

/// How much room a scrollbar takes.
pub(crate) const BAR: f32 = 10.0;
const THUMB: f32 = 6.0;
/// An arrow at each end; a Mac has none.
const ARROW: f32 = if cfg!(target_os = "macos") { 2.0 } else { 12.0 };
const SHORTEST: f32 = 17.0;
const LINE: f32 = 40.0;

/// A box that scrolls when its content is larger than it, with Zen's scrollbars. Give it a height
/// (or a width, for `horizontal`). Rounded, it clips what scrolls to its corners, as
/// [`rounded_clip`] does; `mask_image` fades its edges.
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    vertical: bool,
    horizontal: bool,
    stable_gutter: bool,
    handle: Option<ScrollHandle>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            vertical: true,
            horizontal: false,
            stable_gutter: false,
            handle: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Scrolls sideways instead of up and down.
    pub fn horizontal(mut self) -> Self {
        (self.vertical, self.horizontal) = (false, true);
        self
    }

    /// Scrolls both ways.
    pub fn both(mut self) -> Self {
        (self.vertical, self.horizontal) = (true, true);
        self
    }

    /// Keeps the scrollbar's room when there's nothing to scroll, so what's in it doesn't shift
    /// when there is: CSS's `scrollbar-gutter: stable`.
    pub fn stable_gutter(mut self) -> Self {
        self.stable_gutter = true;
        self
    }

    /// A handle to scroll it with, and to ask where it is.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

styled_parent!(ScrollArea);

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own =
            window.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new());
        let handle = self.handle.unwrap_or_else(|| own.read(cx).clone());
        let gutters = Gutters::of(&self.id, window, cx);
        let shown = *gutters.0.read(cx);
        let room = Point {
            x: shown.x || self.stable_gutter && self.vertical,
            y: shown.y || self.stable_gutter && self.horizontal,
        };
        let mut content = div()
            .id((self.id.clone(), "view"))
            .size_full()
            .track_scroll(&handle)
            .when(self.vertical, |d| d.overflow_y_scroll())
            .when(self.horizontal, |d| d.overflow_x_scroll())
            .children(self.children);
        // The padding and layout given are the content's, as on one element in CSS; the rest,
        // such as its size, is the box's.
        let given = &self.style;
        content.style().display = given.display;
        content.style().flex_direction = given.flex_direction;
        content.style().gap = given.gap.clone();
        let mut root = div().id(self.id.clone()).relative().min_w_0().min_h_0();
        root.style().refine(&self.style);
        // The scrollbars have room of their own, which nothing scrolls into.
        let content = div()
            .size_full()
            .when(room.x, |d| d.pr(px(BAR)))
            .when(room.y, |d| d.pb(px(BAR)))
            .child(content);
        let rem = window.rem_size();
        let border = |width: Option<AbsoluteLength>| width.map_or(px(0.0), |w| w.to_pixels(rem));
        let widths = &self.style.border_widths;
        let edges = Edges {
            top: border(widths.top),
            right: border(widths.right),
            bottom: border(widths.bottom),
            left: border(widths.left),
        };
        let outer = corners(&self.style, px(0.0), rem);
        let inside = |radius: Pixels, a: Pixels, b: Pixels| (radius - a.max(b)).max(px(0.0));
        let radii = Corners {
            top_left: inside(outer.top_left, edges.top, edges.left),
            top_right: inside(outer.top_right, edges.top, edges.right),
            bottom_right: inside(outer.bottom_right, edges.bottom, edges.right),
            bottom_left: inside(outer.bottom_left, edges.bottom, edges.left),
        };
        let content = if radii == Corners::default() {
            content.into_any_element()
        } else {
            rounded_clip(content, radii).into_any_element()
        };
        root.child(content).child(bars(
            self.id,
            handle,
            self.vertical,
            self.horizontal,
            gutters,
            0.0,
            window,
            cx,
        ))
    }
}

/// Which sides a scrollbar has room kept on, known from the last frame.
#[derive(Clone)]
pub(crate) struct Gutters(pub gpui::Entity<Point<bool>>);

impl Gutters {
    pub fn of(id: &ElementId, window: &mut Window, cx: &mut App) -> Self {
        Self(window.use_keyed_state((id.clone(), "gutters"), cx, |_, _| Point::default()))
    }
}

/// One scrollbar as measured: along `axis`, `track` between its arrows, `thumb` in it.
#[derive(Clone, Copy)]
struct Bar {
    axis: Axis,
    whole: Bounds<Pixels>,
    start: Pixels,
    room: Pixels,
    length: Pixels,
    most: Pixels,
}

impl Bar {
    fn new(axis: Axis, whole: Bounds<Pixels>, handle: &ScrollHandle) -> Option<Self> {
        let most = handle.max_offset().along(axis);
        if most <= px(0.5) {
            return None;
        }
        let view = handle.bounds().size.along(axis);
        let track = whole.size.along(axis) - px(2.0 * ARROW);
        let length = (track * (view / (view + most)))
            .max(px(SHORTEST))
            .min(track);
        let at = (-handle.offset().along(axis) / most).clamp(0.0, 1.0);
        let start = whole.origin.along(axis) + px(ARROW) + (track - length) * at;
        Some(Self {
            axis,
            whole,
            start,
            room: track - length,
            length,
            most,
        })
    }

    fn thumb(&self) -> Bounds<Pixels> {
        let inset = px((BAR - THUMB) / 2.0);
        match self.axis {
            Axis::Vertical => Bounds::new(
                point(self.whole.left() + inset, self.start),
                size(px(THUMB), self.length),
            ),
            Axis::Horizontal => Bounds::new(
                point(self.start, self.whole.top() + inset),
                size(self.length, px(THUMB)),
            ),
        }
    }
}

/// Scrolling smoothly to somewhere, as a browser does for a link or a key.
#[derive(Default)]
pub(crate) struct Glide(Cell<Option<Going>>);

#[derive(Clone, Copy)]
struct Going {
    from: Point<Pixels>,
    to: Point<Pixels>,
    start: Instant,
}

impl Glide {
    /// Starts scrolling to the offset `to`, or as near as there is to scroll; [`Self::step`]
    /// moves it from there.
    pub fn to(&self, scroll: &ScrollHandle, to: Point<Pixels>, window: &mut Window, cx: &App) {
        let most = scroll.max_offset();
        let to = point(to.x.clamp(-most.x, px(0.0)), to.y.clamp(-most.y, px(0.0)));
        if cx.reduce_motion() {
            scroll.set_offset(to);
        } else {
            let (from, start) = (scroll.offset(), cx.background_executor().now());
            self.0.set(Some(Going { from, to, start }));
        }
        window.refresh();
    }

    pub fn is_going(&self) -> bool {
        self.0.get().is_some()
    }

    pub fn stop(&self) {
        self.0.set(None);
    }

    /// Where it's going, to go on from there.
    pub fn target(&self, scroll: &ScrollHandle) -> Point<Pixels> {
        self.0.get().map_or(scroll.offset(), |going| going.to)
    }

    pub fn step(&self, scroll: &ScrollHandle, window: &mut Window, cx: &App) {
        let Some(going) = self.0.get() else {
            return;
        };
        let now = cx.background_executor().now();
        let way = going.to - going.from;
        // Chrome's: a duration that grows with the square root of the distance.
        let distance = f32::from(way.x.abs().max(way.y.abs()));
        let t = now.saturating_duration_since(going.start).as_secs_f32()
            / (distance.sqrt() / 60.0).max(0.001);
        scroll.set_offset(going.from + way * ease::css_in_out()(t.min(1.0)));
        if t < 1.0 {
            window.request_animation_frame();
        } else {
            self.0.set(None);
        }
    }
}

/// Scrolls `handle` so that `by` more is past, no further than its ends.
fn scroll_by(handle: &ScrollHandle, axis: Axis, by: Pixels) {
    let most = handle.max_offset().along(axis);
    let to = handle
        .offset()
        .apply_along(axis, |at| (at - by).clamp(-most, px(0.0)));
    handle.set_offset(to);
}

/// The scrollbars of a box scrolled by `handle`, over its right and bottom edges, `foot` short of
/// the bottom. Put them in the box, after what scrolls.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bars(
    id: ElementId,
    handle: ScrollHandle,
    vertical: bool,
    horizontal: bool,
    gutters: Gutters,
    foot: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    bars_reaching(
        id,
        handle,
        vertical,
        horizontal,
        gutters,
        foot,
        px(0.0),
        None,
        window,
        cx,
    )
}

/// [`bars`] whose vertical one takes the pointer `reach` past the right edge of its box too, or,
/// with `to_edge`, as far as the right edge of a maximized window when that is no further than
/// `to_edge` away.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bars_reaching(
    id: ElementId,
    handle: ScrollHandle,
    vertical: bool,
    horizontal: bool,
    gutters: Gutters,
    foot: f32,
    reach: Pixels,
    to_edge: Option<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let color = cx.theme().tokens.tint.color(0.14);
    // Where along the thumb it's held.
    let held = window.use_keyed_state((id, "held"), cx, |_, _| None::<(Axis, Pixels)>);
    let measured = handle.clone();
    canvas(
        move |bounds, window, cx| {
            let most = measured.max_offset();
            let shows = Point {
                x: vertical && most.y > px(0.5),
                y: horizontal && most.x > px(0.5),
            };
            if *gutters.0.read(cx) != shows {
                gutters.0.update(cx, |g, cx| {
                    *g = shows;
                    cx.notify();
                });
                window.request_animation_frame();
            }
            let bar = px(BAR);
            let right = Bounds::from_corners(
                point(bounds.right() - bar, bounds.top()),
                point(
                    bounds.right(),
                    bounds.bottom() - px(foot).max(if shows.y { bar } else { px(0.0) }),
                ),
            );
            let bottom = Bounds::from_corners(
                point(bounds.left(), bounds.bottom() - bar),
                point(
                    bounds.right() - if shows.x { bar } else { px(0.0) },
                    bounds.bottom(),
                ),
            );
            [
                shows
                    .x
                    .then(|| Bar::new(Axis::Vertical, right, &measured))
                    .flatten(),
                shows
                    .y
                    .then(|| Bar::new(Axis::Horizontal, bottom, &measured))
                    .flatten(),
            ]
            .into_iter()
            .flatten()
            .map(|bar| {
                // A vertical one may take the pointer past its edge, up to a screen's.
                let mut area = bar.whole;
                if bar.axis == Axis::Vertical {
                    let gap = window.viewport_size().width - area.right();
                    let edge = to_edge
                        .filter(|most| window.is_maximized() && gap > px(0.0) && gap <= *most)
                        .map(|_| gap);
                    area.size.width += edge.unwrap_or(reach);
                }
                let hitbox = window.insert_hitbox(area, HitboxBehavior::Normal);
                (bar, hitbox)
            })
            .collect()
        },
        move |_, bars: Vec<(Bar, gpui::Hitbox)>, window, _| {
            for (bar, hitbox) in bars {
                window.paint_quad(fill(bar.thumb(), color).corner_radii(px(THUMB / 2.0)));
                if ARROW > 10.0 {
                    arrows(&bar, color, window);
                }
                let axis = bar.axis;
                window.drag_by_touch(&hitbox);
                let (scroll, grip) = (handle.clone(), held.clone());
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || event.button != MouseButton::Left
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    // Neither focuses what's under it nor selects there.
                    window.prevent_default();
                    cx.stop_propagation();
                    let at = event.position.along(axis);
                    let end = bar.whole.origin.along(axis) + bar.whole.size.along(axis);
                    let page = scroll.bounds().size.along(axis) * 0.875;
                    if at >= bar.start && at < bar.start + bar.length {
                        grip.update(cx, |g, _| *g = Some((axis, at - bar.start)));
                    } else if at < bar.whole.origin.along(axis) + px(ARROW) {
                        scroll_by(&scroll, axis, px(-LINE));
                    } else if at >= end - px(ARROW) {
                        scroll_by(&scroll, axis, px(LINE));
                    } else {
                        scroll_by(&scroll, axis, if at < bar.start { -page } else { page });
                    }
                    window.refresh();
                });
                let (scroll, grip) = (handle.clone(), held.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    let Some((_, from)) = grip.read(cx).filter(|(a, _)| *a == axis) else {
                        return;
                    };
                    if phase == DispatchPhase::Capture && bar.room > px(0.0) {
                        let first = bar.whole.origin.along(axis) + px(ARROW);
                        let at = (event.position.along(axis) - from - first) / bar.room;
                        let to = bar.most * at.clamp(0.0, 1.0);
                        scroll.set_offset(scroll.offset().apply_along(axis, |_| -to));
                        window.refresh();
                    }
                });
                let grip = held.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && grip.read(cx).is_some() {
                        grip.update(cx, |g, _| *g = None);
                    }
                });
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The small triangles at a scrollbar's ends.
fn arrows(bar: &Bar, color: Hsla, window: &mut Window) {
    let along = |main: Pixels, across: f32| {
        let across = px(across);
        match bar.axis {
            Axis::Vertical => point(bar.whole.left() + across, main),
            Axis::Horizontal => point(main, bar.whole.top() + across),
        }
    };
    let first = bar.whole.origin.along(bar.axis);
    let last = first + bar.whole.size.along(bar.axis);
    for (tip, base) in [
        (first + px(4.0), first + px(8.75)),
        (last - px(4.0), last - px(8.75)),
    ] {
        let mut path = PathBuilder::fill();
        path.move_to(along(tip, 5.0));
        path.line_to(along(base, 8.0));
        path.line_to(along(base, 2.0));
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

/// The scrollbars of a box its owner scrolls itself (a list that makes only the rows in view,
/// say), over the right and bottom edges of the box they're put in, after what scrolls. They
/// show only while there's something to scroll; `foot` keeps the vertical one that far short of
/// the bottom.
#[derive(IntoElement)]
pub struct Scrollbars {
    id: ElementId,
    handle: ScrollHandle,
    vertical: bool,
    horizontal: bool,
    foot: f32,
    reach: Pixels,
    to_edge: Option<Pixels>,
}

impl Scrollbars {
    /// The vertical scrollbar of what `handle` scrolls.
    pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            vertical: true,
            horizontal: false,
            foot: 0.0,
            reach: px(0.0),
            to_edge: None,
        }
    }

    /// The sideways one instead.
    pub fn horizontal(mut self) -> Self {
        (self.vertical, self.horizontal) = (false, true);
        self
    }

    /// Both.
    pub fn both(mut self) -> Self {
        (self.vertical, self.horizontal) = (true, true);
        self
    }

    /// Keeps the vertical one this many pixels short of the bottom (of a sideways one of its
    /// own, say).
    pub fn foot(mut self, foot: f32) -> Self {
        self.foot = foot;
        self
    }

    /// The vertical one takes the pointer this far past the right edge of its box too: for one
    /// beside the right edge of a maximized window, so the screen's edge reaches it.
    pub fn reach(mut self, reach: Pixels) -> Self {
        self.reach = reach;
        self
    }

    /// The vertical one takes the pointer as far as the right edge of a maximized window, when
    /// that is no further than `within` away: the screen's edge reaches it.
    pub fn to_window_edge(mut self, within: Pixels) -> Self {
        self.to_edge = Some(within);
        self
    }

    /// How much room a scrollbar takes beside what scrolls.
    pub const fn room() -> Pixels {
        px(BAR)
    }
}

impl RenderOnce for Scrollbars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gutters = Gutters::of(&self.id, window, cx);
        div().absolute().inset_0().child(bars_reaching(
            self.id,
            self.handle,
            self.vertical,
            self.horizontal,
            gutters,
            self.foot,
            self.reach,
            self.to_edge,
            window,
            cx,
        ))
    }
}
