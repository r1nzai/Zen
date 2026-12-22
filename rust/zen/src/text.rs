//! Zen's type: Tailwind's scale as the web library uses it, and its text effects.

use gpui::{
    BackgroundClip, ColorSpace, FontFeatureTag, FontFeatures, Styled, Window, linear_color_stop,
    linear_gradient_stops, point, px,
};

use crate::{Oklch, Theme, Tokens};

/// Tailwind's text sizes, each with its line height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSize {
    /// The small uppercase label over a stat, a nav group or a contents list (0.68rem).
    Xs2,
    Xs,
    Sm,
    Base,
    Lg,
    Xl,
    Xl2,
    Xl3,
    Xl4,
    Xl5,
}

impl TextSize {
    pub fn size(self) -> f32 {
        match self {
            TextSize::Xs2 => 0.68 * 16.0,
            TextSize::Xs => 12.0,
            TextSize::Sm => 14.0,
            TextSize::Base => 16.0,
            TextSize::Lg => 18.0,
            TextSize::Xl => 20.0,
            TextSize::Xl2 => 24.0,
            TextSize::Xl3 => 30.0,
            TextSize::Xl4 => 36.0,
            TextSize::Xl5 => 48.0,
        }
    }

    pub fn line_height(self) -> f32 {
        match self {
            // No line height of its own: the page's 1.5.
            TextSize::Xs2 => 1.5 * self.size(),
            TextSize::Xs => 16.0,
            TextSize::Sm => 20.0,
            TextSize::Base => 24.0,
            TextSize::Lg | TextSize::Xl => 28.0,
            TextSize::Xl2 => 32.0,
            TextSize::Xl3 => 36.0,
            TextSize::Xl4 => 40.0,
            TextSize::Xl5 => 48.0,
        }
    }
}

/// Tailwind's breakpoints, against the window's width.
pub(crate) fn at_least(window: &Window, width: f32) -> bool {
    f32::from(window.viewport_size().width) >= width
}
/// Tailwind's screen widths: from where a responsive part changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breakpoint {
    Sm,
    Md,
    Lg,
}

impl Breakpoint {
    /// Whether the window is at least this wide.
    pub fn reached(self, window: &Window) -> bool {
        at_least(
            window,
            match self {
                Breakpoint::Sm => SM,
                Breakpoint::Md => MD,
                Breakpoint::Lg => LG,
            },
        )
    }
}

pub(crate) const SM: f32 = 640.0;
pub(crate) const MD: f32 = 768.0;
pub(crate) const LG: f32 = 1024.0;

/// Zen's text styles on any element.
pub trait ZenTextExt: Styled + Sized {
    fn text(self, size: TextSize) -> Self {
        self.text_size(px(size.size()))
            .line_height(px(size.line_height()))
    }

    /// tracking-tight: −0.025em.
    fn tracking_tight(self) -> Self {
        self.letter_spacing(-0.025)
    }

    /// tracking-widest: 0.1em.
    fn tracking_widest(self) -> Self {
        self.letter_spacing(0.1)
    }

    /// Figures of one width, so numbers line up and don't jitter as they change.
    fn tabular_nums(self) -> Self {
        self.font_features(FontFeatures::new([(
            FontFeatureTag::expect_valid(*b"tnum"),
            1,
        )]))
    }

    /// The system's monospace face, as `ui-monospace` and its fallbacks pick one.
    fn font_mono(self) -> Self {
        self.font_family(if cfg!(target_os = "macos") {
            "Menlo"
        } else if cfg!(target_os = "windows") {
            "Consolas"
        } else {
            "Liberation Mono"
        })
    }

    /// text-glow: a soft halo in the glow colour.
    fn text_glow(self, t: &Tokens) -> Self {
        self.text_shadow(
            t.glow.color(0.55 * t.glow_strength),
            px(18.0),
            point(px(0.0), px(0.0)),
        )
    }

    /// text-aurora: the headline gradient, from near-white (the ink colour in light mode) to
    /// the accent.
    fn text_aurora(self, theme: &Theme) -> Self {
        let t = &theme.tokens;
        let from = if theme.dark {
            Oklch::new(0.98, 0.0, 0.0)
        } else {
            t.foreground
        };
        self.background_clip(BackgroundClip::Text)
            .bg(linear_gradient_stops(
                100.0,
                &[
                    linear_color_stop(from.color(1.0), 0.0),
                    linear_color_stop(t.primary.color(1.0), 0.85),
                ],
            )
            .color_space(ColorSpace::Oklab))
            .text_color(gpui::white())
    }
}

impl<E: Styled> ZenTextExt for E {}
