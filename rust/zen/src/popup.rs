//! Popups: placed against their trigger, above everything else, moving as popupMotion.ts has them;
//! and the stack of those open, which Escape, Tab and clicks outside go by.

mod modal;

use std::{cell::RefCell, rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, AvailableSpace, BackdropStyle, Bounds, ClickEvent, ContentMask, DispatchPhase,
    Div, Element, ElementId, Entity, FocusHandle, Global, GlobalElementId, HitboxBehavior,
    InspectorElementId, IntoElement, KeyDownEvent, LayerEffects, LayoutId, LongPressEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Size, Stateful,
    Style, Task, TouchPhase, WeakEntity, Window, WindowId, div, point, prelude::*, px, size,
    transparent_black,
};

use crate::{
    Button, FieldControl, GlassExt, Pose, Spring, Theme, css_shadow, ease, interaction::kept,
    styles::top_light, themed::keep_theme,
};

pub(crate) use modal::{Modal, ModalPlace};

/// Where a popup is lined up with its trigger, along the edge it opens from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// Which side of its trigger a popup opens on: under it (over it if there's no room), or after it
/// (before it if there's no room).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Below,
    Beside,
}

/// How wide a popup is against its trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PopupWidth {
    /// As its content.
    #[default]
    Auto,
    AtLeast,
    Match,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Placement {
    pub side: Side,
    pub align: Align,
    pub offset: f32,
    pub width: PopupWidth,
    /// How far past the trigger's edges it's lined up with, for a submenu level with its item
    /// inside its own padding.
    pub level: f32,
    /// The least it keeps from the window's edges.
    pub edge: f32,
}

/// The way from a popup to its trigger, and the point of its facing edge nearest the trigger, as
/// a fraction of its box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Facing {
    dx: f32,
    dy: f32,
    origin: Point<f32>,
}

impl Placement {
    /// Where a popup of `size` goes against `trigger`: where it fits, trying the other edge, then
    /// the other side, then both, as `position-try-fallbacks` does; kept inside the window.
    fn place(
        &self,
        trigger: Bounds<Pixels>,
        size: Size<Pixels>,
        window: Size<Pixels>,
    ) -> Bounds<Pixels> {
        let (gap, edge) = (px(self.offset), px(self.edge));
        let mut trigger = trigger;
        trigger.origin.y -= px(self.level);
        trigger.size.height += px(self.level * 2.0);
        // Below, its gap is a margin, on both sides.
        let edge_y = match self.side {
            Side::Below => gap.max(edge),
            Side::Beside => edge,
        };
        let fits = |b: Bounds<Pixels>| {
            b.left() >= edge
                && b.top() >= edge_y
                && b.right() <= window.width - edge
                && b.bottom() <= window.height - edge_y
        };
        let at = |inline: bool, block: bool| {
            let along = |start: Pixels, end: Pixels, length: Pixels, flip: bool| match self.align {
                Align::Center => start + (end - start - length) / 2.0,
                Align::Start if !flip => start,
                Align::End if flip => start,
                _ => end - length,
            };
            let across = |start: Pixels, end: Pixels, length: Pixels, flip: bool| {
                if flip {
                    start - gap - length
                } else {
                    end + gap
                }
            };
            let origin = match self.side {
                Side::Below => point(
                    along(trigger.left(), trigger.right(), size.width, inline),
                    across(trigger.top(), trigger.bottom(), size.height, block),
                ),
                Side::Beside => point(
                    across(trigger.left(), trigger.right(), size.width, inline),
                    along(trigger.top(), trigger.bottom(), size.height, block),
                ),
            };
            Bounds { origin, size }
        };
        let clamp_x = |v: Pixels| v.min(window.width - size.width - edge).max(edge);
        let clamp_y = |v: Pixels| v.min(window.height - size.height - edge_y).max(edge_y);
        // Centred, only the side it's on flips; along the trigger it's shifted to fit.
        let tries: &[(bool, bool)] = match (self.align, self.side) {
            (Align::Center, Side::Below) => &[(false, false), (false, true)],
            (Align::Center, Side::Beside) => &[(false, false), (true, false)],
            _ => &[(false, false), (true, false), (false, true), (true, true)],
        };
        let shifted = |(inline, block)| {
            let mut b: Bounds<Pixels> = at(inline, block);
            if self.align == Align::Center {
                match self.side {
                    Side::Below => b.origin.x = clamp_x(b.origin.x),
                    Side::Beside => b.origin.y = clamp_y(b.origin.y),
                }
            }
            b
        };
        tries
            .iter()
            .map(|t| shifted(*t))
            .find(|b| fits(*b))
            .unwrap_or_else(|| {
                let b = at(false, false);
                Bounds {
                    origin: point(clamp_x(b.origin.x), clamp_y(b.origin.y)),
                    size,
                }
            })
    }
}

impl Facing {
    fn of(popup: Bounds<Pixels>, trigger: Bounds<Pixels>) -> Self {
        let part = |v: Pixels, length: Pixels| {
            if length > px(0.0) {
                (v / length).clamp(0.0, 1.0)
            } else {
                0.5
            }
        };
        let center = trigger.center() - popup.origin;
        let (x, y) = (
            part(center.x, popup.size.width),
            part(center.y, popup.size.height),
        );
        let facing = |dx, dy, x, y| Facing {
            dx,
            dy,
            origin: point(x, y),
        };
        if popup.top() >= trigger.bottom() - px(1.0) {
            facing(0.0, -1.0, x, 0.0)
        } else if popup.bottom() <= trigger.top() + px(1.0) {
            facing(0.0, 1.0, x, 1.0)
        } else if popup.left() >= trigger.center().x {
            facing(-1.0, 0.0, 0.0, y)
        } else {
            facing(1.0, 0.0, 1.0, y)
        }
    }
}

