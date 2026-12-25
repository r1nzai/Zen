//! What a page is made of, used as a person does: toolbars, filters, contents, code, cells.

mod common;

use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
};

use common::*;
use gpui::{
    App, ClipboardKind, ExternalPaths, FileDropEvent, InteractiveElement, IntoElement,
    ParentElement, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, TestAppContext,
    VisualTestContext, Window, div, px,
};
use zen::*;

#[gpui::test]
fn a_toolbar_is_one_tab_stop_moved_through_with_the_arrows(cx: &mut TestAppContext) {
    let pressed = log();
    let p = pressed.clone();
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
        let chips = s
            .borrow()
            .clone()
            .into_iter()
            .map(|name| FilterChip::new(name, name, |_, _| {}));
        FilterBar::new("f", chips)
    });
    cx.update(|_, cx| cx.set_reduce_motion(false));
    set.borrow_mut().remove(0);
    run(cx, &[0, 60, 100, 100, 200, 200]);
}

#[gpui::test]
fn a_table_of_contents_follows_and_goes_to_sections(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let contents = Contents::new(&scroll);
    let s = scroll.clone();
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
        let page = *p.borrow();
        PageTransition::new("pages", page).child(page)
    });
    cx.update(|_, cx| cx.set_reduce_motion(false));
    *page.borrow_mut() = "two";
    run(cx, &[0, 80, 100, 100, 200]);
}

#[gpui::test]
fn a_cell_swaps_in_its_editor_until_closed(cx: &mut TestAppContext) {
    let heard = log();
    let h = heard.clone();
    let cx = &mut stage(cx, move || {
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
fn an_editor_opens_ready_to_type_in(cx: &mut TestAppContext) {
    let heard = log();
    let h = heard.clone();
    let cx = &mut stage(cx, move || {
        let h = h.clone();
        EditableCell::new("cell", "12", move |close, _, _| {
            Input::new("editor").auto_focus().on_submit(
                move |text: &SharedString, window: &mut Window, cx: &mut App| {
                    h.borrow_mut().push(text.to_string());
                    close(window, cx);
                },
            )
        })
    });
    click(cx, 10.0, 10.0);
    type_in(cx, "34");
    press(cx, "enter");
    assert_eq!(*heard.borrow(), ["34"]);
}

#[gpui::test]
fn code_is_copied(cx: &mut TestAppContext) {
    let cx = &mut stage(cx, || CodeBlock::new("code", "\nlet x = 1;\n").w(px(300.0)));
    click(cx, 270.0, 20.0);
    let copied = cx
        .update(|_, cx| cx.read_clipboard(ClipboardKind::Standard))
        .and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("let x = 1;"));
}

#[gpui::test]
fn dropped_files_are_taken_or_refused(cx: &mut TestAppContext) {
    let (taken, refused) = (log(), log());
    let (t, r) = (taken.clone(), refused.clone());
    let cx = &mut stage(cx, move || {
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
    cx.run_until_parked_with_frame();
    cx.simulate_event(FileDropEvent::Submit { position });
    cx.run_until_parked_with_frame();
    assert_eq!(*taken.borrow(), [paths[0].clone()]);
    assert_eq!(*refused.borrow(), [paths[1].clone(), paths[2].clone()]);
}

#[gpui::test]
fn a_carousel_moves_by_its_buttons_dots_and_keys_and_snaps(cx: &mut TestAppContext) {
    let kept: Rc<RefCell<Option<Carousel>>> = Rc::default();
    let k = kept.clone();
    let cx = &mut stage(cx, move || Slides(k.clone()));
    let index = |cx: &mut VisualTestContext| {
        run(cx, &[16, 16, 16]);
        kept.borrow().as_ref().map(|c| (c.index(), c.stops()))
    };
    assert_eq!(index(cx), Some((0, 4)));
    // Under slides 100 tall: previous at the start, next at the end.
    click(cx, 282.0, 130.0);
    assert_eq!(index(cx), Some((1, 4)));
    click(cx, 18.0, 130.0);
    assert_eq!(index(cx), Some((0, 4)));
    click(cx, 18.0, 130.0);
    assert_eq!(index(cx), Some((0, 4)));
    click(cx, 100.0, 50.0);
    press(cx, "right");
    assert_eq!(index(cx), Some((1, 4)));

    let scroll = |cx: &mut VisualTestContext, by: f32| {
        cx.simulate_event(gpui::ScrollEvent {
            position: at(100.0, 50.0),
            delta: gpui::ScrollDelta::Pixels(at(by, 0.0)),
            ..Default::default()
        });
        cx.run_until_parked_with_frame();
        run(cx, &[16, 200]);
    };
    // Not half of the way: back; more than half: on.
    scroll(cx, -100.0);
    let snapped = |cx: &mut VisualTestContext| {
        run(cx, &[16]);
        kept.borrow().as_ref().map(|c| c.index())
    };
    assert_eq!(snapped(cx), Some(1));
    scroll(cx, -200.0);
    assert_eq!(snapped(cx), Some(2));
}

#[derive(IntoElement)]
struct Slides(Rc<RefCell<Option<Carousel>>>);

impl gpui::RenderOnce for Slides {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel("c", window, cx);
        *self.0.borrow_mut() = Some(carousel.clone());
        div()
            .w(px(300.0))
            .child(CarouselContent::new(&carousel).items((0..4).map(|i| {
                let slide = CarouselItem::new().h(px(100.0));
                slide.child(format!("Slide {i}"))
            })))
            .child(
                CarouselControls::new()
                    .child(CarouselPrevious::new(&carousel))
                    .child(CarouselDots::new(&carousel))
                    .child(CarouselNext::new(&carousel)),
            )
    }
}

#[gpui::test]
fn a_heatmaps_days_are_picked(cx: &mut TestAppContext) {
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        let month = intl::Month::new(2026, 9).unwrap();
        CalendarHeatmap::new("h", month, [(month.first_day(), 5.0)])
            .locale("en-US")
            .w(px(284.0))
            .on_selected_change(move |day, _, _| p.borrow_mut().push(day.day))
    });
    // 36px days, 4px apart; the 1st is a Tuesday.
    click(cx, 100.0, 50.0);
    click(cx, 100.0, 90.0);
    assert_eq!(*picked.borrow(), [1, 8]);
}

/// 160px wide, in a row that hears what gets past it.
fn artists(cx: &mut TestAppContext, said: &Log<&'static str>) -> VisualTestContext {
    let said = said.clone();
    stage(cx, move || {
        let say = |what| {
            let said = said.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, _: &mut App| said.borrow_mut().push(what)
        };
        div()
            .id("row")
            .on_click(say("row"))
            .w(px(160.0))
            .text_size(px(12.0))
            .child(
                Marquee::rich(
                    "artists",
                    [
                        MarqueePart::link("Shashwat Sachdev", say("shashwat")),
                        MarqueePart::text(", "),
                        MarqueePart::link("Arijit Singh", say("arijit")),
                    ],
                )
                .trigger(MarqueeTrigger::Always),
            )
    })
}

#[gpui::test]
fn a_marquees_links_are_each_their_own(cx: &mut TestAppContext) {
    let said = log();
    let cx = &mut artists(cx, &said);
    click(cx, 20.0, 10.0);
    click(cx, 140.0, 8.0);
    press(cx, "tab enter tab enter");
    assert_eq!(*said.borrow(), ["shashwat", "arijit", "shashwat", "arijit"]);
}

#[gpui::test]
fn a_marquees_links_are_where_it_has_moved_them(cx: &mut TestAppContext) {
    let said = log();
    let cx = &mut artists(cx, &said);
    click(cx, 100.0, 10.0);
    cx.update(|_, cx| cx.set_reduce_motion(false));
    run(cx, &[16, 1200, 1200, 1200]);
    click(cx, 100.0, 10.0);
    assert_eq!(*said.borrow(), ["shashwat", "arijit"]);
}

#[gpui::test]
fn a_scrollbars_room_can_always_be_kept(cx: &mut TestAppContext) {
    let widths = log();
    let w = widths.clone();
    stage(cx, move || {
        let area = |id: &'static str| {
            let w = w.clone();
            ScrollArea::new(id).size(px(100.0)).child(
                div()
                    .w_full()
                    .h(px(20.0))
                    .on_children_prepainted(move |bounds, _, _| {
                        w.borrow_mut().push((id, f32::from(bounds[0].size.width)))
                    })
                    .child(div().size_full()),
            )
        };
        div()
            .child(area("as needed"))
            .child(area("kept").stable_gutter())
    });
    assert_eq!(*widths.borrow(), [("as needed", 100.0), ("kept", 90.0)]);
}

