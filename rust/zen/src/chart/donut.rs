use std::{
    cell::RefCell,
    f32::consts::{FRAC_PI_2, PI, TAU},
    rc::Rc,
    time::Instant,
};

use gpui::{
    Anchor, AnyElement, App, ElementId, IntoElement, LayerEffects, LayerShadowStyle, PathBuilder,
    Pixels, Point, RenderOnce, Role, SharedString, StyleRefinement, Window, anchored, canvas,
    deferred, div, point, prelude::*, px,
};

use super::{ChartPalette, ChartPart, ChartTooltipCard, Format, share};
use crate::{
    ActiveLocale, ActiveTheme, ease,
    interaction::control_focus,
    intl::{NumberOptions, NumberStyle, format_number},
    macros::styled_parent,
    seen_since,
    themed::keep_theme,
};

const MOVE_MS: f32 = 200.0;
/// How far the segment pointed at comes out.
const LIFT: f32 = 4.0;

/// A ring of parts of a whole (spending by category), with your content in the middle (the
/// total). Segments are parted by a small gap, with rounded corners; pointing at one (or focusing
/// it) lifts it and shows its value. A part too small to show at its share is drawn as a pill, the
/// narrowest segment, taking the room from the larger parts in proportion. Best for a handful of
/// parts: past about six, use bars.
#[derive(IntoElement)]
pub struct DonutChart {
    id: ElementId,
    label: SharedString,
    parts: Vec<ChartPart>,
    size: f32,
    thickness: f32,
    palette: ChartPalette,
    format: Format,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DonutChart {
    /// `label` names it for screen readers; the parts go round from 12 o'clock.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        parts: impl IntoIterator<Item = ChartPart>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parts: parts.into_iter().collect(),
            size: 200.0,
            thickness: 0.32,
            palette: ChartPalette::default(),
            format: Rc::new(|v| v.to_string()),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Its diameter: 200 otherwise.
    pub fn diameter(mut self, diameter: impl Into<Pixels>) -> Self {
        self.size = diameter.into().into();
        self
    }

    /// The ring's thickness as a share of its radius: 0.32 otherwise.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Colours for parts that don't give their own.
    pub fn palette(mut self, palette: ChartPalette) -> Self {
        self.palette = palette;
        self
    }

    /// Values in the tooltip and for screen readers.
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }
}

styled_parent!(DonutChart);

/// Which segment is picked out, kept from frame to frame.
#[derive(Default)]
struct Picked {
    active: Option<usize>,
    focused: Option<usize>,
    pointed: Option<usize>,
    /// How far out each segment was, and how much of it showed, as this one was picked.
    from: Vec<(f32, f32)>,
    since: Option<Instant>,
    origin: Point<Pixels>,
}

impl Picked {
    fn pick(&mut self, active: Option<usize>, parts: usize) {
        if self.active != active {
            self.from = (0..parts).map(|i| self.look(i)).collect();
            self.active = active;
            self.since = Some(Instant::now());
        }
    }

    /// How far out a segment is (0 to 1), and how much of it shows.
    fn look(&self, i: usize) -> (f32, f32) {
        let to = match self.active {
            Some(active) if active == i => (1.0, 1.0),
            Some(_) => (0.0, 0.55),
            None => (0.0, 1.0),
        };
        let from = self.from.get(i).copied().unwrap_or((0.0, 1.0));
        let t = share(self.since, 0.0, MOVE_MS);
        let (out, shown) = (ease::css_out()(t), ease::css()(t));
        (
            from.0 + (to.0 - from.0) * out,
            from.1 + (to.1 - from.1) * shown,
        )
    }
}

