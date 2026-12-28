use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{
    AnyElement, App, Bounds, ElementId, IntoElement, LayerEffects, LayerShadowStyle, LineCap,
    LineJoin, PathBuilder, PathStyle, Pixels, RenderOnce, Role, SharedString, StrokeOptions,
    Window, canvas, div, point, prelude::*, px,
};

use crate::{ActiveTheme, Motion, MotionExt, animated_value, css_shadow, ease};

/// Circular progress, 0–1, with content in the middle. Reaching 1 while shown sends out a ring
/// of glow, once.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    value: f32,
    size: f32,
    stroke: f32,
    label: SharedString,
    children: Vec<AnyElement>,
}

impl ProgressRing {
    /// `value` from 0 to 1 (clamped; NaN, as 0 of 0, is empty); `label` names it, e.g. "Savings goal".
    pub fn new(id: impl Into<ElementId>, value: f32, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: if value.is_nan() {
                0.0
            } else {
                value.clamp(0.0, 1.0)
            },
            size: 84.0,
            stroke: 7.0,
            label: label.into(),
            children: Vec::new(),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn stroke(mut self, stroke: f32) -> Self {
        self.stroke = stroke;
        self
    }
}

impl ParentElement for ProgressRing {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

/// The deviation of a ring's glow: 6px on a ring of 84px (the default) or more, and in proportion
/// on a smaller one, so it's gone before it fills the corners of the ring's square.
fn glow_blur(size: f32) -> f32 {
    size.min(84.0) / 14.0
}

/// A circle's stroke from the top, clockwise for `turn` of the way round.
fn arc(bounds: Bounds<Pixels>, stroke: f32, turn: f32, cap: LineCap) -> Option<gpui::Path> {
    let r = (f32::from(bounds.size.width) - stroke) / 2.0;
    let center = bounds.center();
    let at = |a: f32| {
        point(
            center.x + px(r * (a - FRAC_PI_2).cos()),
            center.y + px(r * (a - FRAC_PI_2).sin()),
        )
    };
    let mut path = PathBuilder::stroke(px(stroke)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: stroke,
        line_cap: cap,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    }));
    if turn >= 1.0 {
        path.move_to(at(0.0));
        path.arc_to(point(px(r), px(r)), px(0.0), false, true, at(TAU / 2.0));
        path.arc_to(point(px(r), px(r)), px(0.0), false, true, at(0.0));
        path.close();
    } else {
        path.move_to(at(0.0));
        path.arc_to(
            point(px(r), px(r)),
            px(0.0),
            turn > 0.5,
            true,
            at(turn * TAU),
        );
    }
    path.build().ok()
}

impl RenderOnce for ProgressRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (size, stroke, v) = (self.size, self.stroke, self.value);
        let shown = animated_value((self.id.clone(), "arc"), v, v, 700, ease::out(), window, cx);
        // Reaching 1 while shown sends out a burst, once each time.
        let bursts = window.use_keyed_state((self.id.clone(), "bursts"), cx, |_, _| (v, 0u32));
        let count = bursts.update(cx, |(prev, count), _| {
            if *prev < 1.0 && v >= 1.0 {
                *count += 1;
            }
            *prev = v;
            *count
        });
        let (track, color) = (t.tint.color(0.07), t.primary.color(1.0));
        let glow = t.glow.color(0.45 * t.glow_k());
        div()
            .id(self.id.clone())
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(100.0)
            .aria_numeric_value((v * 100.0).round() as f64)
            .relative()
            .flex_none()
            .size(px(size))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if let Some(path) = arc(bounds, stroke, 1.0, LineCap::Butt) {
                            window.paint_path(path, track);
                        }
                        if shown <= 0.0 {
                            return;
                        }
                        let effects = LayerEffects {
                            shadow: Some(LayerShadowStyle {
                                color: glow,
                                // Twice the deviation, as a box shadow's.
                                blur: px(2.0 * glow_blur(size)),
                                offset: point(px(0.0), px(0.0)),
                            }),
                            ..LayerEffects::default()
                        };
                        // Not clipped to the ring's square: a blur is mirrored at a clip's edge, which
                        // would fill the square with glow.
                        window.paint_effects(effects, |window| {
                            if let Some(path) = arc(bounds, stroke, shown, LineCap::Round) {
                                window.paint_path(path, color);
                            }
                        });
                    },
                )
                .size_full(),
            )
            .when(count > 0, |ring| {
                ring.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .border(px(stroke))
                        .border_color(t.primary.color(1.0))
                        .shadow(vec![css_shadow(
                            t.glow.color(0.6 * t.glow_k()),
                            0.0,
                            0.0,
                            18.0,
                            0.0,
                            false,
                        )])
                        .motion(
                            crate::child_id(&self.id, count as usize),
                            Motion::ring_burst(),
                        ),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .children(self.children),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glow_is_gone_by_the_corners_of_the_rings_square() {
        for size in [12.0, 20.0, 32.0, 48.0, 84.0, 160.0] {
            // From the ring's outer edge to the corner of its square.
            let corner = size / 2.0 * (2f32.sqrt() - 1.0);
            assert!(glow_blur(size) * 2.8 < corner, "{size}");
        }
    }

    #[test]
    fn a_ring_of_the_default_size_or_more_glows_as_far() {
        assert_eq!([84.0, 160.0].map(glow_blur), [6.0, 6.0]);
    }
}
