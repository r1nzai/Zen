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

    /// A hex colour's lightness, chroma and hue, e.g. to give its hue to a theme; None if it isn't
    /// one. Greys have no hue: 0.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let Rgba { r, g, b, .. } = parse_hex(hex)?;
        let [r, g, b] = [r, g, b].map(srgb_to_linear);
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
        let b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
        let c = a.hypot(b);
        let h = if c < ACHROMATIC {
            0.0
        } else {
            b.atan2(a).to_degrees().rem_euclid(360.0)
        };
        Some(Self::new(
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            c,
            h,
        ))
    }

    /// As "#rrggbb", clipped to sRGB.
    pub fn to_hex(self) -> String {
        format_hex(self.color(1.0).into())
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

fn srgb_to_linear(x: f32) -> f32 {
    if x <= 0.040_45 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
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

/// "#rgb", "#rgba", "#rrggbb" or "#rrggbbaa" as a colour, with or without the #; None if it isn't
/// one.
pub fn parse_hex(hex: &str) -> Option<Rgba> {
    let hex = hex.trim();
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16)).collect::<Option<_>>()?;
    let bytes: Vec<u32> = match digits.len() {
        3 | 4 => digits.iter().map(|d| d * 17).collect(),
        6 | 8 => digits.chunks(2).map(|d| d[0] * 16 + d[1]).collect(),
        _ => return None,
    };
    let channel = |i: usize| bytes.get(i).map_or(1.0, |b| *b as f32 / 255.0);
    Some(Rgba {
        r: channel(0),
        g: channel(1),
        b: channel(2),
        a: channel(3),
    })
}

/// A colour as "#rrggbb", or "#rrggbbaa" when it isn't opaque.
pub fn format_hex(color: Rgba) -> String {
    let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u32;
    let Rgba { r, g, b, a } = color;
    let mut hex = format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b));
    if a < 1.0 {
        hex += &format!("{:02x}", byte(a));
    }
    hex
}

/// Hue in degrees; saturation, value and alpha 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub a: f32,
}

impl Hsv {
    pub fn from_hex(hex: &str) -> Option<Self> {
        let Rgba { r, g, b, a } = parse_hex(hex)?;
        let max = r.max(g).max(b);
        let d = max - r.min(g).min(b);
        let sixths = if d == 0.0 {
            0.0
        } else if max == r {
            (g - b) / d
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        Some(Self {
            h: (sixths * 60.0).rem_euclid(360.0),
            s: if max > 0.0 { d / max } else { 0.0 },
            v: max,
            a,
        })
    }

    pub fn color(self) -> Rgba {
        let channel = |n: f32| {
            let k = (n + self.h / 60.0) % 6.0;
            self.v - self.v * self.s * k.min(4.0 - k).clamp(0.0, 1.0)
        };
        Rgba {
            r: channel(5.0),
            g: channel(3.0),
            b: channel(1.0),
            a: self.a,
        }
    }

    pub fn to_hex(self) -> String {
        format_hex(self.color())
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
    fn hex_reads_and_writes_every_length() {
        let round = |hex: &str| parse_hex(hex).map(format_hex);
        assert_eq!(round(" #7C5CFF ").as_deref(), Some("#7c5cff"));
        assert_eq!(round("0f0").as_deref(), Some("#00ff00"));
        assert_eq!(round("#f008").as_deref(), Some("#ff000088"));
        assert_eq!(round("#ff0000ff").as_deref(), Some("#ff0000"));
        assert_eq!(round("green"), None);
        assert_eq!(round("#12345"), None);
        for hex in ["#7c5cff", "#2bb3a3", "#000000", "#ffffff", "#ef5a7a"] {
            assert_eq!(Hsv::from_hex(hex).unwrap().to_hex(), hex);
            assert_eq!(Oklch::from_hex(hex).unwrap().to_hex(), hex);
        }
        let hue = Oklch::from_hex("#7c5cff").unwrap().h.round();
        assert_eq!(hue, 286.0);
        assert_eq!(Oklch::from_hex("#808080").unwrap().h, 0.0);
    }

    #[test]
    fn white_and_black_round_trip() {
        let w: Rgba = Oklch::new(1.0, 0.0, 0.0).color(1.0).into();
        assert!((w.r - 1.0).abs() < 1e-3 && (w.g - 1.0).abs() < 1e-3 && (w.b - 1.0).abs() < 1e-3);
        let k: Rgba = Oklch::new(0.0, 0.0, 0.0).color(1.0).into();
        assert!(k.r.abs() < 1e-3);
    }
}
