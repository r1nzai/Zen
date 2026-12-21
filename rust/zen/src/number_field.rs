use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, IntoElement, MouseButton, RenderOnce, Role, SharedString,
    StyleRefinement, TextAlign, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, FieldControl, FieldSize, Icon, IconName, InputGroup,
    InputGroupAddon, InputGroupInput, ZenTextExt,
    interaction::kept,
    intl::{
        NumberOptions, NumberStyle, format_number, is_bidi_mark, number_symbols, to_ascii_digits,
    },
    styles::transition,
};

/// How a NumberField's number changed: a step (with what it adds), typing, or Home and End.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberFieldChange {
    Step(f64),
    Input,
    Limit,
}

type OnNumber = Rc<dyn Fn(Option<f64>, NumberFieldChange, &mut Window, &mut App)>;

/// A number to type or step: − and + on either side, ↑↓ by `step`, Page Up and Page Down by
/// `large_step`, Home and End to `min` and `max`. Shown in the locale's way (`format`: a
/// percentage, a unit, decimals) and read back from what's typed in it, digits, separators and
/// all. Kept within `min` and `max` once you leave the field; empty is None.
///
/// `on_value_change` hears each change, typing included, and how it came about;
/// `on_value_commit` each finished one: every step, and what's typed, on Enter or on leaving.
#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    value: Option<Option<f64>>,
    default_value: Option<f64>,
    on_value_change: Option<OnNumber>,
    on_value_commit: Option<OnNumber>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    large_step: Option<f64>,
    format: NumberOptions,
    locale: Option<SharedString>,
    placeholder: SharedString,
    label: Option<SharedString>,
    size: FieldSize,
    invalid: bool,
    disabled: bool,
    style: StyleRefinement,
}

