//! Popups opened, used and closed as a person does.

mod common;

use std::{rc::Rc, time::Duration};

use common::*;
use gpui::{
    ParentElement, Styled, TestAppContext, TestBackgroundExecutorExt as _, VisualTestContext, div,
    px,
};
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
    type_in(cx, "x");
    !typed.borrow().is_empty()
}

#[gpui::test]
fn popovers_open_and_close(cx: &mut TestAppContext) {
    let (opened, typed) = (log(), log());
    let (o, t) = (opened.clone(), typed.clone());
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
        cx.run_until_parked_with_frame();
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

fn entries(menu: Menu, chosen: &Log<String>) -> Menu {
    let say = |what: &'static str| {
        let chosen = chosen.clone();
        move |_: &mut gpui::Window, _: &mut gpui::App| chosen.borrow_mut().push(what.into())
    };
    let (ticked, sorted) = (chosen.clone(), chosen.clone());
    menu.item(MenuItem::new("Edit").on_select(say("edit")))
        .item(MenuItem::new("Gone").disabled(true).on_select(say("gone")))
        .item(
            MenuSub::new("Export")
                .item(MenuItem::new("CSV").on_select(say("csv")))
                .item(MenuItem::new("PDF").on_select(say("pdf"))),
        )
        .separator()
        .item(
            MenuCheckboxItem::new("Notes")
                .on_change(move |on, _, _| ticked.borrow_mut().push(format!("notes {on}"))),
        )
        .item(
            MenuRadioGroup::new()
                .item("date", "Newest")
                .item("size", "Largest")
                .on_change(move |v, _, _| sorted.borrow_mut().push(v.to_string())),
        )
}

fn menu_stage(
    cx: &mut TestAppContext,
    chosen: &Log<String>,
    opened: &Log<bool>,
) -> VisualTestContext {
    let (chosen, opened) = (chosen.clone(), opened.clone());
    stage(cx, move || {
        let opened = opened.clone();
        entries(
            Menu::new("m")
                .align(Align::Start)
                .trigger(Button::new("b").w(px(100.0)).child("View"))
                .on_open_change(move |open, _, _| opened.borrow_mut().push(open)),
            &chosen,
        )
    })
}

#[gpui::test]
fn menus_go_by_the_keyboard(cx: &mut TestAppContext) {
    let (chosen, opened) = (log(), log());
    let cx = &mut menu_stage(cx, &chosen, &opened);
    let said = || chosen.borrow_mut().split_off(0);
    // ↓ on the trigger opens it at its first item; the disabled one is passed over.
    press(cx, "tab down enter");
    assert_eq!(said(), ["edit"]);
    assert_eq!(opened.borrow_mut().split_off(0), [true, false]);
    // The focus came back to the trigger.
    press(cx, "up enter");
    assert_eq!(said(), ["size"]);
    assert_eq!(*opened.borrow(), [true]);
    // Typing jumps; ticking leaves it open; what's ticked stays so when it's opened again.
    press(cx, "n enter");
    assert_eq!(said(), ["notes true"]);
    press(cx, "escape down n enter");
    assert_eq!(said(), ["notes false"]);
    // Into the submenu and back, and a choice there closes both.
    press(cx, "up right down left right enter");
    assert_eq!(said(), ["csv"]);
    assert_eq!(*opened.borrow(), [true, false, true, false]);
}

#[gpui::test]
fn menus_go_by_the_pointer(cx: &mut TestAppContext) {
    let (chosen, opened) = (log(), log());
    let cx = &mut menu_stage(cx, &chosen, &opened);
    let to = |cx: &mut VisualTestContext, x: f32, y: f32| {
        cx.simulate_mouse_move(at(x, y), None, Default::default())
    };
    click(cx, 50.0, 20.0);
    // Its items are 36px tall from 53. Pointing at Export opens it beside.
    to(cx, 50.0, 143.0);
    to(cx, 200.0, 143.0);
    click(cx, 250.0, 179.0);
    assert_eq!(*chosen.borrow(), ["pdf"]);
    assert_eq!(*opened.borrow(), [true, false]);
    // Passing over another item closes the submenu, after a moment.
    click(cx, 50.0, 20.0);
    to(cx, 50.0, 143.0);
    to(cx, 50.0, 70.0);
    cx.executor().advance_clock(Duration::from_millis(300));
    cx.run_until_parked_with_frame();
    click(cx, 250.0, 143.0);
    assert_eq!(chosen.borrow().len(), 1);
    assert_eq!(*opened.borrow(), [true, false, true, false]);
}

