//! Modals: over the page, dimmed and out of reach under a scrim, with the focus kept in them. They
//! move as theme.css's `zen__dialog` and `zen__viewer` do.

use gpui::{Along, Axis, Hitbox, HitboxBehavior};

use super::*;
use crate::{
    ActiveTheme,
    swipe::{FLICK_SPEED, Finger, Swipe},
};

/// Where a modal is, which is also how it arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ModalPlace {
    /// In the middle, grown out of what opened it.
    Center,
    /// Its top this far down the window, as a fraction of it; grown as in the middle.
    Top(f32),
    /// Against an edge, slid in from it.
    Bottom,
    Left,
    Right,
    /// In the middle, grown out of its bottom edge, over the page dimmed and then grey.
    Viewer,
}

/// Letting go of a sheet this far along closes it.
const SWIPE_COMMIT: f32 = 80.0;
/// How far a sheet stretches at most, pulled past where it rests.
const RUBBER: f32 = 64.0;
/// How long a sheet takes, and its scrim.
const SHEET_MS: f32 = 320.0;
const SCRIM_MS: f32 = 150.0;

/// A sheet a finger has taken along, or that's on its way back from there.
#[derive(Clone, Default)]
struct Pulled {
    finger: Finger,
    /// How far (px) toward its edge.
    by: f32,
    let_go: Option<Instant>,
}

impl Pulled {
    /// How far the sheet and its scrim are along, in px.
    fn at(&self) -> (f32, f32) {
        let Some(let_go) = self.let_go else {
            return (self.by, self.by);
        };
        let left = |ease: &dyn Fn(f32) -> f32, ms: f32| {
            self.by * (1.0 - ease((since(let_go) / ms).min(1.0)))
        };
        (left(&ease::sheet(), SHEET_MS), left(&ease::css(), SCRIM_MS))
    }

    fn away(&self) -> bool {
        self.finger.is_swiping()
            || self.let_go.is_some_and(|at| since(at) < SHEET_MS) && self.by != 0.0
    }
}

/// How a modal has moved.
struct Moves {
    /// When it last opened or shut, and how it looked then.
    at: Option<Instant>,
    from: Shown,
    /// The middle of what opened it.
    origin: Option<Point<Pixels>>,
    /// The focus has yet to go to what's first in it.
    arriving: bool,
    /// Its place among those open, kept as it shuts.
    level: usize,
    pulled: Pulled,
}

/// How much of a modal shows: 0 shut, 1 open.
#[derive(Clone, Copy, Default)]
struct Shown {
    opacity: f32,
    shape: f32,
    scrim: f32,
}

const VIEWER_OPENS_MS: f32 = 200.0;
/// From the viewer's bottom edge up to the picture's: Close, and the gap over it.
const VIEWER_CLOSE: f32 = 44.0;

type BuildModal = Box<dyn FnOnce(Size<Pixels>, &mut Window, &mut App) -> Stateful<Div>>;

/// A modal wherever it's put in the page: it takes no room there.
pub(crate) struct Modal {
    id: ElementId,
    popup: Entity<Popup>,
    moves: Entity<Moves>,
    place: ModalPlace,
    dismissible: bool,
    initial_focus: Option<FocusHandle>,
    build: Option<BuildModal>,
}

impl Modal {
    /// `build` is given the window's size; it's only called while the modal shows.
    pub fn new(
        id: &ElementId,
        open: bool,
        place: ModalPlace,
        dismissible: bool,
        on_open_change: Option<OnOpen>,
        window: &mut Window,
        cx: &mut App,
        build: impl FnOnce(Size<Pixels>, &mut Window, &mut App) -> Stateful<Div> + 'static,
    ) -> Self {
        let kind = Kind::Modal { dismissible };
        let popup = Popup::of(id, kind, on_open_change, window, cx);
        let moves = window.use_keyed_state((id.clone(), "moves"), cx, |_, _| Moves {
            at: None,
            from: Shown::default(),
            origin: None,
            arriving: false,
            level: 0,
            pulled: Pulled::default(),
        });
        if open != popup.read(cx).open {
            let mut shown = moves.read(cx).shown(place, !open);
            let sheet = popup.read(cx).panel_bounds.size;
            Popup::change(&popup, open, true, true, window, cx);
            let returns = popup.read(cx).returns.clone();
            let origin = returns.and_then(|trigger| window.focus_bounds(&trigger));
            let level = Popup::stack(window, cx).iter().position(|p| *p == popup);
            let panel = popup.read(cx).panel.clone();
            moves.update(cx, |m, _| {
                if m.pulled.away() {
                    let long = f32::from(sheet.along(place.axis())).max(1.0);
                    let (by, scrim) = m.pulled.at();
                    shown.shape -= by / long;
                    shown.scrim *= 1.0 - (scrim / long).clamp(0.0, 1.0);
                }
                m.pulled.by = 0.0;
                m.at = Some(Instant::now());
                m.from = shown;
                m.arriving = open;
                if open {
                    m.origin = origin.map(|bounds| bounds.center());
                    m.level = level.unwrap_or(0);
                }
            });
            if open {
                focus_after_draw(panel, window, cx);
            }
        }
        Self {
            id: (id.clone(), "modal").into(),
            popup,
            moves,
            place,
            dismissible,
            initial_focus: None,
            build: Some(Box::new(build)),
        }
    }

