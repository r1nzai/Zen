//! The box that slides to a track's active item (Segmented, Tabs, Pills): theme.css's
//! zen__indicator and utils/indicator.ts.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, Canvas, ElementId, Pixels, Point, Window, canvas, point, prelude::*, px, size,
};

use crate::Spring;

/// Where the active item is, written by the track's `on_children_prepainted` and read when the
/// indicator paints, later in the same frame.
pub(crate) type Target = Rc<Cell<Option<Bounds<Pixels>>>>;

struct Slide {
    from: [f32; 4],
    to: [f32; 4],
    start: Instant,
    /// Which edge of each axis leads: the one toward the new item (left/top when moving back).
    toward_end: [bool; 2],
}

const TRAIL: Duration = Duration::from_millis(70);

impl Slide {
    /// The edges (left, top, right, bottom) at `now`, and whether they're still moving.
    fn at(&self, now: Instant) -> ([f32; 4], bool) {
        let spring = Spring::SHAPE;
        let ease = spring.easing();
        let total = Duration::from_millis(spring.ms as u64);
        let mut moving = false;
        let mut edges = self.to;
        for (i, edge) in edges.iter_mut().enumerate() {
            let axis = i % 2;
            let end = i >= 2;
            let delay = if end == self.toward_end[axis] {
                Duration::ZERO
            } else {
                TRAIL
            };
            let elapsed = now.saturating_duration_since(self.start + delay);
            let p = elapsed.as_secs_f32() / total.as_secs_f32();
            let from = self.from[i];
            // An edge already where it goes asks for no more frames (one just drawn, say).
            if p < 1.0 && from != self.to[i] {
                moving = true;
            }
            *edge = from + (self.to[i] - from) * ease(p.clamp(0.0, 1.0));
        }
        (edges, moving)
    }
}

/// An indicator laid over its track (absolute, the track's padding box): `draw` gets the active
/// item's box, sliding there when the item changes, each edge on the shape spring, and the track's.
pub(crate) fn indicator(
    id: ElementId,
    target: Target,
    window: &mut Window,
    cx: &mut App,
    draw: impl Fn(Bounds<Pixels>, Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> Canvas<()> {
    let slide = window.use_keyed_state((id, "indicator"), cx, |_, _| None::<Slide>);
    let reduce = cx.reduce_motion();
    canvas(
        |_, _, _| {},
        move |track, _, window, cx| {
            let Some(item) = target.get() else {
                slide.update(cx, |s, _| *s = None);
                return;
            };
            let o = track.origin;
            let to = [
                f32::from(item.left() - o.x),
                f32::from(item.top() - o.y),
                f32::from(item.right() - o.x),
                f32::from(item.bottom() - o.y),
            ];
            let now = Instant::now();
            let edges = slide.update(cx, |s, _| {
                match s {
                    Some(slide) if slide.to != to => {
                        let (current, _) = slide.at(now);
                        *slide = Slide {
                            from: current,
                            to,
                            start: now,
                            toward_end: [to[0] > slide.to[0], to[1] > slide.to[1]],
                        };
                    }
                    Some(_) => {}
                    None => {
                        *s = Some(Slide {
                            from: to,
                            to,
                            start: now,
                            toward_end: [false, false],
                        })
                    }
                }
                let slide = s.as_ref().expect("set above");
                if reduce {
                    return (to, false);
                }
                slide.at(now)
            });
            let ([l, t, r, b], moving) = edges;
            if moving {
                window.request_animation_frame();
            }
            let at: Point<Pixels> = point(o.x + px(l), o.y + px(t));
            draw(
                Bounds::new(at, size(px(r - l), px(b - t))),
                track,
                window,
                cx,
            );
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One just drawn where its item is asks for no frames; one on its way does.
    #[test]
    fn an_indicator_in_place_asks_for_no_frames() {
        let now = Instant::now();
        let edges = [0.0, 0.0, 40.0, 24.0];
        let still = Slide {
            from: edges,
            to: edges,
            start: now,
            toward_end: [false, false],
        };
        assert!(!still.at(now).1);
        let sliding = Slide {
            from: edges,
            to: [40.0, 0.0, 80.0, 24.0],
            start: now,
            toward_end: [true, false],
        };
        assert!(sliding.at(now).1);
    }
}
