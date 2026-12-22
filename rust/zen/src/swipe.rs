//! A finger swiping something aside.

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    Along, App, Axis, DispatchPhase, Hitbox, Pixels, Point, TouchDragEvent, TouchPhase, Window,
};

/// A flick at least this fast (px/ms) counts, however short.
pub(crate) const FLICK_SPEED: f32 = 0.5;
/// A flick's speed is measured over this long before letting go.
const FLICK_WINDOW: Duration = Duration::from_millis(100);

pub(crate) enum Swipe {
    /// How far along (px): negative once it's come back past the start.
    Move(f32),
    /// Let go this far along, moving at `speed` (px/ms) just before.
    Release { d: f32, speed: f32 },
    /// The system took the touch: put things back.
    Cancel,
}

struct Going {
    from: Point<Pixels>,
    points: Vec<(Instant, f32)>,
}

/// One thing's swipe, kept from frame to frame.
#[derive(Clone, Default)]
pub(crate) struct Finger(Rc<RefCell<Option<Going>>>);

impl Finger {
    pub fn is_swiping(&self) -> bool {
        self.0.borrow().is_some()
    }

    /// Follows a finger swiping `hitbox` along `axis`, toward its end for a `sign` of 1. Only a
    /// deliberate swipe, mostly that way, and not while what's under the finger still scrolls
    /// that way. Call it while painting.
    pub fn listen(
        &self,
        hitbox: Hitbox,
        axis: Axis,
        sign: f32,
        window: &mut Window,
        on: impl Fn(Swipe, &mut Window, &mut App) + 'static,
    ) {
        let going = self.0.clone();
        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let along = |from: Point<Pixels>| {
                let moved = event.position - from;
                (
                    f32::from(moved.along(axis)) * sign,
                    f32::from(moved.along(axis.invert())),
                )
            };
            let now = cx.background_executor().now();
            if event.phase == TouchPhase::Started {
                let (d, across) = along(event.start_position);
                if d > 0.0
                    && across.abs() * 1.5 <= d
                    && !window.default_prevented()
                    && hitbox.is_hovered(window)
                {
                    window.prevent_default();
                    // Measured from here, where it became a swipe, so nothing jumps.
                    *going.borrow_mut() = Some(Going {
                        from: event.position,
                        points: vec![(now, 0.0)],
                    });
                }
                return;
            }
            let Some(mut swipe) = going.take() else {
                return;
            };
            let (d, _) = along(swipe.from);
            let recent = |at: Instant| now.saturating_duration_since(at) < FLICK_WINDOW;
            swipe.points.retain(|(at, _)| recent(*at));
            match event.phase {
                TouchPhase::Moved => {
                    swipe.points.push((now, d));
                    *going.borrow_mut() = Some(swipe);
                    on(Swipe::Move(d), window, cx);
                }
                TouchPhase::Ended => {
                    let (at, from) = swipe.points.first().copied().unwrap_or((now, d));
                    let ms = now.saturating_duration_since(at).as_secs_f32() * 1000.0;
                    let speed = (d - from) / ms.max(1.0);
                    on(Swipe::Release { d, speed }, window, cx);
                }
                _ => on(Swipe::Cancel, window, cx),
            }
            window.refresh();
        });
    }
}