    /// What gets the focus as it opens, in place of what's first in it.
    pub fn initial_focus(mut self, handle: Option<FocusHandle>) -> Self {
        self.initial_focus = handle;
        self
    }

    /// The modal around what's being rendered.
    pub fn around(cx: &App) -> Option<Entity<Popup>> {
        AROUND.with_borrow(|popups| {
            let mut around = popups.iter().rev();
            around.find(|p| p.read(cx).is_modal()).cloned()
        })
    }

    fn float(&mut self, window: &mut Window, cx: &mut App) {
        let Some(build) = self.build.take() else {
            return;
        };
        let popup = self.popup.clone();
        let view = window.viewport_size();
        let (panel, end) = {
            let p = popup.read(cx);
            (p.panel.clone(), p.end.clone())
        };
        let (mut content, size) = Popup::within(&popup, || {
            FieldControl::outside(|| {
                let mut content = build(view, window, cx)
                    .occlude()
                    .track_focus(&panel)
                    .child(div().absolute().size_0().track_focus(&end))
                    .into_any_element();
                let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
                let size = content.layout_as_root(free, window, cx);
                (content, size)
            })
        });
        let (x, y) = (view.width - size.width, view.height - size.height);
        let origin = match self.place {
            ModalPlace::Center | ModalPlace::Viewer => point(x / 2.0, y / 2.0),
            ModalPlace::Top(down) => point(x / 2.0, view.height * down),
            ModalPlace::Bottom => point(x / 2.0, y),
            ModalPlace::Left => point(px(0.0), y / 2.0),
            ModalPlace::Right => point(x, y / 2.0),
        };
        let bounds = Bounds { origin, size };
        popup.update(cx, |p, _| p.panel_bounds = bounds);

        let open = popup.read(cx).open;
        let moves = self.moves.read(cx);
        let level = moves.level;
        let away = moves.pulled.away();
        let moving = !cx.reduce_motion() && moves.moving(self.place, open);
        let mut shown = if moving {
            moves.shown(self.place, open)
        } else {
            Shown {
                opacity: 1.0,
                shape: 1.0,
                scrim: 1.0,
            }
        };
        if away {
            let long = f32::from(size.along(self.place.axis())).max(1.0);
            let (by, scrim) = moves.pulled.at();
            shown.shape -= by / long;
            shown.scrim *= 1.0 - (scrim / long).clamp(0.0, 1.0);
        }
        let moving = moving || away;
        let mut effects = moving.then(|| moves.effects(self.place, open, shown, bounds));
        let grey = moves.grey(open);
        if moving {
            window.request_animation_frame();
        }
        if let Some(effects) = &mut effects
            && let Some(panel) = content.downcast_mut::<Stateful<Div>>()
        {
            effects.backdrop = lift_blur(panel, bounds, window);
        }

        let everything = Bounds {
            origin: Point::default(),
            size: view,
        };
        let viewer = self.place == ModalPlace::Viewer;
        let ask = popup.clone();
        let mut scrim = div()
            .id((self.id.clone(), "scrim"))
            .size_full()
            .occlude()
            .bg(cx.theme().tokens.backdrop_scrim)
            // A press on it leaves the focus where it is.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .when(viewer, |scrim| {
                // brightness(0.6), over the page made grey.
                let dims = div().absolute().inset_0().bg(gpui::black().opacity(0.4));
                scrim.child(dims).when(grey, |scrim| {
                    scrim.backdrop_blur(px(0.0)).backdrop_saturate(0.0)
                })
            })
            .when(!viewer, |scrim| scrim.backdrop_blur(px(8.0)))
            .when(self.dismissible, |scrim| {
                scrim.on_click(move |_, window, cx| Popup::set_open(&ask, false, window, cx))
            });
        let scrim_effects = moving.then(|| LayerEffects {
            opacity: shown.scrim,
            backdrop: lift_blur(&mut scrim, everything, window),
            ..LayerEffects::default()
        });

        let mut floating = Over {
            popup: popup.clone(),
            scrim: scrim.into_any_element(),
            scrim_effects,
            content,
            at: origin,
            effects,
            sheet: (open && self.dismissible && self.place.is_sheet())
                .then(|| (self.place, self.moves.clone())),
        }
        .into_any_element();
        floating = keep_theme(floating, cx);
        floating.layout_as_root(view.map(AvailableSpace::Definite), window, cx);
        window.defer_draw(floating, Point::default(), LEVEL + level, None);

        if self.moves.read(cx).arriving {
            self.moves.update(cx, |m, _| m.arriving = false);
            let initial = self.initial_focus.take();
            let then = window.focused(cx);
            window.defer(cx, move |window, cx| {
                let panel = popup.read(cx).panel.clone();
                // A key pressed before it drew may have closed it and put the focus elsewhere.
                let moved = window.focused(cx) != then && !panel.contains_focused(window, cx);
                if moved {
                    return;
                }
                if let Some(initial) = initial {
                    initial.focus(window, cx);
                } else if panel.is_focused(window) {
                    keep_inside(&popup, false, window, cx);
                }
            });
        }
    }
}

