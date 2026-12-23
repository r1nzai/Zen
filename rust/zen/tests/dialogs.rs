//! Dialogs opened, used and closed as a person does.

mod common;

use std::{cell::Cell, rc::Rc, time::Duration};

use common::*;
use gpui::{
    AnyView, Context, IntoElement, ParentElement, Render, StyleRefinement, Styled, TestAppContext,
    TestBackgroundExecutorExt as _, VisualTestContext, Window, div, px,
};
use zen::*;

type Flag = Rc<Cell<bool>>;

fn set(flag: &Flag) -> impl Fn(bool, &mut Window, &mut gpui::App) + 'static {
    let flag = flag.clone();
    move |open, window, _| {
        flag.set(open);
        window.refresh();
    }
}

fn typed(cx: &mut VisualTestContext, log: &Log<String>) -> bool {
    log.borrow_mut().clear();
    type_in(cx, "x");
    !log.borrow().is_empty()
}

fn field(id: &'static str, log: &Log<String>) -> Input {
    let log = log.clone();
    Input::new(id)
        .w(px(200.0))
        .on_change(move |t, _, _| log.borrow_mut().push(t.to_string()))
}

/// A button at the top left opening a dialog with a field and a button in it.
fn page(
    cx: &mut TestAppContext,
    dismissible: bool,
) -> (VisualTestContext, Flag, Log<String>, Log<String>) {
    let (open, inside, outside) = (Flag::default(), log(), log());
    let (o, i, p) = (open.clone(), inside.clone(), outside.clone());
    let cx = stage(cx, move || {
        let opens = set(&o);
        div()
            .child(
                Button::new("open")
                    .on_click(move |_, window, cx| opens(true, window, cx))
                    .child("Open"),
            )
            .child(field("page", &p))
            .child(
                Dialog::new("d", o.get(), "Edit")
                    .dismissible(dismissible)
                    .on_open_change(set(&o))
                    .child(field("name", &i))
                    .child(
                        DialogFooter::new()
                            .child(DialogClose::new(Button::new("done").child("Done"))),
                    ),
            )
    });
    (cx, open, inside, outside)
}

#[gpui::test]
fn a_dialog_takes_the_focus_and_keeps_it(cx: &mut TestAppContext) {
    let (mut cx, open, inside, outside) = page(cx, true);
    let cx = &mut cx;
    press(cx, "tab enter");
    assert!(open.get());
    assert!(typed(cx, &inside));
    // Past Done and the close button, back to the field; and the other way round.
    press(cx, "tab tab tab");
    assert!(typed(cx, &inside));
    press(cx, "shift-tab shift-tab shift-tab");
    assert!(typed(cx, &inside));
    // The page is out of reach, and a click on it closes the dialog.
    click(cx, 100.0, 60.0);
    assert!(!open.get());
    assert!(!typed(cx, &outside));
    // The focus is back on what opened it.
    press(cx, "enter");
    assert!(open.get());
    press(cx, "escape");
    assert!(!open.get());
    press(cx, "tab");
    assert!(typed(cx, &outside));
}

#[gpui::test]
fn a_dialog_closes_from_its_buttons(cx: &mut TestAppContext) {
    let (mut cx, open, ..) = page(cx, true);
    let cx = &mut cx;
    press(cx, "tab enter tab enter");
    assert!(!open.get());
    press(cx, "enter shift-tab enter");
    assert!(!open.get());
}

#[gpui::test]
fn a_dialog_to_finish_closes_only_from_what_is_in_it(cx: &mut TestAppContext) {
    let (mut cx, open, inside, _) = page(cx, false);
    let cx = &mut cx;
    press(cx, "tab enter escape");
    assert!(open.get());
    click(cx, 5.0, 300.0);
    assert!(open.get());
    assert!(typed(cx, &inside));
    press(cx, "tab enter");
    assert!(!open.get());
}

