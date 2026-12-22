//! A few inputs that make every colour token, as the web library's theme engine has them.

use crate::{Oklch, Tokens};

/// An enum of choices with the ids the web library stores them by.
macro_rules! choices {
    ($(#[$about:meta])* $name:ident { $($(#[$default:tt])? $choice:ident = $id:literal),+ $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$default])? $choice),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$choice),+];

            /// What it's stored as, on the web too.
            pub fn id(self) -> &'static str {
                match self {
                    $(Self::$choice => $id),+
                }
            }

            pub fn from_id(id: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|choice| choice.id() == id)
            }
        }
    };
}

choices! {
    /// How colourful the accent is.
    Intensity { Mono = "mono", Muted = "muted", #[default] Balanced = "balanced", Vivid = "vivid" }
}

choices! {
    /// Neutral greys, or greys faintly tinted with the accent hue.
    ThemeTint { Neutral = "neutral", #[default] Tinted = "tinted" }
}

choices! {
    ThemeContrast { #[default] Standard = "standard", High = "high" }
}

choices! {
    ThemeGlow { Off = "off", #[default] Soft = "soft", Bright = "bright" }
}

choices! {
    /// Strength of the Backdrop's pattern (contours or dots).
    Topography { Off = "off", #[default] Subtle = "subtle", Visible = "visible" }
}

choices! {
    ThemePreset {
        #[default] Violet = "violet",
        Ocean = "ocean",
        Teal = "teal",
        Forest = "forest",
        Amber = "amber",
        Rose = "rose",
        Graphite = "graphite",
    }
}

impl ThemePreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Violet => "Violet",
            Self::Ocean => "Ocean",
            Self::Teal => "Teal",
            Self::Forest => "Forest",
            Self::Amber => "Amber",
            Self::Rose => "Rose",
            Self::Graphite => "Graphite",
        }
    }

    fn inputs(self) -> (f32, Intensity, ThemeTint) {
        use {Intensity::*, ThemeTint::*};
        match self {
            Self::Violet => (295.0, Balanced, Tinted),
            Self::Ocean => (250.0, Balanced, Tinted),
            Self::Teal => (195.0, Balanced, Tinted),
            Self::Forest => (150.0, Muted, Tinted),
            Self::Amber => (75.0, Balanced, Neutral),
            Self::Rose => (15.0, Muted, Neutral),
            Self::Graphite => (270.0, Mono, Neutral),
        }
    }
}

/// What a [`Theme`](crate::Theme) is made from. Lightness is fixed per UI role and these only move
/// hue and chroma, so contrast holds for any colour. The default is Zen's violet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeSettings {
    /// None for a custom theme.
    pub preset: Option<ThemePreset>,
    /// An OKLCH angle, 0 to 359.
    pub hue: f32,
    pub intensity: Intensity,
    pub tint: ThemeTint,
    pub contrast: ThemeContrast,
    pub glow: ThemeGlow,
    pub topography: Topography,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        ThemePreset::default().into()
    }
}

impl From<ThemePreset> for ThemeSettings {
    fn from(preset: ThemePreset) -> Self {
        let (hue, intensity, tint) = preset.inputs();
        Self {
            preset: Some(preset),
            hue,
            intensity,
            tint,
            contrast: ThemeContrast::default(),
            glow: ThemeGlow::default(),
            topography: Topography::default(),
        }
    }
}

impl ThemeSettings {
    /// A preset's colours, keeping the other settings.
    pub fn preset(self, preset: ThemePreset) -> Self {
        Self {
            contrast: self.contrast,
            glow: self.glow,
            topography: self.topography,
            ..preset.into()
        }
    }

    /// Another hue, which makes it a custom theme.
    pub fn hue(self, hue: f32) -> Self {
        Self {
            preset: None,
            hue,
            ..self
        }
    }

    /// Another intensity, which makes it a custom theme.
    pub fn intensity(self, intensity: Intensity) -> Self {
        Self {
            preset: None,
            intensity,
            ..self
        }
    }

