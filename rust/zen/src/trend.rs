use std::rc::Rc;

use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, StyleRefinement, Window,
    div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, TextSize, ZenTextExt,
    intl::{NumberOptions, NumberStyle, SignDisplay, format_number},
    macros::styled_parent,
};

/// Which way a change is good news.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Good {
    #[default]
    Up,
    Down,
}

/// A change, e.g. "+12%" with an arrow, coloured by whether it's good news: savings going up is,
/// spending going up isn't (`good(Good::Down)`). `value` is the change as a fraction (0.12 for
/// 12%); children follow it, muted, e.g. "vs last month".
#[derive(IntoElement)]
pub struct Trend {
    value: f64,
    good: Good,
    locale: Option<SharedString>,
    format: Option<Rc<dyn Fn(f64) -> String>>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Trend {
    pub fn new(value: f64) -> Self {
        Self {
            value,
            good: Good::Up,
            locale: None,
            format: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn good(mut self, good: Good) -> Self {
        self.good = good;
        self
    }

    /// For the default percent format, in place of the app's locale.
    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// How the change reads, e.g. as money instead of a percent.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }
}

styled_parent!(Trend);

impl RenderOnce for Trend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = self.locale.unwrap_or_else(|| cx.locale().locale);
        let text = match &self.format {
            Some(format) => format(self.value),
            None => format_number(
                self.value,
                &locale,
                &NumberOptions {
                    style: NumberStyle::Percent,
                    maximum_fraction_digits: Some(1),
                    sign_display: SignDisplay::ExceptZero,
                    ..NumberOptions::default()
                },
            ),
        };
        let (direction, arrow) = if self.value > 0.0 {
            (Some(Good::Up), Some(IconName::ArrowTrendingUpMicro))
        } else if self.value < 0.0 {
            (Some(Good::Down), Some(IconName::ArrowTrendingDownMicro))
        } else {
            (None, None)
        };
        let (border, bg, fg) = match direction {
            None => (
                t.tint.color(0.1),
                t.tint.color(0.06),
                t.muted_foreground.color(1.0),
            ),
            Some(d) if d == self.good => {
                (t.glow.color(0.3), t.glow.color(0.1), t.primary.color(1.0))
            }
            Some(_) => (
                t.destructive.color(0.4),
                t.destructive.color(0.1),
                t.destructive.color(1.0),
            ),
        };
        let mut trend = div().flex().items_center().gap(px(6.0)).text(TextSize::Xs);
        trend.style().refine(&self.style);
        trend
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .rounded(px(t.radius - 2.0))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_color(fg)
                    .px(px(6.0))
                    .py(px(2.0))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .tabular_nums()
                    .children(arrow.map(|a| Icon::new(a).size(px(14.0))))
                    .child(text),
            )
            .when(!self.children.is_empty(), |trend| {
                trend.child(
                    div()
                        .text_color(t.muted_foreground.color(1.0))
                        .children(self.children),
                )
            })
    }
}
