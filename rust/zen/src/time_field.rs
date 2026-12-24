use std::{fmt, rc::Rc, str::FromStr};

use gpui::{
    App, CursorStyle, ElementId, FocusHandle, IntoElement, KeyDownEvent, MouseButton, RenderOnce,
    Role, SharedString, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, FieldControl, FieldSize, ZenTextExt,
    interaction::kept,
    intl::{ClockPattern, ClockSegment, NumberOptions, clock, format_number, to_ascii_digits},
    styles::{FieldLook, field_box},
};

/// A time of day, with no date and no time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
}

impl TimeOfDay {
    /// None when it isn't a time of day (25:99).
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        (hour <= 23 && minute <= 59).then_some(Self { hour, minute })
    }

    pub fn hour(self) -> u8 {
        self.hour
    }

    pub fn minute(self) -> u8 {
        self.minute
    }
}

/// "HH:MM", 24-hour.
impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// Reads "HH:MM", 24-hour, or "9:30".
impl FromStr for TimeOfDay {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let (hour, minute) = text.split_once(':').ok_or(())?;
        let number = |s: &str| {
            s.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| s.parse().ok())
                .flatten()
        };
        if !(1..=2).contains(&hour.len()) || minute.len() != 2 {
            return Err(());
        }
        number(hour)
            .zip(number(minute))
            .and_then(|(h, m)| Self::new(h, m))
            .ok_or(())
    }
}

type OnTime = Rc<dyn Fn(Option<TimeOfDay>, &mut Window, &mut App)>;

/// A time of day, typed or stepped a part at a time: hour, minute and, where the locale uses a
/// 12-hour clock, AM/PM, in the locale's order and digits. Type digits (it moves on when a part
/// is full), ↑↓ to step (minutes by `step`), ←→ between parts, Backspace to clear one. The value
/// is a time once every part is set, and None until then.
#[derive(IntoElement)]
pub struct TimeField {
    id: ElementId,
    value: Option<Option<TimeOfDay>>,
    default_value: Option<TimeOfDay>,
    on_change: Option<OnTime>,
    step: u8,
    locale: Option<SharedString>,
    label: Option<SharedString>,
    size: FieldSize,
    invalid: bool,
    disabled: bool,
    style: StyleRefinement,
}

