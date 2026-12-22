//! Where a chart's marks go.

use std::ops::Range;

use gpui::{PathBuilder, Pixels, Point, point, px};

pub(super) const TOP: f32 = 12.0;
const RIGHT: f32 = 8.0;
const BOTTOM: f32 = 26.0;
/// The axis labels' size.
pub(super) const TICK: f32 = 11.0;

pub(super) type At = (f32, f32);

/// Round tick values covering `min` to `max`: 0, 5k, 10k, never 0, 3,127, 6,254.
pub fn nice_ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    let (min, max) = match (min, max) {
        (0.0, 0.0) => (0.0, 1.0),
        (min, max) if min == max => (min.min(0.0), max.max(0.0)),
        range => range,
    };
    let raw = (max - min) / count as f64;
    let magnitude = 10f64.powf(raw.log10().floor());
    let step = magnitude
        * match raw / magnitude {
            e if e >= 7.5 => 10.0,
            e if e >= 3.5 => 5.0,
            e if e >= 1.5 => 2.0,
            _ => 1.0,
        };
    let (lo, hi) = ((min / step).floor() as i64, (max / step).ceil() as i64);
    (lo..=hi)
        // To 12 digits: 0.3, not 0.30000000000000004.
        .map(|i| format!("{:.11e}", i as f64 * step).parse().unwrap_or(0.0))
        .collect()
}

/// The plot, `width` wide: what every mark, the crosshair and the tooltip are placed by.
#[derive(Clone)]
pub(super) struct Plot {
    pub ticks: Vec<f64>,
    pub left: f32,
    pub width: f32,
    pub height: f32,
    pub step: f32,
    /// With bars each row has a band; without, points run edge to edge.
    pub banded: bool,
    /// How many series of bars there are, and how wide a bar is.
    bars: usize,
    pub bar: f32,
    rows: usize,
}

impl Plot {
    pub fn new(
        (width, height): (f32, f32),
        rows: usize,
        bars: usize,
        ticks: Vec<f64>,
        longest_tick: usize,
    ) -> Self {
        let left = (longest_tick as f32 * TICK * 0.62).ceil() + 10.0;
        let width = (width - left - RIGHT).max(0.0);
        let banded = bars > 0 || rows == 1;
        let step = match rows {
            0 => 0.0,
            n if banded => width / n as f32,
            n => width / (n - 1) as f32,
        };
        let bar = if bars > 0 {
            (step * 0.72 / bars as f32 - 2.0).clamp(2.0, 24.0)
        } else {
            0.0
        };
        Self {
            ticks,
            left,
            width,
            height: (height - TOP - BOTTOM).max(0.0),
            step,
            banded,
            bars,
            bar,
            rows,
        }
    }

    pub fn x(&self, row: usize) -> f32 {
        let along = row as f32 + if self.banded { 0.5 } else { 0.0 };
        self.left + along * self.step
    }

    pub fn y(&self, value: f64) -> f32 {
        let (lo, hi) = self.range();
        let share = if hi == lo {
            0.5
        } else {
            (hi - value) / (hi - lo)
        };
        TOP + share as f32 * self.height
    }

    fn range(&self) -> (f64, f64) {
        (self.ticks[0], self.ticks[self.ticks.len() - 1])
    }

    /// Where bars and fills stand: at zero, or the end nearest it.
    pub fn base(&self) -> f32 {
        let (lo, hi) = self.range();
        self.y(lo.max(0.0).min(hi))
    }

    /// Where a row's bar of the `k`th series starts.
    pub fn bar_x(&self, row: usize, k: usize) -> f32 {
        let each = self.bar + 2.0;
        self.x(row) - (self.bars as f32 * each - 2.0) / 2.0 + k as f32 * each
    }

    /// The row at `x`.
    pub fn row_at(&self, x: f32) -> Option<usize> {
        if self.rows == 0 || self.step == 0.0 {
            return None;
        }
        let along = (x - self.left) / self.step;
        let row = if self.banded {
            along.floor()
        } else {
            (along + 0.5).floor()
        };
        Some((row.max(0.0) as usize).min(self.rows - 1))
    }

    /// Every how many rows a label fits without touching the next.
    pub fn label_every(&self, longest: usize) -> usize {
        let widest = longest.max(1) as f32 * TICK * 0.6 + 12.0;
        if self.step > 0.0 {
            ((widest / self.step).ceil() as usize).max(1)
        } else {
            1
        }
    }
}

