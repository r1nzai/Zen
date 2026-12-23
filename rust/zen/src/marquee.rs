use std::{ops::Range, rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, CursorStyle, Element, ElementId, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseButton, Pixels, RenderOnce, Role, SharedString, StyleRefinement, StyledText, TextLayout,
    UnderlineStyle, Window, div, linear_color_stop, linear_gradient_stops, point, prelude::*, px,
    size, underline_y_offset,
};

use crate::{
    ActiveTheme, child_id, ease, interaction::control_focus, motion::in_view, styles::ring,
};

const SPEED: f32 = 40.0; // px per second, whatever the length
const PAUSE: f32 = 1200.0; // ms at each end
const FADE: f32 = 16.0; // px, the edges' fade; the end scrolls clear of it

/// What sets a marquee moving.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeTrigger {
    /// While it is hovered, or its host says so with [`Marquee::active`].
    #[default]
    Hover,
    /// Always, e.g. for what's playing.
    Always,
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A stretch of a [`Marquee::rich`]: plain text, or a link.
#[derive(Clone)]
pub struct MarqueePart {
    text: SharedString,
    on_click: Option<OnClick>,
}

impl MarqueePart {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            on_click: None,
        }
    }

    /// Underlined when pointed at, and a Tab stop. Its click goes no further: not to a row it's in.
    pub fn link(
        text: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            text: text.into(),
            on_click: Some(Rc::new(on_click)),
        }
    }
}

/// One line of text that's cut off with an ellipsis, and scrolls to show the rest: to the end, a
/// pause, and back. Only text that doesn't fit moves. Stays an ellipsis with reduced motion. Set
/// the type and colour with the style.
#[derive(IntoElement)]
pub struct Marquee {
    id: ElementId,
    parts: Vec<MarqueePart>,
    trigger: MarqueeTrigger,
    active: bool,
    style: StyleRefinement,
}

impl Marquee {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::rich(id, [MarqueePart::text(text)])
    }

    /// One line made of several parts, some of them links: a song's artists, say. It moves while
    /// a link in it has keyboard focus, too.
    pub fn rich(id: impl Into<ElementId>, parts: impl IntoIterator<Item = MarqueePart>) -> Self {
        Self {
            id: id.into(),
            parts: parts.into_iter().collect(),
            trigger: MarqueeTrigger::Hover,
            active: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn trigger(mut self, trigger: MarqueeTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// Moves while its host (a row, a tile, a link) is hovered or holds focus: pass that here.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl Styled for Marquee {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct State {
    /// How much of the text the box hides, as last laid out.
    hidden: f32,
    width: f32,
    hovered: bool,
    since: Option<Instant>,
}

/// The pose `ms` into a cycle: how far the text has moved (0 to 1 of the way) and the start's fade.
fn at(ms: f32, distance: f32) -> (f32, f32) {
    let travel = distance / SPEED * 1000.0;
    let total = 2.0 * (PAUSE + travel);
    let keys = |stops: &[(f32, f32)], p: f32| {
        let i = stops
            .windows(2)
            .position(|w| p <= w[1].0)
            .unwrap_or(stops.len() - 2);
        let ((a, va), (b, vb)) = (stops[i], stops[i + 1]);
        va + (vb - va) * if b > a { (p - a) / (b - a) } else { 1.0 }
    };
    let p = (ms % total) / total;
    // The scroll's easing runs over the whole cycle, as the web's animation options set it.
    let eased = ease::css_in_out()(p);
    let off = |ms: f32| ms / total;
    let moved = keys(
        &[
            (0.0, 0.0),
            (off(PAUSE), 0.0),
            (off(PAUSE + travel), 1.0),
            (off(2.0 * PAUSE + travel), 1.0),
            (1.0, 0.0),
        ],
        eased,
    );
    let fade_in = travel.min(400.0);
    let fade = keys(
        &[
            (0.0, 0.0),
            (off(PAUSE), 0.0),
            (off(PAUSE + fade_in), FADE),
            (off(2.0 * PAUSE + 2.0 * travel - fade_in), FADE),
            (1.0, 0.0),
        ],
        p,
    );
    (moved, fade)
}

impl RenderOnce for Marquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| State::default());
        let mut whole = String::new();
        let links: Vec<_> = self
            .parts
            .into_iter()
            .filter_map(|part| {
                let start = whole.len();
                whole.push_str(&part.text);
                Some((start..whole.len(), part.text, part.on_click?))
            })
            .enumerate()
            .map(|(i, (range, name, on_click))| {
                let id = child_id(&self.id, i);
                let (focus, focus_visible) = control_focus(&id, window, cx);
                Link {
                    id,
                    range,
                    name,
                    on_click,
                    focus,
                    focus_visible,
                }
            })
            .collect();
        let text = SharedString::from(whole);
        let s = state.read(cx);
        let active = self.trigger == MarqueeTrigger::Always
            || self.active
            || s.hovered
            || links.iter().any(|link| link.focus_visible);
        let moving = s.hidden > 1.0 && active && !cx.reduce_motion();
        let now = cx.background_executor().now();
        let since = match (moving, s.since) {
            (true, Some(since)) => since,
            (true, None) => {
                state.update(cx, |s, _| s.since = Some(now));
                now
            }
            (false, _) => {
                state.update(cx, |s, _| s.since = None);
                now
            }
        };
        let (hidden, width) = (state.read(cx).hidden, state.read(cx).width);
        let measure = state.clone();
        let hover = state.clone();
        let mut marquee = div()
            .relative()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .on_children_prepainted(move |bounds, window, cx| {
                // The box, then the text at its own width.
                if let [shown, text, ..] = bounds.as_slice() {
                    let width = f32::from(shown.size.width);
                    let hidden = (f32::from(text.size.width) - width).max(0.0);
                    let changed = measure.update(cx, |s, _| {
                        let changed =
                            (s.hidden - hidden).abs() > 0.01 || (s.width - width).abs() > 0.01;
                        (s.hidden, s.width) = (hidden, width);
                        changed
                    });
                    // Only one that moves is drawn by it. (A refresh does nothing while drawing.)
                    if changed && active || moving && in_view(*shown, window) {
                        window.request_animation_frame();
                    }
                }
            })
            .id(self.id)
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |s, cx| {
                    s.hovered = *hovered;
                    cx.notify();
                })
            });
        marquee.style().refine(&self.style);
        // Measured at its own width, unseen.
        let probe = div()
            .absolute()
            .top_0()
            .left_0()
            .invisible()
            .flex_none()
            .whitespace_nowrap()
            .child(text.clone());
        if !moving {
            return marquee
                .child(div().w_full().truncate().child(Line::new(text, links)))
                .child(probe);
        }
        let distance = hidden + FADE;
        let (moved, fade) = at(
            now.saturating_duration_since(since).as_secs_f32() * 1000.0,
            distance,
        );
        let stop = |px_at: f32| {
            if width > 0.0 {
                (px_at / width).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let mask = linear_gradient_stops(
            90.0,
            &[
                linear_color_stop(gpui::transparent_black(), 0.0),
                linear_color_stop(gpui::black(), stop(fade)),
                linear_color_stop(gpui::black(), stop(width - 16.0)),
                linear_color_stop(gpui::transparent_black(), 1.0),
            ],
        );
        marquee
            .child(
                div().w_full().mask_image(mask).child(
                    div()
                        .flex()
                        .flex_none()
                        .ml(px(-moved * distance))
                        .child(Line::new(text, links)),
                ),
            )
            .child(probe)
    }
}

