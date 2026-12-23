//! Numbers, codes, tags and times, entered as a person does.

mod common;

use common::*;
use gpui::{ClipboardItem, ClipboardKind, ParentElement, Styled, TestAppContext, div, px};
use zen::*;

#[gpui::test]
fn number_fields_step_type_and_settle_in_range(cx: &mut TestAppContext) {
    let (changes, commits) = (log(), log());
    let (heard, done) = (changes.clone(), commits.clone());
    let cx = &mut stage(cx, move || {
        let (heard, done) = (heard.clone(), done.clone());
        div().w(px(200.0)).child(
            NumberField::new("n")
                .default_value(5.0)
                .min(0.0)
                .max(20.0)
                .on_value_change(move |n, how, _, _| heard.borrow_mut().push((n, how)))
                .on_value_commit(move |n, _, _, _| done.borrow_mut().push(n)),
        )
    });
    use NumberFieldChange::*;
    click(cx, 181.0, 20.0);
    assert_eq!(changes.borrow_mut().split_off(0), [(Some(6.0), Step(1.0))]);
    click(cx, 19.0, 20.0);
    assert_eq!(commits.borrow_mut().split_off(0), [Some(6.0), Some(5.0)]);
    click(cx, 100.0, 20.0);
    press(cx, "up pageup end home");
    assert_eq!(
        changes.borrow_mut().split_off(1),
        [
            (Some(6.0), Step(1.0)),
            (Some(16.0), Step(10.0)),
            (Some(20.0), Limit),
            (Some(0.0), Limit)
        ]
    );
    changes.borrow_mut().clear();
    commits.borrow_mut().clear();
    press(cx, "ctrl-a");
    type_in(cx, "99");
    assert_eq!(changes.borrow().last(), Some(&(Some(99.0), Input)));
    assert!(commits.borrow().is_empty());
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked_with_frame();
    assert_eq!(changes.borrow().last(), Some(&(Some(20.0), Input)));
    assert_eq!(*commits.borrow(), [Some(20.0)]);
    // At its most, + does nothing.
    click(cx, 181.0, 20.0);
    assert_eq!(commits.borrow().len(), 1);
}

#[gpui::test]
fn code_inputs_fill_from_typing_and_pasting(cx: &mut TestAppContext) {
    let (typed, codes) = (log(), log());
    let (heard, done) = (typed.clone(), codes.clone());
    let cx = &mut stage(cx, move || {
        let (heard, done) = (heard.clone(), done.clone());
        CodeInput::new("c")
            .length(4)
            .on_change(move |t, _, _| heard.borrow_mut().push(t.to_string()))
            .on_complete(move |t, _, _| done.borrow_mut().push(t.to_string()))
    });
    // Whichever box is pressed, typing goes on from the end.
    click(cx, 160.0, 20.0);
    type_in(cx, "1x2");
    assert_eq!(*typed.borrow(), ["1", "12"]);
    press(cx, "left backspace");
    assert_eq!(typed.borrow().last().unwrap(), "1");
    cx.update(|_, cx| {
        cx.write_clipboard(
            ClipboardKind::Standard,
            ClipboardItem::new_string("2-3 4 5".into()),
        )
    });
    press(cx, "ctrl-v");
    assert_eq!(*codes.borrow(), ["1234"]);
}

#[gpui::test]
fn tag_inputs_add_take_back_and_remove(cx: &mut TestAppContext) {
    let tags = log();
    let heard = tags.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        div().w(px(300.0)).child(
            TagInput::new("t")
                .validate(|e| e.len() > 1)
                .on_change(move |t, _, _| heard.borrow_mut().push(t.join(" "))),
        )
    });
    let last = || tags.borrow().last().cloned().unwrap_or_default();
    click(cx, 100.0, 20.0);
    type_in(cx, "food,");
    assert_eq!(last(), "food");
    type_in(cx, "rent");
    press(cx, "enter");
    assert_eq!(last(), "food rent");
    // Refused, it stays to be put right.
    type_in(cx, "x,");
    type_in(cx, "y,");
    assert_eq!(last(), "food rent xy");
    press(cx, "backspace");
    assert_eq!(last(), "food rent");
    press(cx, "ctrl-a");
    cx.update(|_, cx| {
        cx.write_clipboard(
            ClipboardKind::Standard,
            ClipboardItem::new_string("fun, gifts\nz".into()),
        )
    });
    press(cx, "ctrl-v");
    assert_eq!(last(), "food rent fun gifts");
    type_in(cx, "oo");
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked_with_frame();
    assert_eq!(last(), "food rent fun gifts zoo");
    // The first ×.
    click(cx, 55.0, 18.0);
    assert_eq!(last(), "rent fun gifts zoo");
}

