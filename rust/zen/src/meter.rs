use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString,
    StyleRefinement, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative,
};

use crate::{ActiveTheme, TextSize, ZenTextExt, animated_value, css_shadow, ease, styles};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeterTone {
    /// Warning past `warn_at` of max, negative past max.
    #[default]
    Auto,
    Default,
    Warning,
    Negative,
}

/// A measure against a limit, e.g. spend against a budget: a bar with a label, a figure and a
/// note. Over the limit it turns red; near it, warm.
#[derive(IntoElement)]
pub struct Meter {
    id: ElementId,
    value: f64,
    max: f64,
    label: Option<SharedString>,
    value_text: Option<SharedString>,
    detail: Option<AnyElement>,
    hint: Option<AnyElement>,
    tone: MeterTone,
    warn_at: f64,
    marks: Vec<f64>,
    style: StyleRefinement,
}

impl Meter {
    /// NaN (e.g. 0 of 0) is none.
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value: if value.is_nan() { 0.0 } else { value },
            max: 100.0,
            label: None,
            value_text: None,
            detail: None,
            hint: None,
            tone: MeterTone::Auto,
            warn_at: 0.85,
            marks: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The limit (default 100). Values past it fill the bar and turn it red.
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The value in words for screen readers, e.g. "₹8,200 of ₹10,000".
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// Top right, e.g. "₹8,200 / ₹10,000".
    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = Some(detail.into_any_element());
        self
    }

    /// Below the bar, e.g. "₹1,800 left".
    pub fn hint(mut self, hint: impl IntoElement) -> Self {
        self.hint = Some(hint.into_any_element());
        self
    }

    pub fn tone(mut self, tone: MeterTone) -> Self {
        self.tone = tone;
        self
    }

    /// Fraction of max where `Auto` turns to warning (default 0.85).
    pub fn warn_at(mut self, warn_at: f64) -> Self {
        self.warn_at = warn_at;
        self
    }

    /// Milestones along the bar, in the same units as value.
    pub fn marks(mut self, marks: impl IntoIterator<Item = f64>) -> Self {
        self.marks = marks.into_iter().collect();
        self
    }
}

impl Styled for Meter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Meter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (value, max) = (self.value, self.max);
        let ratio = if max > 0.0 {
            value / max
        } else if value > 0.0 {
            1.0
        } else {
            0.0
        };
        let pct = (ratio * 100.0).round().clamp(0.0, 100.0) as f32;
        let tone = match self.tone {
            MeterTone::Auto if value > max => MeterTone::Negative,
            MeterTone::Auto if ratio >= self.warn_at => MeterTone::Warning,
            MeterTone::Auto => MeterTone::Default,
            tone => tone,
        };
        let negative = tone == MeterTone::Negative;
        let note = if negative {
            t.destructive.color(1.0)
        } else {
            t.muted_foreground.color(1.0)
        };
        let width = animated_value(
            (self.id.clone(), "fill"),
            pct,
            pct,
            700,
            ease::out_soft(),
            window,
            cx,
        );
        let glow_k = t.glow_k();
        let fill = div().h_full().rounded_full().w(relative(width / 100.0));
        let fill = match tone {
            MeterTone::Negative => fill.bg(t.destructive.color(1.0)).shadow(vec![css_shadow(
                t.destructive.color(0.7 * glow_k),
                0.0,
                0.0,
                12.0,
                0.0,
                false,
            )]),
            MeterTone::Warning => fill
                .bg(t.accent_foreground.color(1.0))
                .shadow(vec![css_shadow(
                    t.accent_foreground.color(0.6 * glow_k),
                    0.0,
                    0.0,
                    12.0,
                    0.0,
                    false,
                )]),
            _ => fill
                .bg(linear_gradient(
                    90.0,
                    linear_color_stop(t.primary.color(1.0), 0.0),
                    linear_color_stop(t.glow_2.color(1.0), 1.0),
                ))
                .shadow(vec![css_shadow(
                    t.glow.color(0.6 * glow_k),
                    0.0,
                    0.0,
                    12.0,
                    0.0,
                    false,
                )]),
        };
        let marks = self.marks.iter().enumerate().map(|(i, &mark)| {
            let left = if max > 0.0 {
                (mark / max * 100.0).min(100.0)
            } else {
                0.0
            } as f32;
            let reached = value >= mark;
            styles::transition(div().id(crate::child_id(&self.id, i)), 700)
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(left / 100.0))
                .w(px(2.0))
                .ml(px(-1.0))
                .bg(if reached {
                    t.background.color(0.7)
                } else {
                    t.tint.color(0.25)
                })
        });
        let mut meter = div()
            .id(self.id.clone())
            .role(Role::Meter)
            .when_some(self.label.clone(), |m, label| m.aria_label(label))
            .when_some(self.value_text, |m, text| m.aria_value(text))
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(max)
            .aria_numeric_value(value.min(max).max(0.0))
            .grid()
            .grid_cols(2)
            .gap_y(px(6.0));
        meter.style().refine(&self.style);
        meter
            .children(self.label.map(|label| {
                div()
                    .text(TextSize::Sm)
                    .font_weight(FontWeight::MEDIUM)
                    .child(label)
            }))
            .children(self.detail.map(|detail| {
                div()
                    .col_start(2)
                    .text_right()
                    .text(TextSize::Sm)
                    .tabular_nums()
                    .text_color(note)
                    .child(detail)
            }))
            .child(
                div()
                    .col_span(2)
                    .relative()
                    .h(px(8.0))
                    .overflow_hidden()
                    .rounded_full()
                    .bg(t.muted.color(1.0))
                    .child(fill)
                    .children(marks),
            )
            .children(self.hint.map(|hint| {
                div()
                    .col_span(2)
                    .text(TextSize::Xs)
                    .text_color(note)
                    .child(hint)
            }))
    }
}
