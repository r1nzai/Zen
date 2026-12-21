//! The controls used as a person does: clicked, dragged and moved through with the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, App, Context, IntoElement, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement, Pixels, Point, Render, Styled, TestAppContext, VisualTestContext, Window, div,
    point, px,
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
fn stage<E: IntoElement>(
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

type Log<T> = Rc<RefCell<Vec<T>>>;

fn log<T>() -> Log<T> {
    Rc::new(RefCell::new(Vec::new()))
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(at(x, y), Modifiers::default());
}

fn drag(cx: &mut VisualTestContext, from: f32, to: &[f32], y: f32) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(at(from, y), None, none);
    cx.simulate_mouse_down(at(from, y), MouseButton::Left, none);
    for &x in to {
        cx.simulate_mouse_move(at(x, y), MouseButton::Left, none);
    }
    let end = to.last().copied().unwrap_or(from);
    cx.simulate_mouse_up(at(end, y), MouseButton::Left, none);
}

/// Presses keys and lets them go: Space and Enter click as they come up.
fn press(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
    }
}

#[gpui::test]
fn toggle_flips_by_click_space_and_enter(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        Toggle::new("t").on_change(move |on, _, _| heard.borrow_mut().push(on))
    });
    click(cx, 10.0, 10.0);
    press(cx, "space enter");
    assert_eq!(*seen.borrow(), [true, false, true]);
}

#[gpui::test]
fn checkbox_flips_by_its_label_and_space_but_not_enter(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        Checkbox::new("c")
            .child("Email me a summary")
            .on_change(move |on, _, _| heard.borrow_mut().push(on))
    });
    click(cx, 60.0, 10.0);
    click(cx, 8.0, 10.0);
    press(cx, "space enter");
    assert_eq!(*seen.borrow(), [true, false, true]);
}

#[gpui::test]
fn a_controlled_checkbox_keeps_its_owners_value(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        Checkbox::new("c")
            .checked(true)
            .on_change(move |on, _, _| heard.borrow_mut().push(on))
    });
    click(cx, 8.0, 8.0);
    click(cx, 8.0, 8.0);
    assert_eq!(*seen.borrow(), [false, false]);
}

#[gpui::test]
fn radios_move_and_choose_with_the_arrows_past_disabled_ones(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        RadioGroup::new(
            "r",
            [
                Radio::new("a").child("A"),
                Radio::new("b").disabled(true).child("B"),
                Radio::new("c").child("C"),
            ],
        )
        .on_change(move |v, _, _| heard.borrow_mut().push(v.to_string()))
    });
    click(cx, 8.0, 10.0);
    press(cx, "down down up");
    assert_eq!(*seen.borrow(), ["a", "c", "a", "c"]);
}

#[gpui::test]
fn tabs_open_with_the_arrows_home_and_end(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        Tabs::new(
            "t",
            [
                Tab::new("a").child("Summary"),
                Tab::new("b").child("Budgets"),
                Tab::new("c").child("Notes"),
            ],
        )
        .default_value("a")
        .on_change(move |v, _, _| heard.borrow_mut().push(v.to_string()))
    });
    click(cx, 20.0, 18.0);
    press(cx, "right end right left home");
    assert_eq!(*seen.borrow(), ["a", "b", "c", "a", "c", "a"]);
}

#[gpui::test]
fn toggle_group_arrows_move_without_pressing(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        let item = |v: &'static str| ToggleGroupItem::new(v).child(v);
        ToggleGroup::new("g", [item("a"), item("b")])
            .multiple(true)
            .on_change(move |v, _, _| heard.borrow_mut().push(v.join("+")))
    });
    click(cx, 20.0, 20.0);
    press(cx, "right space space");
    assert_eq!(*seen.borrow(), ["a", "a+b", "a"]);
}

#[gpui::test]
fn accordion_opens_one_section_at_a_time(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        Accordion::new(
            "a",
            [
                AccordionItem::new("one", "One").child("First"),
                AccordionItem::new("two", "Two").child("Second"),
            ],
        )
        .w(px(300.0))
        .on_change(move |v, _, _| heard.borrow_mut().push(v.join("+")))
    });
    click(cx, 20.0, 20.0);
    press(cx, "down enter enter up space");
    assert_eq!(*seen.borrow(), ["one", "two", "", "one"]);
}

