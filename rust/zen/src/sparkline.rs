use std::time::Instant;

use gpui::{
    App, Bounds, ContentMask, ElementId, IntoElement, LineCap, LineJoin, PathBuilder, PathStyle,
    Pixels, Point, RenderOnce, Role, StrokeOptions, StyleRefinement, Window, canvas, cubic_bezier,
    div, linear_color_stop, linear_gradient, point, prelude::*, px,
};

use crate::{ActiveLocale, ActiveTheme, ease, seen_since};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SparklineTone {
    /// The accent.
    #[default]
    Default,
    Negative,
    Muted,
}

/// A small line of how a number has moved, with no axes: for beside a figure. Size it with the
/// style (96 × 32 by default); it draws itself in when first on screen. A value that isn't a
/// number (NaN, infinite) is a gap in the line.
#[derive(IntoElement)]
pub struct Sparkline {
    id: ElementId,
    values: Vec<f64>,
    area: bool,
    tone: SparklineTone,
    style: StyleRefinement,
}

impl Sparkline {
    pub fn new(id: impl Into<ElementId>, values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            id: id.into(),
            values: values.into_iter().collect(),
            area: true,
            tone: SparklineTone::Default,
            style: StyleRefinement::default(),
        }
    }

    /// A soft fill under the line (on by default).
    pub fn area(mut self, area: bool) -> Self {
        self.area = area;
        self
    }

    pub fn tone(mut self, tone: SparklineTone) -> Self {
        self.tone = tone;
        self
    }
}

impl Styled for Sparkline {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The runs of points between gaps, in the 100 × 40 box the line is drawn in.
fn runs(values: &[f64]) -> Vec<Vec<(f32, f32)>> {
    let numbers: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let min = numbers.iter().copied().fold(f64::INFINITY, f64::min);
    let max = numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = if max - min == 0.0 { 1.0 } else { max - min };
    let last = (values.len() - 1) as f64;
    let mut runs = vec![Vec::new()];
    for (i, v) in values.iter().enumerate() {
        if v.is_finite() {
            let x = i as f64 / last * 100.0;
            let y = 38.0 - (v - min) / span * 36.0;
            runs.last_mut().unwrap().push((x as f32, y as f32));
        } else if !runs.last().unwrap().is_empty() {
            runs.push(Vec::new());
        }
    }
    runs.retain(|run| !run.is_empty());
    runs
}

impl RenderOnce for Sparkline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let values = || self.values.iter().filter(|v| v.is_finite());
        let (first, last) = (values().next(), values().last());
        let said = first.zip(last).map(|(first, last)| {
            let (first, last) = (first.to_string(), last.to_string());
            cx.locale().messages.from_to(&first, &last)
        });
        let mut line = div()
            .id((self.id.clone(), "line"))
            .when_some(said, |line, said| line.role(Role::Image).aria_label(said))
            .relative()
            .w(px(96.0))
            .h(px(32.0))
            .min_w_0()
            .flex_none();
        line.style().refine(&self.style);
        if self.values.iter().filter(|v| v.is_finite()).count() < 2 {
            return line.into_any_element();
        }
        let color = match self.tone {
            SparklineTone::Default => t.primary,
            SparklineTone::Negative => t.destructive,
            SparklineTone::Muted => t.muted_foreground,
        };
        let runs = runs(&self.values);
        let area = self.area;
        let (since, probe) = seen_since(self.id, window, cx);
        let reduced = cx.reduce_motion();
        let elapsed = |ms: f32| match since {
            _ if reduced => 1.0,
            Some(start) => {
                (Instant::now().duration_since(start).as_secs_f32() * 1000.0 / ms).min(1.0)
            }
            None => 0.0,
        };
        let (draw, fade) = (elapsed(900.0), elapsed(800.0));
        if since.is_some() && (draw < 1.0 || fade < 1.0) {
            window.request_animation_frame();
        }
        let draw = cubic_bezier(0.3, 0.7, 0.2, 1.0)(draw);
        let fade = ease::css_out()(fade);
        line.child(probe)
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        let to = |(x, y): (f32, f32)| -> Point<Pixels> {
                            point(
                                bounds.origin.x + bounds.size.width * (x / 100.0),
                                bounds.origin.y + bounds.size.height * (y / 40.0),
                            )
                        };
                        if area && fade > 0.0 {
                            let mut area = PathBuilder::fill();
                            for run in &runs {
                                area.move_to(to(run[0]));
                                for &p in &run[1..] {
                                    area.line_to(to(p));
                                }
                                area.line_to(to((run[run.len() - 1].0, 40.0)));
                                area.line_to(to((run[0].0, 40.0)));
                                area.close();
                            }
                            if let Ok(area) = area.build() {
                                // Down the area's own box, as SVG's objectBoundingBox.
                                window.paint_path(
                                    area,
                                    linear_gradient(
                                        180.0,
                                        linear_color_stop(color.color(0.25 * fade), 0.0),
                                        linear_color_stop(color.color(0.0), 1.0),
                                    ),
                                );
                            }
                        }
                        if draw <= 0.0 {
                            return;
                        }
                        // Revealed from the left: its points only go rightwards.
                        let reveal = Bounds::from_corners(
                            point(bounds.left() - px(1.0), bounds.top() - px(100.0)),
                            point(
                                bounds.left() - px(1.0) + (bounds.size.width + px(2.0)) * draw,
                                bounds.bottom() + px(100.0),
                            ),
                        );
                        window.with_content_mask(Some(ContentMask { bounds: reveal }), |window| {
                            let mut stroke = PathBuilder::stroke(px(2.0)).with_style(
                                PathStyle::Stroke(StrokeOptions {
                                    line_width: 2.0,
                                    line_cap: LineCap::Round,
                                    line_join: LineJoin::Round,
                                    ..StrokeOptions::default()
                                }),
                            );
                            for run in &runs {
                                stroke.move_to(to(run[0]));
                                for &p in &run[1..] {
                                    stroke.line_to(to(p));
                                }
                            }
                            if let Ok(stroke) = stroke.build() {
                                window.paint_path(stroke, color.color(1.0));
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }
}
