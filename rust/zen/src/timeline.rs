use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{ActiveTheme, TextSize, ZenTextExt, css_shadow, macros::styled_parent};

/// Events in order, each on a dot joined by a line: an activity feed, a history.
#[derive(IntoElement)]
pub struct Timeline {
    items: Vec<TimelineItem>,
    style: StyleRefinement,
}

impl Timeline {
    pub fn new(items: impl IntoIterator<Item = TimelineItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Timeline {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One event: its title, when (`time`), and anything more as children. `icon` replaces the dot;
/// `active` lights it in the accent, e.g. what's happening now.
pub struct TimelineItem {
    title: AnyElement,
    time: Option<AnyElement>,
    icon: Option<AnyElement>,
    active: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl TimelineItem {
    pub fn new(title: impl IntoElement) -> Self {
        Self {
            title: title.into_any_element(),
            time: None,
            icon: None,
            active: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn time(mut self, time: impl IntoElement) -> Self {
        self.time = Some(time.into_any_element());
        self
    }

    /// In place of the dot; a 14px icon fits it.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

styled_parent!(TimelineItem);

impl RenderOnce for Timeline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let count = self.items.len();
        let mut list = div().flex().flex_col();
        list.style().refine(&self.style);
        list.children(self.items.into_iter().enumerate().map(|(i, item)| {
            let last = i + 1 == count;
            let has_icon = item.icon.is_some();
            let mut dot = div()
                .relative()
                .mt(px(2.0))
                .size(px(24.0))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded_full();
            dot = if has_icon {
                dot.bg(t.tint.color(0.06))
                    .text_color(t.muted_foreground.color(1.0))
                    .shadow(vec![css_shadow(
                        t.tint.color(0.1),
                        0.0,
                        0.0,
                        0.0,
                        1.0,
                        true,
                    )])
            } else {
                dot
            };
            if item.active {
                dot = dot
                    .bg(t.primary.color(0.15))
                    .text_color(t.primary.color(1.0))
                    .shadow(vec![
                        css_shadow(t.primary.color(0.35), 0.0, 0.0, 0.0, 1.0, true),
                        css_shadow(t.glow.color(0.7 * t.glow_k()), 0.0, 0.0, 16.0, -2.0, false),
                    ]);
            }
            let dot = match item.icon {
                Some(icon) => dot.child(icon),
                None => dot.child(div().size(px(8.0)).rounded_full().bg(if item.active {
                    t.primary.color(1.0)
                } else {
                    t.tint.color(0.3)
                })),
            };
            let mut row = div()
                .relative()
                .flex()
                .gap(px(12.0))
                .when(!last, |row| row.pb(px(24.0)));
            row.style().refine(&item.style);
            row.when(!last, |row| {
                // The line on to the next event.
                row.child(
                    div()
                        .absolute()
                        .left(px(11.0))
                        .top(px(28.0))
                        .bottom(px(4.0))
                        .w(px(1.0))
                        .bg(t.tint.color(0.1)),
                )
            })
            .child(dot)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x(px(12.0))
                            .child(
                                div()
                                    .text(TextSize::Sm)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.foreground.color(1.0))
                                    .child(item.title),
                            )
                            .children(item.time.map(|time| {
                                div()
                                    .text(TextSize::Xs)
                                    .text_color(t.muted_foreground.color(1.0))
                                    .tabular_nums()
                                    .child(time)
                            })),
                    )
                    .when(!item.children.is_empty(), |body| {
                        body.child(
                            div()
                                .text(TextSize::Sm)
                                .line_height(px(24.0))
                                .text_color(t.muted_foreground.color(1.0))
                                .children(item.children),
                        )
                    }),
            )
        }))
    }
}