/// What a popup is to the others open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    /// One at a time, but for one inside another; closed by a click outside or Escape.
    #[default]
    Auto,
    /// Shown while its trigger is pointed at or focused.
    Hover { open_ms: u32, close_ms: u32 },
    /// The window's one tooltip, which gives way to any popup opened by a press.
    Tooltip,
    /// Over the page, which goes inert until its owner closes it.
    Modal { dismissible: bool },
}

pub(crate) type OnOpen = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A popup's state, kept from frame to frame.
pub(crate) struct Popup {
    kind: Kind,
    open: bool,
    /// When it last opened or shut, and how much of it showed then.
    moved: Option<(Instant, f32)>,
    parent: Option<WeakEntity<Popup>>,
    /// Around the trigger and around the panel: what has the focus is found by them.
    trigger: FocusHandle,
    pub panel: FocusHandle,
    /// After the last tab stop in the panel.
    end: FocusHandle,
    /// What had the focus as it opened.
    returns: Option<FocusHandle>,
    trigger_bounds: Bounds<Pixels>,
    panel_bounds: Bounds<Pixels>,
    facing: Facing,
    size: Size<Pixels>,
    /// The size it's easing from, and since when.
    resized: Option<(Size<Pixels>, Instant)>,
    /// Where it was before it moved on to another trigger, and since when.
    handed: Option<(Bounds<Pixels>, Instant)>,
    on_open_change: Option<OnOpen>,
    timer: Option<Task<()>>,
    trigger_focused: bool,
    hovered: (bool, bool),
    /// Where the pointer asked for it, in place of a trigger: a context menu.
    point: Option<Point<Pixels>>,
    /// Whether the focus goes into it as it opens.
    takes_focus: bool,
}

/// Those open, in the order they opened.
#[derive(Default)]
struct Stack(Vec<(WindowId, WeakEntity<Popup>)>);

impl Global for Stack {}

thread_local! {
    static AROUND: RefCell<Vec<Entity<Popup>>> = const { RefCell::new(Vec::new()) };
}

const RESIZE_MS: f32 = 220.0;
const SHUT_MS: f32 = 180.0;
const ROW_DROP: f32 = 8.0;
const ROW_GAP: f32 = 45.0;
/// Rows after this many come with the last: a long list doesn't keep arriving.
const ROW_CAP: usize = 6;

fn since(at: Instant) -> f32 {
    at.elapsed().as_secs_f32() * 1000.0
}

