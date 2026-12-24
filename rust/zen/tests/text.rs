//! Text fields typed in as a person does.

mod common;

use common::*;
use gpui::{
    ClipboardItem, ClipboardKind, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
    ParentElement, ScrollDelta, ScrollEvent, ScrollHandle, Styled, TestAppContext,
    VisualTestContext, div, px,
};
use zen::*;

fn click_times(cx: &mut VisualTestContext, x: f32, y: f32, times: usize) {
    for click_count in 1..=times {
        cx.simulate_event(MouseDownEvent {
            position: at(x, y),
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count,
            first_mouse: false,
        });
        cx.run_until_parked_with_frame();
        cx.simulate_event(MouseUpEvent {
            position: at(x, y),
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count,
        });
        cx.run_until_parked_with_frame();
    }
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    cx.simulate_keystrokes("ctrl-c");
    cx.run_until_parked_with_frame();
    cx.update(|_, cx| cx.read_clipboard(ClipboardKind::Standard))
        .and_then(|item| item.text())
}

/// An Input that keeps its own text, and everything it said it changed to.
fn field(
    cx: &mut TestAppContext,
    build: impl Fn(Input) -> Input + 'static,
) -> (Log<String>, VisualTestContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = stage(cx, move || {
        let heard = heard.clone();
        build(Input::new("i"))
            .on_change(move |text, _, _| heard.borrow_mut().push(text.to_string()))
            .w(px(200.0))
    });
    (seen, cx)
}

fn last(seen: &Log<String>) -> String {
    seen.borrow().last().cloned().unwrap_or_default()
}

#[gpui::test]
fn typing_deleting_and_undoing(cx: &mut TestAppContext) {
    let (seen, mut cx) = field(cx, |i| i);
    let cx = &mut cx;
    click(cx, 100.0, 20.0);
    type_in(cx, "rent");
    assert_eq!(*seen.borrow(), ["r", "re", "ren", "rent"]);
    press(cx, "backspace home delete");
    assert_eq!(last(&seen), "en");
    type_in(cx, "t");
    assert_eq!(last(&seen), "ten");
    press(cx, "ctrl-z ctrl-z ctrl-z");
    assert_eq!(last(&seen), "rent");
    press(cx, "ctrl-shift-z");
    assert_eq!(last(&seen), "ren");
}

#[gpui::test]
fn selections_by_key_click_and_drag_replace_what_they_hold(cx: &mut TestAppContext) {
    let (seen, mut cx) = field(cx, |i| i.default_value("Rent and food"));
    let cx = &mut cx;
    click_times(cx, 20.0, 20.0, 2);
    assert_eq!(copied(cx).as_deref(), Some("Rent"));
    click_times(cx, 20.0, 20.0, 3);
    assert_eq!(copied(cx).as_deref(), Some("Rent and food"));
    press(cx, "end ctrl-shift-left");
    assert_eq!(copied(cx).as_deref(), Some("food"));
    type_in(cx, "fuel");
    assert_eq!(last(&seen), "Rent and fuel");
    drag(cx, 13.0, &[60.0, 190.0], 20.0);
    press(cx, "ctrl-x");
    assert_eq!(last(&seen), "");
    press(cx, "ctrl-v");
    assert_eq!(last(&seen), "Rent and fuel");
}

#[gpui::test]
fn pastes_go_on_one_line_and_no_longer_than_allowed(cx: &mut TestAppContext) {
    let (seen, mut cx) = field(cx, |i| i.max_length(6));
    let cx = &mut cx;
    click(cx, 100.0, 20.0);
    cx.update(|_, cx| {
        cx.write_clipboard(
            ClipboardKind::Standard,
            ClipboardItem::new_string("ab\r\ncd\nefgh".into()),
        )
    });
    press(cx, "ctrl-v");
    assert_eq!(last(&seen), "abcdef");
}

#[gpui::test]
fn a_value_its_owner_holds_changes_only_as_it_does(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        Input::new("i")
            .value("10")
            .on_change(move |text, _, _| heard.borrow_mut().push(text.to_string()))
            .w(px(200.0))
    });
    click(cx, 100.0, 20.0);
    type_in(cx, "5");
    type_in(cx, "6");
    assert_eq!(*seen.borrow(), ["105", "106"]);
}

#[gpui::test]
fn read_only_and_disabled_fields_do_not_change(cx: &mut TestAppContext) {
    let (seen, mut cx) = field(cx, |i| i.default_value("Paid").read_only(true));
    let cx = &mut cx;
    click_times(cx, 20.0, 20.0, 2);
    type_in(cx, "x");
    press(cx, "backspace");
    assert_eq!(copied(cx).as_deref(), Some("Paid"));
    assert!(seen.borrow().is_empty());
}

#[gpui::test]
fn a_password_is_never_copied(cx: &mut TestAppContext) {
    let (_, mut cx) = field(cx, |i| i.default_value("héllo").password());
    let cx = &mut cx;
    click(cx, 100.0, 20.0);
    press(cx, "ctrl-a");
    assert_eq!(copied(cx), None);
}

