//! The page background: slow aurora glows over a faint pattern (contour lines or a dot grid), lit
//! near the pointer, under a vignette. As the web library's Backdrop and Backdrop.kt.

use std::{collections::HashMap, time::Duration};

use gpui::{
    Animation, AnimationExt, App, Background, Bounds, ColorSpace, ContentMask, Div, Global,
    GradientPosition, Hsla, IntoElement, LayerEffects, ParentElement, Pixels, Point, RadialExtent,
    RadialShape, RenderOnce, SharedString, Size, Styled, SvgRaster, Window, black, canvas, div,
    dot_grid, fill, linear_color_stop, point, px, radial_gradient, size, transparent_black, white,
};

use crate::{ActiveTheme, Tokens, pointer::pointer_light};

/// The dots: 1px every 12px.
const DOT_CELL: f32 = 12.0;
const DOT_RADIUS: f32 = 1.0;

/// The aurora's drift (theme.css @keyframes zen-aurora-a/b/c): dx, dy (vmax) and scale at each twelfth.
const AURORA_A: [[f32; 3]; 13] = [
    [0.0, 0.0, 1.0],
    [0.1633, 0.1088, 1.0014],
    [0.6736, 0.449, 1.0056],
    [1.5499, 1.0333, 1.0129],
    [2.7813, 1.8542, 1.0232],
    [4.3059, 2.8706, 1.0359],
    [6.0, 4.0, 1.05],
    [7.6941, 5.1294, 1.0641],
    [9.2187, 6.1458, 1.0768],
    [10.4501, 6.9667, 1.0871],
    [11.3264, 7.551, 1.0944],
    [11.8367, 7.8912, 1.0986],
    [12.0, 8.0, 1.1],
];
const AURORA_B: [[f32; 3]; 13] = [
    [0.0, 0.0, 1.0],
    [-0.1905, -0.0816, 0.9993],
    [-0.7858, -0.3368, 0.9972],
    [-1.8083, -0.775, 0.9935],
    [-3.2448, -1.3906, 0.9884],
    [-5.0236, -2.153, 0.9821],
    [-7.0, -3.0, 0.975],
    [-8.9764, -3.847, 0.9679],
    [-10.7552, -4.6094, 0.9616],
    [-12.1917, -5.225, 0.9565],
    [-13.2142, -5.6632, 0.9528],
    [-13.8095, -5.9184, 0.9507],
    [-14.0, -6.0, 0.95],
];
const AURORA_C: [[f32; 3]; 13] = [
    [0.0, 0.0, 1.0],
    [-0.136, 0.0816, 1.002],
    [-0.5613, 0.3368, 1.0084],
    [-1.2916, 0.775, 1.0194],
    [-2.3177, 1.3906, 1.0348],
    [-3.5883, 2.153, 1.0538],
    [-5.0, 3.0, 1.075],
    [-6.4117, 3.847, 1.0962],
    [-7.6823, 4.6094, 1.1152],
    [-8.7084, 5.225, 1.1306],
    [-9.4387, 5.6632, 1.1416],
    [-9.864, 5.9184, 1.148],
    [-10.0, 6.0, 1.15],
];

/// A clock that every drift repeats within: the alternating aurora periods (2 × 38s, 46s, 52s) and
/// the dots' (2 × 60s), so the loop never jumps.
const DRIFT_LOOP_S: u64 = 681_720;

/// A light's drift `ms` into its animation: `period_s` long, alternating, in `steps` per twelfth
/// (each step 1/6s), between the keyframes.
fn drift(frames: &[[f32; 3]; 13], period_s: u64, steps: f64, ms: f64) -> [f32; 3] {
    let period = period_s as f64 * 1000.0;
    let mut t = (ms % period) / period;
    if (ms / period).floor() as u64 % 2 == 1 {
        t = 1.0 - t;
    }
    let segment = ((t * 12.0).floor() as usize).min(11);
    let local = (((t * 12.0 - segment as f64) * steps).floor() / steps) as f32;
    let (from, to) = (frames[segment], frames[segment + 1]);
    [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * local)
}

/// The background pattern.
#[derive(Clone)]
pub enum Pattern {
    /// A dot grid.
    Dots,
    /// Contour lines: an SVG asset (strokes on transparent), used as the lines' mask, as the web
    /// library's `topoSrc`.
    Contours(SharedString),
}

/// The page background. Put it first in the window, filling it: everything else goes over it.
#[derive(IntoElement)]
pub struct Backdrop {
    pattern: Pattern,
}

impl Backdrop {
    pub fn dots() -> Self {
        Self {
            pattern: Pattern::Dots,
        }
    }

    pub fn contours(path: impl Into<SharedString>) -> Self {
        Self {
            pattern: Pattern::Contours(path.into()),
        }
    }
}

fn circle_glow(radius: f32, at: GradientPosition, color: Hsla) -> Background {
    radial_gradient(
        RadialShape::Circle(px(radius)),
        at,
        &[
            linear_color_stop(color, 0.0),
            linear_color_stop(transparent_black(), 1.0),
        ],
    )
    .color_space(ColorSpace::Oklab)
}