#[gpui::test]
fn time_fields_fill_a_part_at_a_time(cx: &mut TestAppContext) {
    let times = log();
    let heard = times.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        TimeField::new("t")
            .locale("en-US")
            .on_change(move |t, _, _| heard.borrow_mut().push(t.map(|t| t.to_string())))
    });
    click(cx, 3.0, 20.0);
    press(cx, "9 3 0");
    assert!(times.borrow().is_empty());
    press(cx, "p");
    assert_eq!(times.borrow_mut().split_off(0), [Some("21:30".into())]);
    press(cx, "left up");
    assert_eq!(times.borrow_mut().split_off(0), [Some("21:31".into())]);
    press(cx, "ctrl-up backspace");
    assert_eq!(times.borrow_mut().split_off(0), [None]);
    press(cx, "4 5");
    assert_eq!(times.borrow_mut().split_off(0)[0], Some("21:04".into()));
}

#[gpui::test]
fn keypads_type_amounts(cx: &mut TestAppContext) {
    let amounts = log();
    let heard = amounts.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        Keypad::new("k")
            .w(px(316.0))
            .on_change(move |t, _, _| heard.borrow_mut().push(t.to_string()))
    });
    click(cx, 50.0, 220.0);
    click(cx, 150.0, 90.0);
    click(cx, 260.0, 220.0);
    assert_eq!(*amounts.borrow(), ["0.", "0.5", "0."]);
}

/// A field's box by itself, around a text box its owner edits: a field's height, its children
/// inside.
#[gpui::test]
fn a_field_frame_is_a_fields_box_around_its_children(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        gpui::InteractiveElement::debug_selector(
            div().child(
                FieldFrame::new("f")
                    .element(|el| gpui::InteractiveElement::debug_selector(el, || "box".into()))
                    .size(FieldSize::Sm)
                    .focused(true)
                    .w(px(200.0))
                    .child(gpui::InteractiveElement::debug_selector(
                        div().w(px(40.0)).h(px(16.0)),
                        || "inside".into(),
                    )),
            ),
            || "frame".into(),
        )
    });
    let frame = cx.debug_bounds("frame").expect("drawn");
    let inside = cx.debug_bounds("inside").expect("drawn");
    assert_eq!(frame.size.height, px(32.0));
    assert_eq!(frame.size.width, px(200.0));
    assert!(frame.contains(&inside.center()));
    assert_eq!(
        cx.debug_bounds("box"),
        Some(frame),
        "its element is the box"
    );
}

/// A field's box taken as a div, for an owner that builds on it in place: the same box, with what
/// the owner adds after.
#[gpui::test]
fn a_field_frame_taken_as_a_div_is_the_same_box(cx: &mut TestAppContext) {
    use gpui::{App, IntoElement, RenderOnce, Window};
    #[derive(IntoElement)]
    struct Built;
    impl RenderOnce for Built {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            gpui::InteractiveElement::debug_selector(
                FieldFrame::new("f")
                    .size(FieldSize::Sm)
                    .w(px(200.0))
                    .into_div(cx),
                || "box".into(),
            )
            .child(gpui::InteractiveElement::debug_selector(
                div().w(px(40.0)).h(px(16.0)),
                || "inside".into(),
            ))
        }
    }
    let cx = &mut stage(cx, || Built);
    let frame = cx.debug_bounds("box").expect("drawn");
    let inside = cx.debug_bounds("inside").expect("drawn");
    assert_eq!(frame.size.height, px(32.0));
    assert_eq!(frame.size.width, px(200.0));
    assert!(frame.contains(&inside.center()));
}