#[gpui::test]
fn slider_commits_once_let_go_and_moves_by_keys(cx: &mut TestAppContext) {
    let (moved, committed) = (log(), log());
    let (m, c) = (moved.clone(), committed.clone());
    let cx = stage(cx, move || {
        let (m, c) = (m.clone(), c.clone());
        // 220px: a thumb's centre runs 200px, 2px a step.
        div().w(px(220.0)).child(
            Slider::new("s")
                .on_change(move |v, _, _| m.borrow_mut().push(v))
                .on_commit(move |v, _, _| c.borrow_mut().push(v)),
        )
    });
    drag(cx, 110.0, &[130.0, 400.0], 10.0);
    assert_eq!(*moved.borrow(), [50.0, 60.0, 100.0]);
    assert_eq!(*committed.borrow(), [100.0]);
    // Pressed off its centre, the thumb stays where it is.
    drag(cx, 204.0, &[], 10.0);
    assert_eq!(*committed.borrow(), [100.0]);
    press(cx, "left pagedown home left");
    assert_eq!(*committed.borrow(), [100.0, 99.0, 89.0, 0.0]);
}

#[gpui::test]
fn range_thumbs_stop_at_each_other_and_part_either_way(cx: &mut TestAppContext) {
    let committed = log();
    let c = committed.clone();
    let cx = stage(cx, move || {
        let c = c.clone();
        div().w(px(220.0)).child(
            RangeSlider::new("r", "Price")
                .default_value(20.0, 60.0)
                .on_commit(move |v, _, _| c.borrow_mut().push(v)),
        )
    });
    // The bare track takes nothing.
    drag(cx, 90.0, &[100.0], 10.0);
    assert!(committed.borrow().is_empty());
    drag(cx, 50.0, &[100.0, 190.0], 10.0);
    assert_eq!(committed.borrow_mut().pop(), Some([60.0, 60.0]));
    drag(cx, 130.0, &[110.0], 10.0);
    assert_eq!(committed.borrow_mut().pop(), Some([50.0, 60.0]));
}

#[gpui::test]
fn seek_bar_seeks_when_let_go(cx: &mut TestAppContext) {
    let seeks = log();
    let s = seeks.clone();
    let cx = stage(cx, move || {
        let s = s.clone();
        div().w(px(220.0)).child(
            SeekBar::new("s", 0.0, 200.0, move |to, _, _| s.borrow_mut().push(to))
                .times(SeekTimes::Below),
        )
    });
    drag(cx, 10.0, &[60.0, 110.0], 10.0);
    press(cx, "right");
    assert_eq!(*seeks.borrow(), [100.0, 105.0]);
}

#[gpui::test]
fn pagination_goes_to_pages_but_not_the_current_one(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        Pagination::new("p", 1, 9).on_change(move |p, _, _| heard.borrow_mut().push(p))
    });
    // Previous (disabled), 1 (current), 2: about 36px each with 4px between.
    click(cx, 18.0, 20.0);
    click(cx, 60.0, 20.0);
    click(cx, 100.0, 20.0);
    assert_eq!(*seen.borrow(), [2]);
}

#[gpui::test]
fn load_more_loads_once_in_view(cx: &mut TestAppContext) {
    let loads = log();
    let l = loads.clone();
    let cx = stage(cx, move || {
        let l = l.clone();
        LoadMore::new("l", true, move |_, _| l.borrow_mut().push(()))
    });
    cx.refresh().unwrap();
    cx.run_until_parked();
    assert_eq!(loads.borrow().len(), 1);
}

#[gpui::test]
fn theme_toggle_switches_the_theme(cx: &mut TestAppContext) {
    let cx = stage(cx, || ThemeToggle::new("t"));
    click(cx, 20.0, 20.0);
    assert!(!cx.update(|_, cx| cx.theme().dark));
    click(cx, 20.0, 20.0);
    assert!(cx.update(|_, cx| cx.theme().dark));
}
