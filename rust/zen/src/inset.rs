use gpui::{
    AnyElement, App, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{ActiveTheme, Tone, macros::styled_parent};

/// A recessed area inside a card: a tile, or a bordered panel.
#[derive(IntoElement, Default)]
pub struct Inset {
    bordered: bool,
    tone: Tone,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Inset {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

styled_parent!(Inset);

impl RenderOnce for Inset {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let mut inset = if self.bordered {
            let (border, bg) = match self.tone {
                Tone::Default => (t.tint.color(0.08), t.tint.color(0.03)),
                Tone::Positive => (t.primary.color(0.3), t.primary.color(0.07)),
                Tone::Negative => (t.destructive.color(0.35), t.destructive.color(0.08)),
            };
            div()
                .rounded(px(t.radius + 2.0))
                .border_1()
                .border_color(border)
                .bg(bg)
                .p(px(16.0))
        } else {
            let bg = match self.tone {
                Tone::Default => t.tint.color(0.03),
                Tone::Positive => t.primary.color(0.1),
                Tone::Negative => t.destructive.color(0.1),
            };
            div().rounded(px(t.radius)).bg(bg).px(px(12.0)).py(px(10.0))
        };
        inset.style().refine(&self.style);
        inset.children(self.children)
    }
}