    /// Other greys, which makes it a custom theme.
    pub fn tint(self, tint: ThemeTint) -> Self {
        Self {
            preset: None,
            tint,
            ..self
        }
    }

    pub fn contrast(self, contrast: ThemeContrast) -> Self {
        Self { contrast, ..self }
    }

    pub fn glow(self, glow: ThemeGlow) -> Self {
        Self { glow, ..self }
    }

    pub fn topography(self, topography: Topography) -> Self {
        Self { topography, ..self }
    }

    /// Its colours over Zen's own tokens.
    pub fn tokens(self, dark: bool) -> Tokens {
        let h = f64::from(self.hue);
        let c = match self.intensity {
            Intensity::Mono => 0.012,
            Intensity::Muted => 0.07,
            Intensity::Balanced => 0.13,
            Intensity::Vivid => 0.19,
        };
        let mono = self.intensity == Intensity::Mono;
        let tint_c = match self.tint {
            ThemeTint::Tinted => f64::min(0.014, c * 0.12),
            ThemeTint::Neutral => 0.003,
        };
        let n = |l: f64, extra: f64| oklch(l, tint_c * extra, h);
        let hi = |high: f64, standard: f64| match self.contrast {
            ThemeContrast::High => high,
            ThemeContrast::Standard => standard,
        };
        let or_mono = |grey: f64, colour: f64| if mono { grey } else { colour };
        let glow_strength = |soft: f32, bright: f32| match self.glow {
            ThemeGlow::Off => 0.0,
            ThemeGlow::Soft => soft,
            ThemeGlow::Bright => bright,
        };
        let topo_strength = match self.topography {
            Topography::Off => 0.0,
            Topography::Subtle => 0.55,
            Topography::Visible => 1.0,
        };
        let white = oklch(1.0, 0.0, 0.0);

        if dark {
            let base = Tokens::dark();
            let foreground = oklch(0.97, 0.004, h);
            let edge = n(hi(0.4, 0.28), 1.5);
            return Tokens {
                background: n(hi(0.13, 0.155), 1.0),
                foreground,
                card: n(hi(0.17, 0.195), 1.0),
                card_foreground: foreground,
                popover: n(hi(0.18, 0.21), 1.0),
                popover_foreground: foreground,
                secondary: n(0.25, 1.0),
                secondary_foreground: foreground,
                muted: n(0.235, 1.0),
                muted_foreground: n(hi(0.84, 0.72), 1.5),
                border: edge,
                input: edge,
                primary: oklch(or_mono(0.88, 0.72), c, h),
                primary_foreground: oklch(or_mono(0.2, 0.17), or_mono(0.01, 0.03), h),
                accent: oklch(0.3, c * 0.35, h),
                accent_foreground: oklch(0.88, c * 0.5, h),
                ring: oklch(0.72, c, h),
                destructive: oklch(0.64, 0.2, 25.0),
                destructive_foreground: oklch(0.13, 0.02, 25.0),
                glow: oklch(0.7, or_mono(0.02, c), h),
                glow_2: oklch(0.72, or_mono(0.02, c * 0.75), h + 30.0),
                tint: white,
                glow_strength: glow_strength(base.glow_tuned_at, 1.0),
                topo_strength,
                ..base
            };
        }

        let base = Tokens::light();
        let foreground = oklch(hi(0.16, 0.21), 0.02, h);
        let edge = n(hi(0.78, 0.91), 0.8);
        let primary = oklch(
            or_mono(0.3, 0.48),
            or_mono(0.02, f64::min(0.22, c * 1.5)),
            h,
        );
        Tokens {
            background: n(hi(0.995, 0.985), 0.4),
            foreground,
            card: white,
            card_foreground: foreground,
            popover: white,
            popover_foreground: foreground,
            secondary: n(0.955, 0.6),
            secondary_foreground: oklch(0.21, 0.02, h),
            muted: n(0.96, 0.5),
            muted_foreground: n(hi(0.42, 0.5), 1.5),
            border: edge,
            input: edge,
            primary,
            primary_foreground: oklch(0.985, 0.0, 0.0),
            accent: oklch(0.95, or_mono(0.005, c * 0.25), h),
            accent_foreground: oklch(0.42, or_mono(0.02, f64::min(0.16, c * 0.9)), h),
            ring: primary,
            destructive: oklch(0.55, 0.22, 25.0),
            destructive_foreground: oklch(0.985, 0.0, 0.0),
            glow: oklch(0.62, or_mono(0.02, f64::min(0.2, c * 1.4)), h),
            glow_2: oklch(0.65, or_mono(0.02, c * 1.05), h + 30.0),
            tint: oklch(0.21, 0.02, h),
            glow_strength: glow_strength(base.glow_tuned_at, 0.8),
            topo_strength,
            ..base
        }
    }
}