/// Brings the focus back into `modal` if it's not on something in it: to the first, or the last
/// going `back`.
pub(super) fn keep_inside(modal: &Entity<Popup>, back: bool, window: &mut Window, cx: &mut App) {
    let p = modal.read(cx);
    let (panel, end) = (p.panel.clone(), p.end.clone());
    let inside = |window: &Window, cx: &App| {
        panel.contains_focused(window, cx) && !panel.is_focused(window) && !end.is_focused(window)
    };
    if inside(window, cx) {
        return;
    }
    if back {
        end.focus(window, cx);
        window.focus_prev(cx);
    } else {
        panel.focus(window, cx);
        window.focus_next(cx);
    }
    if !inside(window, cx) {
        panel.focus(window, cx);
    }
}

impl ModalPlace {
    fn is_sheet(self) -> bool {
        matches!(self, Self::Bottom | Self::Left | Self::Right)
    }

    /// Which way a sheet slides.
    fn axis(self) -> Axis {
        match self {
            Self::Left | Self::Right => Axis::Horizontal,
            _ => Axis::Vertical,
        }
    }
}

/// Follows a finger swiping a sheet back to its edge: let go far enough along, or flicked, it
/// asks to close; otherwise it springs back.
fn pull(
    place: ModalPlace,
    sheet: Hitbox,
    popup: &Entity<Popup>,
    moves: &Entity<Moves>,
    window: &mut Window,
    cx: &App,
) {
    let sign = if place == ModalPlace::Left { -1.0 } else { 1.0 };
    let finger = moves.read(cx).pulled.finger.clone();
    let (popup, moves) = (popup.clone(), moves.clone());
    finger.listen(
        sheet,
        place.axis(),
        sign,
        window,
        move |swipe, window, cx| {
            let still = cx.reduce_motion();
            moves.update(cx, |m, _| match swipe {
                Swipe::Move(d) if d < 0.0 => {
                    m.pulled.by = RUBBER * d / (RUBBER - d);
                    m.pulled.let_go = None;
                }
                Swipe::Move(d) => {
                    m.pulled.by = d;
                    m.pulled.let_go = None;
                }
                _ if still => m.pulled.by = 0.0,
                _ => m.pulled.let_go = Some(Instant::now()),
            });
            if let Swipe::Release { d, speed } = swipe
                && (d > SWIPE_COMMIT || d > 0.0 && speed > FLICK_SPEED)
            {
                Popup::set_open(&popup, false, window, cx);
            }
        },
    );
}

impl Moves {
    fn elapsed(&self) -> f32 {
        self.at.map_or(f32::MAX, since)
    }

    /// How long its panel takes.
    fn ms(&self, place: ModalPlace, open: bool) -> f32 {
        match place {
            ModalPlace::Center | ModalPlace::Top(_) if self.origin.is_some() => 280.0,
            ModalPlace::Center | ModalPlace::Top(_) => 200.0,
            ModalPlace::Bottom | ModalPlace::Left | ModalPlace::Right => SHEET_MS,
            ModalPlace::Viewer if open => VIEWER_OPENS_MS,
            ModalPlace::Viewer => 170.0,
        }
    }

    fn moving(&self, place: ModalPlace, open: bool) -> bool {
        // The viewer's page goes grey once it's in: one more frame.
        let after = if place == ModalPlace::Viewer {
            20.0
        } else {
            0.0
        };
        self.elapsed() < self.ms(place, open) + after
    }

    fn grey(&self, open: bool) -> bool {
        open && self.elapsed() >= VIEWER_OPENS_MS
    }

