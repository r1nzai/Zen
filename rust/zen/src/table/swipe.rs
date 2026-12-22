//! What a row has behind it, at its end.

use std::{cell::RefCell, rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, Axis, Bounds, ClickEvent, CursorStyle, DispatchPhase, ElementId, FocusHandle,
    FontWeight, Hitbox, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Role,
    SharedString, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, TextSize, Tokens, ZenTextExt, ease,
    interaction::control_focus,
    styles::transition,
    swipe::{FLICK_SPEED, Finger, Swipe},
};

const SETTLE_MS: f32 = 300.0;

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One of the actions behind a row (see [`TableRow::swipe_action`](crate::TableRow::swipe_action)):
/// it fills the row's height.
pub struct TableSwipeAction {
    text: SharedString,
    label: Option<SharedString>,
    negative: bool,
    on_click: Option<OnClick>,
}

impl TableSwipeAction {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            label: None,
            negative: false,
            on_click: None,
        }
    }

    /// What a screen reader calls it, when its text doesn't say enough: "Delete Weekly shop".
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// For what can't be undone: Delete.
    pub fn negative(mut self) -> Self {
        self.negative = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    fn build(
        self,
        id: ElementId,
        tray: &Rc<RefCell<Tray>>,
        t: &Tokens,
        window: &mut Window,
        cx: &mut App,
    ) -> (AnyElement, FocusHandle) {
        let (focus, focus_visible) = control_focus(&id, window, cx);
        let (rest, hovered) = if self.negative {
            (t.destructive.color(0.9), t.destructive.color(1.0))
        } else {
            (t.tint.color(0.09), t.tint.color(0.14))
        };
        let (tray, ring) = (tray.clone(), t.ring.color(0.5));
        let action = transition(div().id(id), 150)
            .role(Role::Button)
            .aria_label(self.label.unwrap_or_else(|| self.text.clone()))
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h_full()
            .px(px(16.0))
            .text(TextSize::Sm)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .cursor(CursorStyle::PointingHand)
            .bg(rest)
            .hover(move |s| s.bg(hovered))
            .when(self.negative, |action| {
                action.text_color(t.destructive_foreground.color(1.0))
            })
            .on_click(move |event, window, cx| {
                cx.stop_propagation();
                if let Some(handler) = &self.on_click {
                    handler(event, window, cx);
                }
                tray.borrow_mut().settle(false, cx);
                window.refresh();
            })
            .child(self.text)
            .when(focus_visible, |action| {
                let ring = div().absolute().inset_0().border_2().border_color(ring);
                action.child(ring)
            });
        (action.into_any_element(), focus)
    }
}

/// How far a row is aside, kept from frame to frame.
#[derive(Default)]
struct Tray {
    open: bool,
    from: f32,
    to: f32,
    start: Option<Instant>,
    /// Its actions' width together.
    width: f32,
    focused: bool,
    pressed: bool,
}

impl Tray {
    fn at(&self, now: Instant) -> (f32, bool) {
        let ms = |start| now.saturating_duration_since(start).as_secs_f32() * 1000.0;
        match self.start.map(ms) {
            Some(ms) if ms < SETTLE_MS => {
                let t = ease::out_soft()(ms / SETTLE_MS);
                (self.from + (self.to - self.from) * t, true)
            }
            _ => (self.to, false),
        }
    }

    fn settle(&mut self, open: bool, cx: &App) {
        let now = cx.background_executor().now();
        self.from = self.at(now).0;
        self.to = if open { self.width } else { 0.0 };
        self.start = (!cx.reduce_motion()).then_some(now);
        self.open = open;
    }

    fn follow(&mut self, d: f32) {
        let to = if self.open { self.width - d } else { d };
        // Past the actions' width, the row only gives a little.
        let over = (to - self.width).max(0.0);
        self.to = to.max(0.0) - over * 0.75;
        self.start = None;
    }
}

/// A row's actions, ready to lay out.
pub(super) struct Actions {
    pub element: AnyElement,
    tray: Rc<RefCell<Tray>>,
    finger: Finger,
    focus: Vec<FocusHandle>,
}

impl Actions {
    pub fn new(
        id: ElementId,
        actions: Vec<TableSwipeAction>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let t = cx.theme().tokens;
        let kept = window.use_keyed_state((id.clone(), "swipe"), cx, |_, _| {
            (Rc::new(RefCell::new(Tray::default())), Finger::default())
        });
        let (tray, finger) = kept.read(cx).clone();
        let mut element = div()
            .absolute()
            .top_0()
            .bottom(px(1.0))
            .right_0()
            .flex()
            .flex_none();
        let mut focus = Vec::with_capacity(actions.len());
        for (i, action) in actions.into_iter().enumerate() {
            let id = ElementId::from((id.clone(), format!("action-{i}")));
            let (action, handle) = action.build(id, &tray, &t, window, cx);
            element = element.child(action);
            focus.push(handle);
        }
        Self {
            element: element.into_any_element(),
            tray,
            finger,
            focus,
        }
    }

    /// How far aside the row is now, its actions `width` wide together.
    pub fn follow(&self, width: Pixels, window: &mut Window, cx: &App) -> Pixels {
        let mut tray = self.tray.borrow_mut();
        tray.width = width.into();
        // They come out for the keyboard, and go when it leaves them.
        let focused = self.focus.iter().any(|focus| focus.is_focused(window));
        if focused != std::mem::replace(&mut tray.focused, focused) && focused != tray.open {
            tray.settle(focused, cx);
        }
        let (at, going) = tray.at(cx.background_executor().now());
        if going {
            window.request_animation_frame();
        }
        px(at)
    }

    /// Follows a finger on `row`, and puts the actions away at a tap on it.
    pub fn listen(&self, row: Hitbox, window: &mut Window) {
        let (tray, open) = (self.tray.clone(), self.tray.borrow().open);
        let sign = if open { 1.0 } else { -1.0 };
        let on = move |swipe, _: &mut Window, cx: &mut App| {
            let mut tray = tray.borrow_mut();
            let open = tray.open;
            match swipe {
                Swipe::Move(d) => tray.follow(d),
                Swipe::Release { d, speed } => {
                    let acts = d > tray.width / 2.0 || speed > FLICK_SPEED;
                    tray.settle(open != acts, cx)
                }
                Swipe::Cancel => tray.settle(open, cx),
            }
        };
        self.finger
            .listen(row.clone(), Axis::Horizontal, sign, window, on);
        if !open {
            return;
        }
        let tray = self.tray.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && event.button == MouseButton::Left
                && row.is_hovered(window)
            {
                tray.borrow_mut().pressed = true;
                window.prevent_default();
                cx.stop_propagation();
            }
        });
        let tray = self.tray.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            let mut tray = tray.borrow_mut();
            if phase == DispatchPhase::Capture && std::mem::take(&mut tray.pressed) {
                tray.settle(false, cx);
                cx.stop_propagation();
                window.refresh();
            }
        });
    }
}

/// The part of a row's end its actions show in, `aside` wide.
pub(super) fn shown(row: Bounds<Pixels>, aside: Pixels) -> Bounds<Pixels> {
    let mut shown = row;
    shown.origin.x = row.right() - aside;
    shown.size.width = aside;
    shown
}
