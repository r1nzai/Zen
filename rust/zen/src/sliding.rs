//! What Slider, RangeSlider and SeekBar share: a thin track that grows as it's pointed at, handles
//! that travel on Zen's spring, and a drag that they follow exactly.

use std::{rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, Background, Bounds, Canvas, Context, Corners, DispatchPhase, Div, ElementId,
    Entity, HitboxBehavior, Hsla, LayerEffects, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Window, canvas, div, hsla, point,
    prelude::*, px, size,
};

use crate::{
    Tokens, css_shadow,
    motion::{Spring, Sprung},
    slider::SliderSize,
};

/// The area to grab, at every size.
pub(crate) const HEIGHT: f32 = 20.0;

/// How much of its glow a handle has at rest.
const GLOW_AT_REST: f32 = 0.4;

/// Steps further apart than this are glided between as a handle is dragged; it can't be under the
/// pointer all the way.
const STOP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drag {
    /// With how far the handle's centre can run, in px.
    Start(f32),
    Move,
    End,
    /// The pointer over the track with nothing held, and off it again.
    Over,
    Out,
}

/// Follows the pointer along a track it covers: how far along (0 to 1, handle centre to handle
/// centre, and past them) as the left button goes down, moves and is let go, wherever by then, and
/// as the pointer passes over. `on` says on `Start` whether it takes the drag.
pub(crate) fn drag_area(
    id: ElementId,
    thumb: f32,
    window: &mut Window,
    cx: &mut App,
    on: impl Fn(Drag, f32, &mut Window, &mut App) -> bool + 'static,
) -> Canvas<gpui::Hitbox> {
    drag_plane(id, thumb, window, cx, move |phase, at, window, cx| {
        on(phase, at.x, window, cx)
    })
}