fn layer(background: Background) -> Div {
    div().absolute().inset_0().bg(background)
}

/// The aurora, and the dots with the glow colours drifting through them, `ms` into their drift.
fn drifting(t: &Tokens, pattern: &Pattern, vmax: f32, ms: f64) -> Vec<Div> {
    let v = vmax / 100.0;
    let [adx, ady, a_scale] = drift(&AURORA_A, 38, 19.0, ms);
    let [bdx, bdy, b_scale] = drift(&AURORA_B, 46, 23.0, ms);
    let [cdx, cdy, c_scale] = drift(&AURORA_C, 52, 26.0, ms);
    // Three soft lights in one layer, faded as one: a, then b, then c on top.
    let aurora = div()
        .absolute()
        .inset_0()
        .layer_opacity(0.16 * t.glow_strength)
        .child(layer(circle_glow(
            35.0 * v * a_scale,
            GradientPosition::offset(px((25.0 + adx) * v), px((-13.0 + ady) * v)),
            t.glow.color(0.9),
        )))
        .child(layer(circle_glow(
            35.0 * v * b_scale,
            GradientPosition::fraction(1.0, 1.0).plus(px((-10.0 + bdx) * v), px(bdy * v)),
            t.glow_2.color(0.7),
        )))
        .child(layer(circle_glow(
            22.5 * v * c_scale,
            GradientPosition::fraction(0.4, 0.3).plus(px((22.5 + cdx) * v), px((22.5 + cdy) * v)),
            t.glow.color(0.6),
        )));
    let mut layers = vec![aurora];
    if let Pattern::Dots = pattern {
        // The dots, faint everywhere.
        layers.push(layer(dot_grid(
            t.muted_foreground.color(0.13 * t.topo_strength),
            px(DOT_CELL),
            px(DOT_RADIUS),
            px(DOT_RADIUS),
        )));
        // The glow colours drifting through the dots (60s, alternating, in 360 steps): their
        // images move, the dot mask stays put.
        let period = 60_000.0;
        let mut p = (ms % period) / period;
        if (ms / period).floor() as u64 % 2 == 1 {
            p = 1.0 - p;
        }
        let p = ((p * 360.0).floor() / 360.0) as f32;
        let ambient = |dx: f32, dy: f32, background: Background| {
            div()
                .absolute()
                .left(px(dx * v * p))
                .top(px(dy * v * p))
                .size_full()
                .bg(background)
        };
        let glow = |rx: f32, ry: f32, x: f32, y: f32, color: Hsla| {
            radial_gradient(
                RadialShape::Ellipse(px(rx * v), px(ry * v)),
                GradientPosition::fraction(x, y),
                &[
                    linear_color_stop(color, 0.0),
                    linear_color_stop(transparent_black(), 0.75),
                ],
            )
            .color_space(ColorSpace::Oklab)
        };
        layers.push(
            div()
                .absolute()
                .inset_0()
                .layer_opacity((1.1 * t.topo_strength * t.glow_strength).min(0.6))
                .mask_image(dots_mask())
                .child(ambient(
                    6.0,
                    4.0,
                    glow(60.0, 45.0, 0.15, 0.1, t.glow.color(0.45)),
                ))
                .child(ambient(
                    -6.0,
                    -3.0,
                    glow(55.0, 42.0, 0.9, 0.95, t.glow_2.color(0.4)),
                )),
        );
    }
    layers
}

fn dots_mask() -> Background {
    dot_grid(black(), px(DOT_CELL), px(DOT_RADIUS), px(DOT_RADIUS))
}

/// The contour image's own size, read once per image.
#[derive(Default)]
struct ContourSizes(HashMap<SharedString, Option<Size<f32>>>);

impl Global for ContourSizes {}

/// Where the contour image goes to cover `bounds`, centred, as CSS's `center / cover`.
fn cover(path: &SharedString, bounds: Bounds<Pixels>, cx: &mut App) -> Option<Bounds<Pixels>> {
    let renderer = cx.svg_renderer();
    let source = cx.asset_source().clone();
    let image = *cx
        .default_global::<ContourSizes>()
        .0
        .entry(path.clone())
        .or_insert_with(|| {
            let bytes = source.load(path).ok().flatten()?;
            renderer.parse_svg(&bytes).ok().map(|svg| svg.size())
        });
    let image = image?;
    let scale = (bounds.size.width / px(image.width)).max(bounds.size.height / px(image.height));
    let fitted = size(px(image.width * scale), px(image.height * scale));
    Some(Bounds::new(
        bounds.center() - point(fitted.width / 2.0, fitted.height / 2.0),
        fitted,
    ))
}

