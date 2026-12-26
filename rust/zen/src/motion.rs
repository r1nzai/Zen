//! Zen's motion: theme.css's timing functions, springs and animations, as Motion.kt has them.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    Animation, AnimationElement, AnimationExt, App, Bounds, Canvas, ElementId, IntoElement, Pixels,
    Point, Styled, Window, canvas, point, px,
};

/// The timing functions Zen's CSS uses.
pub mod ease {
    use gpui::cubic_bezier;

    /// Tailwind's default for transition-* utilities.
    pub fn standard() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.4, 0.0, 0.2, 1.0)
    }

    /// Tailwind's ease-out.
    pub fn out() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.0, 0.0, 0.2, 1.0)
    }

    /// CSS's `ease`, for a transition that names none.
    pub fn css() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.25, 0.1, 0.25, 1.0)
    }

    /// CSS's `ease-in` keyword (not Tailwind's).
    pub fn css_in() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.42, 0.0, 1.0, 1.0)
    }

    /// CSS's `ease-in-out` keyword (not Tailwind's).
    pub fn css_in_out() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.42, 0.0, 0.58, 1.0)
    }

    /// CSS's `ease-out` keyword (not Tailwind's).
    pub fn css_out() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.0, 0.0, 0.58, 1.0)
    }

    /// --ease-out-soft: quick off the mark, a long soft landing.
    pub fn out_soft() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.22, 1.0, 0.36, 1.0)
    }

    /// --ease-sheet: a sheet sliding to or from its edge.
    pub fn sheet() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.32, 0.72, 0.0, 1.0)
    }

    /// --ease-overshoot: runs a little past its mark and settles back.
    pub fn overshoot() -> impl Fn(f32) -> f32 + Copy {
        cubic_bezier(0.24, 1.34, 0.38, 1.0)
    }
}

/// A damped spring (mass 1) settling from 0 to 1, run for `ms`, the time it takes to settle:
/// theme.css's --ease-spring* and --duration-spring*, computed alike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub ms: u32,
}

impl Spring {
    // Springs: generated from tokens/motion.tokens.json by scripts/generate.mjs.
    /// 380/34: travels and settles, the slightest give. Indicators, positions, stacks moving up.
    pub const SHAPE: Spring = Spring {
        stiffness: 380.0,
        damping: 34.0,
        ms: 450,
    };

    /// 500/18: a pop past its size and a jiggle back. Checks, likes, a chosen thing landing.
    pub const POP: Spring = Spring {
        stiffness: 500.0,
        damping: 18.0,
        ms: 770,
    };

    /// 320/30: a stack fanning out or closing up.
    pub const STACK: Spring = Spring {
        stiffness: 320.0,
        damping: 30.0,
        ms: 490,
    };
    // End of the generated springs.

    /// Where the spring is `seconds` in.
    fn at(self, seconds: f32) -> f32 {
        let w = self.stiffness.sqrt();
        let z = self.damping / (2.0 * w);
        let wd = w * (1.0 - z * z).sqrt();
        1.0 - (-z * w * seconds).exp()
            * ((wd * seconds).cos() + (z * w / wd) * (wd * seconds).sin())
    }

    /// The spring as an easing over its `ms`: theme.css's `linear()` curve, 41 points rounded to
    /// four places and landing on 1, straight between them as CSS draws it.
    pub fn easing(self) -> impl Fn(f32) -> f32 + Copy {
        let mut points = [1.0f32; 41];
        for (i, point) in points.iter_mut().enumerate().take(40) {
            let seconds = i as f32 / 40.0 * self.ms as f32 / 1000.0;
            *point = (self.at(seconds) * 10_000.0).round() / 10_000.0;
        }
        move |fraction| {
            if fraction <= 0.0 {
                return 0.0;
            }
            if fraction >= 1.0 {
                return 1.0;
            }
            let position = fraction * 40.0;
            let i = position.floor() as usize;
            points[i] + (points[i + 1] - points[i]) * (position - i as f32)
        }
    }
}

/// A number on a [`Spring`] that keeps its speed when it's sent elsewhere on the way, so changes
/// that come one after another (a key held down, a value moved from outside) run into each other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sprung {
    spring: Spring,
    at: f32,
    speed: f32,
    to: f32,
    since: Instant,
}

impl Sprung {
    pub fn at_rest(spring: Spring, at: f32, now: Instant) -> Self {
        Self {
            spring,
            at,
            speed: 0.0,
            to: at,
            since: now,
        }
    }

    /// Sends it to `to`, from where it has got to.
    pub fn send(&mut self, to: f32, now: Instant) {
        if self.to != to {
            self.step(now);
            self.to = to;
        }
    }

    /// Moves it by `by` at once, to find its way back.
    pub fn push(&mut self, by: f32, now: Instant) {
        self.step(now);
        self.at += by;
    }

    /// There at once.
    pub fn settle(&mut self) {
        (self.at, self.speed) = (self.to, 0.0);
    }

    pub fn is_moving(&self) -> bool {
        self.at != self.to || self.speed != 0.0
    }