/// Rounded as the web writes them, in f64 as JavaScript counts, so both show the same colour.
fn oklch(l: f64, c: f64, h: f64) -> Oklch {
    let round = |n: f64, k: f64| ((n * k + 0.5).floor() / k) as f32;
    Oklch::new(
        round(l, 1000.0),
        round(c, 1000.0),
        round(h.rem_euclid(360.0), 10.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every() -> Vec<ThemeSettings> {
        let mut all: Vec<ThemeSettings> = ThemePreset::ALL.iter().map(|&p| p.into()).collect();
        for hue in (0..360).step_by(15) {
            for &intensity in Intensity::ALL {
                for &contrast in ThemeContrast::ALL {
                    for &tint in ThemeTint::ALL {
                        all.push(
                            ThemeSettings::default()
                                .hue(hue as f32)
                                .intensity(intensity)
                                .contrast(contrast)
                                .tint(tint),
                        );
                    }
                }
            }
        }
        all
    }

    fn contrast(a: Oklch, b: Oklch) -> f32 {
        let luminance = |x: Oklch| {
            let [r, g, b] = x.linear().map(|channel| channel.clamp(0.0, 1.0));
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_default_is_zens_tokens() {
        assert_eq!(ThemeSettings::default().tokens(true), Tokens::dark());
        assert_eq!(ThemeSettings::default().tokens(false), Tokens::light());
    }

    #[test]
    fn readable_for_every_preset_and_hue() {
        for theme in every() {
            for dark in [true, false] {
                let t = theme.tokens(dark);
                for (what, fg, bg, least) in [
                    ("text", t.foreground, t.background, 7.0),
                    ("text on cards", t.card_foreground, t.card, 7.0),
                    ("muted on cards", t.muted_foreground, t.card, 4.5),
                    ("muted on muted", t.muted_foreground, t.muted, 4.5),
                    ("primary label", t.primary_foreground, t.primary, 4.5),
                    ("accent label", t.accent_foreground, t.accent, 4.5),
                    ("primary on cards", t.primary, t.card, 4.5),
                    ("destructive on cards", t.destructive, t.card, 3.0),
                    ("focus ring", t.ring, t.background, 3.0),
                ] {
                    let got = contrast(fg, bg);
                    assert!(got >= least, "{what} {got}, dark {dark}: {theme:?}");
                }
            }
        }
    }

    #[test]
    fn presets_set_the_colours_and_edits_make_it_custom() {
        let ocean = ThemeSettings::default()
            .glow(ThemeGlow::Bright)
            .preset(ThemePreset::Ocean);
        assert_eq!((ocean.preset, ocean.hue), (Some(ThemePreset::Ocean), 250.0));
        assert_eq!(ocean.glow, ThemeGlow::Bright);
        assert_eq!(ocean.contrast(ThemeContrast::High).preset, ocean.preset);
        assert_eq!(ocean.hue(200.0).preset, None);
    }

    #[test]
    fn stored_ids_read_back() {
        for &preset in ThemePreset::ALL {
            assert_eq!(ThemePreset::from_id(preset.id()), Some(preset));
        }
        assert_eq!(Intensity::from_id("neon"), None);
    }
}