struct Link {
    id: ElementId,
    range: Range<usize>,
    name: SharedString,
    on_click: OnClick,
    focus: FocusHandle,
    focus_visible: bool,
}

impl Link {
    /// What takes its presses and its focus, over its words.
    fn area(self, cx: &App) -> AnyElement {
        let on_click = self.on_click;
        let t = cx.theme().tokens;
        div()
            .id(self.id)
            .role(Role::Link)
            .aria_label(self.name)
            .track_focus(&self.focus)
            .size_full()
            .rounded(px(4.0))
            .cursor(CursorStyle::PointingHand)
            // Drawn again as it's pointed at, to underline it.
            .hover(|style| style)
            .when(self.focus_visible, |area| area.shadow(vec![ring(&t)]))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |event, window, cx| {
                cx.stop_propagation();
                on_click(event, window, cx);
            })
            .into_any_element()
    }
}

/// The text as one run, so it's cut off with one ellipsis, and its links over it.
struct Line {
    whole: SharedString,
    text: StyledText,
    layout: TextLayout,
    links: Vec<Link>,
}

struct Area {
    element: AnyElement,
    hitbox: Hitbox,
}

impl Line {
    fn new(text: SharedString, links: Vec<Link>) -> Self {
        let whole = text;
        let text = StyledText::new(whole.clone());
        Self {
            whole,
            layout: text.layout().clone(),
            text,
            links,
        }
    }
}

impl Element for Line {
    /// The text's colour.
    type RequestLayoutState = Hsla;
    type PrepaintState = Vec<Area>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Hsla) {
        let (id, ()) = self.text.request_layout(None, None, window, cx);
        (id, window.text_style().color)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Area> {
        self.text.prepaint(None, None, bounds, &mut (), window, cx);
        // Cut off, it's shorter: a link past the end has no width, but keeps its Tab stop.
        // The ellipsis is part of the link it cuts.
        let shown = self.layout.text();
        let kept = if shown.len() == self.whole.len() {
            shown.len()
        } else {
            shown.trim_end_matches('…').len()
        };
        let at = |index: usize| {
            let index = if index > kept { shown.len() } else { index };
            self.layout.position_for_index(index)
        };
        let height = self.layout.line_height();
        std::mem::take(&mut self.links)
            .into_iter()
            .filter_map(|link| {
                let (start, end) = (at(link.range.start)?, at(link.range.end)?);
                let bounds = Bounds::new(start, size(end.x - start.x, height));
                let mut element = link.area(cx);
                element.layout_as_root(bounds.size.into(), window, cx);
                element.prepaint_at(bounds.origin, window, cx);
                let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
                Some(Area { element, hitbox })
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        color: &mut Hsla,
        areas: &mut Vec<Area>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text
            .paint(None, None, bounds, &mut (), &mut (), window, cx);
        for area in areas {
            area.element.paint(window, cx);
            if area.hitbox.is_hovered(window) {
                let Some(line) = self.layout.line_layout_for_index(0) else {
                    continue;
                };
                let (ascent, descent) = (line.ascent(), line.descent());
                let (at, scale) = (area.hitbox.bounds, window.scale_factor());
                let y = underline_y_offset(at.size.height, ascent, descent, scale);
                let style = UnderlineStyle {
                    thickness: px(1.0),
                    color: Some(*color),
                    ..UnderlineStyle::default()
                };
                window.paint_underline(at.origin + point(px(0.0), y), at.size.width, &style);
            }
        }
    }
}