impl NumberField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            on_value_change: None,
            on_value_commit: None,
            min: None,
            max: None,
            step: 1.0,
            large_step: None,
            format: NumberOptions::default(),
            locale: None,
            placeholder: SharedString::default(),
            label: None,
            size: FieldSize::Default,
            invalid: false,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// The number, or None for empty, when you keep it.
    pub fn value(mut self, value: Option<f64>) -> Self {
        self.value = Some(value);
        self
    }

    /// The first number, when the field keeps its own.
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn on_value_change(
        mut self,
        f: impl Fn(Option<f64>, NumberFieldChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(f));
        self
    }

    pub fn on_value_commit(
        mut self,
        f: impl Fn(Option<f64>, NumberFieldChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_commit = Some(Rc::new(f));
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// What ↑↓ and − + add or take away: more than 0. Default 1.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// What Page Up and Page Down do. Default ten steps.
    pub fn large_step(mut self, step: f64) -> Self {
        self.large_step = Some(step);
        self
    }

    /// How it's shown, as Intl.NumberFormat's options: a percentage, decimals, a unit.
    pub fn format(mut self, format: NumberOptions) -> Self {
        self.format = format;
        self
    }

    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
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

impl gpui::Styled for NumberField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What's typed, while the field has focus; the value, formatted, otherwise.
#[derive(Clone, Default)]
struct Draft {
    text: Option<SharedString>,
    typed: bool,
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale_settings = cx.locale();
        let locale = self.locale.unwrap_or(locale_settings.locale);
        let m = locale_settings.messages;
        let positive = |n: &f64| *n > 0.0 && n.is_finite();
        let step = Some(self.step).filter(positive).unwrap_or(1.0);
        let large = self.large_step.filter(positive).unwrap_or(step * 10.0);
        let steps = Steps {
            min: self.min,
            max: match (self.min, self.max) {
                (Some(min), Some(max)) => Some(max.max(min)),
                (_, max) => max,
            },
            step,
        };
        let reader = Rc::new(NumberReader::new(&locale, self.format));
        let default = self.default_value;
        let controlled = self.value;
        let (value, store) = kept(&self.id, "value", controlled, || default, window, cx);
        let draft = window.use_keyed_state((self.id.clone(), "draft"), cx, |_, _| Draft::default());
        let shown = draft
            .read(cx)
            .text
            .clone()
            .unwrap_or_else(|| value.map_or(String::new(), |n| reader.format(n)).into());

        let change: OnNumber = {
            let on_change = self.on_value_change;
            Rc::new(move |n, how, window, cx| {
                store.update(cx, |v, _| *v = n);
                if let Some(f) = &on_change {
                    f(n, how, window, cx);
                }
                window.refresh();
            })
        };
        let commit = self.on_value_commit;
        let set: OnNumber = {
            let (change, commit, draft) = (change.clone(), commit.clone(), draft.clone());
            Rc::new(move |n, how, window, cx| {
                draft.update(cx, |d, _| *d = Draft::default());
                change(n, how, window, cx);
                if let Some(f) = &commit {
                    f(n, how, window, cx);
                }
            })
        };
        let by = {
            let set = set.clone();
            Rc::new(move |delta: f64, window: &mut Window, cx: &mut App| {
                let to = steps.by(value, delta);
                set(Some(to), NumberFieldChange::Step(delta), window, cx);
            })
        };
        // Ends an edit: what's typed is read, kept in range, and committed.
        let finish = {
            let (change, draft, reader) = (change.clone(), draft.clone(), reader.clone());
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let Draft { text, typed } = draft.update(cx, |d, _| std::mem::take(d));
                window.refresh();
                if !typed {
                    return;
                }
                let read = text.and_then(|text| reader.parse(&text));
                let n = read.unwrap_or(value).map(|n| steps.clamp(n));
                if n != value {
                    change(n, NumberFieldChange::Input, window, cx);
                }
                if let Some(f) = &commit {
                    f(n, NumberFieldChange::Input, window, cx);
                }
            })
        };

        let disabled = self.disabled || FieldControl::around().is_some_and(|f| f.disabled);
        let button = |key: &'static str, icon, label, off: bool, delta: f64, cx: &App| {
            let t = cx.theme().tokens;
            let by = by.clone();
            let off = disabled || off;
            transition(
                div()
                    .id((self.id.clone(), key))
                    .role(Role::Button)
                    .aria_label(label)
                    .size(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(t.radius - 2.0))
                    .text_color(t.muted_foreground.color(1.0))
                    // Focus stays in the input, so typing carries on after a press.
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .map(|b| {
                        if off {
                            return b.opacity(0.4).cursor(CursorStyle::OperationNotAllowed);
                        }
                        b.cursor(CursorStyle::PointingHand)
                            .hover(|s| s.bg(t.tint.color(0.08)).text_color(t.foreground.color(1.0)))
                            .on_click(move |_, window, cx| by(delta, window, cx))
                    }),
                150,
            )
            .child(Icon::new(icon).size(px(16.0)))
        };
        let at_min = value.zip(steps.min).is_some_and(|(v, min)| v <= min);
        let at_max = value.zip(steps.max).is_some_and(|(v, max)| v >= max);
        let less = button(
            "less",
            IconName::MinusMicro,
            m.decrease(),
            at_min,
            -step,
            cx,
        );
        let more = button("more", IconName::PlusMicro, m.increase(), at_max, step, cx);

        let mut input = InputGroupInput::new((self.id.clone(), "input"))
            .value(shown.clone())
            .placeholder(self.placeholder)
            .disabled(self.disabled)
            .tabular_nums()
            .on_change({
                let (draft, reader) = (draft.clone(), reader.clone());
                move |text, window, cx| {
                    draft.update(cx, |d, _| {
                        *d = Draft {
                            text: Some(text.clone()),
                            typed: true,
                        }
                    });
                    if let Some(n) = reader.parse(text) {
                        change(n, NumberFieldChange::Input, window, cx);
                    }
                    window.refresh();
                }
            });
        input.text.label = self.label;
        input.text.role = Some(Role::SpinButton);
        input.text.options.align = TextAlign::Center;
        input.text.options.on_focus = Some({
            let finish = finish.clone();
            Rc::new(move |focused, window, cx| {
                if focused {
                    draft.update(cx, |d, _| d.text = Some(shown.clone()));
                } else {
                    finish(window, cx);
                }
            })
        });
        input.text.on_key = Some(Rc::new(move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return false;
            }
            let limit = |to: Option<f64>, window: &mut Window, cx: &mut App| {
                let to = to.is_some().then_some(to);
                if let Some(to) = to {
                    set(to, NumberFieldChange::Limit, window, cx);
                }
                to.is_some()
            };
            match event.keystroke.key.as_str() {
                // Enter still reaches a form's own handler.
                "enter" => {
                    finish(window, cx);
                    return false;
                }
                "up" => by(step, window, cx),
                "down" => by(-step, window, cx),
                "pageup" => by(large, window, cx),
                "pagedown" => by(-large, window, cx),
                "home" => return limit(steps.min, window, cx),
                "end" => return limit(steps.max, window, cx),
                _ => return false,
            }
            true
        }));

        let mut group = InputGroup::new((self.id, "group"))
            .size(self.size)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .px(px(4.0));
        group.style().refine(&self.style);
        group
            .child(InputGroupAddon::new().child(less))
            .child(input)
            .child(InputGroupAddon::new().child(more))
    }
}