impl RenderOnce for DonutChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = cx.locale().locale.clone();
        let total: f64 = self.parts.iter().map(|part| part.value.max(0.0)).sum();
        let percent = |value: f64| {
            let options = NumberOptions {
                style: NumberStyle::Percent,
                maximum_fraction_digits: Some(0),
                ..NumberOptions::default()
            };
            let share = if total > 0.0 { value / total } else { 0.0 };
            SharedString::from(format_number(share, &locale, &options))
        };
        let count = self.parts.len();
        let ring = Ring::new(self.size, self.thickness, &self.parts);
        let colors = self.parts.iter().enumerate().map(|(i, part)| {
            let color = part.color;
            color.unwrap_or_else(|| self.palette.color(i, count, &t))
        });
        let colors: Vec<_> = colors.collect();

        let picked = window.use_keyed_state((self.id.clone(), "picked"), cx, |_, _| {
            Rc::new(RefCell::new(Picked::default()))
        });
        let picked = picked.read(cx).clone();
        let (since, probe) = seen_since((self.id.clone(), "seen"), window, cx);
        let since = (!cx.reduce_motion()).then_some(since);

        // One to a segment, for the keyboard and screen readers: the ring itself is one drawing.
        let mut focused = None;
        let list = self.parts.iter().enumerate();
        let list = list.filter(|(i, _)| ring.arcs[*i].1 > ring.arcs[*i].0);
        let list: Vec<_> = list
            .map(|(i, part)| {
                let id = ElementId::from((self.id.clone(), format!("part-{i}")));
                let (focus, _) = control_focus(&id, window, cx);
                if focus.is_focused(window) {
                    focused = Some(i);
                }
                let said = format!(
                    "{}: {} ({})",
                    part.label,
                    (self.format)(part.value),
                    percent(part.value)
                );
                div()
                    .id(id)
                    .role(Role::ListItem)
                    .aria_label(said)
                    .track_focus(&focus)
                    .absolute()
                    .size_0()
            })
            .collect();
        let active = {
            let mut picked = picked.borrow_mut();
            if picked.focused != focused {
                picked.focused = focused;
                picked.pick(focused, count);
            }
            picked.active.filter(|active| *active < count)
        };

        let tooltip = active.map(|active| {
            let part = &self.parts[active];
            let card = ChartTooltipCard::new(part.label.clone()).row(
                percent(part.value),
                (self.format)(part.value),
                Some(colors[active]),
            );
            // Beside the segment, on the side it faces, so it never covers the middle.
            let (from, to) = ring.arcs[active];
            let (sin, cos) = ((from + to) / 2.0).sin_cos();
            let out = ring.outer + 10.0;
            let at = point(px(ring.outer + cos * out), px(ring.outer + sin * out));
            let tip = anchored()
                .position(picked.borrow().origin + at)
                .anchor(if cos >= 0.0 {
                    Anchor::LeftCenter
                } else {
                    Anchor::RightCenter
                })
                .snap_to_window_with_margin(px(8.0))
                .child(card)
                .into_any_element();
            deferred(keep_theme(tip, cx))
        });

        let (moved, left, placed) = (picked.clone(), picked.clone(), picked.clone());
        let over = ring.clone();
        let mut root = div()
            .id(self.id)
            .role(Role::List)
            .aria_label(self.label)
            .relative()
            .flex_none()
            .size(px(self.size))
            .on_mouse_move(move |event, window, _| {
                let mut picked = moved.borrow_mut();
                let at = event.position - picked.origin;
                let at = over.part_at(at.x.into(), at.y.into());
                if picked.pointed != at {
                    picked.pointed = at;
                    picked.pick(at, count);
                    window.refresh();
                }
            })
            .on_hover(move |hovered, window, _| {
                let mut picked = left.borrow_mut();
                if !hovered && picked.pointed.take().is_some() {
                    picked.pick(None, count);
                    window.refresh();
                }
            });
        root.style().refine(&self.style);
        root.child(probe)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let was = std::mem::replace(&mut placed.borrow_mut().origin, bounds.origin);
                        if active.is_some() && was != bounds.origin {
                            window.request_animation_frame();
                        }
                    },
                    move |bounds, _, window, _| {
                        let picked = picked.borrow();
                        let centre = bounds.center();
                        let last = count.saturating_sub(1) as f32 * 60.0;
                        let fades = matches!(since, Some(Some(_)))
                            && share(since.flatten(), last, 800.0) < 1.0;
                        if fades || share(picked.since, 0.0, MOVE_MS) < 1.0 {
                            window.request_animation_frame();
                        }
                        for (i, color) in colors.iter().enumerate() {
                            let faded = match since {
                                None => 1.0,
                                Some(None) => 0.0,
                                Some(since) => share(since, i as f32 * 60.0, 800.0),
                            };
                            let (lift, shown) = picked.look(i);
                            let color = color.opacity(ease::css_out()(faded) * shown);
                            let mut path = PathBuilder::fill();
                            if color.a == 0.0 || !ring.trace(i, centre, &mut path) {
                                continue;
                            }
                            let Ok(path) = path.build() else {
                                continue;
                            };
                            let lift = if ring.is_whole(i) { 0.0 } else { lift * LIFT };
                            if lift == 0.0 && active != Some(i) {
                                window.paint_path(path, color);
                                continue;
                            }
                            let (from, to) = ring.arcs[i];
                            let (sin, cos) = ((from + to) / 2.0).sin_cos();
                            let effects = LayerEffects {
                                translate: point(px(cos * lift), px(sin * lift)),
                                shadow: (active == Some(i)).then(|| LayerShadowStyle {
                                    color: colors[i],
                                    blur: px(20.0),
                                    offset: Point::default(),
                                }),
                                ..LayerEffects::default()
                            };
                            window.paint_effects(effects, |window| {
                                window.paint_path(path, color);
                            });
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children(list)
            .when(!self.children.is_empty(), |root| {
                root.child(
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
            })
            .children(tooltip)
    }
}

/// The ring's shape: its radii, and where each part starts and ends (radians, clockwise from 3
/// o'clock).
#[derive(Clone)]
struct Ring {
    outer: f32,
    inner: f32,
    corner: f32,
    /// Half the gap between segments. The same width all the way across, so the gaps have
    /// parallel sides: a fixed angle would make wedges, wider at the rim.
    gap: f32,
    arcs: Vec<(f32, f32)>,
}

impl Ring {
    fn new(size: f32, thickness: f32, parts: &[ChartPart]) -> Self {
        let outer = size / 2.0;
        let inner = outer * (1.0 - thickness);
        let corner = 4f32.min((outer - inner) / 4.0);
        let several = parts.iter().filter(|part| part.value > 0.0).count() > 1;
        let gap = if several { 1.5 } else { 0.0 };
        // The narrowest part: its outer edge cut down to a point, drawn as a pill. No part with a
        // value is drawn narrower, so none is lost.
        let least = 2.0 * cut(gap + corner, outer - corner);
        let mut angle = -FRAC_PI_2;
        let values: Vec<_> = parts.iter().map(|part| part.value).collect();
        let arcs = shares(&values, least).into_iter().map(|sweep| {
            let from = angle;
            angle += sweep;
            (from, angle)
        });
        Self {
            arcs: arcs.collect(),
            outer,
            inner,
            corner,
            gap,
        }
    }

    fn is_whole(&self, i: usize) -> bool {
        self.arcs[i].1 - self.arcs[i].0 >= TAU - 1e-4
    }

    /// The part at a point, from the ring's own corner.
    fn part_at(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = (x - self.outer, y - self.outer);
        let out = x.hypot(y);
        if out < self.inner || out > self.outer {
            return None;
        }
        let angle = (y.atan2(x) + FRAC_PI_2).rem_euclid(TAU) - FRAC_PI_2;
        let edge = cut(self.gap, out);
        let within = |(from, to): &(f32, f32)| angle >= from + edge && angle <= to - edge;
        self.arcs.iter().position(within)
    }

    /// Outlines a part round `centre`; whether there is one. One outline, so a translucent colour
    /// is even all over.
    fn trace(&self, i: usize, centre: Point<Pixels>, path: &mut PathBuilder) -> bool {
        let (from, to) = self.arcs[i];
        if to <= from {
            return false;
        }
        let at = |radius: f32, angle: f32| {
            let (sin, cos) = angle.sin_cos();
            (radius * cos, radius * sin)
        };
        let place = |(x, y): (f32, f32)| centre + point(px(x), px(y));
        let round = |path: &mut PathBuilder, radius: f32, to, large, clockwise| {
            let radii = point(px(radius), px(radius));
            path.arc_to(radii, px(0.0), large, clockwise, place(to));
        };
        if self.is_whole(i) {
            // Its only segment is the whole ring: it has no ends, so no rounding.
            for (radius, clockwise) in [(self.outer, true), (self.inner, false)] {
                path.move_to(place(at(radius, from)));
                for angle in [from + PI, from] {
                    round(path, radius, at(radius, angle), true, clockwise);
                }
                path.close();
            }
            return true;
        }
        let c = self.corner;
        // The corners' centres: in from the edges and the gap by the corner's radius.
        let (r0, r1, inset) = (self.inner + c, self.outer - c, self.gap + c);
        // Where the edge at a radius starts and ends, once cut; where the cuts cross, its middle.
        let edge = |radius: f32| {
            let by = cut(inset, radius);
            if to - by < from + by {
                ((from + to) / 2.0, (from + to) / 2.0)
            } else {
                (from + by, to - by)
            }
        };
        let ((o0, o1), (i0, i1)) = (edge(r1), edge(r0));
        // The way out from a side, going clockwise round the shape.
        let normal = |a: (f32, f32), b: (f32, f32)| {
            let long = (b.0 - a.0).hypot(b.1 - a.1);
            ((b.1 - a.1) / long, (a.0 - b.0) / long)
        };
        let plus = |p: (f32, f32), d: (f32, f32)| (p.0 + d.0 * c, p.1 + d.1 * c);
        let (outer0, outer1) = (at(r1, o0), at(r1, o1));
        let (inner0, inner1) = (at(r0, i0), at(r0, i1));
        let (end, start) = (normal(outer1, inner1), normal(inner0, outer0));
        // Round the outer edge, down the end, back along the inner edge and up the start.
        path.move_to(place(at(r1 + c, o0)));
        if o0 != o1 {
            round(path, r1 + c, at(r1 + c, o1), o1 - o0 > PI, true);
        }
        round(path, c, plus(outer1, end), false, true);
        path.line_to(place(plus(inner1, end)));
        round(path, c, at(r0 - c, i1), false, true);
        if i0 != i1 {
            round(path, r0 - c, at(r0 - c, i0), i1 - i0 > PI, false);
        }
        round(path, c, plus(inner0, start), false, true);
        path.line_to(place(plus(outer0, start)));
        round(path, c, at(r1 + c, o0), false, true);
        path.close();
        true
    }
}

/// How far round from a line through the centre a point at `radius` is `inset` from it: at most a
/// quarter turn, for a radius no wider than the inset.
fn cut(inset: f32, radius: f32) -> f32 {
    if radius > inset {
        (inset / radius).asin()
    } else {
        FRAC_PI_2
    }
}

/// Each part's sweep round the ring: in proportion to its value, but none with a value narrower
/// than `least`. Parts that would be are drawn at `least`, and the rest share what's left, still
/// in proportion. With too many for each to have `least`, all are equal.
fn shares(values: &[f64], least: f32) -> Vec<f32> {
    let full = std::f64::consts::TAU;
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| *v > 0.0).collect();
    sorted.sort_by(f64::total_cmp);
    let floor = f64::from(least).min(full / sorted.len().max(1) as f64);
    let mut rest: f64 = sorted.iter().sum();
    let mut raised = 0;
    let share = |v: f64, rest: f64, raised: usize| v / rest * (full - raised as f64 * floor);
    // Raising a part to the floor leaves less for the rest, which can put the next smallest below
    // it too: so raise them smallest first, until one clears it.
    while raised + 1 < sorted.len() && share(sorted[raised], rest, raised) < floor {
        rest -= sorted[raised];
        raised += 1;
    }
    let sweep = |v: &f64| {
        if *v > 0.0 {
            share(*v, rest, raised).max(floor) as f32
        } else {
            0.0
        }
    };
    values.iter().map(sweep).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_too_small_to_show_takes_room_from_the_rest() {
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(near(&shares(&[1.0, 3.0], 0.1), &[TAU / 4.0, TAU * 0.75]));
        let raised = shares(&[1000.0, 1.0, 0.0, 1000.0], 0.1);
        let each = (TAU - 0.1) / 2.0;
        assert!(near(&raised, &[each, 0.1, 0.0, each]));
        assert!(near(&shares(&[1.0, 9.0], 9.0), &[PI, PI]));
    }

    #[test]
    fn a_point_is_in_the_part_drawn_there() {
        let parts = [1.0, 1.0].map(|v| ChartPart::new("", v));
        let ring = Ring::new(200.0, 0.32, &parts);
        assert_eq!(ring.part_at(190.0, 100.0), Some(0));
        assert_eq!(ring.part_at(10.0, 100.0), Some(1));
        assert_eq!(ring.part_at(100.0, 100.0), None);
        // The gap at 12 o'clock.
        assert_eq!(ring.part_at(100.5, 10.0), None);
    }
}