impl Popup {
    /// The popup `id` keeps, told how it's used this time.
    pub fn of(
        id: &ElementId,
        kind: Kind,
        on_open_change: Option<OnOpen>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Popup> {
        let popup = window.use_keyed_state((id.clone(), "popup"), cx, |_, cx| Popup::new(kind, cx));
        popup.update(cx, |p, _| {
            p.kind = kind;
            p.on_open_change = on_open_change;
            p.parent = Popup::around().map(|p| p.downgrade());
        });
        popup
    }

    pub fn new(kind: Kind, cx: &App) -> Self {
        Popup {
            kind,
            open: false,
            moved: None,
            parent: None,
            trigger: cx.focus_handle(),
            panel: cx.focus_handle(),
            end: cx.focus_handle(),
            returns: None,
            trigger_bounds: Bounds::default(),
            panel_bounds: Bounds::default(),
            facing: Facing::default(),
            size: Size::default(),
            resized: None,
            handed: None,
            on_open_change: None,
            timer: None,
            trigger_focused: false,
            hovered: (false, false),
            point: None,
            takes_focus: false,
        }
    }

    /// Follows `open` when its owner keeps it, and opens at first when `default_open`.
    pub fn follow(
        popup: &Entity<Popup>,
        id: &ElementId,
        open: Option<bool>,
        default_open: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (_, fresh) = kept(id, "fresh", None, || true, window, cx);
        let first = fresh.update(cx, |fresh, _| std::mem::take(fresh));
        let target = open.or((first && default_open).then_some(true));
        if let Some(target) = target
            && target != popup.read(cx).open
        {
            Popup::change(popup, target, true, true, window, cx);
        }
    }

    /// The popup around what's being rendered.
    pub fn around() -> Option<Entity<Popup>> {
        AROUND.with_borrow(|popups| popups.last().cloned())
    }

    fn is_modal(&self) -> bool {
        matches!(self.kind, Kind::Modal { .. })
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(popup: &Entity<Popup>, open: bool, window: &mut Window, cx: &mut App) {
        if popup.read(cx).is_modal() {
            // Its owner keeps whether it's open.
            if let Some(ask) = popup.read(cx).on_open_change.clone() {
                window.defer(cx, move |window, cx| ask(open, window, cx));
            }
            return;
        }
        Popup::change(popup, open, true, false, window, cx);
    }

    /// Opens at `point`, not at its trigger.
    pub fn open_at(popup: &Entity<Popup>, point: Point<Pixels>, window: &mut Window, cx: &mut App) {
        popup.update(cx, |p, _| p.point = Some(point));
        Popup::set_open(popup, true, window, cx);
    }

    /// Opens from `trigger`, which the focus goes back to.
    pub fn open_from(
        popup: &Entity<Popup>,
        trigger: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        Popup::set_open(popup, true, window, cx);
        popup.update(cx, |p, _| p.returns = Some(trigger.clone()));
    }

    pub fn takes_focus(popup: &Entity<Popup>, cx: &mut App) {
        popup.update(cx, |p, _| p.takes_focus = true);
    }

    /// Leaves the focus where it is as it opens, its owner keeping the keys.
    pub(crate) fn leaves_focus(popup: &Entity<Popup>, cx: &mut App) {
        popup.update(cx, |p, _| p.takes_focus = false);
    }

    /// Whether the pointer is over its panel.
    pub fn under_pointer(&self, window: &Window) -> bool {
        self.open && self.panel_bounds.contains(&window.mouse_position())
    }

    /// Moves on, open, from where it is to another trigger, easing to its new place and size.
    pub fn hand_off(popup: &Entity<Popup>, window: &mut Window, cx: &mut App) {
        // Not drawn yet, it has nowhere to move on from.
        if popup.read(cx).panel_bounds.is_empty() {
            return window.refresh();
        }
        popup.update(cx, |p, _| {
            // Another move may be on its way.
            p.handed = Some((p.panel_bounds, Instant::now()));
            p.resized = None;
        });
        window.refresh();
    }

    /// Moves a shared popup in with the one around its trigger.
    pub fn set_parent(&mut self, parent: Option<WeakEntity<Popup>>) {
        self.parent = parent;
    }

    pub fn bounds(&self) -> Bounds<Pixels> {
        self.panel_bounds
    }

    /// Its width at rest, whatever it's easing from.
    pub fn width(&self) -> Pixels {
        self.size.width
    }

    /// Whether a popup opened by a press is open on a trigger inside `scope`.
    pub fn open_in(scope: &FocusHandle, window: &Window, cx: &mut App) -> bool {
        let stack = Popup::stack(window, cx);
        stack.iter().any(|p| {
            let p = p.read(cx);
            p.kind != Kind::Tooltip && scope.contains(&p.trigger, window)
        })
    }

    /// Calls off a closing that was to come.
    pub fn stay(popup: &Entity<Popup>, cx: &mut App) {
        popup.update(cx, |p, _| p.timer = None);
    }

    pub fn toggle(popup: &Entity<Popup>, window: &mut Window, cx: &mut App) {
        let open = popup.read(cx).open;
        Popup::set_open(popup, !open, window, cx);
    }

    /// Whether `self` is inside `other`, however deep.
    fn inside(&self, other: &Entity<Popup>, cx: &App) -> bool {
        let mut parent = self.parent.clone();
        while let Some(p) = parent.and_then(|p| p.upgrade()) {
            if p == *other {
                return true;
            }
            parent = p.read(cx).parent.clone();
        }
        false
    }

    /// Those open in the window, first to last.
    fn stack(window: &Window, cx: &mut App) -> Vec<Entity<Popup>> {
        let id = window.window_handle().window_id();
        let stack = &mut cx.default_global::<Stack>().0;
        stack.retain(|(_, p)| p.upgrade().is_some());
        let here = stack.iter().filter(|(window, _)| *window == id);
        here.filter_map(|(_, p)| p.upgrade()).collect()
    }

    /// `drawing` says its owner's state changed it, as it draws, rather than what someone did.
    fn change(
        popup: &Entity<Popup>,
        open: bool,
        return_focus: bool,
        drawing: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if popup.read(cx).open == open {
            return;
        }
        let kind = popup.read(cx).kind;
        for other in Popup::stack(window, cx) {
            let gives_way = if open {
                !matches!(kind, Kind::Hover { .. } | Kind::Tooltip)
                    && match other.read(cx).kind {
                        // One at a time, but for those this one is inside.
                        Kind::Auto => !popup.read(cx).inside(&other, cx),
                        Kind::Tooltip => true,
                        _ => false,
                    }
            } else {
                other.read(cx).inside(popup, cx)
            };
            if gives_way && other != *popup {
                Popup::change(&other, false, false, false, window, cx);
            }
        }
        let had_focus = popup.read(cx).panel.contains_focused(window, cx);
        let focused = window.focused(cx);
        let id = window.window_handle().window_id();
        // Its owner may have put the focus in it, or on what holds it, before it first drew:
        // that goes with it, so it isn't where the focus goes back to.
        let gone = |p: &Popup, to: &FocusHandle| {
            p.panel.contains(to, window) || to.contains(&p.panel, window)
        };
        let reduce_motion = cx.reduce_motion();
        let returns = popup.update(cx, |p, _| {
            let shown = p.shown();
            if !p.visible(reduce_motion) {
                p.panel_bounds = Bounds::default();
            }
            p.open = open;
            p.moved = Some((Instant::now(), shown));
            p.timer = None;
            p.resized = None;
            p.handed = None;
            if open {
                p.returns = focused;
                None
            } else {
                let returns = return_focus && (had_focus || p.is_modal());
                p.returns.take().filter(|to| returns && !gone(p, to))
            }
        });
        let weak = popup.downgrade();
        let stack = &mut cx.default_global::<Stack>().0;
        stack.retain(|(_, p)| *p != weak);
        if open {
            stack.push((id, weak));
        }
        let p = popup.read(cx);
        let takes = (open && p.takes_focus).then(|| p.panel.clone());
        if let Some(to) = takes.or(returns) {
            if drawing {
                focus_after_draw(to, window, cx);
            } else {
                to.focus(window, cx);
            }
        }
        if !drawing && let Some(on_open_change) = popup.read(cx).on_open_change.clone() {
            window.defer(cx, move |window, cx| on_open_change(open, window, cx));
        }
        window.refresh();
    }

    /// Opens or shuts a hover popup after `ms`.
    pub fn after(popup: &Entity<Popup>, open: bool, ms: u32, window: &mut Window, cx: &mut App) {
        if ms == 0 {
            return Popup::set_open(popup, open, window, cx);
        }
        let weak = popup.downgrade();
        let timer = window.spawn(cx, async move |cx| {
            let wait = std::time::Duration::from_millis(ms.into());
            cx.background_executor().timer(wait).await;
            if let Some(popup) = weak.upgrade() {
                cx.update(|window, cx| {
                    // Taken first: changing the popup drops its timer, which is this.
                    let timer = popup.update(cx, |p, _| p.timer.take());
                    Popup::set_open(&popup, open, window, cx);
                    if let Some(timer) = timer {
                        timer.detach();
                    }
                })
                .ok();
            }
        });
        popup.update(cx, |p, _| p.timer = Some(timer));
    }

    /// How much of a fading popup shows.
    fn shown(&self) -> f32 {
        let target = if self.open { 1.0 } else { 0.0 };
        self.moved.map_or(0.0, |(at, from)| {
            let t = (since(at) / 150.0).min(1.0);
            from + (target - from) * ease::css()(t)
        })
    }

    /// Whether it's drawn: open, or still on its way out.
    pub(crate) fn visible(&self, reduce_motion: bool) -> bool {
        self.open || !reduce_motion && self.moved.is_some_and(|(at, _)| since(at) < SHUT_MS)
    }

    /// The popup's look now, and whether that's still changing.
    fn pose(&self, motion: PopupMotion) -> (LayerEffects, bool) {
        let elapsed = self.moved.map_or(f32::MAX, |(at, _)| since(at));
        let Facing { dx, dy, .. } = self.facing;
        let toward = |by: f32| point(px(dx * by), px(dy * by));
        let mix = |from: f32, to: f32, t: f32| from + (to - from) * t;
        let mut effects = LayerEffects::default();
        // Along the trigger and away from it.
        let scaled = |along: f32, across: f32| {
            if dy != 0.0 {
                size(along, across)
            } else {
                size(across, along)
            }
        };
        let moving = match (motion, self.open) {
            (PopupMotion::Fade, open) => {
                let t = ease::out_soft()((elapsed / SHUT_MS).min(1.0));
                // Turned back halfway, it goes on from there.
                let away = 1.0 - self.moved.map_or(1.0, |(_, shown)| shown);
                effects.opacity = self.shown();
                effects.translate = toward(6.0 * mix(away, if open { 0.0 } else { 1.0 }, t));
                elapsed < SHUT_MS
            }
            (PopupMotion::Grow, true) => {
                let ms = Spring::SHAPE.ms as f32;
                let k = Spring::SHAPE.easing()((elapsed / ms).min(1.0));
                effects.opacity = (elapsed / 150.0).min(1.0);
                effects.scale = scaled(mix(0.86, 1.0, k), mix(0.72, 1.0, k));
                effects.translate = toward(10.0 * (1.0 - k));
                elapsed < ms
            }
            (PopupMotion::Grow, false) => {
                let k = ease::out_soft()((elapsed / SHUT_MS).min(1.0));
                effects.opacity = 1.0 - (elapsed / 130.0).min(1.0);
                effects.scale = scaled(mix(1.0, 0.92, k), mix(1.0, 0.86, k));
                effects.translate = toward(ROW_DROP * k);
                elapsed < SHUT_MS
            }
        };
        (effects, moving)
    }

    /// Row `i`'s look as the popup opens, dropping in after it.
    fn row_pose(&self, i: usize) -> Pose {
        let elapsed = self.moved.map_or(f32::MAX, |(at, _)| since(at));
        let delay = 30.0 + i.min(ROW_CAP) as f32 * ROW_GAP;
        let t = ease::out_soft()(((elapsed - delay) / 260.0).clamp(0.0, 1.0));
        let from = ROW_DROP * (1.0 - t);
        Pose {
            opacity: t,
            translate: point(px(self.facing.dx * from), px(self.facing.dy * from)),
            ..Pose::REST
        }
    }

    fn rows_arriving(&self) -> bool {
        let end = 30.0 + ROW_CAP as f32 * ROW_GAP + 260.0;
        self.open && self.moved.is_some_and(|(at, _)| since(at) < end)
    }
}

/// Focuses `handle` once the frame being drawn is done: what had the focus may be drawn already.
/// If something else took the focus meanwhile (a key pressed before it drew), it stays there.
fn focus_after_draw(handle: FocusHandle, window: &mut Window, cx: &mut App) {
    let then = window.focused(cx);
    window.defer(cx, move |window, cx| {
        if window.focused(cx) == then {
            handle.focus(window, cx);
        }
    });
}

/// What a key does that nothing in the window took: Tab goes through the tab stops, in and out of
/// an open popup from its trigger; Escape closes the one opened last.
pub(crate) fn unhandled_key(event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
    let keys = event.keystroke.modifiers;
    if keys.control || keys.alt || keys.platform || keys.function {
        return false;
    }
    let stack = Popup::stack(window, cx);
    let modal = stack.iter().rposition(|p| p.read(cx).is_modal());
    let over = stack[modal.map_or(0, |i| i + 1)..].iter().rev();
    let top = over.into_iter().find(|p| p.read(cx).kind == Kind::Auto);
    let (modal, top) = (modal.map(|i| stack[i].clone()), top.cloned());
    match event.keystroke.key.as_str() {
        "escape" => {
            let shuts = top.as_ref().or(modal.as_ref());
            let Some(shuts) = shuts else {
                return false;
            };
            if shuts.read(cx).kind != (Kind::Modal { dismissible: false }) {
                Popup::set_open(shuts, false, window, cx);
            }
        }
        "tab" => {
            if let Some(top) = top {
                let p = top.read(cx);
                let (panel, trigger, returns) =
                    (p.panel.clone(), p.trigger.clone(), p.returns.clone());
                let inside = panel.contains_focused(window, cx);
                if !inside && !keys.shift && trigger.contains_focused(window, cx) {
                    let from = window.focused(cx);
                    panel.focus(window, cx);
                    window.focus_next(cx);
                    if panel.contains_focused(window, cx) && !panel.is_focused(window) {
                        return true;
                    }
                    if let Some(from) = from {
                        from.focus(window, cx);
                    }
                }
                if inside {
                    if keys.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    if panel.contains_focused(window, cx) && !panel.is_focused(window) {
                        return true;
                    }
                    // Out of it: back to the trigger, or on from there.
                    if let Some(returns) = returns {
                        returns.focus(window, cx);
                    }
                    if keys.shift {
                        return true;
                    }
                }
            }
            if keys.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            if let Some(modal) = modal
                && !crate::toast::has_focus(window, cx)
            {
                modal::keep_inside(&modal, keys.shift, window, cx);
            }
        }
        _ => return false,
    }
    true
}

/// Closes those a press at `position` is outside of, back to the one it's in (or on the trigger of).
fn press_outside(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    for popup in Popup::stack(window, cx).into_iter().rev() {
        let p = popup.read(cx);
        match p.kind {
            Kind::Auto => {}
            Kind::Hover { .. } | Kind::Tooltip => continue,
            // What's under it is out of reach.
            Kind::Modal { .. } => return,
        }
        if p.panel_bounds.contains(&position) || p.trigger_bounds.contains(&position) {
            return;
        }
        // The press then moves the focus itself, if it's on something that takes it.
        Popup::change(&popup, false, true, false, window, cx);
    }
}

/// How a popup arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PopupMotion {
    /// It grows out of the edge facing the trigger.
    Grow,
    /// It fades, its gap widening: a tooltip.
    Fade,
}

/// An element that opens and closes a popup when pressed: a [`Button`], or a div with an id. It's
/// given whether the popup is open, to say so, and what to call when it's pressed.
pub trait PopupTrigger: IntoElement + 'static {
    fn opens(
        self,
        open: bool,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self;
}

impl PopupTrigger for Button {
    fn opens(
        self,
        open: bool,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.popup_open(open).on_click(toggle)
    }
}

impl PopupTrigger for Stateful<Div> {
    fn opens(
        self,
        open: bool,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.aria_expanded(open).on_click(toggle)
    }
}

/// A popup panel's look: blurred glass with a deeper shadow and a soft glow (POPUP in the web library).
pub(crate) fn popup_look<E: Styled>(element: E, theme: &Theme) -> E {
    let t = &theme.tokens;
    menu_look(element, theme).shadow(vec![
        top_light(0.06),
        t.popup_shadow.to_gpui(),
        css_shadow(t.glow.color(0.5 * t.glow_k()), 0.0, 0.0, 40.0, -20.0, false),
    ])
}

/// A menu's: the same glass, with its own shadow.
pub(crate) fn menu_look<E: Styled>(element: E, theme: &Theme) -> E {
    let t = &theme.tokens;
    element
        .glass(theme)
        .glass_blur()
        .rounded(px(t.radius + 2.0))
        .text_color(t.foreground.color(1.0))
}

/// A popup's panel: its box with its look and style, and what's in it.
pub(crate) struct Panel {
    pub shell: Stateful<Div>,
    pub children: Vec<AnyElement>,
    /// Whether what's in it drops in, one after another: for popups opened now and then.
    pub rows: bool,
}

type BuildPanel = Box<dyn FnOnce(&mut Window, &mut App) -> Panel>;

/// A trigger, laid out as if alone, and its popup over everything while it shows.
pub(crate) struct Anchored {
    id: ElementId,
    popup: Entity<Popup>,
    place: Placement,
    motion: PopupMotion,
    trigger: AnyElement,
    panel: Option<BuildPanel>,
    on_trigger_key: Option<OnTriggerKey>,
    /// A right click on the trigger opens it there.
    context: bool,
    /// What it's placed against, in place of the whole trigger.
    against: Option<FocusHandle>,
    shared: Option<Shared>,
}

/// One trigger of a popup several share.
pub(crate) struct Shared {
    /// Around this trigger.
    pub scope: FocusHandle,
    /// Whether it's this one the popup is at.
    pub here: bool,
    /// Listens for what opens it, as the trigger is painted.
    pub follow: Box<dyn FnOnce(gpui::Hitbox, &mut Window, &mut App)>,
}

/// A key pressed on the trigger, not in the panel; says whether it took it.
type OnTriggerKey = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) -> bool>;

