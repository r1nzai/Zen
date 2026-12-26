//! What redraws, and what has no reason to.

mod common;

use std::{cell::Cell, rc::Rc, time::Duration};

use common::*;
use gpui::{
    AnyElement, AppContext, Context, InteractiveElement, IntoElement, Modifiers, ParentElement,
    Render, StatefulInteractiveElement, StyleRefinement, Styled, TestAppContext, VisualTestContext,
    Window, div, point, px, size,
};
use zen::*;

/// A cached view that counts how often it's drawn.
struct Counted {
    drawn: Rc<Cell<usize>>,
    draw: fn(&Window) -> AnyElement,
}

impl Render for Counted {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn.set(self.drawn.get() + 1);
        (self.draw)(window)
    }
}

struct Page(gpui::Entity<Counted>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let whole = StyleRefinement::default().w(px(400.0)).h(px(300.0));
        div()
            .size_full()
            .child(Backdrop::dots())
            .child(self.0.clone().cached(whole))
    }
}

fn page(
    cx: &mut TestAppContext,
    draw: fn(&Window) -> AnyElement,
) -> (Rc<Cell<usize>>, VisualTestContext) {
    cx.update(init);
    let drawn = Rc::new(Cell::new(0));
    let count = drawn.clone();
    let window = cx.open_window(size(px(1600.0), px(900.0)), move |_, cx| {
        Page(cx.new(|_| Counted { drawn: count, draw }))
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    frames(&mut cx, 2);
    drawn.set(0);
    (drawn, cx)
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.advance_clock(Duration::from_millis(16));
        cx.run_until_parked_with_frame();
    }
}

fn point_at(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(at(x, y), None, Modifiers::default());
    frames(cx, 1);
}

#[gpui::test]
fn the_pointer_light_redraws_only_the_edges_it_reaches(cx: &mut TestAppContext) {
    let (drawn, mut cx) = page(cx, |window| {
        let card = div().size(px(100.0)).border_1().glow_edge(window);
        card.into_any_element()
    });
    frames(&mut cx, 5);
    assert_eq!(drawn.get(), 0, "no light, and nothing moves");
    for x in [1000.0, 1100.0, 1200.0] {
        point_at(&mut cx, x, 600.0);
    }
    let away = drawn.replace(0);
    assert!(away <= 1, "drawn {away} times for a pointer far away");
    for x in [200.0, 150.0, 50.0] {
        point_at(&mut cx, x, 50.0);
        assert!(drawn.replace(0) > 0, "lit from {x}");
    }
    point_at(&mut cx, 1200.0, 600.0);
    assert!(drawn.replace(0) > 0, "no longer lit");
    point_at(&mut cx, 1300.0, 600.0);
    assert_eq!(drawn.get(), 0);
}

#[gpui::test]
fn what_loads_out_of_view_redraws_nothing(cx: &mut TestAppContext) {
    let (drawn, mut cx) = page(cx, |_| {
        div()
            .id("list")
            .size_full()
            .overflow_y_scroll()
            .child(div().h(px(2000.0)).flex_none())
            .child(Spinner::new())
            .child(Skeleton::new("row").w(px(100.0)).h(px(20.0)))
            .child(
                Marquee::new("title", "A title much longer than the room there is for it")
                    .trigger(MarqueeTrigger::Always)
                    .w(px(60.0)),
            )
            .into_any_element()
    });
    frames(&mut cx, 4);
    drawn.set(0);
    frames(&mut cx, 10);
    assert_eq!(drawn.get(), 0);

    cx.simulate_scroll(at(100.0, 100.0), point(px(0.0), px(-3000.0)));
    frames(&mut cx, 1);
    drawn.set(0);
    frames(&mut cx, 10);
    assert_eq!(drawn.get(), 10, "in view, they move every frame");
}

#[gpui::test]
fn sliders_redraw_only_while_they_move(cx: &mut TestAppContext) {
    let (drawn, mut cx) = page(cx, |_| {
        let slider = Slider::new("slider").default_value(20.0);
        let seek = SeekBar::new("seek", 30.0, 200.0, |_, _, _| {});
        let bars = div().w(px(300.0)).flex().flex_col();
        bars.child(slider).child(seek).into_any_element()
    });
    frames(&mut cx, 5);
    assert_eq!(drawn.get(), 0, "at rest");

    // Over the first: it wakes, comes to rest, and doesn't follow every move of the pointer.
    point_at(&mut cx, 100.0, 10.0);
    frames(&mut cx, 5);
    assert!(drawn.replace(0) >= 5, "it grows");
    frames(&mut cx, 60);
    drawn.set(0);
    for x in [120.0, 140.0, 160.0] {
        point_at(&mut cx, x, 10.0);
    }
    assert_eq!(drawn.get(), 0, "over the same one");

    // Over the second, each move takes the time under the pointer along.
    point_at(&mut cx, 100.0, 30.0);
    frames(&mut cx, 60);
    drawn.set(0);
    point_at(&mut cx, 120.0, 30.0);
    assert!(drawn.replace(0) >= 1);

    point_at(&mut cx, 1300.0, 600.0);
    frames(&mut cx, 60);
    drawn.set(0);
    frames(&mut cx, 10);
    assert_eq!(drawn.get(), 0, "at rest again");
}

#[gpui::test]
fn a_film_playing_is_drawn_as_often_as_it_shows(cx: &mut TestAppContext) {
    let (drawn, mut cx) = page(cx, |_| {
        let seek = SeekBar::new("seek", 30.0, 7200.0, |_, _, _| {}).playing(true);
        div().w(px(300.0)).child(seek).into_any_element()
    });
    drawn.set(0);
    frames(&mut cx, 5 * 60);
    let times = drawn.get();
    assert!((3..=6).contains(&times), "{times} times in 5 seconds");
}
