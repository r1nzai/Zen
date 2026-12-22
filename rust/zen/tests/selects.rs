//! Select, Combobox and Collapse used as a person does.

mod common;

use common::*;
use gpui::{ParentElement, Styled, TestAppContext, VisualTestContext, div, px};
use zen::*;

fn select_stage(cx: &mut TestAppContext, chosen: &Log<String>) -> VisualTestContext {
    let chosen = chosen.clone();
    stage(cx, move || {
        let chosen = chosen.clone();
        div().w(px(200.0)).child(
            Select::new("s")
                .on_change(move |v, _, _| chosen.borrow_mut().push(v.to_string()))
                .group(
                    "Home",
                    [
                        SelectItem::new("rent", "Rent"),
                        SelectItem::new("power", "Power").disabled(true),
                        SelectItem::new("food", "Food"),
                    ],
                )
                .separator()
                .item(SelectItem::new("fun", "Fun")),
        )
    })
}

#[gpui::test]
fn selects_go_by_the_keyboard(cx: &mut TestAppContext) {
    let chosen = log();
    let cx = &mut select_stage(cx, &chosen);
    let said = || chosen.borrow_mut().split_off(0);
    // Opens at the first; past the disabled one.
    press(cx, "tab enter down enter");
    assert_eq!(said(), ["food"]);
    // Opens at the chosen one; wraps.
    press(cx, "down down down space");
    assert_eq!(said(), ["rent"]);
    press(cx, "end enter home enter");
    assert_eq!(said(), ["fun", "rent"]);
    // Escape leaves it as it was; Alt+Up and Tab choose.
    press(cx, "down down escape");
    assert!(said().is_empty());
    press(cx, "down down alt-up");
    assert_eq!(said(), ["food"]);
    press(cx, "down down tab");
    assert_eq!(said(), ["fun"]);
}

#[gpui::test]
fn typing_jumps_in_a_select(cx: &mut TestAppContext) {
    let chosen = log();
    let cx = &mut select_stage(cx, &chosen);
    // Closed, it opens at the match; again moves on.
    press(cx, "tab f enter");
    assert_eq!(*chosen.borrow(), ["food"]);
    press(cx, "down f enter");
    assert_eq!(*chosen.borrow(), ["food", "fun"]);
}

#[gpui::test]
fn selects_go_by_the_pointer(cx: &mut TestAppContext) {
    let chosen = log();
    let cx = &mut select_stage(cx, &chosen);
    // From 44: 4 of padding, 28 of label, then rows of 36.
    click(cx, 100.0, 20.0);
    click(cx, 100.0, 130.0);
    assert!(chosen.borrow().is_empty());
    click(cx, 100.0, 166.0);
    assert_eq!(*chosen.borrow(), ["food"]);
    click(cx, 100.0, 94.0);
    assert_eq!(chosen.borrow().len(), 1);
    // The focus stayed on the field.
    click(cx, 100.0, 20.0);
    click(cx, 100.0, 60.0);
    press(cx, "home enter");
    assert_eq!(chosen.borrow().last().unwrap(), "rent");
}

const TAGS: [&str; 5] = ["Food", "Rent", "Café", "Gifts", "Fun"];

#[gpui::test]
fn comboboxes_search_and_choose(cx: &mut TestAppContext) {
    let (chosen, queries) = (log(), log());
    let (c, q) = (chosen.clone(), queries.clone());
    let cx = &mut stage(cx, move || {
        let (c, q) = (c.clone(), q.clone());
        Combobox::new("c", TAGS.map(ComboboxItem::from))
            .on_change(move |v, _, _| c.borrow_mut().push(v.to_string()))
            .on_query_change(move |v, _, _| q.borrow_mut().push(v.to_string()))
    });
    press(cx, "tab down");
    type_in(cx, "cafe");
    press(cx, "down enter");
    assert_eq!(*chosen.borrow(), ["Café"]);
    assert_eq!(
        queries.borrow_mut().split_off(0),
        ["c", "ca", "caf", "cafe", ""]
    );
    // The focus is back on the field; the list starts afresh, and wraps.
    press(cx, "enter up enter");
    assert_eq!(chosen.borrow().last().unwrap(), "Fun");
    // The pointer: rows of 35 from 45 + 40 + 4.
    click(cx, 100.0, 20.0);
    click(cx, 100.0, 89.0 + 35.0 * 1.5);
    assert_eq!(chosen.borrow().last().unwrap(), "Rent");
    press(cx, "enter escape");
    click(cx, 100.0, 141.0);
    assert_eq!(chosen.borrow().len(), 3);
}

#[gpui::test]
fn long_lists_scroll_to_where_the_keys_go(cx: &mut TestAppContext) {
    let chosen = log();
    let c = chosen.clone();
    let items: std::rc::Rc<[_]> = (0..3000)
        .map(|i| ComboboxItem::new(i.to_string(), format!("Item {i}")))
        .collect();
    let cx = &mut stage(cx, move || {
        let c = c.clone();
        Combobox::new("c", items.clone())
            .on_change(move |v, _, _| c.borrow_mut().push(v.to_string()))
    });
    press(cx, "tab enter up");
    // The last row ends 4 above the list's foot.
    click(cx, 100.0, 45.0 + 40.0 + 288.0 - 10.0);
    assert_eq!(*chosen.borrow(), ["2999"]);
    press(cx, "enter up up up up up up up up up");
    // Nine up: the row it's on is the first in view, whole.
    click(cx, 100.0, 45.0 + 40.0 + 10.0);
    assert_eq!(*chosen.borrow(), ["2999", "2991"]);
}

#[gpui::test]
fn several_can_be_chosen_removed_and_created(cx: &mut TestAppContext) {
    let (values, created) = (log(), log());
    let (v, n) = (values.clone(), created.clone());
    let cx = &mut stage(cx, move || {
        let (v, n) = (v.clone(), n.clone());
        Combobox::new("c", TAGS.map(ComboboxItem::from))
            .multiple()
            .w(px(300.0))
            .on_values_change(move |keys, _, _| v.borrow_mut().push(keys.join(",")))
            .on_create(move |text, _, _| n.borrow_mut().push(text.to_string()))
    });
    let said = || values.borrow_mut().split_off(0);
    press(cx, "tab enter down enter down enter enter down enter");
    assert_eq!(said(), ["Food", "Food,Rent", "Food", "Food,Café"]);
    type_in(cx, "Pets");
    press(cx, "enter");
    assert_eq!(*created.borrow(), ["Pets"]);
    // The first chip's ×, by the keyboard: the list stays shut, and the focus goes to the field.
    press(cx, "escape tab enter");
    assert_eq!(said(), ["Café"]);
    press(cx, "enter down enter escape");
    assert_eq!(said(), ["Café,Food"]);
}

#[gpui::test]
fn chips_that_do_not_fit_go_behind_a_button(cx: &mut TestAppContext) {
    let values = log();
    let v = values.clone();
    let cx = &mut stage(cx, move || {
        let v = v.clone();
        Combobox::new("c", TAGS.map(ComboboxItem::from))
            .multiple()
            .w(px(160.0))
            .default_values(TAGS)
            .on_values_change(move |keys, _, _| v.borrow_mut().push(keys.len()))
    });
    // The first chip's ×, the "+4", then the first × in its popover.
    press(cx, "tab tab tab enter tab enter");
    assert_eq!(*values.borrow(), [4]);
}
