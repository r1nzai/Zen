//! The colour, icon and repeat pickers used as a person does.

mod common;

use common::*;
use gpui::{Modifiers, MouseButton, ParentElement, Styled, TestAppContext, div, px};
use zen::{intl::Date, *};

fn panel(changes: &Log<String>, commits: &Log<String>) -> ColorPanel {
    let (changes, commits) = (changes.clone(), commits.clone());
    ColorPanel::new("c")
        .on_change(move |hex, _, _| changes.borrow_mut().push(hex.to_string()))
        .on_commit(move |hex, _, _| commits.borrow_mut().push(hex.to_string()))
}

#[gpui::test]
fn a_colour_goes_by_the_keyboard(cx: &mut TestAppContext) {
    let (changes, commits) = (log(), log());
    let (a, b) = (changes.clone(), commits.clone());
    let cx = &mut stage(cx, move || panel(&a, &b).default_value("#FF000080"));
    press(cx, "tab shift-left down");
    assert_eq!(commits.borrow().last().unwrap(), "#fc1919");
    // The hue survives black.
    press(cx, "shift-right up tab end shift-tab");
    let hue = changes.borrow().last().unwrap().clone();
    for _ in 0..10 {
        press(cx, "shift-down");
    }
    assert_eq!(changes.borrow().last().unwrap(), "#000000");
    for _ in 0..10 {
        press(cx, "shift-up");
    }
    assert_eq!(*changes.borrow().last().unwrap(), hue);
}

#[gpui::test]
fn a_colour_is_dragged_and_typed(cx: &mut TestAppContext) {
    let (changes, commits) = (log(), log());
    let (a, b) = (changes.clone(), commits.clone());
    let cx = &mut stage(cx, move || {
        panel(&a, &b)
            .default_value("#ff0000")
            .swatches([ColorSwatch::new("Accent", "#7C5CFF")])
    });
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(128.0, 80.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    assert_eq!(changes.borrow().last().unwrap(), "#804040");
    // Past the corner is the corner.
    cx.simulate_mouse_move(at(400.0, -20.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    assert!(commits.borrow().is_empty());
    cx.simulate_mouse_up(at(400.0, -20.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    assert_eq!(*commits.borrow(), ["#ff0000"]);

    // The hex, under the area and the hue: one that isn't a colour is dropped.
    let hex = 160.0 + 12.0 + 20.0 + 12.0 + 18.0;
    click(cx, 100.0, hex);
    press(cx, "ctrl-a");
    type_in(cx, "0f0");
    assert_eq!(commits.borrow().len(), 1);
    press(cx, "enter");
    assert_eq!(commits.borrow().last().unwrap(), "#00ff00");
    press(cx, "ctrl-a");
    type_in(cx, "green");
    press(cx, "tab");
    assert_eq!(commits.borrow().len(), 2);

    click(cx, 12.0, hex + 18.0 + 12.0 + 12.0);
    assert_eq!(commits.borrow().last().unwrap(), "#7c5cff");
}

#[gpui::test]
fn a_colour_picker_opens_and_keeps_its_colour(cx: &mut TestAppContext) {
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        div().w(px(224.0)).child(
            ColorPicker::new("c").on_change(move |hex, _, _| p.borrow_mut().push(hex.to_string())),
        )
    });
    click(cx, 100.0, 20.0);
    // The middle of the area: no colour yet, so it's red's.
    click(cx, 13.0 + 128.0, 44.0 + 13.0 + 80.0);
    assert_eq!(picked.borrow().last().unwrap(), "#804040");
    let changes = picked.borrow().len();
    // Outside, it closes.
    click(cx, 600.0, 500.0);
    click(cx, 13.0 + 128.0, 44.0 + 13.0 + 80.0);
    assert_eq!(picked.borrow().len(), changes);
}

#[gpui::test]
fn an_icon_and_a_colour_are_picked_apart(cx: &mut TestAppContext) {
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        let icons = [
            IconOption::emoji("cart", "Groceries", "🛒"),
            IconOption::emoji("train", "Transport", "🚆"),
        ];
        div().ml(px(200.0)).child(
            IconPicker::new("i", "Category icon", icons)
                .default_value(IconChoice::new("cart", "blue"))
                .on_change(move |choice, _, _| p.borrow_mut().push(choice.clone())),
        )
    });
    click(cx, 220.0, 20.0);
    press(cx, "tab right");
    assert_eq!(*picked.borrow(), [IconChoice::new("cart", "orange")]);
    press(cx, "tab right");
    assert_eq!(
        picked.borrow().last(),
        Some(&IconChoice::new("train", "orange"))
    );
    press(cx, "escape");
    press(cx, "right");
    assert_eq!(picked.borrow().len(), 2);
}

fn repeats(rules: &Log<Repeat>, first: Repeat) -> RepeatPicker {
    let rules = rules.clone();
    RepeatPicker::new("r")
        .default_value(first)
        .locale("en-US")
        .start(Date::parse("2026-03-04").unwrap())
        .on_change(move |rule, _, _| rules.borrow_mut().push(rule.clone()))
}

#[gpui::test]
fn how_many_takes_digits_only_and_comes_back(cx: &mut TestAppContext) {
    let rules = log();
    let r = rules.clone();
    let cx = &mut stage(cx, move || repeats(&r, Repeat::every(1, RepeatUnit::Day)));
    press(cx, "tab ctrl-a");
    type_in(cx, "x१२");
    let every = |n| Repeat::every(n, RepeatUnit::Day);
    assert_eq!(rules.borrow().last(), Some(&every(12)));
    // Emptied, it waits; left empty, it's as it was.
    press(cx, "ctrl-a backspace tab shift-tab end 0");
    assert_eq!(rules.borrow().last(), Some(&every(120)));
}

#[gpui::test]
fn weekdays_keep_at_least_one(cx: &mut TestAppContext) {
    let rules = log();
    let r = rules.clone();
    let cx = &mut stage(cx, move || {
        repeats(&r, Repeat::every(1, RepeatUnit::Week).weekdays([3]))
    });
    // Past how many and the unit, to Wednesday.
    press(cx, "tab tab tab tab tab tab space");
    assert!(rules.borrow().is_empty());
    press(cx, "tab tab space");
    let both = Repeat::every(1, RepeatUnit::Week)
        .weekdays([3, 5])
        .week_starts_on(0);
    assert_eq!(rules.borrow().last(), Some(&both));
}

#[gpui::test]
fn a_new_unit_starts_from_the_start_date(cx: &mut TestAppContext) {
    let rules = log();
    let r = rules.clone();
    let cx = &mut stage(cx, move || repeats(&r, Repeat::every(2, RepeatUnit::Day)));
    press(cx, "tab tab enter down enter");
    let weekly = Repeat::every(2, RepeatUnit::Week)
        .weekdays([3])
        .week_starts_on(0);
    assert_eq!(rules.borrow().last(), Some(&weekly));
    press(cx, "enter down enter");
    let monthly = Repeat::every(2, RepeatUnit::Month).day(MonthDay::Day(4));
    assert_eq!(rules.borrow().last(), Some(&monthly));
}
