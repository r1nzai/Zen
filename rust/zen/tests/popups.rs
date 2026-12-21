//! Popups opened, used and closed as a person does.

mod common;

use std::time::Duration;

use common::*;
use gpui::{ParentElement, Styled, TestAppContext, VisualTestContext, div, px};
use zen::*;

fn popover(opened: &Log<bool>, typed: &Log<String>) -> impl gpui::IntoElement + use<> {
    let (opened, typed) = (opened.clone(), typed.clone());
    Popover::new("p")
        .trigger(Button::new("b").w(px(100.0)).child("Edit"))
        .align(Align::Start)
        .on_open_change(move |open, _, _| opened.borrow_mut().push(open))
        .w(px(200.0))
        .p(px(10.0))
        .child(Input::new("name").on_change(move |t, _, _| typed.borrow_mut().push(t.to_string())))
        .child(PopoverClose::new(Button::new("done").child("Done")))
}

fn typed_in(cx: &mut VisualTestContext, typed: &Log<String>) -> bool {
    typed.borrow_mut().clear();
    cx.simulate_input("x");
    !typed.borrow().is_empty()
}

#[gpui::test]
fn popovers_open_and_close(cx: &mut TestAppContext) {
    let (opened, typed) = (log(), log());
    let (o, t) = (opened.clone(), typed.clone());
    let cx = stage(cx, move || {
        div()
            .child(popover(&o, &t))
            .child(Input::new("after").w(px(200.0)))
    });
    let heard = || opened.borrow_mut().split_off(0);
    click(cx, 50.0, 20.0);
    assert_eq!(heard(), [true]);
    // In it: stays open. Its button closes it.
    click(cx, 100.0, 75.0);
    assert!(typed_in(cx, &typed));
    assert!(heard().is_empty());
    click(cx, 40.0, 115.0);
    assert_eq!(heard(), [false]);
    // The trigger toggles it.
    click(cx, 50.0, 20.0);
    click(cx, 50.0, 20.0);
    assert_eq!(heard(), [true, false]);
    // Outside, and Escape.
    click(cx, 50.0, 20.0);
    click(cx, 400.0, 300.0);
    assert_eq!(heard(), [true, false]);
    click(cx, 50.0, 20.0);
    press(cx, "escape");
    assert_eq!(heard(), [true, false]);
}

#[gpui::test]
fn tab_goes_into_a_popover_and_on_from_its_trigger(cx: &mut TestAppContext) {
    let (opened, typed, after) = (log(), log(), log());
    let (o, t, a) = (opened.clone(), typed.clone(), after.clone());
    let cx = stage(cx, move || {
        let a = a.clone();
        div().child(popover(&o, &t)).child(
            Input::new("after")
                .w(px(200.0))
                .on_change(move |t, _, _| a.borrow_mut().push(t.to_string())),
        )
    });
    press(cx, "tab enter");
    assert_eq!(*opened.borrow(), [true]);
    press(cx, "tab");
    assert!(typed_in(cx, &typed));
    // Back to the trigger, in again, and out past its last button to what's after the trigger.
    press(cx, "shift-tab tab");
    assert!(typed_in(cx, &typed));
    press(cx, "tab tab");
    assert!(typed_in(cx, &after));
    assert_eq!(*opened.borrow(), [true]);
    // Escape with the focus in it gives it back to the trigger.
    press(cx, "shift-tab tab escape");
    assert_eq!(*opened.borrow(), [true, false]);
}

#[gpui::test]
fn a_popover_in_a_popover_keeps_it_open(cx: &mut TestAppContext) {
    let (outer, inner) = (log(), log());
    let (o, i) = (outer.clone(), inner.clone());
    let cx = stage(cx, move || {
        let (o, i) = (o.clone(), i.clone());
        Popover::new("outer")
            .trigger(Button::new("b").child("Outer"))
            .align(Align::Start)
            .on_open_change(move |open, _, _| o.borrow_mut().push(open))
            .w(px(200.0))
            .child(
                Popover::new("inner")
                    .trigger(Button::new("c").w(px(100.0)).child("Inner"))
                    .align(Align::Start)
                    .on_open_change(move |open, _, _| i.borrow_mut().push(open))
                    .child(div().h(px(100.0)).child("Deep")),
            )
    });
    click(cx, 30.0, 20.0);
    click(cx, 50.0, 60.0);
    assert_eq!((outer.borrow().len(), inner.borrow().len()), (1, 1));
    // In the inner one nothing closes; in the outer, the inner does.
    click(cx, 50.0, 120.0);
    assert_eq!((outer.borrow().len(), inner.borrow().len()), (1, 1));
    click(cx, 180.0, 60.0);
    assert_eq!((outer.borrow().len(), inner.borrow().len()), (1, 2));
    click(cx, 50.0, 60.0);
    press(cx, "escape");
    assert_eq!((outer.borrow().len(), inner.borrow().len()), (1, 4));
    click(cx, 50.0, 60.0);
    click(cx, 400.0, 400.0);
    assert_eq!(*outer.borrow(), [true, false]);
    assert_eq!(inner.borrow().last(), Some(&false));
}

#[gpui::test]
fn hover_cards_wait_and_let_the_pointer_in(cx: &mut TestAppContext) {
    let clicks = log();
    let heard = clicks.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        HoverCard::new("h")
            .trigger(Button::new("b").w(px(100.0)).child("Ana"))
            .child(Button::new("in").on_click(move |_, _, _| heard.borrow_mut().push(())))
    });
    let to = |cx: &mut VisualTestContext, x: f32, y: f32| {
        cx.simulate_mouse_move(at(x, y), None, Default::default())
    };
    let wait = |cx: &mut VisualTestContext, ms| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    let shows = |cx: &mut VisualTestContext| {
        clicks.borrow_mut().clear();
        to(cx, 40.0, 80.0);
        click(cx, 40.0, 80.0);
        !clicks.borrow().is_empty()
    };
    to(cx, 50.0, 20.0);
    wait(cx, 400);
    assert!(!shows(cx));
    to(cx, 50.0, 20.0);
    wait(cx, 500);
    // Off the trigger and onto the card before it closes.
    to(cx, 50.0, 45.0);
    wait(cx, 100);
    assert!(shows(cx));
    wait(cx, 1000);
    assert!(shows(cx));
    to(cx, 400.0, 400.0);
    wait(cx, 300);
    assert!(!shows(cx));
}
