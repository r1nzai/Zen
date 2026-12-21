use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{ActiveTheme, macros::styled_parent};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
}

/// Positive for good news, negative for bad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Default,
    Positive,
    Negative,
}

/// A small label for status, counts and tags.
#[derive(IntoElement, Default)]
pub struct Badge {
    variant: BadgeVariant,
    tone: Tone,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Badge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

styled_parent!(Badge);

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (border, bg, fg) = match (self.tone, self.variant) {
            (Tone::Negative, _) => (
                t.destructive.color(0.4),
                t.destructive.color(0.1),
                t.destructive.color(1.0),
            ),
            (Tone::Positive, _) | (Tone::Default, BadgeVariant::Default) => {
                (t.glow.color(0.3), t.glow.color(0.1), t.primary.color(1.0))
            }
            (Tone::Default, BadgeVariant::Secondary) => (
                t.tint.color(0.1),
                t.tint.color(0.06),
                t.foreground.color(1.0),
            ),
            (Tone::Default, BadgeVariant::Outline) => (
                t.tint.color(0.1),
                gpui::transparent_black(),
                t.foreground.color(1.0),
            ),
        };
        let mut badge = div()
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(t.radius - 2.0))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .px(px(6.0))
            .py(px(2.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap();
        badge.style().refine(&self.style);
        badge.children(self.children)
    }
}
