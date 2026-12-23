//! A navigation menu pointed at, clicked and tabbed through.

mod common;

use std::time::Duration;

use common::*;
use gpui::{
    Modifiers, MouseButton, ParentElement, Styled, TestAppContext, TestBackgroundExecutorExt as _,
    VisualTestContext, div, px,
};
use zen::*;

/// Two labels with panels between two links; each panel's link says which it is.
fn page(cx: &mut TestAppContext, log: &Log<&'static str>) -> VisualTestContext {
    let log = log.clone();
    stage(cx, move || {
        let link = |label: &'static str| {
            let log = log.clone();
            NavigationMenuItem::link(label, move |_, _, _| log.borrow_mut().push(label))
        };
        let panel = |label: &'static str, row: &'static str| {
            let log = log.clone();
            NavigationMenuItem::panel(label, move |_, _| {
                let log = log.clone();
                div().w(px(200.0)).child(
                    NavigationMenuLink::new("row")
                        .on_click(move |_, _, _| log.borrow_mut().push(row))
                        .child(row),
                )
            })
        };
        NavigationMenu::new("n")
            .item(link("Home"))
            .item(panel("Products", "one"))
            .item(panel("Company", "two"))
            .item(link("Help"))
    })
}

fn point(cx: &mut VisualTestContext, x: f32, y: f32, ms: u64) {
    cx.simulate_mouse_move(at(x, y), None, Modifiers::default());
    cx.run_until_parked_with_frame();
    cx.run_until_parked_with_frame();
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked_with_frame();
}

const PRODUCTS: f32 = 100.0;
const COMPANY: f32 = 210.0;
const ROW: f32 = 70.0;

#[gpui::test]
fn panels_open_on_hover_and_take_each_others_place(cx: &mut TestAppContext) {
    let went = log();
    let cx = &mut page(cx, &went);
    let heard = || went.borrow_mut().split_off(0);
    // Not before the delay.
    point(cx, PRODUCTS, 18.0, 100);
    click(cx, PRODUCTS, ROW);
    assert!(heard().is_empty());
    point(cx, PRODUCTS, 18.0, 160);
    click(cx, PRODUCTS, ROW);
    assert_eq!(heard(), ["one"]);
    // At once while another is open, and it stays while the pointer goes to it.
    point(cx, COMPANY, 18.0, 0);
    point(cx, COMPANY, 40.0, 100);
    point(cx, COMPANY, ROW, 500);
    click(cx, COMPANY, ROW);
    assert_eq!(heard(), ["two"]);
    // Gone once it's been away a while.
    point(cx, 500.0, 400.0, 250);
    click(cx, COMPANY, ROW);
    assert!(heard().is_empty());
}

#[gpui::test]
fn a_click_keeps_what_the_pointer_opened_and_then_closes_it(cx: &mut TestAppContext) {
    let went = log();
    let cx = &mut page(cx, &went);
    point(cx, PRODUCTS, 18.0, 160);
    click(cx, PRODUCTS, 18.0);
    // It's theirs now: it doesn't close as the pointer leaves.
    point(cx, 500.0, 400.0, 500);
    click(cx, PRODUCTS, ROW);
    assert_eq!(went.borrow_mut().split_off(0), ["one"]);
    click(cx, PRODUCTS, 18.0);
    click(cx, PRODUCTS, ROW);
    assert!(went.borrow().is_empty());
}

#[gpui::test]
fn a_long_unsteady_press_keeps_the_panel(cx: &mut TestAppContext) {
    let went = log();
    let cx = &mut page(cx, &went);
    point(cx, PRODUCTS, 18.0, 160);
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(PRODUCTS, 18.0), MouseButton::Left, none);
    cx.simulate_mouse_move(at(PRODUCTS + 1.0, 18.0), Some(MouseButton::Left), none);
    cx.run_until_parked_with_frame();
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked_with_frame();
    // Still there, before the button is let go.
    cx.simulate_mouse_move(at(PRODUCTS, ROW), Some(MouseButton::Left), none);
    cx.simulate_mouse_up(at(PRODUCTS, ROW), MouseButton::Left, none);
    click(cx, PRODUCTS, ROW);
    assert_eq!(went.borrow_mut().split_off(0), ["one"]);
}

#[gpui::test]
fn keys_open_a_panel_go_into_it_and_leave_it(cx: &mut TestAppContext) {
    let went = log();
    let cx = &mut page(cx, &went);
    let heard = || went.borrow_mut().split_off(0);
    press(cx, "tab enter tab enter tab enter");
    assert_eq!(heard(), ["Home", "one"]);
    // Escape gives the focus back to the label; Tab goes on from there.
    press(cx, "escape tab enter tab enter");
    assert_eq!(heard(), ["two"]);
    // Past the panel, on to what's after its label, and it closes.
    press(cx, "tab enter");
    assert_eq!(heard(), ["Help"]);
    click(cx, COMPANY, ROW);
    assert!(heard().is_empty());
}