/// Where steps land: whole ones from `min` (or 0).
#[derive(Clone, Copy)]
struct Steps {
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
}

impl Steps {
    fn clamp(&self, n: f64) -> f64 {
        n.max(self.min.unwrap_or(f64::NEG_INFINITY))
            .min(self.max.unwrap_or(f64::INFINITY))
    }

    /// `value` moved by `delta`, without float drift: 0.1 + 0.2 is 0.3.
    fn by(&self, value: Option<f64>, delta: f64) -> f64 {
        let bound = if delta > 0.0 { self.min } else { self.max };
        let from = value.unwrap_or(bound.unwrap_or(0.0) - delta);
        let base = self.min.unwrap_or(0.0);
        let digits = places(self.step).max(places(base));
        let on_step = |k: f64| rounded(base + k * self.step, digits);
        // At the steps' and `from`'s places the sum is exact even when `delta` drifts (0.57 * 10
        // is 5.699999999999999).
        let target = rounded(from + delta, digits.max(places(from)));
        // The step nearest the target, or the one before it when that's past it: 2.5 goes up to
        // 3, not 4.
        let k = ((target - base) / self.step + 0.5).floor();
        let past = if delta > 0.0 {
            on_step(k) > target
        } else {
            on_step(k) < target
        };
        self.clamp(on_step(if past { k - delta.signum() } else { k }))
    }
}

/// Decimal places of `n` written out in full: 1e-7 has 7.
fn places(n: f64) -> usize {
    n.to_string().split_once('.').map_or(0, |(_, f)| f.len())
}

/// `n` to `digits` decimal places: the decimal a float sum meant.
fn rounded(n: f64, digits: usize) -> f64 {
    format!("{n:.digits$}").parse().unwrap_or(n)
}

/// Formats numbers for a locale, and reads them back from text typed that way.
struct NumberReader {
    locale: SharedString,
    options: NumberOptions,
    decimal: char,
    group: char,
    /// What the format itself writes around the number: a % sign, a unit, a currency.
    affix: Vec<char>,
}

impl NumberReader {
    fn new(locale: &SharedString, options: NumberOptions) -> Self {
        let (decimal, group) = number_symbols(locale);
        let first = |s: &str, or| s.chars().find(|c| !is_bidi_mark(*c)).unwrap_or(or);
        let (decimal, group) = (first(decimal, '.'), first(group, ','));
        let written = to_ascii_digits(
            &[-1234567.5, 1234567.5]
                .map(|n| format_number(n, locale, &options))
                .concat(),
        );
        let affix = written
            .chars()
            .filter(|c| {
                !(c.is_ascii_digit()
                    || c.is_whitespace()
                    || is_bidi_mark(*c)
                    || matches!(*c, '-' | '−' | '+')
                    || *c == decimal
                    || *c == group)
            })
            .collect();
        Self {
            locale: locale.clone(),
            options,
            decimal,
            group,
            affix,
        }
    }

    fn format(&self, n: f64) -> String {
        format_number(n, &self.locale, &self.options)
            .chars()
            .map(|c| if c.is_whitespace() { ' ' } else { c })
            .collect()
    }