#[gpui::test]
fn popups_in_a_dialog_close_before_it(cx: &mut TestAppContext) {
    let open = Flag::default();
    open.set(true);
    let opened = log();
    let (o, l) = (open.clone(), opened.clone());
    let cx = &mut stage(cx, move || {
        let l = l.clone();
        Dialog::new("d", o.get(), "Edit")
            .on_open_change(set(&o))
            .child(
                Popover::new("p")
                    .trigger(Button::new("b").child("More"))
                    .on_open_change(move |open, _, _| l.borrow_mut().push(open))
                    .child(PopoverClose::new(Button::new("in").child("In it"))),
            )
    });
    press(cx, "enter");
    assert_eq!(*opened.borrow(), [true]);
    press(cx, "escape");
    assert_eq!(*opened.borrow(), [true, false]);
    assert!(open.get());
    press(cx, "enter tab enter");
    assert_eq!(*opened.borrow(), [true, false, true, false]);
    assert!(open.get());
    press(cx, "escape");
    assert!(!open.get());
}

#[gpui::test]
fn confirming_waits_for_what_it_does(cx: &mut TestAppContext) {
    let (open, goes_well, ran) = (Flag::default(), Flag::default(), log());
    open.set(true);
    let (o, g, r) = (open.clone(), goes_well.clone(), ran.clone());
    let cx = &mut stage(cx, move || {
        let (g, r) = (g.clone(), r.clone());
        ConfirmDialog::new("c", o.get(), "Delete it?", "Delete")
            .tone(ButtonTone::Negative)
            .on_open_change(set(&o))
            .on_confirm_task(move |_, cx| {
                r.borrow_mut().push(());
                let (well, timer) = (
                    g.get(),
                    cx.background_executor().timer(Duration::from_secs(1)),
                );
                cx.spawn(async move |_| {
                    timer.await;
                    well
                })
            })
    });
    let wait = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked_with_frame();
    };
    // Cancel has the focus.
    press(cx, "tab enter");
    assert_eq!(ran.borrow().len(), 1);
    // Busy: nothing closes it.
    press(cx, "escape");
    assert!(open.get());
    wait(cx);
    // It failed: open, with the focus on the button for another try.
    assert!(open.get());
    goes_well.set(true);
    press(cx, "enter");
    assert_eq!(ran.borrow().len(), 2);
    wait(cx);
    assert!(!open.get());
}

#[gpui::test]
fn the_command_palette_finds_and_runs(cx: &mut TestAppContext) {
    let (open, ran) = (Flag::default(), log::<&'static str>());
    let (o, r) = (open.clone(), ran.clone());
    let cx = &mut stage(cx, move || {
        let item = |label: &'static str| {
            let r = r.clone();
            CommandItem::new(label, move |_, _| r.borrow_mut().push(label))
        };
        let items = [
            item("New entry"),
            item("Open goals").keywords(["savings"]),
            item("Goals"),
        ];
        div().child(Button::new("b").child("Page")).child(
            CommandPalette::new("c", o.get(), items)
                .shortcut("k")
                .on_open_change(set(&o)),
        )
    });
    press(cx, "ctrl-k");
    assert!(open.get());
    press(cx, "down enter");
    assert!(!open.get());
    // It starts afresh, and narrows; those starting with what's typed are first.
    press(cx, "ctrl-k");
    type_in(cx, "goals");
    press(cx, "enter ctrl-k");
    type_in(cx, "savings");
    press(cx, "enter ctrl-k up enter ctrl-k");
    assert_eq!(
        *ran.borrow(),
        ["Open goals", "Goals", "Open goals", "Goals"]
    );
    // Nothing found: Enter leaves it open.
    type_in(cx, "zzz");
    press(cx, "enter");
    assert!(open.get());
    press(cx, "escape");
    assert!(!open.get());
}

