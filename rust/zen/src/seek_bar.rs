//! Where a track has played to, and seeking in it: Zen's SeekBar.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, CursorStyle, ElementId, IntoElement, Pixels, RenderOnce, Role, StyleRefinement, Styled,
    Task, Window, deferred, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, ZenTextExt, animated_value, ease,
    interaction::control_focus,
    popup::popup_look,
    slider::{Scale, SliderSize},
    sliding::{Drag, HEIGHT, Rail, Sliding, drag_area},
    themed::keep_theme,
};

type OnSeek = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// Seconds an arrow key moves.
const KEY_STEP: f64 = 5.0;

/// Where the times go: on each side of the bar, or under its ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeekTimes {
    #[default]
    Beside,
    Below,
}

/// A slider over a track's length, in seconds. While `playing` it glides on by itself between
/// the times it's given. A thin line until it's pointed at, when its handle shows and a bubble says
/// the time under the pointer. Seeking calls `on_seek` once, when let go.
#[derive(IntoElement)]
pub struct SeekBar {
    id: ElementId,
    current_time: f64,
    duration: f64,
    buffered: f64,
    playing: bool,
    playback_rate: f64,
    times: SeekTimes,
    bubble: bool,
    disabled: bool,
    on_seek: OnSeek,
    style: StyleRefinement,
}