impl Anchored {
    pub fn new(
        id: ElementId,
        popup: Entity<Popup>,
        place: Placement,
        motion: PopupMotion,
        trigger: impl IntoElement,
        panel: impl FnOnce(&mut Window, &mut App) -> Panel + 'static,
    ) -> Self {
        Self {
            id: (id, "anchored").into(),
            popup,
            place,
            motion,
            trigger: trigger.into_any_element(),
            panel: Some(Box::new(panel)),
            on_trigger_key: None,
            context: false,
            against: None,
            shared: None,
        }
    }

    pub fn shared(mut self, shared: Shared) -> Self {
        self.shared = Some(shared);
        self
    }

    pub fn on_trigger_key(
        mut self,
        f: impl Fn(&KeyDownEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_trigger_key = Some(Rc::new(f));
        self
    }

    /// Opens where the trigger is right-clicked, rather than against it.
    pub fn context(mut self) -> Self {
        self.context = true;
        self
    }

    /// Placed against the part of the trigger with this focus handle.
    pub fn against(mut self, part: Option<FocusHandle>) -> Self {
        self.against = part;
        self
    }

    fn listen(&mut self, bounds: Bounds<Pixels>, trigger: gpui::Hitbox, window: &mut Window) {
        if let Some(on_key) = self.on_trigger_key.take() {
            let popup = self.popup.clone();
            window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
                let p = popup.read(cx);
                if phase == DispatchPhase::Bubble
                    && !p.panel.contains_focused(window, cx)
                    && on_key(event, window, cx)
                {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            });
        }
        if self.context {
            let (popup, held) = (self.popup.clone(), trigger.clone());
            window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && event.phase == TouchPhase::Started
                    && !window.default_prevented()
                    && held.is_hovered(window)
                {
                    window.prevent_default();
                    Popup::open_at(&popup, event.position, window, cx);
                }
            });
            let popup = self.popup.clone();
            let ask = move |button, position, window: &mut Window, cx: &mut App| {
                if button == MouseButton::Right && trigger.is_hovered(window) {
                    Popup::open_at(&popup, position, window, cx);
                    cx.stop_propagation();
                }
            };
            // As the system asks for one: on the press on macOS, on letting go elsewhere.
            if cfg!(target_os = "macos") {
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble {
                        ask(event.button, event.position, window, cx);
                    }
                });
            } else {
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble {
                        ask(event.button, event.position, window, cx);
                    }
                });
            }
            let popup = self.popup.clone();
            window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
                let key = &event.keystroke;
                let asks = key.key == "menu" || key.key == "f10" && key.modifiers.shift;
                if phase == DispatchPhase::Bubble && asks && !popup.read(cx).open {
                    Popup::open_at(&popup, bounds.bottom_left(), window, cx);
                    cx.stop_propagation();
                }
            });
        }
    }

    /// Shows while the trigger is pointed at or has keyboard focus.
    fn follow_pointer(&self, trigger: gpui::Hitbox, window: &mut Window, cx: &mut App) {
        let Kind::Hover { open_ms, close_ms } = self.popup.read(cx).kind else {
            return;
        };
        let popup = self.popup.clone();
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let on_trigger = trigger.is_hovered(window);
            let p = popup.read(cx);
            let on_panel = p.open && p.panel_bounds.contains(&window.mouse_position());
            let was = p.hovered;
            if was == (on_trigger, on_panel) {
                return;
            }
            popup.update(cx, |p, _| p.hovered = (on_trigger, on_panel));
            if on_panel || on_trigger && popup.read(cx).open {
                popup.update(cx, |p, _| p.timer = None);
            } else if on_trigger {
                Popup::after(&popup, true, open_ms, window, cx);
            } else {
                Popup::after(&popup, false, close_ms, window, cx);
            }
        });
        let p = self.popup.read(cx);
        let focused =
            p.trigger.contains_focused(window, cx) || p.panel.contains_focused(window, cx);
        if focused != p.trigger_focused {
            let popup = self.popup.clone();
            popup.update(cx, |p, _| p.trigger_focused = focused);
            // Keyboard focus only: a click focusing the trigger shouldn't pop it open.
            if !focused || window.last_input_was_keyboard() {
                window.defer(cx, move |window, cx| {
                    Popup::set_open(&popup, focused, window, cx);
                });
            }
        }
        let popup = self.popup.clone();
        window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble && event.keystroke.key == "escape" {
                Popup::set_open(&popup, false, window, cx);
            }
        });
    }

    /// Lays the panel out, places it and hands it to be drawn over the rest.
    fn float(&mut self, trigger: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some(build) = self.panel.take() else {
            return;
        };
        let reduce_motion = cx.reduce_motion();
        let place = self.place;
        let popup = self.popup.clone();
        let view = window.viewport_size();
        let mut content = Popup::within(&popup, || {
            FieldControl::outside(|| {
                let Panel {
                    mut shell,
                    mut children,
                    rows,
                } = build(window, cx);
                let p = popup.read(cx);
                if rows && children.len() > 1 && p.rows_arriving() && !reduce_motion {
                    window.request_animation_frame();
                    children = children
                        .into_iter()
                        .enumerate()
                        .map(|(i, child)| {
                            let pose = p.row_pose(i);
                            Posed { child, pose }.into_any_element()
                        })
                        .collect();
                }
                let style = shell.style();
                match place.width {
                    PopupWidth::Auto => {}
                    PopupWidth::AtLeast => {
                        style
                            .min_size
                            .width
                            .get_or_insert(trigger.size.width.into());
                    }
                    PopupWidth::Match => style.size.width = Some(trigger.size.width.into()),
                }
                style.max_size.width.get_or_insert(view.width.into());
                let (panel, end) = (p.panel.clone(), p.end.clone());
                let shell = shell
                    // A tooltip on its way out leaves what's under it to the pointer.
                    .when(p.open || p.kind != Kind::Tooltip, |shell| shell.occlude())
                    .track_focus(&panel)
                    .children(children)
                    .child(div().absolute().size_0().track_focus(&end));
                let mut content = shell.into_any_element();
                let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
                let natural = content.layout_as_root(free, window, cx);
                Measured { content, natural }
            })
        });

        let natural = content.natural;
        let (size, easing) = popup.update(cx, |p, _| {
            let settled = p.open
                && p.moved
                    .is_some_and(|(at, _)| since(at) >= Spring::SHAPE.ms as f32);
            let now = p.eased_size();
            if p.handed.is_some_and(|(_, at)| since(at) >= RESIZE_MS) {
                p.handed = None;
            }
            if p.handed.is_some() {
                p.size = natural;
            }
            if p.size != natural {
                if settled && p.size.width > px(0.0) && !reduce_motion {
                    p.resized = Some((now, Instant::now()));
                }
                p.size = natural;
            }
            let size = p.eased_size();
            (size, size != natural)
        });
        let mut bounds = place.place(trigger, size, view);
        let handed = popup.read(cx).handed.filter(|_| !reduce_motion);
        if let Some((from, at)) = handed {
            let k = ease::out_soft()(since(at) / RESIZE_MS);
            let mix = |from: Pixels, to: Pixels| from + (to - from) * k;
            bounds = Bounds {
                origin: point(
                    mix(from.origin.x, bounds.origin.x),
                    mix(from.origin.y, bounds.origin.y),
                ),
                size: gpui::size(
                    mix(from.size.width, size.width),
                    mix(from.size.height, size.height),
                ),
            };
        }
        let (size, easing) = (bounds.size, easing || handed.is_some());
        let effects = popup.update(cx, |p, _| {
            p.trigger_bounds = trigger;
            p.panel_bounds = bounds;
            p.facing = Facing::of(bounds, trigger);
            let (mut effects, moving) = p.pose(self.motion);
            let origin = p.facing.origin;
            effects.origin =
                bounds.origin + point(bounds.size.width * origin.x, bounds.size.height * origin.y);
            (moving && !reduce_motion).then_some(effects)
        });
        if easing || effects.is_some() {
            window.request_animation_frame();
        }

        // Its box is drawn apart from what's in it, to ease to a new size while that has its own.
        let mut shell = match content.content.downcast_mut::<Stateful<Div>>() {
            Some(panel) => take_look(panel),
            None => div(),
        };
        let backdrop = effects
            .is_some()
            .then(|| lift_blur(&mut shell, bounds, window));
        let effects = effects.map(|effects| LayerEffects {
            backdrop: backdrop.flatten(),
            ..effects
        });
        let level = Popup::stack(window, cx)
            .iter()
            .position(|p| *p == popup)
            .unwrap_or(0);
        let mut floating = Floating {
            popup,
            shell: shell.size_full().into_any_element(),
            content: content.content,
            size,
            effects,
            clip: easing,
        }
        .into_any_element();
        floating = keep_theme(floating, cx);
        let available = size.map(AvailableSpace::Definite);
        floating.layout_as_root(available, window, cx);
        window.defer_draw(floating, bounds.origin, LEVEL + level, None);
    }
}