#[gpui::test]
fn a_long_unsteady_press_keeps_the_submenu(cx: &mut TestAppContext) {
    let (chosen, opened) = (log(), log());
    let cx = &mut menu_stage(cx, &chosen, &opened);
    let none = gpui::Modifiers::default();
    let left = gpui::MouseButton::Left;
    click(cx, 50.0, 20.0);
    cx.simulate_mouse_move(at(50.0, 143.0), None, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_down(at(50.0, 143.0), left, none);
    cx.simulate_mouse_move(at(51.0, 143.0), Some(left), none);
    cx.run_until_parked_with_frame();
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_up(at(250.0, 179.0), left, none);
    click(cx, 250.0, 179.0);
    assert_eq!(*chosen.borrow(), ["pdf"]);
}

#[gpui::test]
fn context_menus_open_at_the_pointer(cx: &mut TestAppContext) {
    let chosen = log();
    let heard = chosen.clone();
    let cx = &mut stage(cx, move || {
        let heard = heard.clone();
        ContextMenu::new("c", |_| div().size(px(300.0)))
            .item(MenuItem::new("Copy").on_select(move |_, _| heard.borrow_mut().push("copy")))
    });
    let none = gpui::Modifiers::default();
    cx.simulate_mouse_move(at(100.0, 100.0), None, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_down(at(100.0, 100.0), gpui::MouseButton::Right, none);
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_up(at(100.0, 100.0), gpui::MouseButton::Right, none);
    cx.run_until_parked_with_frame();
    click(cx, 130.0, 125.0);
    assert_eq!(*chosen.borrow(), ["copy"]);
    click(cx, 130.0, 125.0);
    assert_eq!(chosen.borrow().len(), 1);
}

#[gpui::test]
fn a_menubar_is_one_stop_and_switches_menus(cx: &mut TestAppContext) {
    let chosen = log();
    let heard = chosen.clone();
    let cx = &mut stage(cx, move || {
        let say = |what: &'static str| {
            let heard = heard.clone();
            move |_: &mut gpui::Window, _: &mut gpui::App| heard.borrow_mut().push(what)
        };
        let (new, undo, week) = (say("new"), say("undo"), say("week"));
        Menubar::new("bar")
            .menu("File", |m| m.item(MenuItem::new("New").on_select(new)))
            .menu("Edit", |m| m.item(MenuItem::new("Undo").on_select(undo)))
            .menu("View", |m| m.item(MenuItem::new("Week").on_select(week)))
    });
    press(cx, "tab right down enter");
    assert_eq!(*chosen.borrow(), ["undo"]);
    // Across, from one open menu to the next.
    press(cx, "down right enter");
    assert_eq!(*chosen.borrow(), ["undo", "week"]);
    press(cx, "right down enter");
    assert_eq!(*chosen.borrow(), ["undo", "week", "new"]);
    // Pointing at another with one open.
    click(cx, 30.0, 20.0);
    cx.simulate_mouse_move(at(80.0, 20.0), None, Default::default());
    cx.run_until_parked_with_frame();
    cx.simulate_mouse_move(at(82.0, 20.0), None, Default::default());
    cx.run_until_parked_with_frame();
    press(cx, "down enter");
    assert_eq!(chosen.borrow().last(), Some(&"undo"));
}

#[gpui::test]
fn a_menus_items_can_wait_until_it_opens(cx: &mut TestAppContext) {
    let (chosen, made) = (log(), log());
    let (heard, making) = (chosen.clone(), made.clone());
    let cx = &mut stage(cx, move || {
        let (heard, making) = (heard.clone(), making.clone());
        Menu::new("m")
            .trigger(Button::new("b").child("More"))
            .items_with(move |_, _| {
                making.borrow_mut().push(());
                ["Edit", "Delete"].map(|what| {
                    let heard = heard.clone();
                    MenuItem::new(what)
                        .on_select(move |_, _| heard.borrow_mut().push(what))
                        .into()
                })
            })
    });
    press(cx, "tab");
    assert!(made.borrow().is_empty());
    press(cx, "down enter");
    assert_eq!(*chosen.borrow(), ["Edit"]);
    press(cx, "up enter");
    assert_eq!(*chosen.borrow(), ["Edit", "Delete"]);
}

#[gpui::test]
fn a_menu_panel_works_as_a_menu_and_closes_when_done(cx: &mut TestAppContext) {
    let (chosen, closed) = (log(), log());
    let (c, d) = (chosen.clone(), closed.clone());
    let cx = &mut stage(cx, move || {
        let d = d.clone();
        let (edit, notes) = (c.clone(), c.clone());
        MenuPanel::new("m")
            .item(
                MenuItem::new("Edit").on_select(move |_, _| edit.borrow_mut().push("edit".into())),
            )
            .item(
                MenuCheckboxItem::new("Notes")
                    .on_change(move |on, _, _| notes.borrow_mut().push(format!("notes {on}"))),
            )
            .on_close(move |_, _| d.borrow_mut().push(()))
    });
    let said = || chosen.borrow_mut().split_off(0);
    // It has the focus as it shows: ↓ is its first item, and choosing one is done with it.
    press(cx, "down enter");
    assert_eq!(said(), ["edit"]);
    assert_eq!(closed.borrow_mut().split_off(0).len(), 1);
    // Ticking is not done with it; Escape is.
    press(cx, "n enter");
    assert_eq!(said(), ["notes true"]);
    assert!(closed.borrow().is_empty());
    press(cx, "escape");
    assert_eq!(closed.borrow().len(), 1);
}

/// A menu panel in a window that doesn't take the keyboard: its owner moves the highlight, and
/// its items take what's the app's own.
#[gpui::test]
fn a_menu_panel_can_take_its_highlight_from_its_owner(cx: &mut TestAppContext) {
    let chosen = log();
    let c = chosen.clone();
    let cx =
        &mut stage(cx, move || {
            let c = c.clone();
            MenuPanel::new("m")
                .highlighted(Some(1))
                .item(MenuItem::new("Restore").element(|row| {
                    gpui::InteractiveElement::debug_selector(row, || "restore".into())
                }))
                .separator()
                .item(
                    MenuItem::new("Delete")
                        .element(|row| {
                            gpui::InteractiveElement::debug_selector(row, || "delete".into())
                        })
                        .on_select(move |_, _| c.borrow_mut().push("delete")),
                )
        });
    assert!(
        cx.debug_bounds("restore").is_some(),
        "found by what the app gave it"
    );
    let delete = cx.debug_bounds("delete").expect("drawn").center();
    click(cx, f32::from(delete.x), f32::from(delete.y));
    assert_eq!(*chosen.borrow(), ["delete"]);
}

/// A menu panel its owner sizes keeps that size, the item its owner lights is scrolled into view,
/// as a focused one is, and its owner can see where it's scrolled.
#[gpui::test]
fn a_menu_panel_keeps_its_owners_size_and_scroll_and_shows_the_lit_item(cx: &mut TestAppContext) {
    let lit = Rc::new(std::cell::Cell::new(None));
    let scroll = gpui::ScrollHandle::new();
    let (l, s) = (lit.clone(), scroll.clone());
    let cx = &mut stage(cx, move || {
        let items = (0..30).map(|n| {
            MenuItem::new(format!("Item {n}")).element(move |row| {
                gpui::InteractiveElement::debug_selector(row, move || format!("row-{n}"))
            })
        });
        let panel = MenuPanel::new("m")
            .highlighted(l.get())
            .track_scroll(&s)
            .items(items)
            .w(px(300.0))
            .max_h(px(200.0));
        gpui::InteractiveElement::debug_selector(div().child(panel), || "panel".into())
    });
    let panel = cx.debug_bounds("panel").expect("drawn");
    assert_eq!(panel.size.width, px(300.0), "as wide as it's made");
    // Its border is on the outside of the list that scrolls.
    assert!(panel.size.height <= px(202.0), "no taller than it's let be");
    lit.set(Some(25));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked_with_frame();
    cx.run_until_parked_with_frame();
    let row = cx.debug_bounds("row-25").expect("drawn");
    assert!(
        row.bottom() <= panel.bottom() && row.top() >= panel.top(),
        "{row:?} in {panel:?}"
    );
    assert!(scroll.offset().y < px(0.0), "its owner sees it scrolled");
}

/// An owner that stops lighting its items leaves none lit: lit again, the item is shown again.
#[gpui::test]
fn a_menu_panel_its_owner_stops_lighting_forgets_the_item(cx: &mut TestAppContext) {
    let lit = Rc::new(std::cell::Cell::new(Some(Some(25))));
    let scroll = gpui::ScrollHandle::new();
    let (l, s) = (lit.clone(), scroll.clone());
    let cx = &mut stage(cx, move || {
        let panel = MenuPanel::new("m")
            .track_scroll(&s)
            .items((0..30).map(|n| MenuItem::new(format!("Item {n}"))))
            .max_h(px(200.0));
        div().child(match l.get() {
            Some(lit) => panel.highlighted(lit),
            None => panel,
        })
    });
    let draw = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked_with_frame();
        cx.run_until_parked_with_frame();
    };
    draw(cx);
    assert!(scroll.offset().y < px(0.0), "shown");
    lit.set(None);
    draw(cx);
    scroll.set_offset(gpui::point(px(0.0), px(0.0)));
    draw(cx);
    assert_eq!(scroll.offset().y, px(0.0), "nothing lit to show");
    lit.set(Some(Some(25)));
    draw(cx);
    assert!(scroll.offset().y < px(0.0), "shown again");
}

