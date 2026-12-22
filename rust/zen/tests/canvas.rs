//! A canvas and a chart, used as a person does.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::*;
use gpui::{
    IntoElement, Modifiers, MouseButton, MouseMoveEvent, SharedString, Styled, TestAppContext,
    VisualTestContext, div, prelude::*, px,
};
use zen::*;

type Rects = Rc<RefCell<Vec<CanvasItemRect>>>;

/// A 400×200 canvas shown twice as large, with three cards on it, and what it's told.
struct Desk {
    rects: Rects,
    selected: Rc<RefCell<Vec<SharedString>>>,
    ends: Log<(f32, f32)>,
    pressed: Log<()>,
}

impl Desk {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            rects: Rc::new(RefCell::new(vec![
                CanvasItemRect::new("back", 0.0, 0.0, 400.0, 200.0).locked(),
                CanvasItemRect::new("a", 10.0, 10.0, 80.0, 40.0),
                CanvasItemRect::new("b", 200.0, 100.0, 80.0, 40.0),
            ])),
            selected: Rc::default(),
            ends: log(),
            pressed: log(),
        })
    }

    fn canvas(self: &Rc<Self>) -> Canvas {
        let (items, ends, selected) = (self.clone(), self.clone(), self.clone());
        let pressed = self.clone();
        Canvas::new(
            "desk",
            "Desk",
            (400.0, 200.0),
            self.rects.borrow().iter().cloned(),
        )
        .scale(2.0)
        .on_items_change(move |rects, _, _| *items.rects.borrow_mut() = rects.to_vec())
        .on_items_change_end(move |next, before, _, _| {
            ends.ends.borrow_mut().push((before[1].x, next[1].x))
        })
        .selected(self.selected.borrow().iter().cloned())
        .on_selected_change(move |ids, _, _| *selected.selected.borrow_mut() = ids.to_vec())
        .item(CanvasItem::new("back", "Backdrop"))
        .item(
            CanvasItem::new("a", "Title").child(
                Button::new("press")
                    .child("Go")
                    .on_click(move |_, _, _| pressed.pressed.borrow_mut().push(()))
                    .w(px(20.0))
                    .h(px(10.0)),
            ),
        )
        .item(CanvasItem::new("b", "Goal").child(div()))
    }

    fn at(&self, i: usize) -> (f32, f32, f32, f32) {
        let rect = &self.rects.borrow()[i];
        (rect.x, rect.y, rect.w, rect.h)
    }

    fn selected(&self) -> Vec<SharedString> {
        self.selected.borrow().clone()
    }
}

fn desk(
    cx: &mut TestAppContext,
    with: impl Fn(Canvas) -> Canvas + 'static,
) -> (Rc<Desk>, VisualTestContext) {
    let desk = Desk::new();
    let shown = desk.clone();
    let cx = stage(cx, move || with(shown.canvas()).into_any_element());
    (desk, cx)
}

#[gpui::test]
fn drags_in_its_own_units(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c);
    let cx = &mut cx;
    // Two on screen is one of its own, and a shaky click moves nothing.
    hold(cx, (100.0, 80.0), &[(102.0, 80.0)]);
    let_go(cx, 102.0, 80.0);
    assert_eq!(desk.at(1), (10.0, 10.0, 80.0, 40.0));
    assert_eq!(desk.selected(), ["a"]);
    hold(cx, (100.0, 80.0), &[(120.0, 80.0), (140.0, 100.0)]);
    assert_eq!(desk.at(1), (30.0, 20.0, 80.0, 40.0));
    let_go(cx, 140.0, 100.0);
    assert_eq!(*desk.ends.borrow(), [(10.0, 30.0)]);
}

#[gpui::test]
fn escape_puts_a_drag_back(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c);
    let cx = &mut cx;
    hold(cx, (100.0, 80.0), &[(140.0, 100.0)]);
    assert_eq!(desk.at(1).0, 30.0);
    press(cx, "escape");
    assert_eq!(desk.at(1).0, 10.0);
    cx.simulate_mouse_move(at(180.0, 100.0), MouseButton::Left, Modifiers::default());
    cx.run_until_parked_with_frame();
    let_go(cx, 180.0, 100.0);
    assert_eq!((desk.at(1).0, desk.ends.borrow().len()), (10.0, 0));
    assert_eq!(desk.selected(), ["a"]);
}

#[gpui::test]
fn a_handle_resizes_and_shift_keeps_the_shape(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c);
    let cx = &mut cx;
    click(cx, 100.0, 80.0);
    // Its bottom right corner is at (90, 50): (180, 100) on screen.
    hold(cx, (183.0, 103.0), &[(203.0, 103.0)]);
    assert_eq!(desk.at(1), (10.0, 10.0, 90.0, 40.0));
    cx.simulate_event(MouseMoveEvent {
        position: at(223.0, 103.0),
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::shift(),
    });
    cx.run_until_parked_with_frame();
    assert_eq!(desk.at(1), (10.0, 10.0, 100.0, 50.0));
    let_go(cx, 223.0, 103.0);
}