#[gpui::test]
fn enter_submits_a_line_and_breaks_one_in_a_textarea(cx: &mut TestAppContext) {
    let sent = log();
    let heard = sent.clone();
    let typed = log();
    let wrote = typed.clone();
    let cx = &mut stage(cx, move || {
        let (heard, wrote) = (heard.clone(), wrote.clone());
        div()
            .w(px(200.0))
            .child(Input::new("i").on_submit(move |t, _, _| heard.borrow_mut().push(t.to_string())))
            .child(
                Textarea::new("t").on_change(move |t, _, _| wrote.borrow_mut().push(t.to_string())),
            )
    });
    click(cx, 100.0, 20.0);
    type_in(cx, "go");
    press(cx, "enter");
    assert_eq!(*sent.borrow(), ["go"]);
    click(cx, 100.0, 80.0);
    type_in(cx, "ab");
    press(cx, "enter");
    type_in(cx, "cd");
    press(cx, "up end");
    type_in(cx, "!");
    assert_eq!(last(&typed), "ab!\ncd");
    press(cx, "down home");
    type_in(cx, "-");
    assert_eq!(last(&typed), "ab!\n-cd");
}

#[gpui::test]
fn labels_and_addons_focus_the_input(cx: &mut TestAppContext) {
    let seen = log();
    let heard = seen.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        Field::new("f", "Amount").w(px(200.0)).child(
            InputGroup::new("g")
                .child(InputGroupAddon::new().child("USD"))
                .child(
                    InputGroupInput::new("i")
                        .on_change(move |t, _, _| heard.borrow_mut().push(t.to_string())),
                ),
        )
    });
    click(cx, 10.0, 7.0);
    type_in(cx, "1");
    cx.update(|window, cx| window.blur(cx));
    click(cx, 20.0, 42.0);
    type_in(cx, "2");
    assert_eq!(last(&seen), "12");
}

#[gpui::test]
fn scroll_areas_scroll_by_wheel_and_thumb(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let shown = handle.clone();
    let cx = &mut stage(cx, move || {
        ScrollArea::new("s")
            .track_scroll(&shown)
            .w(px(100.0))
            .h(px(100.0))
            .child(div().h(px(400.0)))
    });
    cx.simulate_event(ScrollEvent {
        position: at(50.0, 50.0),
        delta: ScrollDelta::Pixels(at(0.0, -60.0)),
        ..ScrollEvent::default()
    });
    cx.run_until_parked_with_frame();
    assert_eq!(handle.offset().y, px(-60.0));
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(95.0, 30.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_move(at(95.0, 200.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_up(at(95.0, 200.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    assert_eq!(handle.offset().y, px(-300.0));
    click(cx, 95.0, 15.0);
    assert_eq!(handle.offset().y, px(-212.5));
}

#[gpui::test]
fn tab_goes_through_the_controls_and_selects_a_lines_text(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, move || {
        div()
            .w(px(200.0))
            .child(Input::new("a").default_value("one"))
            .child(Input::new("skipped").disabled(true))
            .child(Input::new("b").default_value("two"))
    });
    press(cx, "tab");
    assert_eq!(copied(cx).as_deref(), Some("one"));
    press(cx, "tab");
    assert_eq!(copied(cx).as_deref(), Some("two"));
    press(cx, "shift-tab");
    assert_eq!(copied(cx).as_deref(), Some("one"));
}

/// The scrollbar of a list its owner scrolls itself: over the edge of the box it's in, the thumb
/// drags what the handle scrolls, and it takes the pointer as far past the edge as it reaches.
#[gpui::test]
fn scrollbars_of_their_own_scroll_what_their_handle_does(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let shown = handle.clone();
    let cx = &mut stage(cx, move || {
        div()
            .relative()
            .w(px(100.0))
            .h(px(100.0))
            .child(
                gpui::StatefulInteractiveElement::track_scroll(
                    gpui::StatefulInteractiveElement::overflow_y_scroll(
                        gpui::InteractiveElement::id(div(), "list"),
                    ),
                    &shown,
                )
                .size_full()
                .child(div().h(px(400.0))),
            )
            .child(Scrollbars::new("bars", &shown).reach(px(20.0)))
    });
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(95.0, 30.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_move(at(95.0, 200.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_up(at(95.0, 200.0), MouseButton::Left, none);
    cx.run_until_parked_with_frame();
    assert_eq!(handle.offset().y, px(-300.0));
    // Past the box's edge, as far as it reaches: above the thumb, a page up.
    click(cx, 110.0, 30.0);
    assert!(handle.offset().y > px(-300.0), "{:?}", handle.offset());
}

#[gpui::test]
fn a_fields_lit_edge_follows_the_corners_it_is_given(cx: &mut TestAppContext) {
    fn check<E: gpui::IntoElement>(
        cx: &mut TestAppContext,
        what: &str,
        field: impl Fn() -> E + 'static,
    ) {
        let cx = &mut stage(cx, field);
        click(cx, 100.0, 20.0);
        run(cx, &[150, 150]);
        cx.update(|window, _| {
            let scale = window.scale_factor();
            // The border over the box, which only shows while the field has the focus.
            let lit: Vec<_> = (window.painted_quads().into_iter())
                .filter(|quad| {
                    quad.bounds.size.width.as_f32() == 200.0 * scale
                        && quad.border_widths.top.as_f32() > 0.0
                        && quad.border_color.a > 0.5
                })
                .collect();
            assert!(!lit.is_empty(), "{what}: it has the focus");
            for quad in &lit {
                assert_eq!(quad.corner_radii.top_right.as_f32(), 20.0 * scale, "{what}");
            }
        });
    }
    check(cx, "Input", || Input::new("i").w(px(200.0)).rounded_full());
    check(cx, "InputGroup", || {
        InputGroup::new("g")
            .w(px(200.0))
            .rounded_full()
            .child(InputGroupInput::new("i"))
    });
    check(cx, "TimeField", || {
        TimeField::new("t").w(px(200.0)).rounded_full()
    });
    check(cx, "FieldFrame", || {
        FieldFrame::new("f")
            .focused(true)
            .w(px(200.0))
            .rounded_full()
    });
}
