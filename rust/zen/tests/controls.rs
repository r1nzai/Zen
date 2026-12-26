//! The controls used as a person does: clicked, dragged and moved through with the keyboard.

mod common;

use std::{cell::Cell, rc::Rc};

use common::*;
use gpui::{
    App, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, TestAppContext,
    Window, div, px,
};
use zen::*;

#[gpui::test]
fn toggle_flips_by_click_space_and_enter(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
fn a_slider_picked_up_off_its_centre_is_dragged_from_there(cx: &mut TestAppContext) {
    let moved = log();
    let m = moved.clone();
    let cx = &mut stage(cx, move || {
        let m = m.clone();
        div().w(px(220.0)).child(
            Slider::new("s")
                .default_value(50.0)
                .on_change(move |v, _, _| m.borrow_mut().push(v)),
        )
    });
    // 6px right of the centre: 20px on is ten steps, not thirteen.
    drag(cx, 116.0, &[136.0, 400.0], 10.0);
    assert_eq!(*moved.borrow(), [60.0, 100.0]);
}

#[gpui::test]
fn a_held_slider_says_every_value_its_owner_is_slow_to_give_back(cx: &mut TestAppContext) {
    let (moved, committed) = (log(), log());
    let (m, c) = (moved.clone(), committed.clone());
    let cx = &mut stage(cx, move || {
        let (m, c) = (m.clone(), c.clone());
        div().w(px(220.0)).child(
            Slider::new("s")
                .value(50.0)
                .on_change(move |v, _, _| m.borrow_mut().push(v))
                .on_commit(move |v, _, _| c.borrow_mut().push(v)),
        )
    });
    hold(
        cx,
        (110.0, 10.0),
        &[(130.0, 10.0), (110.0, 10.0), (120.0, 10.0)],
    );
    assert_eq!(*moved.borrow(), [60.0, 50.0, 55.0]);
    let_go(cx, 120.0, 10.0);
    assert_eq!(*committed.borrow(), [55.0]);
}

#[gpui::test]
fn range_thumbs_stop_at_each_other_and_part_either_way(cx: &mut TestAppContext) {
    let committed = log();
    let c = committed.clone();
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
        let l = l.clone();
        LoadMore::new("l", true, move |_, _| l.borrow_mut().push(()))
    });
    cx.update(|window, _| window.refresh());
    cx.run_until_parked_with_frame();
    assert_eq!(loads.borrow().len(), 1);
}

#[gpui::test]
fn theme_toggle_switches_the_theme(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || ThemeToggle::new("t"));
    click(cx, 20.0, 20.0);
    assert!(!cx.update(|_, cx| cx.theme().dark));
    click(cx, 20.0, 20.0);
    assert!(cx.update(|_, cx| cx.theme().dark));
}

#[gpui::test]
fn the_theme_toggle_keeps_the_settings(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || ThemeToggle::new("t"));
    let settings = ThemeSettings::default()
        .hue(14.0)
        .intensity(Intensity::Vivid);
    cx.update(|_, cx| set_theme(cx, Theme::from_settings(settings, true)));
    cx.run_until_parked_with_frame();
    click(cx, 20.0, 20.0);
    let theme = cx.update(|_, cx| *cx.theme());
    assert!(!theme.dark);
    assert_eq!(theme.settings, settings);
    assert_eq!(theme.tokens, settings.tokens(false));
}

#[gpui::test]
fn a_themed_area_has_a_theme_of_its_own(cx: &mut TestAppContext) {
    let (dark, seen) = (Rc::new(Cell::new(true)), log());
    let (d, s) = (dark.clone(), seen.clone());
    let target = ThemeTarget::new();
    let cx = &mut stage(cx, move || {
        let (s, switch) = (s.clone(), d.clone());
        let theme = if d.get() {
            Theme::dark()
        } else {
            Theme::light()
        };
        div()
            .child(
                ThemeToggle::new("t")
                    .dark(d.get())
                    .target(&target)
                    .on_change(move |dark, window, _| {
                        switch.set(dark);
                        window.refresh();
                    }),
            )
            .child(
                Themed::new(theme, move |_, cx| {
                    s.borrow_mut().push(cx.theme().dark);
                    div().size(px(100.0))
                })
                .target(&target),
            )
    });
    assert_eq!(seen.borrow().last(), Some(&true));
    click(cx, 20.0, 20.0);
    assert!(!dark.get());
    assert_eq!(seen.borrow().last(), Some(&false));
    assert!(cx.update(|_, cx| cx.theme().dark));
}

#[gpui::test]
fn a_finger_drags_a_slider(cx: &mut TestAppContext) {
    let committed = log();
    let c = committed.clone();
    let cx = &mut stage(cx, move || {
        let c = c.clone();
        div().w(px(220.0)).child(
            Slider::new("s")
                .default_value(50.0)
                .on_commit(move |v, _, _| c.borrow_mut().push(v)),
        )
    });
    swipe(cx, &[(110.0, 10.0), (130.0, 10.0), (400.0, 10.0)], 10);
    assert_eq!(*committed.borrow(), [100.0]);
}