    /// Where it is at `now`. Within a ten-thousandth of its mark, and all but still, it's there.
    pub fn step(&mut self, now: Instant) -> f32 {
        let t = now.saturating_duration_since(self.since).as_secs_f32();
        self.since = now;
        if t > 0.0 && self.is_moving() {
            let w = self.spring.stiffness.sqrt();
            let decay = self.spring.damping / 2.0;
            let wd = (w * w - decay * decay).sqrt();
            let (sin, cos) = (wd * t).sin_cos();
            let left = (-decay * t).exp();
            let a = self.at - self.to;
            let b = (self.speed + decay * a) / wd;
            self.at = self.to + left * (a * cos + b * sin);
            self.speed = left * ((b * wd - decay * a) * cos - (a * wd + decay * b) * sin);
            if (self.at - self.to).abs() < 1e-4 && self.speed.abs() < 1e-2 {
                self.settle();
            }
        }
        self.at
    }
}

/// How an element looks at one end of a motion: CSS's `opacity`, `scale` and `translate`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub opacity: f32,
    pub scale: f32,
    pub translate: Point<Pixels>,
}

impl Pose {
    /// As the element is styled, with no motion on it.
    pub const REST: Pose = Pose {
        opacity: 1.0,
        scale: 1.0,
        translate: Point {
            x: Pixels::ZERO,
            y: Pixels::ZERO,
        },
    };

    pub fn lerp(self, to: Pose, t: f32) -> Pose {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Pose {
            opacity: mix(self.opacity, to.opacity).clamp(0.0, 1.0),
            scale: mix(self.scale, to.scale),
            translate: point(
                px(mix(self.translate.x.into(), to.translate.x.into())),
                px(mix(self.translate.y.into(), to.translate.y.into())),
            ),
        }
    }

    /// `element` in this pose.
    pub fn apply<E: Styled>(self, element: E) -> E {
        element
            .layer_opacity(self.opacity)
            .layer_scale(self.scale)
            .layer_translate(self.translate.x, self.translate.y)
    }
}

/// One of Zen's animations: from one pose to another, as a CSS animation that fills both ways.
#[derive(Clone)]
pub struct Motion {
    pub from: Pose,
    pub to: Pose,
    pub duration_ms: u32,
    pub delay_ms: u32,
    pub easing: Rc<dyn Fn(f32) -> f32>,
}

impl Motion {
    fn enter(from: Pose, duration_ms: u32, delay_ms: u32) -> Self {
        Self {
            from,
            to: Pose::REST,
            duration_ms,
            delay_ms,
            easing: Rc::new(ease::out_soft()),
        }
    }

    fn rising(y: f32) -> Pose {
        Pose {
            opacity: 0.0,
            translate: point(px(0.0), px(y)),
            ..Pose::REST
        }
    }

    /// `.rise`'s `index`th child entering: up 8px and in, one after another.
    pub fn rise(index: usize) -> Self {
        Self::enter(Self::rising(8.0), 500, 50 * index.min(4) as u32)
    }

    /// `.rise-list`'s `index`th row entering, in quicker steps; rows past the first screenful
    /// just appear.
    pub fn rise_list(index: usize) -> Option<Self> {
        (index < 12).then(|| Self::enter(Self::rising(8.0), 450, 35 * index as u32))
    }

    /// A filter added to a FilterBar.
    pub fn chip_in() -> Self {
        let from = Pose {
            scale: 0.92,
            ..Self::rising(3.0)
        };
        Self::enter(from, 280, 0)
    }

    /// The selection bar rising into view.
    pub fn bar_in() -> Self {
        Self::enter(Self::rising(16.0), 300, 0)
    }

    /// Content arriving where its placeholder was.
    pub fn reveal() -> Self {
        Self::enter(Self::rising(4.0), 450, 0)
    }

    /// A dialog opening: in from 95%.
    pub fn dialog_open() -> Self {
        Self::enter(
            Pose {
                opacity: 0.0,
                scale: 0.95,
                ..Pose::REST
            },
            200,
            0,
        )
    }

    /// A chosen thing landing: popped in on the pop spring.
    pub fn pop() -> Self {
        Self {
            from: Pose {
                scale: 0.0,
                ..Pose::REST
            },
            to: Pose::REST,
            duration_ms: Spring::POP.ms,
            delay_ms: 0,
            easing: Rc::new(Spring::POP.easing()),
        }
    }

    /// A progress ring reaching its goal: a ring of glow going out from it and fading.
    pub fn ring_burst() -> Self {
        Self {
            from: Pose {
                opacity: 0.9,
                ..Pose::REST
            },
            to: Pose {
                opacity: 0.0,
                scale: 1.45,
                ..Pose::REST
            },
            duration_ms: 900,
            delay_ms: 500,
            easing: Rc::new(ease::out_soft()),
        }
    }

