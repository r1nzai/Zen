use gpui::{Hsla, Rgba};

/// A colour as OKLCH, the space Zen's tokens are written in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}

// Below it, float noise from an sRGB grey's conversion, not a hue.
const ACHROMATIC: f32 = 1e-4;

impl Oklch {
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        Self { l, c, h }
    }

    /// As `oklch(L c h / alpha)` in CSS, clipped to sRGB.
    pub fn color(self, alpha: f32) -> Hsla {
        let [r, g, b] = self.linear().map(linear_to_srgb);
        Rgba {
            r,
            g,
            b,
            a: alpha.clamp(0.0, 1.0),
        }
        .into()
    }

    /// The same hue and chroma at another lightness.
    pub fn with_l(self, l: f32) -> Self {
        Self { l, ..self }
    }

    /// CSS's `color-mix(in oklch, self, other t)`: the hue the shorter way round, and a grey's
    /// powerless hue takes the other colour's.
    pub fn mix(self, other: Oklch, t: f32) -> Self {
        let h = if self.c < ACHROMATIC { other.h } else { self.h };
        let oh = if other.c < ACHROMATIC { h } else { other.h };
        let mut dh = oh - h;
        if dh > 180.0 {
            dh -= 360.0
        } else if dh < -180.0 {
            dh += 360.0
        }
        Self::new(
            self.l + (other.l - self.l) * t,
            self.c + (other.c - self.c) * t,
            ((h + dh * t) % 360.0 + 360.0) % 360.0,
        )
    }

    /// The linear-light sRGB channels, unclipped.
    pub fn linear(self) -> [f32; 3] {
        let hr = self.h.to_radians();
        let (a, b) = (self.c * hr.cos(), self.c * hr.sin());
        let l = self.l + 0.396_337_78 * a + 0.215_803_76 * b;
        let m = self.l - 0.105_561_35 * a - 0.063_854_17 * b;
        let s = self.l - 0.089_484_18 * a - 1.291_485_5 * b;
        let (l, m, s) = (l * l * l, m * m * m, s * s * s);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_93 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
            -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }
}

fn linear_to_srgb(x: f32) -> f32 {
    let v = x.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// A CSS box-shadow, in px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Hsla,
}

impl Shadow {
    pub fn to_gpui(self) -> gpui::BoxShadow {
        css_shadow(self.color, self.x, self.y, self.blur, self.spread, false)
    }
}

/// A shadow as CSS's `box-shadow` writes it. CSS blurs by a Gaussian of half the blur radius;
/// GPUI's `blur_radius` is the Gaussian's own deviation.
pub fn css_shadow(
    color: Hsla,
    x: f32,
    y: f32,
    blur: f32,
    spread: f32,
    inset: bool,
) -> gpui::BoxShadow {
    gpui::BoxShadow {
        color,
        offset: gpui::point(gpui::px(x), gpui::px(y)),
        blur_radius: gpui::px(blur / 2.0),
        spread_radius: gpui::px(spread),
        inset,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_and_black_round_trip() {
        let w: Rgba = Oklch::new(1.0, 0.0, 0.0).color(1.0).into();
        assert!((w.r - 1.0).abs() < 1e-3 && (w.g - 1.0).abs() < 1e-3 && (w.b - 1.0).abs() < 1e-3);
        let k: Rgba = Oklch::new(0.0, 0.0, 0.0).color(1.0).into();
        assert!(k.r.abs() < 1e-3);
    }
}
