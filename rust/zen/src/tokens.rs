// Generated from tokens/ by scripts/generate.mjs; don't edit.
use gpui::{Hsla, hsla, rgb};

use crate::{Oklch, Shadow};

/// Zen's design tokens (tokens/zen.tokens.json): one field per token, as web/packages/variables.css has one custom property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    /// --radius (px)
    pub radius: f32,
    /// --background
    pub background: Oklch,
    /// --foreground
    pub foreground: Oklch,
    /// --card
    pub card: Oklch,
    /// --card-foreground
    pub card_foreground: Oklch,
    /// --popover
    pub popover: Oklch,
    /// --popover-foreground
    pub popover_foreground: Oklch,
    /// --primary: violet
    pub primary: Oklch,
    /// --primary-foreground
    pub primary_foreground: Oklch,
    /// --secondary
    pub secondary: Oklch,
    /// --secondary-foreground
    pub secondary_foreground: Oklch,
    /// --muted
    pub muted: Oklch,
    /// --muted-foreground
    pub muted_foreground: Oklch,
    /// --accent
    pub accent: Oklch,
    /// --accent-foreground
    pub accent_foreground: Oklch,
    /// --destructive
    pub destructive: Oklch,
    /// --destructive-foreground
    pub destructive_foreground: Oklch,
    /// --border
    pub border: Oklch,
    /// --input
    pub input: Oklch,
    /// --ring
    pub ring: Oklch,
    /// --glow
    pub glow: Oklch,
    /// --glow-2: analogous, a little further round the wheel
    pub glow_2: Oklch,
    /// --glow-strength: 0 turns every glow off
    pub glow_strength: f32,
    /// --glow-trail (ms): How far the pointer light trails the pointer, as one light for every glow Backdrop drives; 0ms (the default) follows exactly.
    pub glow_trail: f32,
    /// --glow-k: The glow strength the component halos were tuned at: --glow-k is glow-strength over this.
    pub glow_tuned_at: f32,
    /// --tint: Ink for translucent overlays (hairlines, glass fills, hover tints), used with an alpha: white on dark, deep violet-grey on light.
    pub tint: Oklch,
    /// --zen-control-edge
    pub zen_control_edge: f32,
    /// --zen-control-edge-hover
    pub zen_control_edge_hover: f32,
    /// --zen-placeholder
    pub zen_placeholder: f32,
    /// --zen-thumb-off
    pub zen_thumb_off: Hsla,
    /// --glass-shadow
    pub glass_shadow: Shadow,
    /// --popup-shadow
    pub popup_shadow: Shadow,
    /// --toast-shadow
    pub toast_shadow: Shadow,
    /// --backdrop-scrim
    pub backdrop_scrim: Hsla,
    /// --topo-strength
    pub topo_strength: f32,
    /// --chart-1
    pub chart_1: Hsla,
    /// --chart-2
    pub chart_2: Hsla,
    /// --chart-3
    pub chart_3: Hsla,
    /// --chart-4
    pub chart_4: Hsla,
    /// --chart-5
    pub chart_5: Hsla,
    /// --chart-6
    pub chart_6: Hsla,
    /// --chart-7
    pub chart_7: Hsla,
    /// --chart-8
    pub chart_8: Hsla,
}

impl Tokens {
    /// --glow-k: halos tuned at the default strength scale with glow-strength, so 0 turns them off too.
    pub fn glow_k(&self) -> f32 {
        self.glow_strength / self.glow_tuned_at
    }