#[gpui::test]
fn a_marquee_always_moving_starts_by_itself(cx: &mut TestAppContext) {
    let moves = |cx: &mut TestAppContext, trigger| {
        let cx = &mut moving_stage(cx, move || {
            div().mt(px(50.0)).w(px(60.0)).child(
                Marquee::new("title", "A title far too long to fit in its box").trigger(trigger),
            )
        });
        (0..5).all(|_| {
            let drew = cx.run_frame();
            cx.run_until_parked();
            drew
        })
    };
    assert!(!moves(cx, MarqueeTrigger::Hover));
    assert!(moves(cx, MarqueeTrigger::Always));
}

#[gpui::test]
fn a_focused_tile_settles_whole_in_view(cx: &mut TestAppContext) {
    let at = Rc::new(Cell::new(px(0.0)));
    let seen = at.clone();
    let cx = &mut stage(cx, move || {
        let seen = seen.clone();
        with(move |window: &mut Window, cx: &mut App| {
            let slides = use_carousel("shelf", window, cx);
            // 100px tiles 16px apart in a 400px row: the fourth is half in view.
            let tiles = (0..10).map(|i| {
                let seen = seen.clone();
                CarouselItem::new().w(px(100.0)).child(
                    div()
                        .on_children_prepainted(move |bounds, _, _| {
                            if i == 3 {
                                seen.set(bounds[0].right())
                            }
                        })
                        .child(div().size_full())
                        .id(("tile", i as usize))
                        .h(px(50.0))
                        .tab_index(0),
                )
            });
            div()
                .w(px(400.0))
                .child(CarouselContent::new(&slides).items(tiles))
        })
    });
    // The row, then its tiles.
    press(cx, "tab tab tab tab tab");
    run(cx, &[16; 60]);
    assert!(
        (px(100.0)..=px(400.5)).contains(&at.get()),
        "{:?}",
        at.get()
    );
}

/// A named card takes what its owner adds to it: here a scroll and a name to find it by.
#[gpui::test]
fn a_named_card_takes_its_owners_behaviour(cx: &mut TestAppContext) {
    use gpui::{
        InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _, Styled as _,
        div, px,
    };
    let cx = &mut stage(cx, || {
        div().w(px(300.0)).child(
            Card::new()
                .id("list")
                .element(|card| card.debug_selector(|| "list".into()).overflow_y_scroll())
                .h(px(100.0))
                .p_0()
                .child(div().h(px(400.0))),
        )
    });
    let card = cx.debug_bounds("list").expect("found by the owner's name");
    assert_eq!(card.size.height, px(100.0));
}