impl TimeField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            on_change: None,
            step: 1,
            locale: None,
            label: None,
            size: FieldSize::Default,
            invalid: false,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// The time, or None, when you keep it.
    pub fn value(mut self, value: Option<TimeOfDay>) -> Self {
        self.value = Some(value);
        self
    }

    /// The first time, when the field keeps its own.
    pub fn default_value(mut self, value: TimeOfDay) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn on_change(
        mut self,
        f: impl Fn(Option<TimeOfDay>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Minutes ↑↓ move by, e.g. 5 or 15. Default 1.
    pub fn step(mut self, step: u8) -> Self {
        self.step = step.max(1);
        self
    }

    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Its name for assistive technology; a Field's label otherwise.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Height, matching Button's.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl gpui::Styled for TimeField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The parts as shown: the hour in the locale's cycle (1–12 or 0–23), and AM (0) or PM (1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Parts {
    hour: Option<u8>,
    minute: Option<u8>,
    period: Option<u8>,
}

impl Parts {
    fn get(self, segment: ClockSegment) -> Option<u8> {
        match segment {
            ClockSegment::Hour => self.hour,
            ClockSegment::Minute => self.minute,
            ClockSegment::DayPeriod => self.period,
        }
    }

    fn with(mut self, segment: ClockSegment, n: Option<u8>) -> Self {
        match segment {
            ClockSegment::Hour => self.hour = n,
            ClockSegment::Minute => self.minute = n,
            ClockSegment::DayPeriod => self.period = n,
        }
        self
    }
}

struct Clock {
    locale: SharedString,
    pattern: ClockPattern,
}

impl Clock {
    fn new(locale: SharedString) -> Self {
        Self {
            pattern: clock(&locale),
            locale,
        }
    }

    fn range(&self, segment: ClockSegment) -> (u8, u8) {
        match segment {
            ClockSegment::Hour if self.pattern.h12 => (1, 12),
            ClockSegment::Hour => (0, 23),
            ClockSegment::Minute => (0, 59),
            ClockSegment::DayPeriod => (0, 1),
        }
    }

    fn show(&self, segment: ClockSegment, n: u8) -> String {
        if segment == ClockSegment::DayPeriod {
            let (am, pm) = &self.pattern.periods;
            return if n == 0 { am } else { pm }.clone();
        }
        let one = segment == ClockSegment::Hour && self.pattern.h12;
        let options = NumberOptions {
            minimum_integer_digits: if one { 1 } else { 2 },
            ..NumberOptions::default()
        };
        format_number(n.into(), &self.locale, &options)
    }

    fn split(&self, time: Option<TimeOfDay>) -> Parts {
        let h12 = self.pattern.h12;
        let Some(TimeOfDay { hour, minute }) = time else {
            return Parts {
                period: (!h12).then_some(0),
                ..Parts::default()
            };
        };
        Parts {
            hour: Some(match hour % 12 {
                _ if !h12 => hour,
                0 => 12,
                h => h,
            }),
            minute: Some(minute),
            period: Some((h12 && hour >= 12) as u8),
        }
    }

    fn join(&self, parts: Parts) -> Option<TimeOfDay> {
        let (hour, minute, period) = (parts.hour?, parts.minute?, parts.period?);
        let hour = if self.pattern.h12 {
            hour % 12 + period * 12
        } else {
            hour
        };
        TimeOfDay::new(hour, minute)
    }

    fn step(&self, parts: Parts, segment: ClockSegment, up: bool, minutes: u8) -> Parts {
        if segment == ClockSegment::DayPeriod {
            return parts.with(segment, Some((parts.period != Some(1)) as u8));
        }
        let (lo, hi) = self.range(segment);
        let (lo, hi) = (lo as i32, hi as i32);
        let unit = if segment == ClockSegment::Minute {
            minutes as i32
        } else {
            1
        };
        let next = match parts.get(segment) {
            None if up => 0,
            None => (hi - lo) / unit * unit,
            // On to the next whole step either way (7 goes down to 5 and up to 10), wrapping
            // round the clock.
            Some(n) if up => ((n as i32 - lo) / unit + 1) * unit,
            Some(n) => ((n as i32 - lo + unit - 1) / unit - 1) * unit,
        };
        parts.with(segment, Some((lo + next.rem_euclid(hi - lo + 1)) as u8))
    }

    /// The part's number from the digits typed into it, and whether it's full (so focus moves on).
    fn typed(&self, segment: ClockSegment, digits: &str) -> (u8, bool) {
        let (lo, hi) = self.range(segment);
        let n: u8 = digits.parse().unwrap_or(0);
        if digits.len() == 2 {
            return if (lo..=hi).contains(&n) {
                (n, true)
            } else {
                self.typed(segment, &digits[1..])
            };
        }
        // Done after one digit when no second could follow it (a 3 in hours: there's no
        // 30-something o'clock).
        (n, n as u32 * 10 > hi as u32)
    }

    fn period_for(&self, key: &str) -> Option<u8> {
        let key = key.to_lowercase();
        let (am, pm) = &self.pattern.periods;
        let names = |name: &str, letter| key == letter || name.to_lowercase().starts_with(&key);
        if key.is_empty() {
            None
        } else if names(am, "a") {
            Some(0)
        } else if names(pm, "p") {
            Some(1)
        } else {
            None
        }
    }
}

/// What's set so far while the time is incomplete, and the digits typed into the focused part,
/// to read "1" then "2" as 12.
#[derive(Default)]
struct Entry {
    draft: Option<Parts>,
    typed: String,
    part: Option<usize>,
}

impl RenderOnce for TimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let settings = cx.locale();
        let m = settings.messages;
        let field = FieldControl::around();
        let disabled = self.disabled || field.as_ref().is_some_and(|f| f.disabled);
        let invalid = self.invalid || field.as_ref().is_some_and(|f| f.invalid);
        let clock = Rc::new(Clock::new(self.locale.unwrap_or(settings.locale)));
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let entry = window.use_keyed_state((self.id.clone(), "entry"), cx, |_, _| Entry::default());
        // A time from outside replaces the parts set so far.
        if value.is_some() && entry.read(cx).draft.is_some() {
            entry.update(cx, |e, _| e.draft = None);
        }
        let parts = entry.read(cx).draft.unwrap_or_else(|| clock.split(value));

        let count = clock.pattern.parts.iter().filter(|p| p.segment.is_some());
        let handles: Rc<[FocusHandle]> = (0..count.count())
            .map(|i| {
                // The first takes the field's focus: its label's click goes there.
                if let Some(field) = field.as_ref().filter(|_| i == 0) {
                    return field.focus.clone().tab_stop(true);
                }
                let key = crate::child_id(&self.id, i);
                window
                    .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
                    .read(cx)
                    .clone()
            })
            .collect();
        let part = handles.iter().position(|h| h.is_focused(window));
        if entry.read(cx).part != part {
            entry.update(cx, |e, _| {
                e.part = part;
                e.typed.clear();
            });
        }

        let update = {
            let (clock, entry, on_change) = (clock.clone(), entry.clone(), self.on_change);
            Rc::new(move |next: Parts, window: &mut Window, cx: &mut App| {
                let time = clock.join(next);
                entry.update(cx, |e, _| e.draft = time.is_none().then_some(next));
                if time != value {
                    store.update(cx, |v, _| *v = time);
                    if let Some(f) = &on_change {
                        f(time, window, cx);
                    }
                }
                window.refresh();
            })
        };
        let step = self.step;
        let mut at = 0;
        let shown: Vec<_> = clock
            .pattern
            .parts
            .iter()
            .map(|part| {
                let Some(segment) = part.segment else {
                    return div()
                        .flex_none()
                        .whitespace_nowrap()
                        .text_color(t.muted_foreground.color(1.0))
                        .child(SharedString::from(part.text.clone()))
                        .into_any_element();
                };
                let i = at;
                at += 1;
                let text = parts.get(segment).map(|n| clock.show(segment, n));
                let (lo, hi) = clock.range(segment);
                let label = match segment {
                    ClockSegment::Hour => m.hour(),
                    ClockSegment::Minute => m.minute(),
                    ClockSegment::DayPeriod => m.day_period(),
                };
                let focused = handles[i].is_focused(window);
                let (clock, entry, update, handles) = (
                    clock.clone(),
                    entry.clone(),
                    update.clone(),
                    handles.clone(),
                );
                div()
                    .id((crate::child_id(&self.id, i), "part"))
                    .role(Role::SpinButton)
                    .aria_label(label)
                    .aria_min_numeric_value(lo.into())
                    .aria_max_numeric_value(hi.into())
                    .when_some(parts.get(segment), |p, n| p.aria_numeric_value(n.into()))
                    .when_some(text.clone(), |p, text| p.aria_value(text))
                    .flex_none()
                    .rounded(px(t.radius - 4.0))
                    .px(px(2.0))
                    .tabular_nums()
                    .when(text.is_none() && !focused, |p| {
                        p.text_color(t.muted_foreground.color(1.0))
                    })
                    .when(focused, |p| p.bg(t.primary.color(0.2)))
                    .child(text.unwrap_or_else(|| "––".into()))
                    .when(!disabled, |p| {
                        let focus = handles[i].clone();
                        p.track_focus(&focus)
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                focus.focus(window, cx);
                                window.prevent_default();
                            })
                            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                let keys = event.keystroke.modifiers;
                                if keys.control || keys.platform || keys.alt {
                                    return;
                                }
                                let go = |to: Option<usize>, window: &mut Window, cx: &mut App| {
                                    if let Some(to) = to.and_then(|to| handles.get(to)) {
                                        to.focus(window, cx);
                                    }
                                };
                                let forget =
                                    |cx: &mut App| entry.update(cx, |e, _| e.typed.clear());
                                let key = event.keystroke.key.as_str();
                                match key {
                                    "left" => go(i.checked_sub(1), window, cx),
                                    "right" => go(Some(i + 1), window, cx),
                                    "up" | "down" => {
                                        forget(cx);
                                        let next = clock.step(parts, segment, key == "up", step);
                                        update(next, window, cx);
                                    }
                                    "backspace" | "delete" => {
                                        forget(cx);
                                        update(parts.with(segment, None), window, cx);
                                    }
                                    _ => {
                                        let typed = event.keystroke.key_char.as_deref();
                                        let typed = typed.unwrap_or(key);
                                        if segment == ClockSegment::DayPeriod {
                                            let Some(period) = clock.period_for(typed) else {
                                                return;
                                            };
                                            update(parts.with(segment, Some(period)), window, cx);
                                        } else {
                                            let digit = to_ascii_digits(typed);
                                            if digit.len() != 1
                                                || !digit.as_bytes()[0].is_ascii_digit()
                                            {
                                                return;
                                            }
                                            let digits = entry.read(cx).typed.clone() + &digit;
                                            let (n, done) = clock.typed(segment, &digits);
                                            entry.update(cx, |e, _| {
                                                e.typed = if done { String::new() } else { digits };
                                            });
                                            update(parts.with(segment, Some(n)), window, cx);
                                            if done {
                                                go(Some(i + 1), window, cx);
                                            }
                                        }
                                    }
                                }
                                cx.stop_propagation();
                                window.prevent_default();
                            })
                    })
                    .into_any_element()
            })
            .collect();

        let look = FieldLook {
            open: false,
            focused: part.is_some(),
            invalid,
            disabled,
            border: None,
        };
        let first = handles.first().cloned();
        let label = self.label.or(field.as_ref().and_then(|f| f.label.clone()));
        let mut shell = field_box(self.id, &t, self.size, look, &self.style)
            .role(Role::Group)
            .when(invalid, |f| f.aria_invalid(true))
            .when_some(label, |f, label| f.aria_label(label))
            .flex_none()
            .line_height(px(20.0))
            .cursor(if disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::IBeam
            })
            // A press on the field but not a part goes to the first part.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if disabled || window.default_prevented() {
                    return;
                }
                window.prevent_default();
                if let Some(first) = &first {
                    first.focus(window, cx);
                }
            });
        shell.style().refine(&self.style);
        shell.children(shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_read_padded_or_not_and_only_real_ones() {
        let read = |s: &str| s.parse::<TimeOfDay>().map(|t| t.to_string());
        assert_eq!(read("9:30").as_deref(), Ok("09:30"));
        for bad in ["25:99", "9:3", "+9:30", "9", "", "009:30"] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn clocks_show_and_step_as_the_locale_does() {
        let time = TimeOfDay::new(15, 5);
        let us = Clock::new("en-US".into());
        let parts = us.split(time);
        assert_eq!(us.show(ClockSegment::Hour, parts.hour.unwrap()), "3");
        assert_eq!(us.show(ClockSegment::DayPeriod, 1), "PM");
        assert_eq!(us.join(parts), time);
        let gb = Clock::new("en-GB".into());
        let parts = gb.split(TimeOfDay::new(23, 7));
        let step = |parts, segment, up| gb.step(parts, segment, up, 5);
        assert_eq!(step(parts, ClockSegment::Hour, true).hour, Some(0));
        assert_eq!(step(parts, ClockSegment::Minute, false).minute, Some(5));
        assert_eq!(step(parts, ClockSegment::Minute, true).minute, Some(10));
        assert_eq!(gb.typed(ClockSegment::Hour, "3"), (3, true));
        assert_eq!(gb.typed(ClockSegment::Hour, "14"), (14, true));
        assert_eq!(gb.typed(ClockSegment::Hour, "1"), (1, false));
    }
}
