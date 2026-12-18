use gpui::{Styled, hsla, linear_color_stop, linear_gradient, px};

use crate::Theme;

/// Zen's glass surfaces, as the web's `glass` and `glass-blur` utilities.
pub trait GlassExt: Styled + Sized {
    /// Tinted glass without a live blur, for cards that sit on the page.
    fn glass(self, theme: &Theme) -> Self {
        let t = &theme.tokens;
        let inner = gpui::BoxShadow {
            color: hsla(0.0, 0.0, 1.0, 0.06),
            offset: gpui::point(px(0.0), px(1.0)),
            blur_radius: px(0.0),
            spread_radius: px(0.0),
            inset: true,
        };
        self.bg(linear_gradient(
            180.0,
            linear_color_stop(t.card.color(0.82), 0.0),
            linear_color_stop(t.card.color(0.7), 1.0),
        ))
        .border_1()
        .border_color(t.tint.color(0.07))
        .shadow(vec![inner, t.glass_shadow.to_gpui()])
    }

    /// The live blur overlays add over `glass`: 18px, saturated 1.4×.
    fn glass_blur(self) -> Self {
        self.backdrop_blur(px(18.0)).backdrop_saturate(1.4)
    }
}

impl<E: Styled> GlassExt for E {}
