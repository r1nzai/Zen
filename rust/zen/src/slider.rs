//! A value on a range, dragged along a track: Zen's Slider and RangeSlider.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Background, BoxShadow, Canvas, CursorStyle, DispatchPhase, Div, ElementId,
    FocusHandle, HitboxBehavior, Hsla, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Point, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, canvas,
    div, hsla, linear_color_stop, linear_gradient_stops, point, prelude::*, px, relative,
};

use crate::{
    ActiveLocale, ActiveTheme, Tokens, css_shadow,
    interaction::{control_focus, kept},
    styles::spread,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderSize {
    Sm,
    #[default]
    Default,
}

impl SliderSize {
    fn track(self) -> f32 {
        match self {
            SliderSize::Sm => 4.0,
            SliderSize::Default => 10.0,
        }
    }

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

pub(crate) const HEIGHT: f32 = 20.0;

/// The values a slider takes, as a native range input's min, max and step do; `step` 0 is any.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Scale {
    /// `value` moved to the nearest step, inside the range.
    fn snap(self, value: f64) -> f64 {
        let (span, value) = ((self.max - self.min).max(0.0), value - self.min);
        if self.step <= 0.0 {
            return self.min + value.clamp(0.0, span);
        }
        // The last step can fall short of max. The nudge keeps 0.3 / 0.1 at 3 steps.
        let steps = (span / self.step + 1e-9).floor();
        let snapped = self.min + (value / self.step).round().clamp(0.0, steps) * self.step;
        // 0.1 × 3 is 0.3, not 0.30000000000000004.
        (snapped * 1e10).round() / 1e10
    }

    pub fn at(self, fraction: f32) -> f64 {
        self.snap(self.min + (self.max - self.min) * fraction as f64)
    }

    pub fn fraction(self, value: f64) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        (((value - self.min) / (self.max - self.min)) as f32).clamp(0.0, 1.0)
    }

    /// Where a key takes `value`: the arrows a step (a hundredth of the range without one), Page
    /// Up and Down a tenth of the range, Home and End its ends.
    pub fn key(self, key: &str, value: f64) -> Option<f64> {
        let span = self.max - self.min;
        let step = if self.step > 0.0 {
            self.step
        } else {
            span / 100.0
        };
        let page = step.max(span / 10.0);
        Some(self.snap(match key {
            "right" | "up" => value + step,
            "left" | "down" => value - step,
            "pageup" => value + page,
            "pagedown" => value - page,
            "home" => self.min,
            "end" => self.max,
            _ => return None,
        }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drag {
    /// With how far the thumb's centre can run, in px.
    Start(f32),
    Move,
    End,
}

/// Follows the pointer along a track it covers: how far along (0 to 1, thumb centre to thumb
/// centre) as the left button goes down, moves and is let go, wherever by then. `on` says on
/// `Start` whether it takes the drag.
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
            let fraction = move |p: Point<gpui::Pixels>| {
                let x = (f32::from(p.x - bounds.left()) - thumb / 2.0) / room;
                let y = (p.y - bounds.top()) / bounds.size.height.max(px(1.0));
                point(x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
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
            let (state, handler) = (dragging.clone(), on.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && *state.read(cx) {
                    handler(Drag::Move, fraction(event.position), window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && *dragging.read(cx)
                {
                    dragging.update(cx, |d, _| *d = false);
                    on(Drag::End, fraction(event.position), window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// A slider's thumb, `fraction` of the way along; put it in a relative box as wide as the slider.
pub(crate) fn thumb(
    t: &Tokens,
    size: SliderSize,
    fraction: f32,
    color: Hsla,
    focus_ring: bool,
    dress: impl FnOnce(Div) -> AnyElement,
) -> Div {
    let d = size.thumb();
    let mut shadows: Vec<BoxShadow> = vec![
        spread(hsla(0.0, 0.0, 0.0, 0.3), 1.0),
        css_shadow(t.glow.color(0.8 * t.glow_k()), 0.0, 0.0, 16.0, 0.0, false),
    ];
    if focus_ring {
        shadows.insert(0, spread(t.ring.color(0.4), 4.0));
    }
    div()
        .absolute()
        .left_0()
        .right(px(d))
        .top(px((HEIGHT - d) / 2.0))
        .h(px(d))
        .child(dress(
            div()
                .absolute()
                .left(relative(fraction))
                .top_0()
                .size(px(d))
                .rounded_full()
                .border(px(size.border()))
                .border_color(hsla(0.0, 0.0, 1.0, 1.0))
                .bg(color)
                .shadow(shadows),
        ))
}

fn track(size: SliderSize, background: Background) -> Div {
    let h = size.track();
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(px((HEIGHT - h) / 2.0))
        .h(px(h))
        .rounded_full()
        .bg(background)
}

type OnValue = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// A thumb on a track, dragged or moved with the arrow keys, Page Up and Down, Home and End. It
/// keeps its value itself (from `default_value`) unless given `value`.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: Option<f64>,
    default_value: Option<f64>,
    scale: Scale,
    size: SliderSize,
    disabled: bool,
    label: Option<SharedString>,
    value_text: Option<Rc<dyn Fn(f64) -> String>>,
    track_background: Option<Background>,
    track: Option<AnyElement>,
    thumb_color: Option<Hsla>,
    on_change: Option<OnValue>,
    on_commit: Option<OnValue>,
    style: StyleRefinement,
}

impl Slider {
    /// From 0 to 100 by 1, until told otherwise.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            scale: Scale {
                min: 0.0,
                max: 100.0,
                step: 1.0,
            },
            size: SliderSize::Default,
            disabled: false,
            label: None,
            value_text: None,
            track_background: None,
            track: None,
            thumb_color: None,
            on_change: None,
            on_commit: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        (self.scale.min, self.scale.max) = (min, max);
        self
    }

    /// The step between values; 0 for any value.
    pub fn step(mut self, step: f64) -> Self {
        self.scale.step = step;
        self
    }

    pub fn size(mut self, size: SliderSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its accessible name.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The value as screen readers say it, e.g. "40%".
    pub fn value_text(mut self, text: impl Fn(f64) -> String + 'static) -> Self {
        self.value_text = Some(Rc::new(text));
        self
    }

    /// Paints the whole track, e.g. a hue gradient, instead of filling it up to the thumb.
    pub fn track_background(mut self, background: impl Into<Background>) -> Self {
        self.track_background = Some(background.into());
        self
    }

    /// Fills the track with an element of your own, rounded as it is, for what one background can't
    /// paint.
    pub fn track(mut self, track: impl IntoElement) -> Self {
        self.track = Some(track.into_any_element());
        self
    }

    pub fn thumb_color(mut self, color: Hsla) -> Self {
        self.thumb_color = Some(color);
        self
    }

    /// Called as the thumb moves.
    pub fn on_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called once a change is done: the thumb let go, or a key pressed.
    pub fn on_commit(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_commit = Some(Rc::new(handler));
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let scale = self.scale;
        let default = self.default_value.unwrap_or(scale.min);
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let gesture = window.use_keyed_state((self.id.clone(), "gesture"), cx, |_, _| Gesture {
            from: value,
            last: value,
        });
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let fraction = scale.fraction(value);
        let (primary, muted) = (t.primary.color(1.0), t.muted.color(1.0));
        let custom = self.track.is_some();
        let background = self.track_background.unwrap_or_else(|| {
            if custom {
                return Hsla::default().into();
            }
            linear_gradient_stops(
                90.0,
                &[
                    linear_color_stop(primary, fraction),
                    linear_color_stop(muted, fraction),
                ],
            )
        });
        let mut root = div()
            .id(self.id.clone())
            .role(Role::Slider)
            .aria_min_numeric_value(scale.min)
            .aria_max_numeric_value(scale.max)
            .aria_numeric_value(value)
            .when_some(self.label, |s, label| s.aria_label(label))
            .when_some(self.value_text, |s, text| s.aria_value(text(value)))
            .relative()
            .h(px(HEIGHT))
            .w_full();
        root.style().refine(&self.style);
        let root = root
            .child(track(self.size, background).children(self.track))
            .child(thumb(
                &t,
                self.size,
                fraction,
                self.thumb_color.unwrap_or(primary),
                focus_visible && !self.disabled,
                |thumb| thumb.into_any_element(),
            ));
        if self.disabled {
            return root
                .cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5);
        }
        let on_change = self.on_change;
        let set: OnValue = Rc::new(move |next, window, cx| {
            if next == value {
                return;
            }
            store.update(cx, |v, _| *v = next);
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
            window.refresh();
        });
        let on_commit = self.on_commit;
        let commit: OnValue = Rc::new(move |value, window, cx| {
            if let Some(handler) = &on_commit {
                handler(value, window, cx);
            }
        });
        let drag = {
            let (set, commit) = (set.clone(), commit.clone());
            let thumb_size = self.size.thumb();
            drag_area(
                self.id,
                self.size.thumb(),
                window,
                cx,
                move |phase, at, window, cx| {
                    let to = scale.at(at);
                    match phase {
                        // Picked up by the thumb, it stays; on the track, it comes to the pointer.
                        Drag::Start(room) => {
                            let on_thumb = (at - fraction).abs() * room <= thumb_size / 2.0;
                            let last = if on_thumb { value } else { to };
                            gesture.update(cx, |g, _| *g = Gesture { from: value, last });
                            set(last, window, cx);
                        }
                        Drag::Move => {
                            gesture.update(cx, |g, _| g.last = to);
                            set(to, window, cx);
                        }
                        Drag::End => {
                            let Gesture { from, last } = *gesture.read(cx);
                            if from != last {
                                commit(last, window, cx);
                            }
                        }
                    }
                    true
                },
            )
        };
        root.track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let Some(next) = scale.key(&event.keystroke.key, value) else {
                    return;
                };
                cx.stop_propagation();
                if next != value {
                    set(next, window, cx);
                    commit(next, window, cx);
                }
            })
            .child(drag)
    }
}

type OnRange = Rc<dyn Fn([f64; 2], &mut Window, &mut App)>;

/// Two thumbs on one track, for a lowest and a highest value; neither passes the other.
#[derive(IntoElement)]
pub struct RangeSlider {
    id: ElementId,
    label: SharedString,
    value: Option<[f64; 2]>,
    default_value: Option<[f64; 2]>,
    scale: Scale,
    size: SliderSize,
    disabled: bool,
    thumb_labels: Option<[SharedString; 2]>,
    value_text: Option<Rc<dyn Fn(f64) -> String>>,
    on_change: Option<OnRange>,
    on_commit: Option<OnRange>,
    style: StyleRefinement,
}

impl RangeSlider {
    /// `label` names the pair for screen readers, e.g. "Price".
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
            default_value: None,
            scale: Scale {
                min: 0.0,
                max: 100.0,
                step: 1.0,
            },
            size: SliderSize::Default,
            disabled: false,
            thumb_labels: None,
            value_text: None,
            on_change: None,
            on_commit: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn value(mut self, low: f64, high: f64) -> Self {
        self.value = Some([low, high]);
        self
    }

    pub fn default_value(mut self, low: f64, high: f64) -> Self {
        self.default_value = Some([low, high]);
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        (self.scale.min, self.scale.max) = (min, max);
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.scale.step = step;
        self
    }

    pub fn size(mut self, size: SliderSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The thumbs' accessible names: Minimum and Maximum by default.
    pub fn thumb_labels(
        mut self,
        low: impl Into<SharedString>,
        high: impl Into<SharedString>,
    ) -> Self {
        self.thumb_labels = Some([low.into(), high.into()]);
        self
    }

    pub fn value_text(mut self, text: impl Fn(f64) -> String + 'static) -> Self {
        self.value_text = Some(Rc::new(text));
        self
    }

    /// Called as a thumb moves.
    pub fn on_change(
        mut self,
        handler: impl Fn([f64; 2], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called once a change is done: a thumb let go, or a key pressed.
    pub fn on_commit(
        mut self,
        handler: impl Fn([f64; 2], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_commit = Some(Rc::new(handler));
        self
    }
}

impl Styled for RangeSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `value` with thumb `i` at `to`, stopped at the other thumb.
fn moved([low, high]: [f64; 2], i: usize, to: f64) -> [f64; 2] {
    if i == 0 {
        [to.min(high), high]
    } else {
        [low, to.max(low)]
    }
}

/// A drag: the value when it began and as last moved. Letting go where it began commits nothing.
#[derive(Clone, Copy)]
struct Gesture<T> {
    from: T,
    last: T,
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let scale = self.scale;
        let default = self.default_value.unwrap_or([scale.min, scale.max]);
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let gesture = window.use_keyed_state((self.id.clone(), "gesture"), cx, |_, _| Gesture {
            from: value,
            last: value,
        });
        // Which thumb a drag moves: not known until it moves when both were in one place.
        let held = window.use_keyed_state((self.id.clone(), "held"), cx, |_, _| None::<usize>);
        let fractions = value.map(|v| scale.fraction(v));
        let (primary, muted) = (t.primary.color(1.0), t.muted.color(1.0));
        let background = linear_gradient_stops(
            90.0,
            &[
                linear_color_stop(muted, fractions[0]),
                linear_color_stop(primary, fractions[0]),
                linear_color_stop(primary, fractions[1]),
                linear_color_stop(muted, fractions[1]),
            ],
        );
        let labels = self
            .thumb_labels
            .unwrap_or_else(|| [m.minimum(), m.maximum()]);
        let on_change = self.on_change;
        let set: OnRange = Rc::new(move |next, window, cx| {
            if next == value {
                return;
            }
            store.update(cx, |v, _| *v = next);
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
            window.refresh();
        });
        let on_commit = self.on_commit;
        let commit: OnRange = Rc::new(move |value, window, cx| {
            if let Some(handler) = &on_commit {
                handler(value, window, cx);
            }
        });
        let ids = [0, 1].map(|i| crate::child_id(&self.id, i));
        let focus: [(FocusHandle, bool); 2] = [
            control_focus(&ids[0], window, cx),
            control_focus(&ids[1], window, cx),
        ];
        let handles = [focus[0].0.clone(), focus[1].0.clone()];
        let enabled = !self.disabled;
        let thumbs = [0, 1].map(|i| {
            let (focus, focus_visible) = focus[i].clone();
            let (set, commit) = (set.clone(), commit.clone());
            let (id, label) = (ids[i].clone(), labels[i].clone());
            let text = self.value_text.as_ref().map(|text| text(value[i]));
            thumb(
                &t,
                self.size,
                fractions[i],
                primary,
                focus_visible && enabled,
                move |thumb| {
                    thumb
                        .id(id)
                        .role(Role::Slider)
                        .aria_label(label)
                        .aria_min_numeric_value(scale.min)
                        .aria_max_numeric_value(scale.max)
                        .aria_numeric_value(value[i])
                        .when_some(text, |s, text| s.aria_value(text))
                        .when(enabled, |thumb| {
                            thumb
                                .track_focus(&focus)
                                .cursor(CursorStyle::PointingHand)
                                .on_key_down(move |event, window, cx| {
                                    if event.keystroke.modifiers.modified() {
                                        return;
                                    }
                                    let Some(to) = scale.key(&event.keystroke.key, value[i]) else {
                                        return;
                                    };
                                    cx.stop_propagation();
                                    let next = moved(value, i, to);
                                    if next != value {
                                        set(next, window, cx);
                                        commit(next, window, cx);
                                    }
                                })
                        })
                        .into_any_element()
                },
            )
        });
        // The low thumb on top past the middle: with both at the end, it's the one that can move.
        let [low, high] = thumbs;
        let thumbs = if fractions[0] > 0.5 {
            [high, low]
        } else {
            [low, high]
        };
        let mut root = div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label)
            .relative()
            .h(px(HEIGHT))
            .w_full();
        root.style().refine(&self.style);
        let root = root.child(track(self.size, background));
        if !enabled {
            return root
                .children(thumbs)
                .cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5);
        }
        let d = self.size.thumb();
        let drag = drag_area(self.id, d, window, cx, move |phase, at, window, cx| {
            match phase {
                Drag::Start(room) => {
                    // Only the thumbs take the pointer, the nearer first.
                    let off = fractions.map(|f| (f - at).abs());
                    let i = if off[0] < off[1] { 0 } else { 1 };
                    if off[i] * room > d / 2.0 {
                        return false;
                    }
                    let together = value[0] == value[1];
                    let start = Gesture {
                        from: value,
                        last: value,
                    };
                    gesture.update(cx, |g, _| *g = start);
                    held.update(cx, |h, _| *h = (!together).then_some(i));
                    if !together {
                        window.focus(&handles[i], cx);
                    }
                }
                Drag::Move => {
                    let to = scale.at(at);
                    let known = *held.read(cx);
                    let nearer = if to < value[0] { 0 } else { 1 };
                    if let Some(i) = known.or((to != value[0]).then_some(nearer)) {
                        if known.is_none() {
                            held.update(cx, |h, _| *h = Some(i));
                            window.focus(&handles[i], cx);
                        }
                        let next = moved(value, i, to);
                        gesture.update(cx, |g, _| g.last = next);
                        set(next, window, cx);
                    }
                }
                Drag::End => {
                    let Gesture { from, last } = *gesture.read(cx);
                    if from != last {
                        commit(last, window, cx);
                    }
                }
            }
            true
        });
        root.children(thumbs).child(drag)
    }
}

#[cfg(test)]
mod tests {
    use super::{Scale, moved};

    #[test]
    fn values_snap_and_keys_move_as_a_native_range_input() {
        let scale = Scale {
            min: 0.0,
            max: 1.0,
            step: 0.1,
        };
        assert_eq!(scale.at(0.31), 0.3);
        assert_eq!(scale.key("right", 0.2), Some(0.3));
        assert_eq!(scale.key("end", 0.2), Some(1.0));
        assert_eq!(scale.key("a", 0.2), None);
        let short = Scale {
            min: 0.0,
            max: 10.0,
            step: 4.0,
        };
        assert_eq!(short.at(1.0), 8.0);
        let any = Scale {
            min: 0.0,
            max: 200.0,
            step: 0.0,
        };
        assert_eq!(any.key("pageup", 10.0), Some(30.0));
        assert_eq!(any.key("left", 10.0), Some(8.0));
    }

    #[test]
    fn a_thumb_stops_at_the_other() {
        assert_eq!(moved([20.0, 60.0], 0, 80.0), [60.0, 60.0]);
        assert_eq!(moved([20.0, 60.0], 1, 10.0), [20.0, 20.0]);
    }
}
