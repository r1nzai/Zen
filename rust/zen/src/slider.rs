//! A value on a range, dragged along a track: Zen's Slider and RangeSlider.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Background, CursorStyle, ElementId, Entity, FocusHandle, Hsla, IntoElement,
    RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*, px, relative,
};

use crate::{
    ActiveLocale, ActiveTheme,
    interaction::{control_focus, kept},
    sliding::{Drag, HEIGHT, Rail, Sliding, drag_area},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderSize {
    Sm,
    #[default]
    Default,
}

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

    /// How much of the range a step is; 0 without one.
    fn step_fraction(self) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        (self.step / (self.max - self.min)) as f32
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

type OnValue = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// A handle on a track, dragged or moved with the arrow keys, Page Up and Down, Home and End. It
/// keeps its value itself (from `default_value`) unless given `value`. The track is thin until it's
/// pointed at; the handle follows a drag exactly, and travels to a value it's sent to any other way.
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
        let (scale, size, enabled) = (self.scale, self.size, !self.disabled);
        let default = self.default_value.unwrap_or(scale.min);
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let gesture = Gesture::kept(&self.id, value, window, cx);
        let sliding = Sliding::<1>::kept(&self.id, window, cx);
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let focused = focus_visible && enabled;
        // While it's held it stays with the pointer, whatever value it's given.
        let held = enabled && sliding.read(cx).holds();
        let shown = if held { gesture.read(cx).last } else { value };
        let to = [scale.fraction(shown)];
        let pose = Sliding::pose(&sliding, to, enabled, focused, window, cx);
        let primary = t.primary.color(1.0);
        let muted = t.muted.color(1.0).into();
        let whole = self.track_background;
        let rail = Rail {
            size,
            background: match &self.track {
                Some(_) => whole,
                None => Some(whole.unwrap_or(muted)),
            },
            under: Vec::new(),
            fill: (whole.is_none() && self.track.is_none()).then_some(primary),
            handle: self.thumb_color.unwrap_or(primary),
            bare: false,
            ring: focused.then_some(0),
            top: 0,
        };
        let track = self.track.map(|track| {
            let height = size.track(pose.awake);
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px((HEIGHT - height) / 2.0))
                .h(px(height))
                .rounded_full()
                .child(track)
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
            .children(track)
            .child(rail.draw(sliding.clone(), pose, &t));
        if !enabled {
            return root
                .cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5);
        }
        let on_change = self.on_change;
        let set: OnValue = Rc::new(move |next, window, cx| {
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
            let thumb = size.thumb();
            drag_area(self.id, thumb, window, cx, move |phase, at, window, cx| {
                match phase {
                    // Picked up by the handle, it stays; on the track, it comes to the pointer.
                    Drag::Start(room) => {
                        let off = at - scale.fraction(value);
                        let (last, grab) = if off.abs() * room <= thumb / 2.0 {
                            (value, off)
                        } else {
                            (scale.at(at), 0.0)
                        };
                        gesture.update(cx, |g, _| {
                            *g = Gesture {
                                from: value,
                                last,
                                grab,
                            }
                        });
                        sliding.update(cx, |s, cx| s.hold(Some(0), cx));
                        if last != value {
                            set(last, window, cx);
                        }
                    }
                    Drag::Move => {
                        let Gesture { last, grab, .. } = *gesture.read(cx);
                        let to = scale.at(at - grab);
                        if to != last {
                            gesture.update(cx, |g, _| g.last = to);
                            sliding.update(cx, |s, _| {
                                s.drag(0, scale.fraction(to), scale.step_fraction(), size)
                            });
                            set(to, window, cx);
                        }
                    }
                    Drag::End => {
                        let Gesture { from, last, .. } = *gesture.read(cx);
                        sliding.update(cx, |s, cx| s.hold(None, cx));
                        if from != last {
                            commit(last, window, cx);
                        }
                    }
                    Drag::Over | Drag::Out => {
                        sliding.update(cx, |s, cx| s.point(phase, at, false, cx))
                    }
                }
                true
            })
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

/// A drag: the value when it began and as last moved, and how far from the handle's centre it was
/// taken hold of, as a share of its run. Letting go where it began commits nothing.
#[derive(Clone, Copy)]
struct Gesture<T> {
    from: T,
    last: T,
    grab: f32,
}

impl<T: Copy + 'static> Gesture<T> {
    fn kept(id: &ElementId, value: T, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state((id.clone(), "gesture"), cx, |_, _| Gesture {
            from: value,
            last: value,
            grab: 0.0,
        })
    }
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let (scale, size, enabled) = (self.scale, self.size, !self.disabled);
        let default = self.default_value.unwrap_or([scale.min, scale.max]);
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let gesture = Gesture::kept(&self.id, value, window, cx);
        // Which thumb a drag moves: not known until it moves when both were in one place.
        let held = window.use_keyed_state((self.id.clone(), "held"), cx, |_, _| None::<usize>);
        let sliding = Sliding::<2>::kept(&self.id, window, cx);
        let ids = [0, 1].map(|i| crate::child_id(&self.id, i));
        let focus: [(FocusHandle, bool); 2] = [
            control_focus(&ids[0], window, cx),
            control_focus(&ids[1], window, cx),
        ];
        let ring = [0, 1].into_iter().find(|&i| focus[i].1 && enabled);
        // While it's held it stays with the pointer, whatever value it's given.
        let dragged = enabled && sliding.read(cx).holds();
        let shown = if dragged {
            gesture.read(cx).last
        } else {
            value
        };
        let fractions = shown.map(|v| scale.fraction(v));
        let pose = Sliding::pose(&sliding, fractions, enabled, ring.is_some(), window, cx);
        // The low thumb on top past the middle: with both at the end, it's the one that can move.
        let top = if fractions[0] > 0.5 { 0 } else { 1 };
        let primary = t.primary.color(1.0);
        let rail = Rail {
            size,
            background: Some(t.muted.color(1.0).into()),
            under: Vec::new(),
            fill: Some(primary),
            handle: primary,
            bare: false,
            ring,
            top,
        };
        let labels = self
            .thumb_labels
            .unwrap_or_else(|| [m.minimum(), m.maximum()]);
        let on_change = self.on_change;
        let set: OnRange = Rc::new(move |next, window, cx| {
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
        let handles = [focus[0].0.clone(), focus[1].0.clone()];
        let d = size.thumb();
        // What the keyboard and screen readers reach; the rail draws them.
        let thumbs = [0, 1].map(|i| {
            let focus = focus[i].0.clone();
            let (set, commit) = (set.clone(), commit.clone());
            let text = self.value_text.as_ref().map(|text| text(value[i]));
            let thumb = div()
                .id(ids[i].clone())
                .role(Role::Slider)
                .aria_label(labels[i].clone())
                .aria_min_numeric_value(scale.min)
                .aria_max_numeric_value(scale.max)
                .aria_numeric_value(value[i])
                .when_some(text, |s, text| s.aria_value(text))
                .absolute()
                .left(relative(fractions[i]))
                .top_0()
                .size(px(d))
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
                });
            div()
                .absolute()
                .left_0()
                .right(px(d))
                .top(px((HEIGHT - d) / 2.0))
                .h(px(d))
                .child(thumb)
        });
        let mut root = div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label)
            .relative()
            .h(px(HEIGHT))
            .w_full();
        root.style().refine(&self.style);
        let root = root
            .child(rail.draw(sliding.clone(), pose, &t))
            .children(thumbs);
        if !enabled {
            return root
                .cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5);
        }
        let drag = drag_area(self.id, d, window, cx, move |phase, at, window, cx| {
            match phase {
                Drag::Start(room) => {
                    // Only the thumbs take the pointer, the nearer first.
                    let off = value.map(|v| at - scale.fraction(v));
                    let i = if off[0].abs() < off[1].abs() { 0 } else { 1 };
                    if off[i].abs() * room > d / 2.0 {
                        return false;
                    }
                    let together = value[0] == value[1];
                    let start = Gesture {
                        from: value,
                        last: value,
                        grab: off[i],
                    };
                    gesture.update(cx, |g, _| *g = start);
                    held.update(cx, |h, _| *h = (!together).then_some(i));
                    sliding.update(cx, |s, cx| s.hold(Some(if together { top } else { i }), cx));
                    if !together {
                        window.focus(&handles[i], cx);
                    }
                }
                Drag::Move => {
                    let Gesture { from, last, grab } = *gesture.read(cx);
                    let to = scale.at(at - grab);
                    let known = *held.read(cx);
                    let nearer = if to < from[0] { 0 } else { 1 };
                    if let Some(i) = known.or((to != from[0]).then_some(nearer)) {
                        if known.is_none() {
                            held.update(cx, |h, _| *h = Some(i));
                            sliding.update(cx, |s, cx| s.hold(Some(i), cx));
                            window.focus(&handles[i], cx);
                        }
                        let next = moved(last, i, to);
                        if next != last {
                            gesture.update(cx, |g, _| g.last = next);
                            sliding.update(cx, |s, _| {
                                let at = scale.fraction(next[i]);
                                s.drag(i, at, scale.step_fraction(), size)
                            });
                            set(next, window, cx);
                        }
                    }
                }
                Drag::End => {
                    let Gesture { from, last, .. } = *gesture.read(cx);
                    sliding.update(cx, |s, cx| s.hold(None, cx));
                    if from != last {
                        commit(last, window, cx);
                    }
                }
                Drag::Over | Drag::Out => sliding.update(cx, |s, cx| s.point(phase, at, false, cx)),
            }
            true
        });
        root.child(drag)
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