/// The light around the pointer, showing through what `lines` paints.
fn light_contours(
    bounds: Bounds<Pixels>,
    at: Point<Pixels>,
    lit: f32,
    t: &Tokens,
    window: &mut Window,
    lines: impl FnOnce(&mut Window),
) {
    const RADIUS: f32 = 420.0;
    const END: f32 = 0.7;
    let local = at - bounds.origin;
    let light = radial_gradient(
        RadialShape::Circle(px(RADIUS)),
        GradientPosition::offset(local.x, local.y),
        &[
            linear_color_stop(t.glow.color(0.9), 0.0),
            linear_color_stop(t.glow_2.color(0.3), 0.45),
            linear_color_stop(transparent_black(), END),
        ],
    )
    .color_space(ColorSpace::Oklab);
    let effects = LayerEffects {
        opacity: 0.6 * t.topo_strength * t.glow_strength * lit,
        ..Default::default()
    };
    // A pixel more, as the mask snaps to whole ones.
    let reach = px(RADIUS * END + 1.0);
    let mask = ContentMask {
        bounds: Bounds::centered_at(at, size(reach * 2.0, reach * 2.0)),
    };
    window.with_content_mask(Some(mask), |window| {
        window.paint_masked_effects(
            effects,
            |window| window.paint_quad(fill(bounds, light)),
            lines,
        );
    });
}

impl RenderOnce for Backdrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let viewport = window.viewport_size();
        let vmax = f32::from(viewport.width.max(viewport.height));
        let pattern = self.pattern;

        let drift_pattern = pattern.clone();
        let drifting_layers = div().absolute().inset_0().with_animation(
            "zen-backdrop-drift",
            Animation::new(Duration::from_secs(DRIFT_LOOP_S))
                .repeat()
                .with_max_fps(6.0),
            move |element, fraction| {
                let ms = fraction as f64 * DRIFT_LOOP_S as f64 * 1000.0;
                element.children(drifting(&t, &drift_pattern, vmax, ms))
            },
        );

        // Contours take longer than a frame to draw, so a window being resized doesn't wait for them.
        let raster = match &pattern {
            Pattern::Contours(path) => {
                Some(window.use_keyed_state(path.clone(), cx, |window, cx| {
                    SvgRaster::new(path.clone(), window, cx)
                }))
            }
            Pattern::Dots => None,
        };
        let lines = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let (at, lit) = pointer_light(window, cx);
                let local = at - bounds.origin;
                let t = cx.theme().tokens;
                match &pattern {
                    Pattern::Dots => {
                        // The dots lit up in the glow colour near the pointer.
                        if lit > 0.0 {
                            let light = radial_gradient(
                                RadialShape::Circle(px(110.0)),
                                GradientPosition::offset(local.x, local.y),
                                &[
                                    linear_color_stop(t.glow.color(1.0), 0.0),
                                    linear_color_stop(t.glow.color(0.35), 0.45),
                                    linear_color_stop(transparent_black(), 0.75),
                                ],
                            )
                            .color_space(ColorSpace::Oklab);
                            window.paint_effects(
                                LayerEffects {
                                    opacity: (100.0 * t.topo_strength * t.glow_strength).min(1.0)
                                        * lit,
                                    mask_gradient: Some((dots_mask(), bounds)),
                                    ..Default::default()
                                },
                                |window| window.paint_quad(fill(bounds, light)),
                            );
                        }
                    }
                    Pattern::Contours(path) => {
                        let Some(image) = cover(path, bounds, cx) else {
                            return;
                        };
                        let Some(raster) = &raster else { return };
                        let paint_lines = |window: &mut Window, color: Hsla, cx: &mut App| {
                            window.paint_svg_raster(raster, image, color, cx).ok();
                        };
                        // Faint everywhere, in the ink colour…
                        paint_lines(window, t.tint.color(0.1 * t.topo_strength), cx);
                        // …and lit up around the pointer in the glow colour.
                        if lit > 0.0 {
                            light_contours(bounds, at, lit, &t, window, |window| {
                                paint_lines(window, white(), cx)
                            });
                        }
                    }
                }
            },
        )
        .absolute()
        .inset_0();

        // A vignette, so content edges stay calm.
        let vignette = layer(
            radial_gradient(
                RadialShape::EllipseTo(RadialExtent::FarthestCorner),
                GradientPosition::fraction(0.5, 0.2),
                &[
                    linear_color_stop(transparent_black(), 0.4),
                    linear_color_stop(t.background.color(0.85), 1.0),
                ],
            )
            .color_space(ColorSpace::Oklab),
        );

        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(t.background.color(1.0))
            .child(drifting_layers)
            .child(lines)
            .child(vignette)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use gpui::{AvailableSpace, TestAppContext};

    use super::*;

    #[gpui::test]
    fn the_light_in_the_contours_is_drawn_only_where_it_reaches(cx: &mut TestAppContext) {
        let drawn = Rc::new(Cell::new(None));
        let seen = drawn.clone();
        let mut cx = cx.add_empty_window();
        let whole = size(px(1600.0), px(900.0));
        cx.draw(
            point(px(0.0), px(0.0)),
            whole.map(AvailableSpace::Definite),
            move |_, _| {
                canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        let page = Bounds::new(Default::default(), whole);
                        let at = point(px(800.0), px(450.0));
                        light_contours(page, at, 1.0, &Tokens::dark(), window, |window| {
                            seen.set(Some(window.content_mask().bounds.size));
                        });
                    },
                )
                .size_full()
            },
        );
        assert_eq!(drawn.get(), Some(size(px(590.0), px(590.0))));
    }
}