#[gpui::test]
fn a_box_made_pressable_is_a_button(cx: &mut TestAppContext) {
    let pressed = log();
    let p = pressed.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        with(move |_: &mut Window, cx: &mut App| {
            div()
                .id("cover")
                .size(px(100.0))
                .pressable("Play Halo", cx)
                .on_click(move |_, _, _| p.borrow_mut().push(()))
        })
    });
    click(cx, 50.0, 50.0);
    press(cx, "tab enter space");
    assert_eq!(pressed.borrow().len(), 3);
    cx.simulate_accessibility_activation();
    run(cx, &[16, 16]);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree");
    assert!(tree.contains("Play Halo"), "{tree}");
}

#[gpui::test]
fn a_toolbar_button_leaves_the_keyboard_where_it_is(cx: &mut TestAppContext) {
    let (typed, pressed) = (log(), log());
    let (t, p) = (typed.clone(), pressed.clone());
    let cx = &mut stage(cx, move || {
        let (t, p) = (t.clone(), p.clone());
        div()
            .flex()
            .child(
                Input::new("name")
                    .w(px(200.0))
                    .on_change(move |text, _, _| t.borrow_mut().push(text.to_string())),
            )
            .child(
                Button::new("bold")
                    .focusable(false)
                    .w(px(100.0))
                    .child("Bold")
                    .on_click(move |_, _, _| p.borrow_mut().push(())),
            )
            .child(Button::new("after").w(px(100.0)).child("After"))
    });
    click(cx, 100.0, 20.0);
    // Pressed with the pointer, it runs and the text box keeps the keyboard.
    click(cx, 250.0, 20.0);
    assert_eq!(pressed.borrow().len(), 1);
    type_in(cx, "x");
    assert_eq!(*typed.borrow(), ["x"]);
    // Tab passes it by, to the button after it: Enter there doesn't press it.
    press(cx, "tab enter");
    assert_eq!(pressed.borrow().len(), 1);
}

/// A switch and a checkbox in a flyout over a list leave the keyboard on the list.
#[gpui::test]
fn a_switch_and_a_checkbox_can_leave_the_keyboard_where_it_is(cx: &mut TestAppContext) {
    let (switched, ticked) = (log(), log());
    let (s, k) = (switched.clone(), ticked.clone());
    let cx = &mut stage(cx, move || {
        let (s, k) = (s.clone(), k.clone());
        div()
            .flex()
            .gap(px(8.0))
            .child(
                Toggle::new("switch")
                    .focusable(false)
                    .label("Hidden items")
                    .on_change(move |on, _, _| s.borrow_mut().push(on)),
            )
            .child(
                Checkbox::new("box")
                    .focusable(false)
                    .label("Extensions")
                    .on_change(move |on, _, _| k.borrow_mut().push(on)),
            )
    });
    press(cx, "tab");
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "neither is a Tab stop"
    );
    let switch = cx.debug_bounds("switch").expect("found by its id").center();
    let tick = cx.debug_bounds("box").expect("found by its id").center();
    click(cx, f32::from(switch.x), f32::from(switch.y));
    click(cx, f32::from(tick.x), f32::from(tick.y));
    assert_eq!(*switched.borrow(), [true]);
    assert_eq!(*ticked.borrow(), [true]);
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "a click focuses neither"
    );
}

/// A toolbar's segmented control leaves the keyboard where it is, and each option takes what's
/// the app's own.
#[gpui::test]
fn a_toolbar_segmented_control_leaves_the_keyboard_where_it_is(cx: &mut TestAppContext) {
    let (chosen, tipped) = (log(), log());
    let (c, t) = (chosen.clone(), tipped.clone());
    let cx = &mut stage(cx, move || {
        let (c, t) = (c.clone(), t.clone());
        Segmented::new(
            "view",
            ["list", "grid"].map(|v| {
                let t = t.clone();
                SegmentedItem::new(v)
                    .debug_selector(move || format!("view-{v}"))
                    .element(move |el| {
                        el.on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {
                            t.borrow_mut().push(v)
                        })
                    })
                    .child(v)
            }),
        )
        .focusable(false)
        .default_value("list")
        .on_change(move |v, _, _| c.borrow_mut().push(v.to_string()))
    });
    press(cx, "tab");
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "no option is a Tab stop"
    );
    let grid = cx
        .debug_bounds("view-grid")
        .expect("found by its selector")
        .center();
    click(cx, f32::from(grid.x), f32::from(grid.y));
    assert_eq!(*chosen.borrow(), ["grid"]);
    assert_eq!(*tipped.borrow(), ["grid"]);
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "a click focuses none"
    );
}