#[gpui::test]
fn a_picture_closes_from_anywhere(cx: &mut TestAppContext) {
    let (open, asked) = (Flag::default(), log());
    let (o, a) = (open.clone(), asked.clone());
    let cx = &mut stage(cx, move || {
        let (opens, closes, a) = (set(&o), set(&o), a.clone());
        div()
            .child(
                Button::new("b")
                    .on_click(move |_, window, cx| opens(true, window, cx))
                    .child("Cover"),
            )
            .child(
                ImageViewer::new("v", o.get(), "nowhere.png", "Cover").on_open_change(
                    move |open, window, cx| {
                        a.borrow_mut().push(open);
                        closes(open, window, cx)
                    },
                ),
            )
    });
    let size = cx.update(|window, _| window.viewport_size());
    let (x, y) = (f32::from(size.width) / 2.0, f32::from(size.height) / 2.0);
    // Close has the focus.
    press(cx, "tab enter enter");
    assert!(!open.get());
    for (x, y) in [(x, y - 20.0), (x, y + 166.0), (10.0, y)] {
        press(cx, "enter");
        assert!(open.get());
        asked.borrow_mut().clear();
        click(cx, x, y);
        assert_eq!(*asked.borrow(), [false]);
    }
    press(cx, "enter escape");
    assert!(!open.get());
}

#[gpui::test]
fn a_sheet_is_swiped_away_or_springs_back(cx: &mut TestAppContext) {
    let open = Flag::default();
    open.set(true);
    let o = open.clone();
    let cx = &mut stage(cx, move || {
        Dialog::new("d", o.get(), "Sheet")
            .side(SheetSide::Right)
            .on_open_change(set(&o))
    });
    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    let from = width - 200.0;
    let path = |to: f32| {
        [
            (from, 300.0),
            (from + 15.0, 300.0),
            (from + 15.0 + to, 300.0),
        ]
    };
    swipe(cx, &path(60.0), 200);
    assert!(open.get());
    swipe(cx, &path(-60.0), 200);
    assert!(open.get());
    swipe(cx, &path(100.0), 200);
    assert!(!open.get());
}

/// A dialog in a view of its own, drawn after the page is.
struct Later(Flag);

impl Render for Later {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Dialog::new("d", self.0.get(), "Edit").on_open_change(set(&self.0))
    }
}

#[gpui::test]
fn a_dialog_drawn_after_its_button_takes_the_focus(cx: &mut TestAppContext) {
    let open = Flag::default();
    let o = open.clone();
    let cx = &mut stage(cx, move || {
        let (opens, o) = (set(&o), o.clone());
        div()
            .child(
                Button::new("open")
                    .on_click(move |_, window, cx| opens(true, window, cx))
                    .child("Open"),
            )
            .child(with(move |window, cx| {
                let later = window.use_keyed_state("later", cx, |_, _| Later(o));
                AnyView::from(later).cached(StyleRefinement::default().size(px(10.0)))
            }))
    });
    cx.simulate_accessibility_activation();
    run(cx, &[16]);
    // Two things focused in one frame panic.
    press(cx, "tab enter");
    run(cx, &[16, 16]);
    assert!(open.get());
    press(cx, "escape");
    run(cx, &[16, 16]);
    assert!(!open.get());
}

#[gpui::test]
fn a_dialog_panel_closes_from_its_button_and_escape(cx: &mut TestAppContext) {
    let (closed, inside) = (log(), log());
    let (d, i) = (closed.clone(), inside.clone());
    let cx = &mut stage(cx, move || {
        let d = d.clone();
        DialogPanel::new("d", "Edit")
            .on_close(move |_, _| d.borrow_mut().push(()))
            .child(field("name", &i))
    });
    // What's in it is in reach, as in a dialog.
    press(cx, "tab");
    assert!(typed(cx, &inside));
    press(cx, "escape");
    assert_eq!(closed.borrow_mut().split_off(0).len(), 1);
    // Its close button, at the top right.
    press(cx, "tab enter");
    assert_eq!(closed.borrow().len(), 1);
}
