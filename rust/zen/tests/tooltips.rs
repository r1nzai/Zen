//! The window's one tooltip, over a row of icon buttons.

mod common;

use std::time::Duration;

use common::*;
use gpui::{
    AnyElement, Bounds, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    MouseExitEvent, ParentElement, Pixels, StatefulInteractiveElement as _, Styled, TestAppContext,
    TestBackgroundExecutorExt as _, VisualTestContext, div, point, px, size,
};
use zen::*;

const NAMES: [&str; 3] = ["Copy", "Paste as plain text", "Cut"];
/// The buttons' middles, and the row's.
const X: [f32; 3] = [120.0, 164.0, 208.0];
const Y: f32 = 120.0;

fn tip(name: &'static str) -> Tooltip {
    Tooltip::new(name)
        .trigger(
            Button::new(("button", name.len()))
                .label("An action")
                .w(px(40.0))
                .h(px(40.0)),
        )
        .child(div().debug_selector(move || name.into()).child(name))
}

/// 40px buttons, 4px apart, 100px in.
fn bar() -> gpui::Div {
    let row = div().flex().gap(px(4.0)).children(NAMES.map(tip));
    div().pt(px(100.0)).pl(px(100.0)).child(row)
}

fn point_at(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(at(x, y), None, Modifiers::default());
    settle(cx);
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked_with_frame();
    cx.run_until_parked_with_frame();
}

fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    settle(cx);
}

/// What the tooltips showing say.
fn says(cx: &mut VisualTestContext) -> Vec<&'static str> {
    let names = NAMES.into_iter();
    names.filter(|n| cx.debug_bounds(n).is_some()).collect()
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("{name} isn't showing"))
}

fn open(cx: &mut VisualTestContext, i: usize) {
    point_at(cx, X[i], Y);
    wait(cx, 400);
    assert_eq!(says(cx), [NAMES[i]]);
}

#[gpui::test]
fn crossing_the_row_shows_nothing(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    for step in 0..40 {
        point_at(cx, 96.0 + step as f32 * 4.0, Y);
        wait(cx, 40);
        assert!(says(cx).is_empty(), "at step {step}");
    }
    wait(cx, 1000);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn it_opens_once_the_pointer_rests(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    point_at(cx, X[0] - 10.0, Y);
    wait(cx, 390);
    // Still going: the wait starts over.
    point_at(cx, X[0], Y);
    wait(cx, 390);
    // A hand's tremble isn't going anywhere.
    point_at(cx, X[0] + 1.0, Y);
    assert!(says(cx).is_empty());
    wait(cx, 10);
    assert_eq!(says(cx), ["Copy"]);
}

#[gpui::test]
fn its_delay_can_be_set(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        div()
            .flex()
            .child(tip("Copy").open_delay_ms(0))
            .child(tip("Cut").open_delay_ms(900))
    });
    point_at(cx, 60.0, 20.0);
    wait(cx, 890);
    assert!(says(cx).is_empty());
    wait(cx, 10);
    assert_eq!(says(cx), ["Cut"]);
    point_at(cx, 400.0, 400.0);
    wait(cx, 1000);
    point_at(cx, 20.0, 20.0);
    assert_eq!(says(cx), ["Copy"]);
}

#[gpui::test]
fn moving_on_keeps_the_one_open(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    for i in [1, 2, 1, 0, 2] {
        // Over the gap between them first.
        point_at(cx, X[i.max(1)] - 22.0, Y);
        assert_eq!(says(cx).len(), 1);
        point_at(cx, X[i], Y);
        assert_eq!(says(cx), [NAMES[i]]);
        let middle = bounds(cx, NAMES[i]).center().x;
        assert!((f32::from(middle) - X[i]).abs() < 1.5, "{middle:?}");
    }
}

