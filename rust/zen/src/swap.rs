//! A popup's contents as it moves on to another trigger: the old ones slide out the way it goes as
//! the new ones follow. popupMotion.ts has the same numbers.

use std::time::Instant;

use gpui::{AnyElement, Bounds, IntoElement, Pixels, Point, point, px};

use crate::{Pose, ease, popup::Posed};

const SWAP_MS: f32 = 220.0;
const SHIFT: f32 = 12.0;
/// The old ones are gone by here; the new start at `IN_AT`.
const OUT_MS: f32 = 100.0;
const IN_AT: f32 = 60.0;

#[derive(Clone, Copy)]
pub(crate) struct Swap {
    since: Instant,
    /// The way it goes, along the axis it goes furthest on.
    way: Point<f32>,
}

impl Swap {
    pub fn between(from: Bounds<Pixels>, to: Bounds<Pixels>) -> Self {
        let by = to.center() - from.center();
        let way = if by.x.abs() >= by.y.abs() {
            point(f32::from(by.x).signum(), 0.0)
        } else {
            point(0.0, f32::from(by.y).signum())
        };
        Self {
            since: Instant::now(),
            way,
        }
    }

    fn ms(&self) -> f32 {
        self.since.elapsed().as_secs_f32() * 1000.0
    }

    /// Whether the old contents still show.
    pub fn leaving(&self) -> bool {
        self.ms() < OUT_MS
    }

    /// `children` on their way in, over `old` on its way out.
    pub fn pose(&self, children: Vec<AnyElement>, old: Option<AnyElement>) -> Vec<AnyElement> {
        let ms = self.ms();
        if ms >= SWAP_MS {
            return children;
        }
        let ease = |t: f32| ease::out_soft()(t.clamp(0.0, 1.0));
        let posed = |child: AnyElement, opacity: f32, by: f32| {
            let pose = Pose {
                opacity,
                translate: point(px(self.way.x * by), px(self.way.y * by)),
                ..Pose::REST
            };
            Posed { child, pose }.into_any_element()
        };
        let slid = ease(ms / SWAP_MS);
        let shown = ease((ms - IN_AT) / (SWAP_MS - IN_AT));
        let gone = 1.0 - ease(ms / OUT_MS);
        let arriving = children
            .into_iter()
            .map(|child| posed(child, shown, SHIFT * (1.0 - slid)));
        let old = old.map(|old| posed(old, gone, -SHIFT * slid));
        arriving.chain(old).collect()
    }
}
