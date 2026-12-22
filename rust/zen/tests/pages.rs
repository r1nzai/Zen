//! What a page is made of, used as a person does: toolbars, filters, contents, code, cells.

mod common;

use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

use common::*;
use gpui::{
    ExternalPaths, FileDropEvent, ParentElement, ScrollHandle, Styled, TestAppContext, div, px,
};
use zen::*;

#[gpui::test]
fn a_toolbar_is_one_tab_stop_moved_through_with_the_arrows(cx: &mut TestAppContext) {
    let pressed = log();
    let p = pressed.clone();
    let cx = stage(cx, move || {
        let button = |id: &'static str| {
            let p = p.clone();
            Button::new(id)
                .on_click(move |_, _, _| p.borrow_mut().push(id))
                .child(id)
        };
        let group = p.clone();
        div()
            .child(button("before"))
            .child(
                Toolbar::new("bar")
                    .child(button("a"))
                    .child(
                        ToggleGroup::new("g", ["x", "y"].map(|v| ToggleGroupItem::new(v).child(v)))
                            .on_change(move |v, _, _| {
                                group.borrow_mut().push(if v[0] == "y" {
                                    "toggled y"
                                } else {
                                    "toggled x"
                                })
                            }),
                    )
                    .child(ToolbarSeparator::new())
                    .child(button("z")),
            )
            .child(button("after"))
    });
    press(cx, "tab tab enter right right enter right enter");
    assert_eq!(*pressed.borrow(), ["a", "toggled y", "z"]);
    pressed.borrow_mut().clear();
    // Out of it, and back in where it was left.
    press(
        cx,
        "tab enter shift-tab enter right enter end enter home enter",
    );
    assert_eq!(*pressed.borrow(), ["after", "z", "a", "z", "a"]);
}

#[gpui::test]
fn removing_a_filter_moves_the_focus_to_the_next(cx: &mut TestAppContext) {
    let set = Rc::new(RefCell::new(vec!["one", "two", "three"]));
    let s = set.clone();
    let cx = stage(cx, move || {
        let chips = s.borrow().clone().into_iter().map(|name| {
            let s = s.clone();
            FilterChip::new(name, name, move |_, _| {
                s.borrow_mut().retain(|n| *n != name)
            })
        });
        let clear = s.clone();
        FilterBar::new("f", chips).on_clear(move |_, _| clear.borrow_mut().clear())
    });
    press(cx, "tab tab enter");
    assert_eq!(*set.borrow(), ["one", "three"]);
    press(cx, "enter");
    assert_eq!(*set.borrow(), ["one"]);
    press(cx, "enter");
    assert!(set.borrow().is_empty());
}

#[gpui::test]
fn removed_filters_leave_and_the_rest_slide_over(cx: &mut TestAppContext) {
    let set = Rc::new(RefCell::new(vec!["one", "two", "three"]));
    let s = set.clone();
    let cx = stage(cx, move || {
        let chips = s
            .borrow()
            .clone()
            .into_iter()
            .map(|name| FilterChip::new(name, name, |_, _| {}));
        FilterBar::new("f", chips)
    });
    cx.update(|_, cx| cx.set_reduce_motion(false));
    set.borrow_mut().remove(0);
    for ms in [0, 60, 100, 100, 200, 200] {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.refresh().unwrap();
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_table_of_contents_follows_and_goes_to_sections(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let contents = Contents::new(&scroll);
    let s = scroll.clone();
    let cx = stage(cx, move || {
        let sections = ["a", "b", "c"].map(|id| {
            div()
                .relative()
                .flex_none()
                .h(px(300.0))
                .child(div().relative().h(px(20.0)).child(contents.section(id)))
        });
        div()
            .child(
                TableOfContents::new(
                    "toc",
                    &contents,
                    ["a", "b", "c"].map(|id| ContentsItem::new(id, id)),
                )
                .title(""),
            )
            .child(
                ScrollArea::new("page")
                    .track_scroll(&s)
                    .w(px(200.0))
                    .h(px(200.0))
                    .flex()
                    .flex_col()
                    .children(sections),
            )
    });
    // The second link.
    click(cx, 20.0, 38.0);
    assert_eq!(scroll.offset().y, px(-300.0));
}

#[gpui::test]
fn a_page_gives_way_to_another(cx: &mut TestAppContext) {
    let page = Rc::new(RefCell::new("one"));
    let p = page.clone();
    let cx = stage(cx, move || {
        let page = *p.borrow();
        PageTransition::new("pages", page).child(page)
    });
    cx.update(|_, cx| cx.set_reduce_motion(false));
    *page.borrow_mut() = "two";
    for ms in [0, 80, 100, 100, 200] {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.refresh().unwrap();
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_cell_swaps_in_its_editor_until_closed(cx: &mut TestAppContext) {
    let heard = log();
    let h = heard.clone();
    let cx = stage(cx, move || {
        let h = h.clone();
        EditableCell::new("cell", "12", |close, _, _| {
            Button::new("done")
                .on_click(move |_, window, cx| close(window, cx))
                .child("Done")
        })
        .on_editing_change(move |editing, _, _| h.borrow_mut().push(editing))
    });
    click(cx, 10.0, 10.0);
    assert_eq!(*heard.borrow(), [true]);
    click(cx, 10.0, 10.0);
    assert_eq!(*heard.borrow(), [true, false]);
}

#[gpui::test]
fn code_is_copied(cx: &mut TestAppContext) {
    let cx = stage(cx, || CodeBlock::new("code", "\nlet x = 1;\n").w(px(300.0)));
    click(cx, 270.0, 20.0);
    let copied = cx
        .update(|_, cx| cx.read_from_clipboard())
        .and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("let x = 1;"));
}

#[gpui::test]
fn dropped_files_are_taken_or_refused(cx: &mut TestAppContext) {
    let (taken, refused) = (log(), log());
    let (t, r) = (taken.clone(), refused.clone());
    let cx = stage(cx, move || {
        let (t, r) = (t.clone(), r.clone());
        FileDrop::new("d", move |files, _, _| {
            t.borrow_mut().extend(files.to_vec())
        })
        .accept(".csv")
        .on_reject(move |files, _, _| r.borrow_mut().extend(files.to_vec()))
        .child("Drop a CSV here")
    });
    let paths = ["a.csv", "b.csv", "c.png"].map(PathBuf::from);
    let position = at(20.0, 20.0);
    cx.simulate_event(FileDropEvent::Entered {
        position,
        paths: ExternalPaths(paths.iter().cloned().collect()),
    });
    cx.simulate_event(FileDropEvent::Submit { position });
    assert_eq!(*taken.borrow(), [paths[0].clone()]);
    assert_eq!(*refused.borrow(), [paths[1].clone(), paths[2].clone()]);
}
