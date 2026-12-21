use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement, Window, div, prelude::*,
};

use crate::{
    ActiveLocale, ZenTextExt, animated_value, ease,
    intl::{Money, format_money},
};

/// A number that counts smoothly to each new value (and up from zero when it first appears).
/// Rounds to whole numbers while moving, so money in minor units never shows fractions, and lands
/// on the value itself. With `roll`, each digit rolls to its new one instead, like an odometer.
/// Instant with reduced motion.
#[derive(IntoElement)]
pub struct AnimatedNumber {
    id: ElementId,
    value: f64,
    format: Rc<dyn Fn(f64) -> String>,
    duration_ms: u32,
    from_zero: bool,
    roll: bool,
    style: StyleRefinement,
}

impl AnimatedNumber {
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
            format: Rc::new(|v| v.to_string()),
            duration_ms: 650,
            from_zero: true,
            roll: false,
            style: StyleRefinement::default(),
        }
    }

    /// Turns the number (whole while it counts, then the value) into text.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    pub fn duration_ms(mut self, duration_ms: u32) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Count up from zero when first shown (the default), or start at the value.
    pub fn from_zero(mut self, from_zero: bool) -> Self {
        self.from_zero = from_zero;
        self
    }

    /// Roll each digit to its new one, like an odometer, instead of counting.
    pub fn roll(mut self, roll: bool) -> Self {
        self.roll = roll;
        self
    }
}

impl Styled for AnimatedNumber {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct Counting {
    from: f64,
    to: f64,
    start: Instant,
    shown: f64,
}

impl RenderOnce for AnimatedNumber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut number = div().flex().tabular_nums();
        number.style().refine(&self.style);
        if self.roll {
            let text = (self.format)(self.value);
            let line = window.text_style().line_height_in_pixels(window.rem_size());
            let len = text.chars().count();
            let digits = text.chars().enumerate().map(|(i, ch)| {
                let Some(digit) = ch.to_digit(10) else {
                    return div().child(ch.to_string()).into_any_element();
                };
                let digit = digit as f32;
                // Keyed from the end, so a place keeps its strip as the number grows.
                let at = animated_value(
                    crate::child_id(&self.id, len - i),
                    if self.from_zero { 0.0 } else { digit },
                    digit,
                    self.duration_ms,
                    ease::out_soft(),
                    window,
                    cx,
                );
                div()
                    .h(line)
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .relative()
                            .top(line * -at)
                            .children((0..10).map(|d| div().child(d.to_string()))),
                    )
                    .into_any_element()
            });
            return number.items_start().children(digits.collect::<Vec<_>>());
        }
        let (value, duration) = (self.value, self.duration_ms as f64);
        let state = window.use_keyed_state(self.id, cx, |_, _| {
            let start = if self.from_zero { 0.0 } else { value };
            Counting {
                from: start,
                to: start,
                start: Instant::now(),
                shown: start,
            }
        });
        let reduced = cx.reduce_motion() || duration <= 0.0;
        let shown = state.update(cx, |c, _| {
            let now = Instant::now();
            if reduced {
                *c = Counting {
                    from: value,
                    to: value,
                    start: now,
                    shown: value,
                };
                return value;
            }
            if c.to != value {
                *c = Counting {
                    from: c.shown,
                    to: value,
                    start: now,
                    shown: c.shown,
                };
            }
            let t = (now.duration_since(c.start).as_secs_f64() * 1000.0 / duration).min(1.0);
            c.shown = if t < 1.0 {
                (c.from + (c.to - c.from) * (1.0 - (1.0 - t).powi(3))).round()
            } else {
                c.to
            };
            c.shown
        });
        if shown != value {
            window.request_animation_frame();
        }
        number.child((self.format)(shown))
    }
}

/// An amount of money (minor units) that counts to each new value; an [`AnimatedNumber`]
/// otherwise.
#[derive(IntoElement)]
pub struct AnimatedMoney {
    number: AnimatedNumber,
    currency: SharedString,
    locale: Option<SharedString>,
    show_decimals: bool,
}

impl AnimatedMoney {
    pub fn new(id: impl Into<ElementId>, value: Money, currency: impl Into<SharedString>) -> Self {
        Self {
            number: AnimatedNumber::new(id, value as f64),
            currency: currency.into(),
            locale: None,
            show_decimals: false,
        }
    }

    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn show_decimals(mut self, show_decimals: bool) -> Self {
        self.show_decimals = show_decimals;
        self
    }

    pub fn duration_ms(mut self, duration_ms: u32) -> Self {
        self.number = self.number.duration_ms(duration_ms);
        self
    }

    pub fn from_zero(mut self, from_zero: bool) -> Self {
        self.number = self.number.from_zero(from_zero);
        self
    }

    pub fn roll(mut self, roll: bool) -> Self {
        self.number = self.number.roll(roll);
        self
    }
}

impl Styled for AnimatedMoney {
    fn style(&mut self) -> &mut StyleRefinement {
        self.number.style()
    }
}

impl RenderOnce for AnimatedMoney {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let locale = self.locale.unwrap_or_else(|| cx.locale().locale);
        let (currency, decimals) = (self.currency, self.show_decimals);
        self.number
            .format(move |v| format_money(v as Money, &currency, &locale, decimals))
    }
}
