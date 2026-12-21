//! Where a track has played to, and seeking in it: Zen's SeekBar.

use std::{rc::Rc, time::Instant};

use gpui::{
    App, CursorStyle, ElementId, IntoElement, RenderOnce, Role, StyleRefinement, Styled, Window,
    canvas, div, prelude::*, px, relative,
};

use crate::{
    ActiveLocale, ActiveTheme, ZenTextExt, animated_value, ease,
    interaction::control_focus,
    slider::{Drag, HEIGHT, Scale, SliderSize, drag_area, thumb},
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
/// the times it's given. Seeking calls `on_seek` once, when let go.
#[derive(IntoElement)]
pub struct SeekBar {
    id: ElementId,
    current_time: f64,
    duration: f64,
    buffered: f64,
    playing: bool,
    playback_rate: f64,
    times: SeekTimes,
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
    fn now(self) -> f64 {
        (self.from + self.since.elapsed().as_secs_f64() * self.rate).min(self.duration)
    }
}

impl RenderOnce for SeekBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let (current, duration, rate) = (self.current_time, self.duration, self.playback_rate);
        let state =
            window.use_keyed_state((self.id.clone(), "seeking"), cx, |_, _| Seeking::default());
        let (time, shown, gliding) = state.update(cx, |s, _| {
            let settling = s.dropped.filter(|d| d.1 == current).map(|d| d.0);
            let time = s.dragging.or(settling).unwrap_or(current);
            let time = time.min(duration).max(0.0);
            let gliding = self.playing
                && s.dragging.is_none()
                && settling.is_none()
                && duration > 0.0
                && time < duration;
            if !gliding {
                s.glide = None;
                return (time, time, false);
            }
            // A reported time close to where it has glided to doesn't disturb it.
            let on = s.glide.filter(|g| {
                g.rate == rate && g.duration == duration && (g.now() - time).abs() < 0.15
            });
            let glide = on.unwrap_or(Glide {
                from: time,
                since: Instant::now(),
                rate,
                duration,
            });
            s.glide = Some(glide);
            (time, glide.now(), true)
        });
        if gliding {
            window.request_animation_frame();
        }
        let off = self.disabled || duration <= 0.0;
        let scale = Scale {
            min: 0.0,
            max: if duration > 0.0 { duration } else { 1.0 },
            step: 0.0,
        };
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let at = scale.fraction(shown);
        let loaded = if duration > 0.0 {
            (self.buffered.min(duration) / duration) as f32
        } else {
            0.0
        };
        let buffered_id = (self.id.clone(), "buffered");
        let standard = ease::standard();
        let loaded = animated_value(buffered_id, loaded, loaded, 300, standard, window, cx);
        let (now, total) = (format_duration(time), format_duration(duration));
        let below = self.times == SeekTimes::Below;
        let primary = t.primary.color(1.0);
        let inset = px(SliderSize::Default.thumb() / 2.0);

        // Laid out, the thumb would step from pixel to pixel as it glides; moved as a layer over
        // the distance it runs (known from the last frame), it doesn't.
        let room = window.use_keyed_state((self.id.clone(), "room"), cx, |_, _| None::<f32>);
        let run = *room.read(cx);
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
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(5.0))
                    .h(px(10.0))
                    .overflow_hidden()
                    .rounded_full()
                    .bg(t.muted.color(1.0))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .h_full()
                            .w(relative(loaded))
                            .rounded_l_full()
                            .bg(t.tint.color(0.22)),
                    )
                    // To the thumb's centre, which runs from 10px in to 10px short of the end.
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .h_full()
                            .w(inset)
                            .rounded_l_full()
                            .bg(primary),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(inset)
                            .right(inset)
                            .top_0()
                            .h_full()
                            .child(div().h_full().w(relative(at)).bg(primary)),
                    ),
            )
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let width = f32::from(bounds.size.width);
                        room.update(cx, |r, _| *r = Some(width - 2.0 * f32::from(inset)));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(thumb(
                &t,
                SliderSize::Default,
                if run.is_some() { 0.0 } else { at },
                primary,
                focus_visible && !off,
                |thumb| {
                    match run {
                        Some(run) => thumb.layer_translate(px(at * run), px(0.0)),
                        None => thumb,
                    }
                    .into_any_element()
                },
            ));
        let bar = if off {
            bar.cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5)
        } else {
            let (seek, drag_state) = (self.on_seek.clone(), state.clone());
            let d = SliderSize::Default.thumb();
            let drag = drag_area(self.id, d, window, cx, move |phase, at, window, cx| {
                let to = scale.at(at);
                if phase == Drag::End {
                    drag_state.update(cx, |s, _| {
                        s.dragging = None;
                        s.dropped = Some((to, current));
                    });
                    seek(to, window, cx);
                } else {
                    drag_state.update(cx, |s, _| s.dragging = Some(to));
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
        // As wide as the whole length reads (CSS's `ch`), so the bar doesn't move as the time grows.
        let font = window
            .text_system()
            .resolve_font(&window.text_style().font());
        let ch = window.text_system().ch_advance(font, px(12.0));
        let width = ch.unwrap_or(px(8.0)) * total.chars().count() as f32;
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