    /// The number in the text, Some(None) when it's empty, or None when it isn't a number (yet).
    /// It takes digits in any script, the locale's grouping (or spaces) between whole digits, its
    /// decimal separator, a sign before them, and what the format writes around the number; any
    /// other character means it isn't a number.
    fn parse(&self, text: &str) -> Option<Option<f64>> {
        let ascii = to_ascii_digits(text);
        let chars: Vec<char> = ascii.chars().filter(|c| !is_bidi_mark(*c)).collect();
        if chars.iter().all(|c| c.is_whitespace()) {
            return Some(None);
        }
        let around = |c: char| c.is_whitespace() || self.affix.contains(&c);
        let mut start = 0;
        let mut negative = false;
        while let Some(&c) = chars.get(start) {
            match c {
                '-' | '−' if negative => return None,
                '-' | '−' => negative = true,
                '+' => {}
                c if around(c) => {}
                _ => break,
            }
            start += 1;
        }
        let end = chars.iter().rposition(|c| !around(*c))? + 1;
        let mut number = String::from(if negative { "-" } else { "" });
        let (mut fraction, mut after_digit) = (false, false);
        for &c in chars.get(start..end)? {
            if c.is_ascii_digit() {
                number.push(c);
                after_digit = true;
            } else if after_digit && !fraction && c == self.decimal {
                number.push('.');
                (fraction, after_digit) = (true, false);
            } else if after_digit && !fraction && (c == self.group || c.is_whitespace()) {
                after_digit = false;
            } else {
                return None;
            }
        }
        if !after_digit {
            return None;
        }
        // Hundredths in decimal, so 33.3% is 0.333, not 33.3 / 100 (0.33299999999999996).
        if self.options.style == NumberStyle::Percent {
            number.push_str("e-2");
        }
        number.parse().ok().map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_land_on_whole_steps_without_drift() {
        let steps = |min, max, step| Steps { min, max, step };
        assert_eq!(steps(None, None, 0.1).by(Some(0.2), 0.1), 0.3);
        assert_eq!(steps(None, None, 1.0).by(Some(2.5), 1.0), 3.0);
        assert_eq!(steps(None, None, 1.0).by(Some(2.5), -1.0), 2.0);
        assert_eq!(steps(Some(1.0), None, 5.0).by(Some(1.0), 5.0), 6.0);
        assert_eq!(steps(Some(0.0), Some(10.0), 1.0).by(Some(9.5), 10.0), 10.0);
        assert_eq!(steps(Some(3.0), None, 1.0).by(None, 1.0), 3.0);
        assert_eq!(steps(None, None, 0.57).by(Some(0.0), 0.57 * 10.0), 5.7);
        assert_eq!(places(1e-7), 7);
    }

    #[test]
    fn reads_what_it_writes_and_what_people_type() {
        let reader = |locale: &'static str, options| NumberReader::new(&locale.into(), options);
        let plain = reader("en-US", NumberOptions::default());
        assert_eq!(plain.parse("1,234.5"), Some(Some(1234.5)));
        assert_eq!(plain.parse("−5"), Some(Some(-5.0)));
        assert_eq!(plain.parse(" "), Some(None));
        for bad in ["-", "1.", "1..2", "5x", "1,,2", "--1"] {
            assert_eq!(plain.parse(bad), None, "{bad}");
        }
        let german = reader("de", NumberOptions::default());
        assert_eq!(german.parse("1.234,5"), Some(Some(1234.5)));
        let percent = reader(
            "en-US",
            NumberOptions {
                style: NumberStyle::Percent,
                maximum_fraction_digits: Some(1),
                ..NumberOptions::default()
            },
        );
        assert_eq!(percent.format(0.333), "33.3%");
        assert_eq!(percent.parse("33.3%"), Some(Some(0.333)));
        assert_eq!(percent.parse("33.3"), Some(Some(0.333)));
        for locale in ["fr", "ar-EG", "hi", "fa", "de-CH"] {
            let reader = reader(locale, NumberOptions::default());
            assert_eq!(reader.parse(&reader.format(-1234.5)), Some(Some(-1234.5)));
        }
    }
}
