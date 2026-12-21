use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, StyleRefinement, Window,
    div, prelude::*, px,
};

use crate::{
    ActiveTheme, TextSize, ZenTextExt,
    macros::styled_parent,
    text::{LG, at_least},
};

/// A page's opening: a small eyebrow, the headline in the aurora gradient, and a lead.
#[derive(IntoElement)]
pub struct PageHeader {
    eyebrow: Option<SharedString>,
    title: SharedString,
    lead: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            eyebrow: None,
            title: title.into(),
            lead: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    pub fn lead(mut self, lead: impl IntoElement) -> Self {
        self.lead = Some(lead.into_any_element());
        self
    }
}

styled_parent!(PageHeader);

impl RenderOnce for PageHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let t = &theme.tokens;
        let muted = t.muted_foreground.color(1.0);
        let size = if at_least(window, LG) {
            TextSize::Xl5
        } else {
            TextSize::Xl4
        };
        // The gradient paints only inside the box: it reaches 0.2em past the line box so
        // descenders keep it, and the margins give that back to layout.
        let reach = px(0.2 * size.size());
        let mut header = div().flex().flex_col().gap(px(12.0));
        header.style().refine(&self.style);
        header
            .children(self.eyebrow.map(|eyebrow| {
                div()
                    .text(TextSize::Xs)
                    .text_color(muted)
                    .tracking_widest()
                    .child(eyebrow.to_uppercase())
            }))
            .child(
                div()
                    .text(size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .tracking_tight()
                    .text_aurora(&theme)
                    .py(reach)
                    .my(-reach)
                    .child(self.title),
            )
            .children(self.lead.map(|lead| {
                div()
                    .max_w(px(672.0))
                    .text(TextSize::Lg)
                    .line_height(px(18.0 * 1.625))
                    .text_color(muted)
                    .child(lead)
            }))
            .children(self.children)
    }
}