    fn shown(&self, place: ModalPlace, open: bool) -> Shown {
        let elapsed = self.elapsed();
        let to = if open { 1.0 } else { 0.0 };
        let on = |ms: f32| (elapsed / ms).min(1.0);
        let mix = |from: f32, t: f32| from + (to - from) * t;
        let ms = self.ms(place, open);
        let (opacity, shape) = match place {
            ModalPlace::Center | ModalPlace::Top(_) => {
                let t = ease::out_soft()(on(ms));
                (t, t)
            }
            ModalPlace::Bottom | ModalPlace::Left | ModalPlace::Right => {
                (ease::css()(on(200.0)), ease::sheet()(on(ms)))
            }
            ModalPlace::Viewer => {
                let t = ease::out_soft()(on(ms));
                (if open { t } else { on(ms) }, t)
            }
        };
        let scrim = match place {
            ModalPlace::Viewer if !open => 0.0,
            ModalPlace::Viewer => mix(self.from.scrim, ease::css()(on(VIEWER_OPENS_MS))),
            _ => mix(self.from.scrim, ease::css()(on(SCRIM_MS))),
        };
        Shown {
            opacity: mix(self.from.opacity, opacity),
            shape: mix(self.from.shape, shape),
            scrim,
        }
    }

    fn effects(
        &self,
        place: ModalPlace,
        open: bool,
        shown: Shown,
        bounds: Bounds<Pixels>,
    ) -> LayerEffects {
        let mut effects = LayerEffects {
            opacity: shown.opacity,
            origin: bounds.center(),
            ..LayerEffects::default()
        };
        let gone = 1.0 - shown.shape;
        let mut from = |hidden: f32| {
            let scale = hidden + (1.0 - hidden) * shown.shape;
            effects.scale = size(scale, scale);
        };
        match place {
            ModalPlace::Center | ModalPlace::Top(_) => {
                from(if self.origin.is_some() { 0.4 } else { 0.95 });
                effects.origin = self.origin.unwrap_or(bounds.center());
            }
            ModalPlace::Viewer => {
                from(if open { 0.75 } else { 0.6 });
                effects.origin.y = bounds.bottom() - px(VIEWER_CLOSE);
            }
            ModalPlace::Bottom => effects.translate.y = bounds.size.height * gone,
            ModalPlace::Left => effects.translate.x = -bounds.size.width * gone,
            ModalPlace::Right => effects.translate.x = bounds.size.width * gone,
        }
        effects
    }
}

impl Element for Modal {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
    ) -> (LayoutId, ()) {
        let style = Style {
            position: gpui::Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let open = self.popup.read(cx).open;
        let moves = self.moves.read(cx);
        if open || !cx.reduce_motion() && moves.moving(self.place, open) {
            self.float(window, cx);
        } else if let Some(id) = id
            && moves.at.is_some()
        {
            window.retain_element_state(id);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

/// The scrim over the window, and the modal's panel over that.
struct Over {
    popup: Entity<Popup>,
    scrim: AnyElement,
    scrim_effects: Option<LayerEffects>,
    content: AnyElement,
    at: Point<Pixels>,
    effects: Option<LayerEffects>,
    /// Which sheet it is, when a finger can swipe it away.
    sheet: Option<(ModalPlace, Entity<Moves>)>,
}

impl Element for Over {
    type RequestLayoutState = ();
    type PrepaintState = Option<Hitbox>;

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
    ) -> (LayoutId, ()) {
        let scrim = self.scrim.request_layout(window, cx);
        let mut style = Style::default();
        style.size = window.viewport_size().map(Into::into);
        (window.request_layout(style, [scrim], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Hitbox> {
        self.scrim.prepaint(window, cx);
        Popup::within(&self.popup, || {
            self.content.prepaint_at(self.at, window, cx)
        });
        self.sheet.as_ref()?;
        let bounds = self.popup.read(cx).panel_bounds;
        Some(window.insert_hitbox(bounds, HitboxBehavior::Normal))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Option<Hitbox>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(((place, moves), sheet)) = self.sheet.take().zip(hitbox.take()) {
            pull(place, sheet, &self.popup, &moves, window, cx);
        }
        match self.scrim_effects.take() {
            Some(effects) => window.paint_effects(effects, |window| self.scrim.paint(window, cx)),
            None => self.scrim.paint(window, cx),
        }
        let mut draw = |window: &mut Window| {
            Popup::within(&self.popup, || {
                window.with_grayscale_text(|window| self.content.paint(window, cx))
            })
        };
        match self.effects.take() {
            Some(effects) => window.paint_effects(effects, draw),
            None => draw(window),
        }
    }
}