/// `panel`'s box by itself, taken off it but for the room its border takes.
pub(crate) fn take_look(panel: &mut impl Styled) -> Div {
    let mut shell = div();
    let (style, look) = (panel.style(), shell.style());
    look.background = style.background.take();
    look.box_shadow = style.box_shadow.take();
    look.border_color = style.border_color.replace(transparent_black());
    look.border_widths = style.border_widths.clone();
    look.corner_radii = style.corner_radii.clone();
    look.backdrop_blur = style.backdrop_blur.take();
    look.backdrop_saturation = style.backdrop_saturation.take();
    shell
}

/// Takes `element`'s blur off it, for the layer it's in to draw: inside one there's nothing to blur.
pub(crate) fn lift_blur(
    element: &mut impl Styled,
    bounds: Bounds<Pixels>,
    window: &Window,
) -> Option<BackdropStyle> {
    let look = element.style();
    let blur = look.backdrop_blur.take()?;
    let mut resolved = Style::default();
    resolved.refine(look);
    Some(BackdropStyle {
        bounds,
        corner_radii: resolved
            .corner_radii
            .to_pixels(window.rem_size())
            .clamp_radii_for_quad_size(bounds.size),
        blur,
        saturation: look.backdrop_saturation.unwrap_or(1.0),
    })
}

