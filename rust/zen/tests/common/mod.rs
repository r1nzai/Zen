//! A window with one thing in it, and hands to use it with.
#![allow(dead_code)]

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Context, IntoElement, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement, Pixels, Point, Render, Styled, TestAppContext, TouchEvent, TouchId, TouchPhase,
    VisualTestContext, Window, div, point, px,
};
use zen::*;

struct Stage(Box<dyn Fn() -> AnyElement>);

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child((self.0)())
    }
}

/// Draws `build` at the window's top left.
pub fn stage<E: IntoElement>(
    cx: &mut TestAppContext,
    build: impl Fn() -> E + 'static,
) -> &mut VisualTestContext {
    cx.update(|cx: &mut App| {
        init(cx);
        cx.set_reduce_motion(true);
    });
    let (_, cx) =
        cx.add_window_view(move |_, _| Stage(Box::new(move || build().into_any_element())));
    cx.run_until_parked();
    cx
}

pub type Log<T> = Rc<RefCell<Vec<T>>>;

pub fn log<T>() -> Log<T> {
    Rc::new(RefCell::new(Vec::new()))
}

pub fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

pub fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(at(x, y), Modifiers::default());
}

pub fn drag(cx: &mut VisualTestContext, from: f32, to: &[f32], y: f32) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(at(from, y), None, none);
    cx.simulate_mouse_down(at(from, y), MouseButton::Left, none);
    for &x in to {
        cx.simulate_mouse_move(at(x, y), MouseButton::Left, none);
    }
    let end = to.last().copied().unwrap_or(from);
    cx.simulate_mouse_up(at(end, y), MouseButton::Left, none);
}

/// Takes hold at `from` and goes through `to`, without letting go.
pub fn hold(cx: &mut VisualTestContext, from: (f32, f32), to: &[(f32, f32)]) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(at(from.0, from.1), None, none);
    cx.simulate_mouse_down(at(from.0, from.1), MouseButton::Left, none);
    for &(x, y) in to {
        cx.simulate_mouse_move(at(x, y), MouseButton::Left, none);
    }
}

pub fn let_go(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(at(x, y), MouseButton::Left, Modifiers::default());
}

/// Presses keys and lets them go: Space and Enter click as they come up.
pub fn press(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
    }
}

/// Lets time go by, drawing a frame after each of `steps` (ms).
pub fn run(cx: &mut VisualTestContext, steps: &[u64]) {
    for &ms in steps {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

/// A finger landing on the first of `path`, going through the rest, `ms` apart, and lifting.
pub fn swipe(cx: &mut VisualTestContext, path: &[(f32, f32)], ms: u64) {
    let mut touch = |phase, (x, y): (f32, f32)| {
        cx.simulate_event(TouchEvent {
            id: TouchId(1),
            phase,
            position: at(x, y),
            ..TouchEvent::default()
        });
        run(cx, &[ms]);
    };
    touch(TouchPhase::Started, path[0]);
    for &to in &path[1..] {
        touch(TouchPhase::Moved, to);
    }
    touch(TouchPhase::Ended, path[path.len() - 1]);
}