/// As `drag_area`, up and down too: 0 at the top edge, 1 at the bottom one.
pub(crate) fn drag_plane(
    id: ElementId,
    thumb: f32,
    window: &mut Window,
    cx: &mut App,
    on: impl Fn(Drag, Point<f32>, &mut Window, &mut App) -> bool + 'static,
) -> Canvas<gpui::Hitbox> {
    let dragging = window.use_keyed_state((id, "dragging"), cx, |_, _| false);
    let on = Rc::new(on);
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            window.drag_by_touch(&hitbox);
            let room = (f32::from(bounds.size.width) - thumb).max(1.0);
            let fraction = move |p: Point<Pixels>| {
                let x = (f32::from(p.x - bounds.left()) - thumb / 2.0) / room;
                let y = (p.y - bounds.top()) / bounds.size.height.max(px(1.0));
                point(x, y)
            };
            // A finger rests on nothing.
            let resting = {
                let hitbox = hitbox.clone();
                move |window: &Window| {
                    if hitbox.is_hovered(window) && !window.last_input_was_touch() {
                        Drag::Over
                    } else {
                        Drag::Out
                    }
                }
            };
            let (state, handler) = (dragging.clone(), on.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && event.button == MouseButton::Left
                    && hitbox.is_hovered(window)
                    && handler(Drag::Start(room), fraction(event.position), window, cx)
                {
                    state.update(cx, |d, _| *d = true);
                }
            });
            let (state, handler, rest) = (dragging.clone(), on.clone(), resting.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let phase = match event.pressed_button {
                    _ if *state.read(cx) => Drag::Move,
                    // Something else dragged across it.
                    Some(_) => Drag::Out,
                    None => rest(window),
                };
                handler(phase, fraction(event.position), window, cx);
            });
            let (state, handler) = (dragging.clone(), on.clone());
            window.on_mouse_event(move |event: &MouseExitEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && !*state.read(cx) {
                    handler(Drag::Out, fraction(event.position), window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && *dragging.read(cx)
                {
                    dragging.update(cx, |d, _| *d = false);
                    let at = fraction(event.position);
                    on(Drag::End, at, window, cx);
                    on(resting(window), at, window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

impl SliderSize {
    /// How tall the track is, at rest and in use.
    fn track(self) -> (f32, f32) {
        match self {
            SliderSize::Sm => (4.0, 6.0),
            SliderSize::Default => (6.0, 10.0),
        }
    }

    /// A handle's width and height: round at rest, a little larger in use, narrow and tall held.
    fn handle(self) -> [(f32, f32); 3] {
        match self {
            SliderSize::Sm => [(10.0, 10.0), (12.0, 12.0), (6.0, 16.0)],
            SliderSize::Default => [(14.0, 14.0), (16.0, 16.0), (8.0, HEIGHT)],
        }
    }

    /// How wide a handle is to the pointer; its centre runs from half this in to half this short
    /// of the end.
    pub(crate) fn thumb(self) -> f32 {
        match self {
            SliderSize::Sm => 12.0,
            SliderSize::Default => 20.0,
        }
    }

    fn border(self) -> f32 {
        match self {
            SliderSize::Sm => 1.5,
            SliderSize::Default => 2.0,
        }
    }
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// The sizes of a slider's parts on this screen. At rest, in use and held they're whole pixels, all
/// with their middle in one place, so they're sharp; on the way from one to the next they're
/// anything between, or 4px more would show as two jumps.
#[derive(Clone, Copy)]
struct Fit {
    size: SliderSize,
    /// Pixels of the screen to a px.
    dots: f32,
    /// How tall the track is at rest, in the screen's pixels.
    rest: f32,
}

impl Fit {
    fn new(size: SliderSize, dots: f32) -> Self {
        let rest = (size.track().0 * dots).round();
        Self { size, dots, rest }
    }

    /// The whole pixels nearest to `length` that leave as many over the track at rest as under it.
    fn length(self, length: f32) -> f32 {
        let beyond = (length * self.dots - self.rest) / 2.0;
        (self.rest + 2.0 * (beyond - 0.5).ceil()) / self.dots
    }

    fn track(self, awake: f32) -> f32 {
        let (rest, used) = self.size.track();
        mix(self.length(rest), self.length(used), awake)
    }

    fn handle(self, awake: f32, held: f32) -> (f32, f32) {
        let [rest, used, narrow] = self
            .size
            .handle()
            .map(|(w, h)| (self.length(w), self.length(h)));
        let on = |rest, used, narrow| mix(mix(rest, used, awake), narrow, held);
        (on(rest.0, used.0, narrow.0), on(rest.1, used.1, narrow.1))
    }

    /// Where a middle has to be, at `at` or up to half a pixel off, for the lengths to be sharp.
    fn middle(self, at: Pixels) -> Pixels {
        let half = self.rest / 2.0;
        px(((f32::from(at) * self.dots - half).round() + half) / self.dots)
    }
}

/// An owner's own `track` element, as tall as the drawn one. It's laid out on whole pixels, at the
/// next height that has the same middle, and scaled by what that's too much.
pub(crate) fn track_of(track: AnyElement, size: SliderSize, awake: f32, window: &Window) -> Div {
    let fit = Fit::new(size, window.scale_factor());
    let height = fit.track(awake);
    let beyond = ((height * fit.dots - fit.rest) / 2.0 - 1e-3).ceil();
    let whole = (fit.rest + 2.0 * beyond) / fit.dots;
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(px((HEIGHT - whole) / 2.0))
        .h(px(whole))
        .rounded_full()
        .when(height != whole, |d| d.layer_scale_xy(1.0, height / whole))
        .child(track)
}

/// How a slider with `N` handles moves, kept from frame to frame.
pub(crate) struct Sliding<const N: usize> {
    /// The pointer is over it, or was last, this far along.
    pub over: bool,
    pub pointer: f32,
    held: Option<usize>,
    /// How wide it was drawn.
    pub width: f32,
    awake: Sprung,
    grips: [Grip; N],
}

/// One handle: how far it still is from where it goes. Its place can then change under it (a drag,
/// a track playing on) without the two fighting.
#[derive(Clone, Copy)]
struct Grip {
    at: Option<f32>,
    behind: Sprung,
    held: Sprung,
}

/// Where a slider's parts are in one frame.
#[derive(Clone, Copy)]
pub(crate) struct Pose<const N: usize> {
    /// 0 at rest, 1 pointed at, focused or held.
    pub awake: f32,
    pub at: [f32; N],
    held: [f32; N],
}

impl<const N: usize> Sliding<N> {
    pub fn kept(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state((id.clone(), "sliding"), cx, |_, cx| {
            let now = cx.background_executor().now();
            let still = Sprung::at_rest(Spring::SHAPE, 0.0, now);
            Self {
                over: false,
                pointer: 0.0,
                held: None,
                width: 0.0,
                awake: still,
                grips: [Grip {
                    at: None,
                    behind: still,
                    held: still,
                }; N],
            }
        })
    }

    pub fn holds(&self) -> bool {
        self.held.is_some()
    }

    /// Takes in that the pointer is over it or not; `closely`, each move over it draws it again.
    pub fn point(&mut self, phase: Drag, at: f32, closely: bool, cx: &mut Context<Self>) {
        let over = phase == Drag::Over;
        let at = if over {
            at.clamp(0.0, 1.0)
        } else {
            self.pointer
        };
        if self.over != over || closely && self.pointer != at {
            cx.notify();
        }
        (self.over, self.pointer) = (over, at);
    }

    /// A handle taken hold of, or let go.
    pub fn hold(&mut self, handle: Option<usize>, cx: &mut Context<Self>) {
        self.held = handle;
        cx.notify();
    }

    /// Puts a handle at `at` at once, rather than have it travel there.
    pub fn place(&mut self, handle: usize, at: f32) {
        self.grips[handle].at = Some(at);
    }

    /// As it's dragged from step to step, `step` of the track apart.
    pub fn drag(&mut self, handle: usize, at: f32, step: f32, size: SliderSize) {
        if step * (self.width - size.thumb()) <= STOP {
            self.place(handle, at);
        }
    }

    /// Moves on to this frame, its handles going to `to`; asks for the next while any of it moves.
    pub fn pose(
        state: &Entity<Self>,
        to: [f32; N],
        enabled: bool,
        focused: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Pose<N> {
        let (now, still) = (cx.background_executor().now(), cx.reduce_motion());
        let (pose, moving) = state.update(cx, |s, _| {
            if !enabled {
                (s.over, s.held) = (false, None);
            }
            s.advance(to, focused, still, now)
        });
        if moving {
            window.request_animation_frame();
        }
        pose
    }

    fn advance(
        &mut self,
        to: [f32; N],
        focused: bool,
        still: bool,
        now: Instant,
    ) -> (Pose<N>, bool) {
        let share = |on: bool| if on { 1.0 } else { 0.0 };
        let awake = self.over || focused || self.held.is_some();
        self.awake.send(share(awake), now);
        let mut moving = false;
        let mut step = |spring: &mut Sprung| {
            if still {
                spring.settle();
            }
            let at = spring.step(now);
            moving |= spring.is_moving();
            at
        };
        let mut pose = Pose {
            awake: step(&mut self.awake),
            at: to,
            held: [0.0; N],
        };
        for (i, grip) in self.grips.iter_mut().enumerate() {
            if let Some(was) = grip.at.replace(to[i])
                && was != to[i]
            {
                grip.behind.push(was - to[i], now);
            }
            grip.held.send(share(self.held == Some(i)), now);
            pose.at[i] = (to[i] + step(&mut grip.behind)).clamp(0.0, 1.0);
            pose.held[i] = step(&mut grip.held);
        }
        (pose, moving)
    }
}

/// What a slider paints: its track, what's filled of it, and its handles.
pub(crate) struct Rail {
    pub size: SliderSize,
    /// The whole track's, where the owner has no element for it.
    pub background: Option<Background>,
    /// Behind the fill, each a share of the track from its start.
    pub under: Vec<(f32, Hsla)>,
    /// From the start to the handle, or between two.
    pub fill: Option<Hsla>,
    pub handle: Hsla,
    /// No handle at rest: the fill ends round.
    pub bare: bool,
    /// The handle with the keyboard's focus.
    pub ring: Option<usize>,
    /// The handle over the others.
    pub top: usize,
}

impl Rail {
    /// How far in from the track's ends the handles' centres turn.
    fn inset(&self, fit: Fit, awake: f32) -> f32 {
        let ends = self.size.thumb() / 2.0;
        if self.bare {
            // At rest the fill runs from end to end.
            mix(fit.track(0.0) / 2.0, ends, awake)
        } else {
            ends
        }
    }

    /// Draws it in `pose`, over the box it's put in.
    pub fn draw<const N: usize>(
        self,
        state: Entity<Sliding<N>>,
        pose: Pose<N>,
        t: &Tokens,
    ) -> Canvas<()> {
        let t = *t;
        canvas(
            move |bounds, _, cx| {
                state.update(cx, |s, _| s.width = bounds.size.width.into());
            },
            move |bounds, _, window, _| self.paint(pose, bounds, &t, window),
        )
        .absolute()
        .inset_0()
    }

    fn paint<const N: usize>(
        &self,
        pose: Pose<N>,
        bounds: Bounds<Pixels>,
        t: &Tokens,
        window: &mut Window,
    ) {
        let fit = Fit::new(self.size, window.scale_factor());
        let width = f32::from(bounds.size.width);
        let (left, middle) = (bounds.left(), fit.middle(bounds.center().y));
        let height = fit.track(pose.awake);
        let inset = self.inset(fit, pose.awake);
        let centre = |at: f32| inset + at * (width - 2.0 * inset).max(0.0);
        let round = height / 2.0;
        let strip = |from: f32, to: f32, ends: (f32, f32)| {
            let bounds = Bounds::new(
                point(left + px(from), middle - px(round)),
                size(px(to - from), px(height)),
            );
            (bounds, ends)
        };
        let mut bar =
            |(bounds, ends), color: Background| rounded(bounds, ends, round, color, window);
        if let Some(background) = self.background {
            bar(strip(0.0, width, (round, round)), background);
        }
        for &(share, color) in &self.under {
            if share > 0.0 && color.a > 0.0 {
                let end = (share * width).max(height).min(width);
                bar(strip(0.0, end, (round, round)), color.into());
            }
        }
        if let Some(fill) = self.fill {
            let from = if N == 1 { 0.0 } else { centre(pose.at[0]) };
            let to = centre(pose.at[N - 1]);
            let start = if N == 1 { round } else { 0.0 };
            // A round end past where the handle is, never wider than the one over it.
            let end = if self.bare {
                round.min(fit.handle(pose.awake, pose.held[0]).0 / 2.0)
            } else {
                0.0
            };
            bar(strip(from, to + end, (start, end)), fill.into());
        }
        let shown = if self.bare { pose.awake } else { 1.0 };
        if shown < 0.01 {
            return;
        }
        let glow = 0.8 * t.glow_k() * mix(GLOW_AT_REST, 1.0, pose.awake.clamp(0.0, 1.0));
        // From just inside its edge, which isn't on whole pixels, as shadows are.
        let glow = css_shadow(t.glow.color(glow), 0.0, 0.0, 16.0, 1.0, false);
        // Half a pixel is left off, as from a border.
        let border = (self.size.border() * fit.dots - 0.5).ceil().max(1.0) / fit.dots;
        let order = (0..N).filter(|&i| i != self.top).chain([self.top]);
        for i in order {
            let (w, h) = fit.handle(pose.awake, pose.held[i]);
            let x = left + px(centre(pose.at[i]));
            let ring = self.ring == Some(i);
            float(x, middle, shown, fit, window, |centre, window| {
                let whole = Bounds::centered_at(centre, size(px(w), px(h)));
                let inside = whole.dilate(px(-1.0));
                let radii = Corners::all(inside.size.width.min(inside.size.height) / 2.0);
                window.paint_drop_shadows(inside, radii, std::slice::from_ref(&glow));
                let mut disc = |by: f32, color: Hsla| {
                    let bounds = whole.dilate(px(by));
                    let r = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0;
                    rounded(bounds, (r, r), r, color.into(), window);
                };
                disc(1.0, hsla(0.0, 0.0, 0.0, 0.3));
                if ring {
                    disc(4.0, t.ring.color(0.4));
                }
                disc(0.0, hsla(0.0, 0.0, 1.0, 1.0));
                disc(-border, self.handle);
            });
        }
    }
}

/// Paints a box with round corners, `ends` wide at its start and end and `tall` high, at just the size it's
/// given: a quad would be put on whole pixels.
fn rounded(
    bounds: Bounds<Pixels>,
    ends: (f32, f32),
    tall: f32,
    color: Background,
    window: &mut Window,
) {
    let (start, end) = (point(px(ends.0), px(tall)), point(px(ends.1), px(tall)));
    let (left, right) = (bounds.left(), bounds.right());
    let (top, bottom) = (bounds.top(), bounds.bottom());
    let mut path = PathBuilder::fill();
    path.move_to(point(left + start.x, top));
    for (radii, from, to) in [
        (end, point(right - end.x, top), point(right, top + end.y)),
        (
            end,
            point(right, bottom - end.y),
            point(right - end.x, bottom),
        ),
        (
            start,
            point(left + start.x, bottom),
            point(left, bottom - start.y),
        ),
        (
            start,
            point(left, top + start.y),
            point(left + start.x, top),
        ),
    ] {
        path.line_to(from);
        path.arc_to(radii, px(0.0), false, true, to);
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// Paints around `x`, `y` between the pixels: laid on them, what glides would step from one to the
/// next.
fn float(
    x: Pixels,
    y: Pixels,
    scale: f32,
    fit: Fit,
    window: &mut Window,
    paint: impl FnOnce(Point<Pixels>, &mut Window),
) {
    let half = (fit.rest / 2.0).fract();
    let on = px(((f32::from(x) * fit.dots - half).floor() + half) / fit.dots);
    let centre = point(on, y);
    let effects = LayerEffects {
        scale: size(scale, scale),
        origin: centre,
        translate: point(x - on, px(0.0)),
        ..LayerEffects::default()
    };
    window.paint_effects(effects, |window| paint(centre, window));
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn sliding(now: Instant) -> Sliding<1> {
        let still = Sprung::at_rest(Spring::SHAPE, 0.0, now);
        Sliding {
            over: false,
            pointer: 0.0,
            held: None,
            width: 220.0,
            awake: still,
            grips: [Grip {
                at: None,
                behind: still,
                held: still,
            }],
        }
    }

    #[test]
    fn a_handle_travels_to_a_new_place_and_follows_a_drag_exactly() {
        let start = Instant::now();
        let ms = |ms: u64| start + Duration::from_millis(ms);
        let mut s = sliding(start);
        let at = |s: &mut Sliding<1>, to, t| s.advance([to], false, false, ms(t)).0.at[0];
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert_eq!(at(&mut s, 0.2, 0), 0.2, "where it is from the first");
        assert!(near(at(&mut s, 0.8, 100), 0.2), "it sets off");
        let on_the_way = at(&mut s, 0.8, 150);
        assert!(on_the_way > 0.3 && on_the_way < 0.7, "{on_the_way}");

        // A drag taking over moves it by as much as the pointer went, and it still catches up.
        s.place(0, 0.85);
        assert!(near(at(&mut s, 0.85, 150), on_the_way + 0.05));
        assert_eq!(at(&mut s, 0.85, 1500), 0.85);
        s.place(0, 0.4);
        assert_eq!(at(&mut s, 0.4, 1516), 0.4);
        assert!(!s.advance([0.4], false, false, ms(1532)).1, "and rests");
    }

    #[test]
    fn far_apart_steps_are_glided_between() {
        let start = Instant::now();
        let mut s = sliding(start);
        s.advance([0.0], false, false, start);
        s.drag(0, 0.01, 0.01, SliderSize::Default);
        assert_eq!(s.advance([0.01], false, false, start).0.at[0], 0.01);
        s.drag(0, 0.26, 0.25, SliderSize::Default);
        let at = s.advance([0.26], false, false, start).0.at[0];
        assert!((at - 0.01).abs() < 1e-4, "{at}");
    }

    #[test]
    fn with_reduced_motion_everything_changes_at_once() {
        let start = Instant::now();
        let mut s = sliding(start);
        s.advance([0.2], false, true, start);
        s.held = Some(0);
        let (pose, moving) = s.advance([0.8], false, true, start);
        assert_eq!((pose.at, pose.awake, pose.held), ([0.8], 1.0, [1.0]));
        assert!(!moving);
    }

    #[test]
    fn at_rest_in_use_and_held_all_is_whole_pixels_round_one_middle() {
        for size in [SliderSize::Sm, SliderSize::Default] {
            for dots in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
                let fit = Fit::new(size, dots);
                let middle = f32::from(fit.middle(px(33.3))) * dots;
                assert!((middle - 33.3 * dots).abs() <= 0.501, "{middle}");
                let sizes = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
                for (awake, held) in sizes {
                    let (_, handle) = fit.handle(awake, held);
                    for height in [fit.track(awake), handle] {
                        let top = middle - height * dots / 2.0;
                        assert!((top - top.round()).abs() < 1e-3, "{height} at {dots}");
                    }
                }
                let [(_, rest), (_, used), (_, held)] = size.handle();
                for (is, meant) in [
                    (fit.track(0.0), size.track().0),
                    (fit.track(1.0), size.track().1),
                    (fit.handle(0.0, 0.0).1, rest),
                    (fit.handle(1.0, 0.0).1, used),
                    (fit.handle(1.0, 1.0).1, held),
                ] {
                    assert!(
                        (is - meant).abs() * dots <= 1.001,
                        "{is} for {meant} at {dots}"
                    );
                }
            }
        }
        let fit = Fit::new(SliderSize::Default, 1.0);
        assert_eq!((fit.track(0.0), fit.track(1.0)), (6.0, 10.0));
        assert_eq!(fit.handle(0.0, 0.0), (14.0, 14.0));
        assert_eq!(fit.handle(1.0, 0.0), (16.0, 16.0));
        assert_eq!(fit.handle(1.0, 1.0), (8.0, HEIGHT));
        assert_eq!(fit.track(0.3), 7.2, "anything between on the way");
    }
}