    /// The pose `elapsed_ms` in, the delay held at the start as CSS's `backwards` fill holds it.
    pub fn at(&self, elapsed_ms: f32) -> Pose {
        let t = ((elapsed_ms - self.delay_ms as f32) / self.duration_ms as f32).clamp(0.0, 1.0);
        self.from.lerp(self.to, (self.easing)(t))
    }

    /// Runs for the delay and the motion; its value is the motion's progress, 0 through the delay.
    fn animation(&self) -> Animation {
        let (delay, duration) = (self.delay_ms as f32, self.duration_ms as f32);
        let total = delay + duration;
        Animation::new(Duration::from_millis(total as u64))
            .with_easing(move |fraction| ((fraction * total - delay) / duration).clamp(0.0, 1.0))
    }
}

/// Plays a [`Motion`] on an element.
pub trait MotionExt: Styled + IntoElement + 'static {
    /// Runs `motion` once, from when the element first shows.
    fn motion(self, id: impl Into<ElementId>, motion: Motion) -> AnimationElement<Self> {
        let animation = motion.animation();
        self.with_animation(id, animation, move |element, t| {
            motion
                .from
                .lerp(motion.to, (motion.easing)(t))
                .apply(element)
        })
    }
}

impl<E: Styled + IntoElement + 'static> MotionExt for E {}

/// A number moving to `target` over `duration_ms` on `easing` whenever `target` changes, from
/// wherever it was, as a CSS transition on it moves; `initial` is where it starts the first time
/// (the target, for no motion until it first changes). Instant with reduced motion.
pub fn animated_value(
    id: impl Into<ElementId>,
    initial: f32,
    target: f32,
    duration_ms: u32,
    easing: impl Fn(f32) -> f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    struct Moving {
        from: f32,
        to: f32,
        start: Instant,
    }
    let now = cx.background_executor().now();
    let state = window.use_keyed_state(id, cx, |_, _| Moving {
        from: initial,
        to: target,
        start: now,
    });
    let at = |m: &Moving| {
        let t = (now.saturating_duration_since(m.start).as_secs_f32() * 1000.0
            / duration_ms.max(1) as f32)
            .min(1.0);
        (m.from + (m.to - m.from) * easing(t), t)
    };
    if cx.reduce_motion() || duration_ms == 0 {
        state.update(cx, |m, _| {
            *m = Moving {
                from: target,
                to: target,
                start: now,
            }
        });
        return target;
    }
    let (value, moving) = state.update(cx, |m, _| {
        if m.to != target {
            let (current, _) = at(m);
            *m = Moving {
                from: current,
                to: target,
                start: now,
            };
        }
        let (value, t) = at(m);
        (value, t < 1.0 && m.from != m.to)
    });
    if moving {
        window.request_animation_frame();
    }
    value
}

/// Whether any of `bounds` shows, for what moves all the time to rest while it's scrolled away.
/// Ask while painting.
pub(crate) fn in_view(bounds: Bounds<Pixels>, window: &Window) -> bool {
    bounds.intersects(&window.content_mask().bounds)
}

/// When an element was first on screen, for animations held at their start until they're seen
/// (a chart drawing itself in): `None` until then. Put the returned probe inside the element.
pub fn seen_since(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> (Option<Instant>, Canvas<()>) {
    let state = window.use_keyed_state(id, cx, |_, _| None::<Instant>);
    let since = *state.read(cx);
    let probe = canvas(
        move |bounds, window, cx| {
            if state.read(cx).is_none() && in_view(bounds, window) {
                state.update(cx, |since, _| *since = Some(Instant::now()));
                window.refresh();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();
    (since, probe)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Spring, Sprung};

    #[test]
    fn springs_follow_theme_css_linear_curves() {
        // --ease-spring-pop's 7th and 8th points, and halfway between them.
        let pop = Spring::POP.easing();
        assert!((pop(6.0 / 40.0) - 1.143).abs() < 1e-4);
        assert!((pop(7.0 / 40.0) - 1.2269).abs() < 1e-4);
        assert!((pop(6.5 / 40.0) - (1.143 + 1.2269) / 2.0).abs() < 1e-4);
        assert_eq!(pop(1.0), 1.0);
    }

    #[test]
    fn a_sprung_number_follows_its_spring_and_keeps_its_speed() {
        let start = Instant::now();
        let ms = |ms: u64| start + Duration::from_millis(ms);
        let mut one = Sprung::at_rest(Spring::SHAPE, 0.0, start);
        one.send(1.0, start);
        // In steps or in one go, it's where the spring is.
        for t in [16, 32, 48, 90] {
            one.step(ms(t));
        }
        assert!((one.step(ms(100)) - Spring::SHAPE.at(0.1)).abs() < 1e-3);

        // Sent on halfway, it doesn't stop first: it gets further than one that sets off from there.
        let mut rested = Sprung::at_rest(Spring::SHAPE, one.at, ms(100));
        one.send(2.0, ms(100));
        rested.send(2.0, ms(100));
        assert!(one.step(ms(130)) > rested.step(ms(130)) + 0.1);

        assert_eq!(one.step(ms(2000)), 2.0);
        assert!(!one.is_moving());
    }
}
