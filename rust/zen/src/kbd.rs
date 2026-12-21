use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{ActiveTheme, css_shadow, macros::styled_parent};

/// A key on the keyboard, for shortcuts in hints and tooltips. Sized from the text around it.
#[derive(IntoElement, Default)]
pub struct Kbd {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Kbd {
    pub fn new(key: impl IntoElement) -> Self {
        Self::default().child(key)
    }
}

styled_parent!(Kbd);

impl RenderOnce for Kbd {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        // Its em is its own font size: 0.8 of the text around it.
        let em = 0.8 * f32::from(window.text_style().font_size.to_pixels(window.rem_size()));
        let mut kbd = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(1.7 * em))
            .min_w(px(1.7 * em))
            .rounded(px(0.4 * em))
            .border_1()
            .border_color(t.tint.color(0.15))
            .bg(t.tint.color(0.06))
            .text_color(t.muted_foreground.color(1.0))
            .px(px(0.45 * em))
            .text_size(px(em))
            .line_height(px(em))
            .font_weight(FontWeight::MEDIUM)
            .shadow(vec![css_shadow(
                t.tint.color(0.12),
                0.0,
                -1.0,
                0.0,
                0.0,
                true,
            )]);
        kbd.style().refine(&self.style);
        kbd.children(self.children)
    }
}