#[gpui::test]
fn moving_on_it_glides(cx: &mut TestAppContext) {
    let cx = &mut moving_stage(cx, bar);
    open(cx, 0);
    std::thread::sleep(Duration::from_millis(200));
    settle(cx);
    let from = bounds(cx, "Copy");
    point_at(cx, X[2], Y);
    let first = bounds(cx, "Cut");
    // On its way: near where it was, the old words leaving.
    assert!(first.origin.x < px(X[2] - 30.0), "{first:?} from {from:?}");
    assert_eq!(first.origin.y, from.origin.y);
    let mut last = first.origin.x;
    for _ in 0..6 {
        std::thread::sleep(Duration::from_millis(45));
        cx.update(|window, _| window.refresh());
        settle(cx);
        let now = bounds(cx, "Cut").origin.x;
        assert!(now >= last);
        last = now;
    }
    assert_eq!(says(cx), ["Cut"]);
    let middle = f32::from(bounds(cx, "Cut").center().x);
    assert!((middle - X[2]).abs() < 1.5, "{middle}");
}

#[gpui::test]
fn with_reduced_motion_it_jumps(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    point_at(cx, X[2], Y);
    let middle = f32::from(bounds(cx, "Cut").center().x);
    assert!((middle - X[2]).abs() < 1.5, "{middle}");
}

#[gpui::test]
fn for_a_while_after_it_opens_at_once(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    point_at(cx, 400.0, 400.0);
    wait(cx, 250);
    assert!(says(cx).is_empty());
    point_at(cx, X[1], Y);
    assert_eq!(says(cx), [NAMES[1]]);
    point_at(cx, 400.0, 400.0);
    wait(cx, 310);
    point_at(cx, X[1], Y);
    assert!(says(cx).is_empty());
    wait(cx, 400);
    assert_eq!(says(cx), [NAMES[1]]);
}