    pub fn dark() -> Self {
        Self {
            radius: 10.0,
            background: Oklch::new(0.155, 0.014, 295.0),
            foreground: Oklch::new(0.97, 0.004, 295.0),
            card: Oklch::new(0.195, 0.014, 295.0),
            card_foreground: Oklch::new(0.97, 0.004, 295.0),
            popover: Oklch::new(0.21, 0.014, 295.0),
            popover_foreground: Oklch::new(0.97, 0.004, 295.0),
            primary: Oklch::new(0.72, 0.13, 295.0),
            primary_foreground: Oklch::new(0.17, 0.03, 295.0),
            secondary: Oklch::new(0.25, 0.014, 295.0),
            secondary_foreground: Oklch::new(0.97, 0.004, 295.0),
            muted: Oklch::new(0.235, 0.014, 295.0),
            muted_foreground: Oklch::new(0.72, 0.021, 295.0),
            accent: Oklch::new(0.3, 0.046, 295.0),
            accent_foreground: Oklch::new(0.88, 0.065, 295.0),
            destructive: Oklch::new(0.64, 0.2, 25.0),
            destructive_foreground: Oklch::new(0.13, 0.02, 25.0),
            border: Oklch::new(0.28, 0.021, 295.0),
            input: Oklch::new(0.28, 0.021, 295.0),
            ring: Oklch::new(0.72, 0.13, 295.0),
            glow: Oklch::new(0.7, 0.13, 295.0),
            glow_2: Oklch::new(0.72, 0.098, 325.0),
            glow_strength: 0.55,
            glow_trail: 0.0,
            glow_tuned_at: 0.55,
            tint: Oklch::new(1.0, 0.0, 0.0),
            zen_control_edge: 0.35,
            zen_control_edge_hover: 0.5,
            zen_placeholder: 0.8,
            zen_thumb_off: Oklch::new(1.0, 0.0, 0.0).color(0.7),
            glass_shadow: Shadow {
                x: 0.0,
                y: 10.0,
                blur: 40.0,
                spread: -12.0,
                color: hsla(0.0, 0.0, 0.0, 0.6),
            },
            popup_shadow: Shadow {
                x: 0.0,
                y: 20.0,
                blur: 60.0,
                spread: -20.0,
                color: hsla(0.0, 0.0, 0.0, 0.8),
            },
            toast_shadow: Shadow {
                x: 0.0,
                y: 18.0,
                blur: 50.0,
                spread: -20.0,
                color: Oklch::new(0.0, 0.0, 0.0).color(0.8),
            },
            backdrop_scrim: Oklch::new(0.0, 0.0, 0.0).color(0.5),
            topo_strength: 0.55,
            chart_1: Hsla::from(rgb(0x3987E5)),
            chart_2: Hsla::from(rgb(0xD95926)),
            chart_3: Hsla::from(rgb(0x199E70)),
            chart_4: Hsla::from(rgb(0xC98500)),
            chart_5: Hsla::from(rgb(0xD55181)),
            chart_6: Hsla::from(rgb(0x008300)),
            chart_7: Hsla::from(rgb(0x9085E9)),
            chart_8: Hsla::from(rgb(0xE66767)),
        }
    }

    pub fn light() -> Self {
        Self {
            radius: 10.0,
            background: Oklch::new(0.985, 0.006, 295.0),
            foreground: Oklch::new(0.21, 0.02, 295.0),
            card: Oklch::new(1.0, 0.0, 0.0),
            card_foreground: Oklch::new(0.21, 0.02, 295.0),
            popover: Oklch::new(1.0, 0.0, 0.0),
            popover_foreground: Oklch::new(0.21, 0.02, 295.0),
            primary: Oklch::new(0.48, 0.195, 295.0),
            primary_foreground: Oklch::new(0.985, 0.0, 0.0),
            secondary: Oklch::new(0.955, 0.008, 295.0),
            secondary_foreground: Oklch::new(0.21, 0.02, 295.0),
            muted: Oklch::new(0.96, 0.007, 295.0),
            muted_foreground: Oklch::new(0.5, 0.021, 295.0),
            accent: Oklch::new(0.95, 0.033, 295.0),
            accent_foreground: Oklch::new(0.42, 0.117, 295.0),
            destructive: Oklch::new(0.55, 0.22, 25.0),
            destructive_foreground: Oklch::new(0.985, 0.0, 0.0),
            border: Oklch::new(0.91, 0.011, 295.0),
            input: Oklch::new(0.91, 0.011, 295.0),
            ring: Oklch::new(0.48, 0.195, 295.0),
            glow: Oklch::new(0.62, 0.182, 295.0),
            glow_2: Oklch::new(0.65, 0.137, 325.0),
            glow_strength: 0.4,
            glow_trail: 0.0,
            glow_tuned_at: 0.4,
            tint: Oklch::new(0.21, 0.02, 295.0),
            zen_control_edge: 0.5,
            zen_control_edge_hover: 0.65,
            zen_placeholder: 1.0,
            zen_thumb_off: Oklch::new(0.21, 0.02, 295.0).color(0.5),
            glass_shadow: Shadow {
                x: 0.0,
                y: 10.0,
                blur: 30.0,
                spread: -14.0,
                color: Oklch::new(0.3, 0.05, 295.0).color(0.25),
            },
            popup_shadow: Shadow {
                x: 0.0,
                y: 20.0,
                blur: 50.0,
                spread: -20.0,
                color: Oklch::new(0.3, 0.05, 295.0).color(0.35),
            },
            toast_shadow: Shadow {
                x: 0.0,
                y: 18.0,
                blur: 50.0,
                spread: -20.0,
                color: Oklch::new(0.3, 0.05, 295.0).color(0.35),
            },
            backdrop_scrim: Oklch::new(0.21, 0.02, 295.0).color(0.3),
            topo_strength: 0.55,
            chart_1: Hsla::from(rgb(0x2A78D6)),
            chart_2: Hsla::from(rgb(0xEB6834)),
            chart_3: Hsla::from(rgb(0x1BAF7A)),
            chart_4: Hsla::from(rgb(0xEDA100)),
            chart_5: Hsla::from(rgb(0xE87BA4)),
            chart_6: Hsla::from(rgb(0x008300)),
            chart_7: Hsla::from(rgb(0x4A3AA7)),
            chart_8: Hsla::from(rgb(0xE34948)),
        }
    }
}