/// The places of consecutive values: a missing one breaks them.
pub(super) fn runs<T>(items: &[Option<T>]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for i in (0..items.len()).filter(|&i| items[i].is_some()) {
        match runs.last_mut() {
            Some(run) if run.end == i => run.end = i + 1,
            _ => runs.push(i..i + 1),
        }
    }
    runs
}

/// A line through points: straight between them, or a smooth one that never overshoots them
/// (monotone cubic).
pub(super) struct Curve {
    points: Vec<At>,
    /// The slope at each point, for a smooth one.
    slopes: Option<Vec<f32>>,
}

impl Curve {
    pub fn new(points: Vec<At>, smooth: bool) -> Self {
        let n = points.len();
        let slopes = (smooth && n > 2).then(|| {
            let widths: Vec<_> = points.windows(2).map(|p| p[1].0 - p[0].0).collect();
            let rises = points.windows(2).map(|p| p[1].1 - p[0].1);
            let m: Vec<_> = rises.zip(&widths).map(|(rise, dx)| rise / dx).collect();
            let slope = |i: usize| match i {
                0 => m[0],
                i if i == n - 1 => m[n - 2],
                i if m[i - 1] * m[i] <= 0.0 => 0.0,
                i => {
                    let (a, b) = (widths[i - 1], widths[i]);
                    3.0 * (a + b) / ((2.0 * b + a) / m[i - 1] + (b + 2.0 * a) / m[i])
                }
            };
            (0..n).map(slope).collect()
        });
        Self { points, slopes }
    }

    pub fn ends(&self) -> (At, At) {
        (self.points[0], self.points[self.points.len() - 1])
    }

    /// Each stretch: its control points and end.
    fn stretches(&self) -> impl Iterator<Item = [At; 4]> {
        self.points.windows(2).enumerate().map(|(i, p)| {
            let (a, b) = (p[0], p[1]);
            let third = (b.0 - a.0) / 3.0;
            let slope = |j: usize| match &self.slopes {
                Some(slopes) => slopes[j],
                None => (b.1 - a.1) / (b.0 - a.0),
            };
            [
                a,
                (a.0 + third, a.1 + slope(i) * third),
                (b.0 - third, b.1 - slope(i + 1) * third),
                b,
            ]
        })
    }

    pub fn trace(&self, path: &mut PathBuilder, origin: Point<Pixels>) {
        let to = |(x, y): At| origin + point(px(x), px(y));
        path.move_to(to(self.points[0]));
        if self.points.len() == 1 {
            path.line_to(to(self.points[0]));
        }
        for [_, a, b, end] in self.stretches() {
            if self.slopes.is_some() {
                path.cubic_bezier_to(to(end), to(a), to(b));
            } else {
                path.line_to(to(end));
            }
        }
    }

    pub fn length(&self) -> f32 {
        const PIECES: usize = 16;
        let stretches = self.stretches().map(|[a, b, c, d]| {
            let at = |t: f32| {
                let s = 1.0 - t;
                let mix = |a: f32, b: f32, c: f32, d: f32| {
                    s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d
                };
                (mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1))
            };
            let points: Vec<At> = (0..=PIECES).map(|i| at(i as f32 / PIECES as f32)).collect();
            let pieces = points.windows(2);
            let long = pieces.map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1));
            long.sum::<f32>()
        });
        stretches.sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_round_and_cover_the_values() {
        assert_eq!(
            nice_ticks(0.0, 112_000.0, 5),
            [0.0, 20e3, 40e3, 60e3, 80e3, 100e3, 120e3]
        );
        assert_eq!(nice_ticks(0.0, 0.0, 5), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
        assert_eq!(
            nice_ticks(-3.0, 4.0, 5),
            [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0]
        );
        assert_eq!(nice_ticks(5.0, 5.0, 5), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    }

    #[test]
    fn a_gap_breaks_a_run() {
        let runs = runs(&[None, Some(1), Some(2), None, Some(3)]);
        assert_eq!(runs, [1..3, 4..5]);
    }

    #[test]
    fn a_curve_does_not_overshoot() {
        let curve = Curve::new(vec![(0.0, 0.0), (10.0, 10.0), (20.0, 10.0)], true);
        assert_eq!(curve.slopes, Some(vec![1.0, 0.0, 0.0]));
        let line = Curve::new(vec![(0.0, 0.0), (3.0, 4.0)], true);
        assert!((line.length() - 5.0).abs() < 1e-4);
    }
}