impl SeekBar {
    pub fn new(
        id: impl Into<ElementId>,
        current_time: f64,
        duration: f64,
        on_seek: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            current_time,
            duration,
            buffered: 0.0,
            playing: false,
            playback_rate: 1.0,
            times: SeekTimes::Beside,
            bubble: true,
            disabled: false,
            on_seek: Rc::new(on_seek),
            style: StyleRefinement::default(),
        }
    }

    /// How far it's loaded, shown behind the fill.
    pub fn buffered(mut self, seconds: f64) -> Self {
        self.buffered = seconds;
        self
    }

    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    pub fn playback_rate(mut self, rate: f64) -> Self {
        self.playback_rate = rate;
        self
    }

    pub fn times(mut self, times: SeekTimes) -> Self {
        self.times = times;
        self
    }

    /// Whether the time under the pointer shows over the bar, or where a drag would land (it does
    /// by default).
    pub fn bubble(mut self, bubble: bool) -> Self {
        self.bubble = bubble;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for SeekBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Seconds as a clock reads them: 3:07, or 1:02:07 from an hour up.
pub fn format_duration(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    let (h, m, s) = (total / 3600, total % 3600 / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[derive(Default)]
struct Seeking {
    dragging: Option<f64>,
    /// Where it was let go, held until the owner's time moves from what it was then.
    dropped: Option<(f64, f64)>,
    glide: Option<Glide>,
    /// The time last reported.
    time: f64,
    /// Another length is another track, not somewhere else in this one.
    duration: f64,
    /// Until it has glided on far enough to be drawn again.
    next: Option<Task<()>>,
}

/// Draws it again once it has moved on a quarter of a pixel, at `speed` px a second: a frame for
/// every refresh of the screen, through a whole film, would show nothing more.
fn next_step(speed: f64, window: &mut Window, cx: &mut App) -> Option<Task<()>> {
    let wait = 0.25 / speed;
    if wait < 1.0 / 60.0 {
        window.request_animation_frame();
        return None;
    }
    let view = window.current_view();
    Some(cx.spawn(async move |cx| {
        let wait = Duration::from_secs_f64(wait.min(1.0));
        cx.background_executor().timer(wait).await;
        cx.update(|cx| cx.notify(view));
    }))
}

/// Playing on from `from` at `rate` since `since`.
#[derive(Clone, Copy)]
struct Glide {
    from: f64,
    since: Instant,
    rate: f64,
    duration: f64,
}

impl Glide {
    fn at(self, now: Instant) -> f64 {
        let on = now.saturating_duration_since(self.since).as_secs_f64();
        (self.from + on * self.rate).min(self.duration)
    }
}

/// `seconds` on a small card over a bar `wide`, centred on `x` but never past the bar's ends.
fn time_bubble(
    seconds: f64,
    x: f32,
    wide: f32,
    width: Pixels,
    shown: f32,
    cx: &App,
) -> impl IntoElement + use<> {
    let half = f32::from(width) / 2.0;
    let left = x.min(wide - half).max(half) - half;
    let card = popup_look(div(), cx.theme())
        .absolute()
        .left(px(left))
        .bottom(px(HEIGHT + 4.0))
        .w(width)
        .py(px(3.0))
        .flex()
        .justify_center()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .tabular_nums()
        .child(format_duration(seconds))
        .layer_opacity(shown)
        .layer_translate(px(0.0), px(4.0 * (1.0 - shown)));
    deferred(keep_theme(card.into_any_element(), cx))
}

impl RenderOnce for SeekBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let now = cx.background_executor().now();
        let (current, duration, rate) = (self.current_time, self.duration, self.playback_rate);
        let state =
            window.use_keyed_state((self.id.clone(), "seeking"), cx, |_, _| Seeking::default());
        let off = self.disabled || duration <= 0.0;
        // `runs_on`: it's where its glide has brought it, not sent there.
        let (time, shown, gliding, runs_on) = state.update(cx, |s, _| {
            if off {
                s.dragging = None;
            }
            let settling = s.dropped.filter(|d| d.1 == current).map(|d| d.0);
            let time = s.dragging.or(settling).unwrap_or(current);
            let time = time.min(duration).max(0.0);
            let another = std::mem::replace(&mut s.duration, duration) != duration;
            let reported = std::mem::replace(&mut s.time, time) != time;
            let gliding = self.playing
                && s.dragging.is_none()
                && settling.is_none()
                && duration > 0.0
                && time < duration;
            if !gliding {
                s.glide = None;
                return (time, time, false, another);
            }
            // A reported time close to where it has glided to doesn't disturb it.
            let on = s.glide.filter(|g| {
                let close = (g.at(now) - time).abs() < 0.15;
                g.rate == rate && g.duration == duration && (close || !reported)
            });
            let glide = on.unwrap_or(Glide {
                from: time,
                since: now,
                rate,
                duration,
            });
            s.glide = Some(glide);
            (time, glide.at(now), true, another || on.is_some())
        });
        let scale = Scale {
            min: 0.0,
            max: if duration > 0.0 { duration } else { 1.0 },
            step: 0.0,
        };
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let focused = focus_visible && !off;
        let at = scale.fraction(shown);
        let sliding = Sliding::<1>::kept(&self.id, window, cx);
        if runs_on {
            sliding.update(cx, |s, _| s.place(0, at));
        }
        let pose = Sliding::pose(&sliding, [at], !off, focused, window, cx);
        let (over, pointer, held, wide) = {
            let s = sliding.read(cx);
            (s.over, s.pointer, s.holds(), s.width)
        };
        // Not yet drawn, it's drawn again at once.
        let run = if wide > 0.0 {
            wide as f64
        } else {
            f64::INFINITY
        };
        let next = gliding.then(|| next_step(run / duration * rate, window, cx));
        state.update(cx, |s, _| s.next = next.flatten());
        let loaded = if duration > 0.0 {
            (self.buffered.min(duration) / duration) as f32
        } else {
            0.0
        };
        let mut eased = |part: &'static str, to: f32, initial: f32, ms: u32| {
            let id = (self.id.clone(), part);
            animated_value(id, initial, to, ms, ease::standard(), window, cx)
        };
        let loaded = eased("buffered", loaded, loaded, 300);
        let share = |on: bool| if on { 1.0 } else { 0.0 };
        let ahead = eased("ahead", share(over && !held), 0.0, 150);
        let bubble = eased("bubble", share(self.bubble && (over || held)), 0.0, 150);

        let (now, total) = (format_duration(time), format_duration(duration));
        let below = self.times == SeekTimes::Below;
        // CSS's `ch`, at the size of the times.
        let font = window
            .text_system()
            .resolve_font(&window.text_style().font());
        let ch = window.text_system().ch_advance(font, px(12.0));
        // As wide as the whole length reads, so nothing moves as the time grows.
        let width = ch.unwrap_or(px(8.0)) * total.chars().count() as f32;

        let run = |at: f32| {
            let ends = SliderSize::Default.thumb() / 2.0;
            ends + at * (wide - 2.0 * ends)
        };
        let primary = t.primary.color(1.0);
        let tint = |alpha: f32| t.tint.color(alpha);
        let pointed = if wide > 0.0 { run(pointer) / wide } else { 0.0 };
        let rail = Rail {
            size: SliderSize::Default,
            background: Some(t.muted.color(1.0).into()),
            under: vec![(loaded, tint(0.22)), (pointed, tint(0.18 * ahead))],
            fill: Some(primary),
            handle: primary,
            bare: true,
            ring: focused.then_some(0),
            top: 0,
        };
        let bar = div()
            .id(self.id.clone())
            .role(Role::Slider)
            .aria_label(m.seek())
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(scale.max)
            .aria_numeric_value(time)
            .aria_value(m.time_of(&now, &total))
            .relative()
            .h(px(HEIGHT))
            .min_w_0()
            .map(|b| if below { b.w_full() } else { b.flex_1() })
            .child(rail.draw(sliding.clone(), pose, &t))
            .when(bubble > 0.0, |bar| {
                let (at, says) = if held {
                    (at, time)
                } else {
                    (pointer, scale.at(pointer))
                };
                let card = time_bubble(says, run(at), wide, width + px(16.0), bubble, cx);
                bar.child(card)
            });
        let bar = if off {
            bar.cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5)
        } else {
            let (seek, drag_state) = (self.on_seek.clone(), state.clone());
            let d = SliderSize::Default.thumb();
            let drag = drag_area(self.id, d, window, cx, move |phase, at, window, cx| {
                let to = scale.at(at);
                match phase {
                    Drag::Over | Drag::Out => {
                        sliding.update(cx, |s, cx| s.point(phase, at, true, cx));
                        return true;
                    }
                    Drag::Start(_) => {
                        drag_state.update(cx, |s, _| s.dragging = Some(to));
                        sliding.update(cx, |s, cx| s.hold(Some(0), cx));
                    }
                    Drag::Move => {
                        drag_state.update(cx, |s, _| s.dragging = Some(to));
                        sliding.update(cx, |s, _| s.place(0, scale.fraction(to)));
                    }
                    Drag::End => {
                        drag_state.update(cx, |s, _| {
                            s.dragging = None;
                            s.dropped = Some((to, current));
                        });
                        sliding.update(cx, |s, cx| s.hold(None, cx));
                        seek(to, window, cx);
                    }
                }
                window.refresh();
                true
            });
            let seek = self.on_seek;
            bar.track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let to = match event.keystroke.key.as_str() {
                        "up" | "right" => (shown + KEY_STEP).min(duration),
                        "down" | "left" => (shown - KEY_STEP).max(0.0),
                        key => match scale.key(key, shown) {
                            Some(to) => to,
                            None => return,
                        },
                    };
                    cx.stop_propagation();
                    state.update(cx, |s, _| s.dropped = Some((to, current)));
                    seek(to, window, cx);
                    window.refresh();
                })
                .child(drag)
        };
        let muted = t.muted_foreground.color(1.0);
        let text = |text: String, end: bool| {
            div()
                .flex()
                .flex_none()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .tabular_nums()
                .text_color(muted)
                .when(!below, |d| d.w(width))
                .when(end && !below, |d| d.justify_end())
                .child(text)
        };
        let (now, total) = (text(now, true), text(total, false));
        let mut root = div().flex();
        root = if below {
            root.flex_col().gap_1()
        } else {
            root.items_center().gap_3()
        };
        root.style().refine(&self.style);
        if below {
            root.child(bar)
                .child(div().flex().justify_between().child(now).child(total))
        } else {
            root.child(now).child(bar).child(total)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_duration;

    #[test]
    fn durations_read_as_a_clock() {
        assert_eq!(format_duration(187.9), "3:07");
        assert_eq!(format_duration(3727.0), "1:02:07");
        assert_eq!(format_duration(-1.0), "0:00");
    }
}
