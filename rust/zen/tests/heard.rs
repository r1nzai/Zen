//! What a screen reader is told of what's only drawn.

mod common;

use common::*;
use gpui::{ParentElement, TestAppContext, div};
use zen::*;

#[gpui::test]
fn what_is_drawn_is_said_too(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        div()
            .child(Spinner::new().label("Loading entries"))
            .child(Avatar::new("Ada").alt("Ada Lovelace"))
            .child(Avatar::new("Bo"))
            .child(Separator::new().id("between"))
            .child(Sparkline::new("trend", [3.0, 5.0, 9.0]))
            .child(
                Meter::new("food", 1200.0)
                    .max(1000.0)
                    .label("Food")
                    .value_text("1,200 of 1,000"),
            )
            .child(Breadcrumbs::new([
                Breadcrumb::new("home", "Home"),
                Breadcrumb::new("here", "Budgets").current(true),
            ]))
            .child(Chip::new("chip").pressed(true).child("Paid"))
            .child(Segmented::new("size", [SegmentedItem::new("s").child("S")]).label("Size"))
            .child(Segmented::new("days", [SegmentedItem::new("d").child("D")]).aria_label("Days"))
            .child(
                ToggleGroup::new("style", [ToggleGroupItem::new("b").child("B")])
                    .aria_label("Text style"),
            )
            .child(Stepper::new(
                "steps",
                1,
                ["Account", "Bank", "Done"].map(|step| Step::new().child(step)),
            ))
            .child(Input::new("email").aria_label("Email").invalid(true))
    });
    cx.simulate_accessibility_activation();
    run(cx, &[16, 16]);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree");
    for said in [
        "Loading entries",
        "Ada Lovelace",
        "From 3 to 9",
        "Food",
        "1,200 of 1,000",
        "Breadcrumb",
        "Budgets",
        "Size",
        "Days",
        "Text style",
        "not started",
    ] {
        assert!(tree.contains(said), "{said} isn't said:\n{tree}");
    }
}

#[gpui::test]
fn a_button_says_if_its_on(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        div()
            .child(Button::new("like").label("Like").pressed(true))
            .child(Button::new("save").label("Save"))
    });
    cx.simulate_accessibility_activation();
    run(cx, &[16, 16]);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree");
    assert_eq!(tree.matches("toggled").count(), 1, "{tree}");
}

/// A menu's separators are said, as lines between its groups.
#[gpui::test]
fn a_menus_lines_are_said(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || {
        MenuPanel::new("m")
            .item(MenuItem::new("Copy"))
            .separator()
            .item(MenuItem::new("Delete"))
    });
    cx.simulate_accessibility_activation();
    run(cx, &[16, 16]);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree");
    assert!(
        tree.contains("splitter") || tree.contains("Splitter"),
        "no line:\n{tree}"
    );
}

/// A tooltip's card by itself is told as a tooltip.
#[gpui::test]
fn a_tooltip_card_is_told_as_one(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || TooltipCard::new("tip").child("Refresh the folder"));
    cx.simulate_accessibility_activation();
    run(cx, &[16, 16]);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree");
    assert!(tree.to_lowercase().contains("tooltip"), "{tree}");
}