#[gpui::test]
fn a_click_closes_it_until_the_pointer_comes_back(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    click(cx, X[0], Y);
    assert!(says(cx).is_empty());
    point_at(cx, X[0] + 8.0, Y);
    wait(cx, 1000);
    assert!(says(cx).is_empty());
    point_at(cx, 400.0, 400.0);
    open(cx, 0);
    // One clicked before it opened doesn't either.
    point_at(cx, 400.0, 400.0);
    wait(cx, 1000);
    point_at(cx, X[1], Y);
    click(cx, X[1], Y);
    wait(cx, 1000);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn escape_closes_it_wherever_the_focus_is(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    press(cx, "escape");
    assert!(says(cx).is_empty());
    point_at(cx, X[0] + 8.0, Y);
    wait(cx, 1000);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn scrolling_closes_it(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        div()
            .id("list")
            .size(px(300.0))
            .overflow_y_scroll()
            .child(bar())
            .child(div().h(px(2000.0)))
    });
    open(cx, 0);
    // One that moves nothing closes nothing.
    cx.simulate_scroll(at(X[0], Y), point(px(0.0), px(10.0)));
    settle(cx);
    assert_eq!(says(cx), ["Copy"]);
    cx.simulate_scroll(at(X[0], Y), point(px(0.0), px(-10.0)));
    settle(cx);
    settle(cx);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn it_closes_as_the_window_loses_focus(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    cx.update(|window, _| window.activate_window());
    settle(cx);
    open(cx, 0);
    cx.deactivate_window();
    settle(cx);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn it_closes_as_the_pointer_leaves_the_window(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    cx.simulate_event(MouseExitEvent {
        position: at(X[0], -1.0),
        ..Default::default()
    });
    wait(cx, 100);
    assert!(says(cx).is_empty());
    wait(cx, 1000);
    open(cx, 0);
}

#[gpui::test]
fn it_goes_with_its_trigger(cx: &mut TestAppContext) {
    let shown = log::<()>();
    let gone = shown.clone();
    let cx = &mut stage(cx, move || {
        div()
            .flex()
            .children(gone.borrow().is_empty().then(|| tip("Copy")))
            .child(tip("Cut"))
    });
    point_at(cx, 20.0, 20.0);
    wait(cx, 400);
    assert_eq!(says(cx), ["Copy"]);
    shown.borrow_mut().push(());
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert!(says(cx).is_empty());
    // The next one works as ever.
    point_at(cx, 21.0, 20.0);
    assert!(says(cx).is_empty());
    wait(cx, 400);
    assert_eq!(says(cx), ["Cut"]);
}

#[gpui::test]
fn keyboard_focus_shows_it_at_once(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    press(cx, "tab");
    settle(cx);
    assert_eq!(says(cx), ["Copy"]);
    press(cx, "tab");
    settle(cx);
    assert_eq!(says(cx), [NAMES[1]]);
    press(cx, "shift-tab");
    settle(cx);
    assert_eq!(says(cx), ["Copy"]);
    press(cx, "escape");
    assert!(says(cx).is_empty());
    // Focused by a click, it doesn't.
    click(cx, X[2], Y);
    wait(cx, 1000);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn it_stays_while_the_pointer_is_on_it(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    open(cx, 0);
    let on = bounds(cx, "Copy").center();
    point_at(cx, on.x.into(), on.y.into());
    wait(cx, 1000);
    assert_eq!(says(cx), ["Copy"]);
    point_at(cx, 400.0, 400.0);
    wait(cx, 100);
    assert!(says(cx).is_empty());
}

#[gpui::test]
fn it_gives_way_to_a_menu_and_stays_shut_while_that_is_open(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        div()
            .flex()
            .child(
                Tooltip::new("tip")
                    .trigger(
                        Menu::new("menu")
                            .trigger(Button::new("more").label("More").w(px(40.0)).h(px(40.0)))
                            .item(MenuItem::new("Rename")),
                    )
                    .child(div().debug_selector(|| "Copy".into()).child("More")),
            )
            .child(tip("Cut"))
    });
    press(cx, "tab");
    settle(cx);
    assert_eq!(says(cx), ["Copy"]);
    press(cx, "enter");
    settle(cx);
    assert!(says(cx).is_empty());
    point_at(cx, 20.0, 20.0);
    wait(cx, 1000);
    point_at(cx, 24.0, 20.0);
    wait(cx, 1000);
    assert!(says(cx).is_empty());
}

fn cornered(right: bool, bottom: bool) -> AnyElement {
    let corner = div().absolute().flex().gap(px(4.0));
    let corner = if right {
        corner.right_0()
    } else {
        corner.left_0()
    };
    let corner = if bottom {
        corner.bottom_0()
    } else {
        corner.top_0()
    };
    let bar = corner.child(tip(NAMES[0])).child(tip(NAMES[1]));
    div().size_full().relative().child(bar).into_any_element()
}

#[gpui::test]
fn it_keeps_clear_of_the_windows_edges(cx: &mut TestAppContext) {
    for (right, bottom) in [(false, false), (true, false), (false, true), (true, true)] {
        let cx = &mut stage(cx, move || cornered(right, bottom));
        cx.simulate_resize(size(px(500.0), px(400.0)));
        settle(cx);
        let y = if bottom { 380.0 } else { 20.0 };
        let xs = if right { [436.0, 480.0] } else { [20.0, 64.0] };
        for (i, x) in xs.into_iter().enumerate() {
            point_at(cx, x, y);
            wait(cx, 400);
            // Its words are 10 and 6px inside it.
            let b = bounds(cx, NAMES[i]);
            assert!(b.left() >= px(18.0) && b.right() <= px(482.0), "{b:?}");
            assert_eq!(b.top() > px(y), !bottom, "{b:?}");
        }
        point_at(cx, 250.0, 200.0);
        wait(cx, 1000);
    }
}

#[gpui::test]
fn short_words_are_centred_on_a_wide_trigger(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        let wide = Button::new("wide").label("An action").w(px(300.0));
        Tooltip::new("tip")
            .trigger(wide)
            .child(div().debug_selector(|| "Copy".into()).child("Copy"))
    });
    point_at(cx, 100.0, 20.0);
    wait(cx, 400);
    let b = bounds(cx, "Copy");
    assert!((f32::from(b.center().x) - 150.0).abs() < 1.0, "{b:?}");
}

#[gpui::test]
fn nothing_opens_while_dragging_over(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, bar);
    let left = Some(MouseButton::Left);
    cx.simulate_mouse_down(at(400.0, 400.0), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(at(X[0], Y), left, Modifiers::default());
    settle(cx);
    wait(cx, 1000);
    assert!(says(cx).is_empty());
}