/// Over anything an app defers itself.
pub(crate) const LEVEL: usize = 1000;

struct Measured {
    content: AnyElement,
    natural: Size<Pixels>,
}

impl Popup {
    pub(crate) fn within<R>(popup: &Entity<Popup>, f: impl FnOnce() -> R) -> R {
        AROUND.with_borrow_mut(|popups| popups.push(popup.clone()));
        let result = f();
        AROUND.with_borrow_mut(|popups| popups.pop());
        result
    }

    /// Its size now, on its way to the one it has.
    fn eased_size(&self) -> Size<Pixels> {
        let Some((from, at)) = self.resized else {
            return self.size;
        };
        let t = since(at) / RESIZE_MS;
        if t >= 1.0 {
            return self.size;
        }
        let k = ease::out_soft()(t);
        size(
            from.width + (self.size.width - from.width) * k,
            from.height + (self.size.height - from.height) * k,
        )
    }
}

impl Element for Anchored {
    type RequestLayoutState = ();
    type PrepaintState = gpui::Hitbox;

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
        (self.trigger.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let scope = match &self.shared {
            Some(shared) => shared.scope.clone(),
            None => self.popup.read(cx).trigger.clone(),
        };
        window.set_focus_handle(&scope, cx);
        self.trigger.prepaint(window, cx);
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        if self.shared.as_ref().is_some_and(|s| !s.here) {
        } else if !self.popup.read(cx).visible(cx.reduce_motion()) {
            if let Some(id) = id
                && self.popup.read(cx).moved.is_some()
            {
                window.retain_element_state(id);
            }
        } else if let Some(point) = self.popup.read(cx).point.filter(|_| self.context) {
            self.float(Bounds::new(point, Size::default()), window, cx);
        } else if window.content_mask().bounds.intersects(&bounds) {
            // Scrolled out of sight, its popup goes with it.
            let part = self.against.as_ref().and_then(|p| window.focus_bounds(p));
            self.float(part.unwrap_or(bounds), window, cx);
        } else if let Some(id) = id {
            window.retain_element_state(id);
        }
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Before the trigger is painted: after, its dispatch node would be the one listening.
        match self.shared.take() {
            Some(shared) => (shared.follow)(hitbox.clone(), window, cx),
            None => self.follow_pointer(hitbox.clone(), window, cx),
        }
        self.listen(bounds, hitbox.clone(), window);
        self.trigger.paint(window, cx);
    }
}

