//! The theme changing like a drop falling into water: utils/theme-wave.ts's themeWave.

use std::{
    cell::Cell,
    f32::consts::TAU,
    hash::{BuildHasher, RandomState},
    rc::Rc,
    time::Duration,
};

use gpui::{App, Bounds, Corners, Pixels, Point, Window, cubic_bezier, point, px};

use crate::{ActiveTheme, Oklch, Theme};

/// Into a light theme, the new one spreads out: quick off the switch, slowing towards the edges.
const SPREAD_MS: f32 = 1330.0;
/// Into a dark one, the old is pulled in, faster and faster.
const CLOSE_MS: f32 = 1050.0;
/// The furthest the ring's waves pull its edge in: see the renderer's `water_wobble`.
const MAX_WOBBLE: f32 = 36.0;

/// Where a [`Themed`](crate::Themed) area is and the theme it has, for a wave to play inside it.
#[derive(Clone, Debug, Default)]
pub struct ThemeTarget(pub(crate) Rc<Cell<Option<Themeable>>>);

#[derive(Clone, Copy, Debug)]
pub(crate) struct Themeable {
    pub area: Bounds<Pixels>,
    pub corner_radii: Corners<Pixels>,
    pub theme: Theme,
}

impl ThemeTarget {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Changes the theme with `change` (as [`set_theme`](crate::set_theme) does) like a drop falling
/// into water at `from`, the middle by default. Into a light theme, the new one spreads in a wavy
/// ring; into a dark one, the old is pulled into the point. With a `target`, whose theme `change`
/// changes, the water stays inside it.
///
/// With reduced motion, or no GPU, the theme just changes.
pub fn theme_wave(
    from: Option<Point<Pixels>>,
    target: Option<&ThemeTarget>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    let software = window
        .gpu_specs()
        .is_some_and(|specs| specs.is_software_emulated);
    if cx.reduce_motion() || software {
        change(window, cx);
        cx.skip_transitions();
        return;
    }
    let target = target.cloned();
    window.view_transition(cx, move |window, cx| {
        change(window, cx);
        let page = Bounds {
            origin: Point::default(),
            size: window.viewport_size(),
        };
        let seed = (RandomState::new().hash_one(0u8) % 10_000) as f32 / 10_000.0 * TAU;
        move |elapsed, cx| {
            let Themeable {
                area,
                corner_radii,
                theme,
            } = match &target {
                Some(target) => target.0.get()?,
                None => Themeable {
                    area: page,
                    corner_radii: Corners::default(),
                    theme: *cx.theme(),
                },
            };
            water(elapsed, from, area, corner_radii, &theme, seed)
        }
    });
}

fn smoothstep(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The water `elapsed` into the change to `theme`, until it's over.
fn water(
    elapsed: Duration,
    from: Option<Point<Pixels>>,
    area: Bounds<Pixels>,
    corner_radii: Corners<Pixels>,
    theme: &Theme,
    seed: f32,
) -> Option<gpui::Water> {
    let t = &theme.tokens;
    let closing = t.background.l <= 0.5;
    let duration = if closing { CLOSE_MS } else { SPREAD_MS };
    let p = elapsed.as_secs_f32() * 1000.0 / duration;
    if p >= 1.0 {
        return None;
    }
    let from = from.unwrap_or(area.center());
    let reach = point(
        (from.x - area.left()).max(area.right() - from.x),
        (from.y - area.top()).max(area.bottom() - from.y),
    );
    // Past the furthest corner, however far the waves pull the edge in.
    let radius = f32::from(reach.x).hypot(reach.y.into()) + MAX_WOBBLE + 2.0;
    // Everything fades to nothing by the end.
    let fade = ((1.0 - p) / 0.12).min(1.0);
    let (edge, strength, prism) = if closing {
        let edge = (1.0 - cubic_bezier(0.55, 0.0, 0.85, 0.35)(p)) * radius;
        // Gathering as it falls in, and gone as it closes.
        let strength = 1.6 * p * (1.0 - p).sqrt();
        (edge, strength, (p * 4.0).min(1.0) * (edge / 24.0).min(1.0))
    } else {
        let edge = cubic_bezier(0.25, 0.55, 0.35, 1.0)(p) * radius;
        // Calm at first, its ripples building as more pours in, then settling as it fills.
        let strength = 1.6 * smoothstep(0.05, 0.45, p) * (1.0 - p).powf(1.5);
        (edge, strength, (edge / 40.0).min(1.0) * (1.0 - p.powi(3)))
    };
    let glow = t.glow;
    // The glow colours and, for an aurora's green, the glow turned a third of the way round.
    let green = Oklch::new(glow.l, glow.c, (glow.h + 240.0) % 360.0);
    Some(gpui::Water {
        area,
        corner_radii,
        from,
        edge: px(edge),
        closing,
        time: p * duration / 1000.0,
        seed,
        strength: strength * fade,
        prism: prism * fade,
        aurora: [glow, t.glow_2, green].map(|c| c.color(1.0).into()),
    })
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    fn at(ms: u64, theme: Theme) -> Option<gpui::Water> {
        let area = Bounds::new(Point::default(), size(px(300.0), px(400.0)));
        let corner = Some(Point::default());
        let ms = Duration::from_millis(ms);
        water(ms, corner, area, Corners::default(), &theme, 0.0)
    }

    #[test]
    fn a_light_theme_spreads_out_past_the_far_corner() {
        let (start, end) = (
            at(0, Theme::light()).unwrap(),
            at(1329, Theme::light()).unwrap(),
        );
        assert!(!start.closing && start.edge == px(0.0) && start.prism == 0.0);
        assert!(end.edge > px(536.0) && end.strength < 0.01 && end.prism < 0.01);
        assert!(at(1330, Theme::light()).is_none());
    }

    #[test]
    fn a_dark_theme_closes_in() {
        let (start, end) = (
            at(0, Theme::dark()).unwrap(),
            at(1049, Theme::dark()).unwrap(),
        );
        assert!(start.closing && start.edge == px(538.0));
        assert!(end.edge < px(5.0) && end.prism < 0.01);
        assert!(at(1050, Theme::dark()).is_none());
    }
}