/// A menu panel its owner lights, as under a text box, leaves the keyboard where it is as it
/// opens and when its items are pressed.
#[gpui::test]
fn a_menu_panel_its_owner_lights_leaves_the_focus_where_it_is(cx: &mut TestAppContext) {
    let typing = cx.update(|cx| cx.focus_handle());
    let open = Rc::new(std::cell::Cell::new(false));
    let (t, o) = (typing.clone(), open.clone());
    let cx = &mut stage(cx, move || {
        let panel = o.get().then(|| {
            MenuPanel::new("m")
                .highlighted(Some(0))
                .item(MenuItem::new("Documents").element(|row| {
                    gpui::InteractiveElement::debug_selector(row, || "documents".into())
                }))
                .w(px(200.0))
        });
        gpui::InteractiveElement::track_focus(div(), &t)
            .size(px(100.0))
            .children(panel)
    });
    cx.update(|window, cx| typing.focus(window, cx));
    open.set(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked_with_frame();
    cx.run_until_parked_with_frame();
    assert!(
        cx.update(|window, _| typing.is_focused(window)),
        "the text box keeps the keys"
    );
    // A press on an item doesn't take them either.
    let at = cx.debug_bounds("documents").expect("drawn").center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.run_until_parked_with_frame();
    assert!(
        cx.update(|window, _| typing.is_focused(window)),
        "still the text box's"
    );
}

/// A menu panel's header and footer stay in view while its items scroll, and all of it is no
/// taller than it's let be.
#[gpui::test]
fn a_menu_panels_header_and_footer_stay_while_its_items_scroll(cx: &mut TestAppContext) {
    let scroll = gpui::ScrollHandle::new();
    let s = scroll.clone();
    let cx = &mut stage(cx, move || {
        let named = |name: &'static str| {
            gpui::InteractiveElement::debug_selector(div().h(px(30.0)).w(px(100.0)), move || {
                name.into()
            })
        };
        let panel = MenuPanel::new("m")
            .highlighted(None)
            .track_scroll(&s)
            .header(named("header"))
            .footer(named("footer"))
            .items((0..30).map(|n| MenuItem::new(format!("Item {n}"))))
            .w(px(240.0))
            .max_h(px(300.0));
        gpui::InteractiveElement::debug_selector(div().child(panel), || "panel".into())
    });
    let panel = cx.debug_bounds("panel").expect("drawn");
    let (header, footer) = (
        cx.debug_bounds("header").expect("drawn"),
        cx.debug_bounds("footer").expect("drawn"),
    );
    assert!(panel.size.height <= px(302.0), "{panel:?}");
    assert!(
        header.top() >= panel.top() && footer.bottom() <= panel.bottom(),
        "{footer:?}"
    );
    let list = scroll.bounds();
    assert!(
        list.top() >= header.bottom() && list.bottom() <= footer.top(),
        "the items scroll between them: {list:?}"
    );
}

/// A popup's panel by itself, for an app that opens its own: the owner's size and children.
#[gpui::test]
fn a_popup_panel_holds_what_its_owner_puts_in_it(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, div, px};
    let cx = &mut stage(cx, || {
        with(|_, cx| {
            PopupPanel::into_div("flyout", cx)
                .debug_selector(|| "flyout".into())
                .w(px(240.0))
                .p(px(8.0))
                .child(div().h(px(40.0)))
        })
    });
    let panel = cx.debug_bounds("flyout").expect("drawn");
    assert_eq!(panel.size.width, px(240.0));
    assert!(panel.size.height >= px(56.0));
}

/// The panel's look on an element its owner already has, as a dragged chip.
#[gpui::test]
fn a_popup_panel_can_dress_an_element_its_owner_has(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, div, px};
    let cx = &mut stage(cx, || {
        with(|_, cx| {
            PopupPanel::on(div().debug_selector(|| "chip".into()).w(px(120.0)), cx)
                .child(div().h(px(20.0)))
        })
    });
    let chip = cx.debug_bounds("chip").expect("drawn");
    assert_eq!(chip.size.width, px(120.0));
}