/// A popup's panel, placed and sized.
struct Floating {
    popup: Entity<Popup>,
    shell: AnyElement,
    content: AnyElement,
    size: Size<Pixels>,
    effects: Option<LayerEffects>,
    clip: bool,
}

impl Element for Floating {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
        let shell = self.shell.request_layout(window, cx);
        let mut style = Style::default();
        style.size = self.size.map(Into::into);
        (window.request_layout(style, [shell], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.shell.prepaint(window, cx);
        let mask = self.clip.then_some(ContentMask { bounds });
        Popup::within(&self.popup, || {
            window.with_content_mask(mask, |window| {
                self.content.prepaint_at(bounds.origin, window, cx)
            })
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let popup = self.popup.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            // The last one opened answers for them all.
            if phase == DispatchPhase::Capture && Popup::stack(window, cx).last() == Some(&popup) {
                press_outside(event.position, window, cx);
            }
        });
        let mask = self.clip.then_some(ContentMask { bounds });
        let mut draw = |window: &mut Window| {
            self.shell.paint(window, cx);
            Popup::within(&self.popup, || {
                window.with_content_mask(mask, |window| {
                    // Its blur is the shell's, drawn apart from it.
                    window.with_grayscale_text(|window| self.content.paint(window, cx))
                })
            });
        };
        match self.effects.take() {
            Some(effects) => window.paint_effects(effects, draw),
            None => draw(window),
        }
    }
}

/// An element in a pose, laid out as if without it.
pub(crate) struct Posed {
    pub child: AnyElement,
    pub pose: Pose,
}

impl Element for Posed {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.pose == Pose::REST {
            return self.child.paint(window, cx);
        }
        let effects = LayerEffects {
            opacity: self.pose.opacity,
            scale: size(self.pose.scale, self.pose.scale),
            origin: bounds.center(),
            translate: self.pose.translate,
            ..LayerEffects::default()
        };
        window.paint_effects(effects, |window| self.child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, bounds, point, px, size};

