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

/// A side navigation link its owner keeps the keys for, as a tree row: no Tab stop, a click
/// still runs it and takes no focus, and its owner can build on the link in place.
#[gpui::test]
fn a_side_nav_link_left_to_its_owner_takes_no_focus(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, StatefulInteractiveElement as _};
    let clicked = log::<()>();
    let heard = clicked.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        with(move |_, cx| {
            div().w(px(200.0)).child(
                SideNavLink::new("row")
                    .active(true)
                    .into_owned_div(cx)
                    .debug_selector(|| "row".into())
                    .h(px(28.0))
                    .on_click(move |_, _, _| heard.borrow_mut().push(()))
                    .child("Documents"),
            )
        })
    });
    press(cx, "tab");
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "not a Tab stop"
    );
    let row = cx.debug_bounds("row").expect("found by its id");
    assert_eq!(row.size.height, px(28.0), "the owner's height");
    click(cx, f32::from(row.center().x), f32::from(row.center().y));
    assert_eq!(clicked.borrow().len(), 1);
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "a click takes no focus"
    );
}

/// Tabs of open pages: a click on one runs it, and the current one wears the page's surface.
/// Owned by its owner, a tab takes no focus.
#[gpui::test]
fn page_tabs_take_clicks_and_the_owner_keeps_the_keys(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, StatefulInteractiveElement as _};
    let clicked = log::<&'static str>();
    let heard = clicked.clone();
    let cx = &mut stage(cx, move || {
        let (one, two) = (heard.clone(), heard.clone());
        with(move |window, cx| {
            div()
                .flex()
                .child(
                    PageTab::new("one")
                        .active(true)
                        .on_click(move |_, _, _| one.borrow_mut().push("one"))
                        .w(px(120.0))
                        .h(px(32.0))
                        .into_div(window, cx)
                        .debug_selector(|| "one".into())
                        .child("Downloads"),
                )
                .child(
                    PageTab::new("two")
                        .into_owned_div(cx)
                        .debug_selector(|| "two".into())
                        .w(px(120.0))
                        .h(px(32.0))
                        .on_click(move |_, _, _| two.borrow_mut().push("two"))
                        .child("Documents"),
                )
        })
    });
    let one = cx.debug_bounds("one").expect("drawn");
    let two = cx.debug_bounds("two").expect("drawn");
    assert_eq!(one.size.width, px(120.0));
    click(cx, f32::from(two.center().x), f32::from(two.center().y));
    click(cx, f32::from(one.center().x), f32::from(one.center().y));
    assert_eq!(*clicked.borrow(), ["two", "one"]);
    press(cx, "tab");
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_some(),
        "the focusable tab is a Tab stop"
    );
}