#[gpui::test]
fn several_are_selected_and_moved_together(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c);
    let cx = &mut cx;
    click(cx, 100.0, 80.0);
    cx.simulate_click(at(480.0, 240.0), Modifiers::shift());
    cx.run_until_parked_with_frame();
    assert_eq!(desk.selected(), ["a", "b"]);
    hold(cx, (480.0, 240.0), &[(500.0, 240.0)]);
    let_go(cx, 500.0, 240.0);
    assert_eq!((desk.at(1).0, desk.at(2).0), (20.0, 210.0));
    // A press on empty space, here on the locked backdrop, lets go of them.
    click(cx, 700.0, 30.0);
    assert!(desk.selected().is_empty());
    // And dragging a box from there selects what it touches.
    hold(cx, (700.0, 30.0), &[(500.0, 300.0)]);
    assert_eq!(desk.selected(), ["b"]);
    let_go(cx, 500.0, 300.0);
    assert_eq!(desk.selected(), ["b"]);
}

#[gpui::test]
fn what_is_in_an_item_is_used_and_not_dragged(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c);
    let cx = &mut cx;
    click(cx, 40.0, 30.0);
    assert_eq!(desk.pressed.borrow().len(), 1);
    hold(cx, (40.0, 30.0), &[(100.0, 30.0)]);
    let_go(cx, 100.0, 30.0);
    assert_eq!(desk.at(1).0, 10.0);
    assert!(desk.selected().is_empty());
}

#[gpui::test]
fn the_keyboard_moves_resizes_and_selects(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c);
    let cx = &mut cx;
    press(cx, "tab");
    assert_eq!(desk.selected(), ["back"]);
    press(cx, "right");
    assert_eq!(desk.at(0).0, 0.0);
    press(cx, "tab");
    assert_eq!(desk.selected(), ["a"]);
    press(cx, "right shift-down alt-right");
    assert_eq!(desk.at(1), (11.0, 20.0, 81.0, 40.0));
    press(cx, "ctrl-a");
    assert_eq!(desk.selected(), ["a", "b"]);
    press(cx, "left");
    assert_eq!((desk.at(1).0, desk.at(2).0), (10.0, 199.0));
    press(cx, "escape");
    assert!(desk.selected().is_empty());
}

#[gpui::test]
fn snaps_within_reach_on_screen(cx: &mut TestAppContext) {
    let (desk, mut cx) = desk(cx, |c| c.snap(true));
    let cx = &mut cx;
    // Its right edge comes to 197.5, 5px on screen from b's left edge at 200.
    hold(cx, (100.0, 80.0), &[(315.0, 80.0)]);
    assert_eq!(desk.at(1).0, 120.0);
    let_go(cx, 315.0, 80.0);
}

/// A chart 400px wide saying which row its tooltip is for.
fn chart(shown: Log<usize>) -> impl IntoElement {
    let rows = Chart::new("flow", "Cash flow", ["Jan", "Feb", "Mar", "Apr"])
        .series(ChartSeries::bars("Income", [100.0, 120.0, 110.0, 140.0]))
        .render_tooltip(move |row, _, _| {
            shown.borrow_mut().push(row);
            ChartTooltipCard::new("Row")
        });
    div().w(px(400.0)).child(rows)
}

#[gpui::test]
fn a_chart_reads_out_the_row_pointed_at_or_reached(cx: &mut TestAppContext) {
    let shown = log();
    let s = shown.clone();
    let cx = &mut stage(cx, move || chart(s.clone()));
    let last = |cx: &mut VisualTestContext| {
        shown.borrow_mut().clear();
        run(cx, &[16]);
        shown.borrow().last().copied()
    };
    let none = Modifiers::default();
    assert_eq!(last(cx), None);
    cx.simulate_mouse_move(at(60.0, 100.0), None, none);
    cx.run_until_parked_with_frame();
    assert_eq!(last(cx), Some(0));
    cx.simulate_mouse_move(at(380.0, 100.0), None, none);
    cx.run_until_parked_with_frame();
    assert_eq!(last(cx), Some(3));
    cx.simulate_mouse_move(at(500.0, 500.0), None, none);
    cx.run_until_parked_with_frame();
    assert_eq!(last(cx), None);
    press(cx, "tab right right");
    assert_eq!(last(cx), Some(1));
    press(cx, "end");
    assert_eq!(last(cx), Some(3));
    press(cx, "left");
    assert_eq!(last(cx), Some(2));
    press(cx, "escape");
    assert_eq!(last(cx), None);
}