    use super::*;

    fn placed(align: Align, side: Side, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        let trigger = bounds(point(px(x), px(y)), size(px(80.0), px(40.0)));
        let place = Placement {
            align,
            side,
            offset: 5.0,
            ..Placement::default()
        };
        let at: Bounds<_> = place.place(trigger, size(px(w), px(h)), size(px(400.0), px(300.0)));
        (at.origin.x.into(), at.origin.y.into())
    }

    #[test]
    fn popups_go_where_they_fit() {
        use Align::*;
        use Side::*;
        assert_eq!(placed(Start, Below, 20.0, 20.0, 200.0, 100.0), (20.0, 65.0));
        assert_eq!(placed(End, Below, 200.0, 20.0, 200.0, 100.0), (80.0, 65.0));
        // No room after: the other edge; none under: over it.
        assert_eq!(
            placed(Start, Below, 300.0, 20.0, 200.0, 100.0),
            (180.0, 65.0)
        );
        assert_eq!(
            placed(Start, Below, 20.0, 200.0, 200.0, 100.0),
            (20.0, 95.0)
        );
        assert_eq!(
            placed(Start, Below, 300.0, 200.0, 200.0, 100.0),
            (180.0, 95.0)
        );
        // Centred, it's shifted to stay in the window.
        assert_eq!(
            placed(Center, Below, 160.0, 20.0, 100.0, 50.0),
            (150.0, 65.0)
        );
        assert_eq!(placed(Center, Below, 0.0, 20.0, 100.0, 50.0), (0.0, 65.0));
        assert_eq!(
            placed(Center, Beside, 20.0, 20.0, 100.0, 20.0),
            (105.0, 30.0)
        );
        assert_eq!(
            placed(Center, Beside, 300.0, 20.0, 100.0, 20.0),
            (195.0, 30.0)
        );
        // Nowhere: where it was meant to be, as far in as it goes.
        assert_eq!(placed(Start, Below, 20.0, 150.0, 200.0, 290.0), (20.0, 5.0));
    }
}
