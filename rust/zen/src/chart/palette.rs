use gpui::Hsla;

use crate::Tokens;

/// Where a chart's colours come from when a series or part doesn't give its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartPalette {
    /// The categorical palette: eight distinct hues.
    #[default]
    Chart,
    /// Shades of the theme's two glow colours, from the first to the second and deepening towards
    /// the background, for a chart in the theme's own colours (parts of one whole).
    Glow,
}

impl ChartPalette {
    /// The `i`th (from 0) of `n` colours: what a chart draws its `i`th series or part in, for a
    /// legend of your own beside it.
    pub fn color(self, i: usize, n: usize, t: &Tokens) -> Hsla {
        if self == Self::Chart {
            let colors = [
                t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5, t.chart_6, t.chart_7,
                t.chart_8,
            ];
            return colors[i.min(7)];
        }
        let along = if n <= 1 {
            0.0
        } else {
            i as f32 / (n - 1) as f32
        };
        let share = |most: f32| (along * most).round() / 100.0;
        t.glow
            .mix(t.glow_2, share(100.0))
            .mix(t.background, share(45.0))
            .color(1.0)
    }
}
