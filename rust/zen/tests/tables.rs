//! Tables, trees and lists to put in order, used as a person does.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::*;
use gpui::{
    AnyElement, App, IntoElement, Modifiers, ParentElement, RenderOnce, ScrollHandle, Styled,
    TestAppContext, VisualTestContext, Window, div, px,
};
use zen::*;

type Build = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// Lets a test use the window as a component does.
#[derive(IntoElement)]
struct With(Build);

fn with<E: IntoElement>(build: impl FnOnce(&mut Window, &mut App) -> E + 'static) -> With {
    With(Box::new(|window, cx| build(window, cx).into_any_element()))
}

impl RenderOnce for With {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn row(id: usize) -> TableRow {
    TableRow::new(id).cell(TableCell::new().child(format!("Row {id}")))
}

#[gpui::test]
fn a_heading_sorts_reverses_and_clears(cx: &mut TestAppContext) {
    let shown = Rc::new(RefCell::new(Vec::new()));
    let s = shown.clone();
    let cx = stage(cx, move || {
        let s = s.clone();
        with(move |window: &mut Window, cx: &mut App| {
            let sort = use_sort("by", None, window, cx);
            let mut rows = [2usize, 3, 1];
            sort.sort(&mut rows, |_: &&str, a, b| a.cmp(b));
            *s.borrow_mut() = rows.to_vec();
            Table::new("t")
                .header(TableRow::new("head").cell(sort.head("n", TableHead::new("Number"))))
                .rows(rows.map(row))
        })
    });
    assert_eq!(*shown.borrow(), [2, 3, 1]);
    for order in [[1, 2, 3], [3, 2, 1], [2, 3, 1]] {
        click(cx, 30.0, 20.0);
        assert_eq!(*shown.borrow(), order);
    }
    press(cx, "tab enter");
    assert_eq!(*shown.borrow(), [1, 2, 3]);
}

#[gpui::test]
fn rows_are_selected_one_by_one_in_runs_and_all_at_once(cx: &mut TestAppContext) {
    let selected = Rc::new(RefCell::new(Vec::new()));
    let s = selected.clone();
    let cx = stage(cx, move || {
        let s = s.clone();
        with(move |window: &mut Window, cx: &mut App| {
            let selection = use_selection("picked", 1..=5usize, window, cx);
            *s.borrow_mut() = selection.selected();
            let clear = selection.clone();
            let bar = SelectionBar::new(selection.len(), move |window, _| clear.clear(window));
            let rows = (1..=5usize).map(|n| {
                TableRow::new(n)
                    .selected(selection.is_selected(&n))
                    .cell(selection.cell(&n, format!("Select {n}")))
                    .cell(TableCell::new().child(n.to_string()))
            });
            div()
                .child(
                    Table::new("t")
                        .header(TableRow::new("head").cell(selection.head(cx)))
                        .rows(rows),
                )
                .child(bar)
        })
    });
    let at = |row: usize| 20.0 + 41.0 * row as f32;
    click(cx, 20.0, at(2));
    assert_eq!(*selected.borrow(), [2]);
    cx.simulate_modifiers_change(Modifiers::shift());
    cx.simulate_click(common::at(20.0, at(4)), Modifiers::shift());
    cx.simulate_modifiers_change(Modifiers::default());
    assert_eq!(*selected.borrow(), [2, 3, 4]);
    // Some are, so the header clears them; then it selects them all.
    click(cx, 20.0, at(0));
    assert!(selected.borrow().is_empty());
    click(cx, 20.0, at(0));
    assert_eq!(*selected.borrow(), [1, 2, 3, 4, 5]);
}

#[gpui::test]
fn the_header_stays_put_and_covers_the_rows_under_it(cx: &mut TestAppContext) {
    let (scroll, clicked) = (ScrollHandle::new(), log());
    let (s, c) = (scroll.clone(), clicked.clone());
    let cx = stage(cx, move || {
        let c = c.clone();
        let rows = (0..30).map(move |n| {
            let c = c.clone();
            row(n).on_click(move |_, _, _| c.borrow_mut().push(n))
        });
        TableContainer::new("c", Table::new("t").header(head()).rows(rows))
            .track_scroll(&s)
            .label("Rows")
            .w(px(300.0))
            .max_h(px(200.0))
    });
    assert_eq!(scroll.bounds().size.height, px(198.0));
    click(cx, 30.0, 20.0);
    click(cx, 30.0, 60.0);
    assert_eq!(*clicked.borrow(), [0]);
    press(cx, "tab down down");
    assert_eq!(scroll.offset().y, px(-80.0));
    // The second row is under the header now, the third below it.
    click(cx, 30.0, 20.0);
    click(cx, 30.0, 60.0);
    assert_eq!(*clicked.borrow(), [0, 2]);
    press(cx, "end");
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
}

fn head() -> TableRow {
    TableRow::new("head").cell(TableHead::new("Row"))
}

#[gpui::test]
fn a_wide_table_scrolls_sideways_under_its_first_column(cx: &mut TestAppContext) {
    let (scroll, clicked) = (ScrollHandle::new(), log());
    let (s, c) = (scroll.clone(), clicked.clone());
    let cx = stage(cx, move || {
        let button = |id: usize, width: f32| {
            let c = c.clone();
            div()
                .w(px(width))
                .flex()
                .child(Button::new(id).on_click(move |_, _, _| c.borrow_mut().push(id)))
        };
        let row = TableRow::new("r")
            .cell(TableCell::new().sticky().child(button(0, 60.0)))
            .cell(TableCell::new().child(button(1, 300.0)));
        TableContainer::new("c", Table::new("t").row(row))
            .track_scroll(&s)
            .w(px(200.0))
    });
    assert_eq!(scroll.max_offset().x, px(60.0 + 300.0 + 48.0 - 198.0));
    cx.update(|window, _| {
        scroll.set_offset(gpui::point(px(-90.0), px(0.0)));
        window.refresh();
    });
    cx.run_until_parked();
    // The second column's button is under the first column, which is where it was.
    click(cx, 20.0, 30.0);
    assert_eq!(*clicked.borrow(), [0]);
}

#[gpui::test]
fn rows_come_go_and_change_places(cx: &mut TestAppContext) {
    let set = Rc::new(RefCell::new(vec![1, 2, 3, 4]));
    let s = set.clone();
    let cx = stage(cx, move || {
        Table::new("t")
            .rise()
            .rows(s.borrow().iter().copied().map(row))
    });
    cx.update(|_, cx| cx.set_reduce_motion(false));
    run(cx, &[0, 60, 600]);
    for next in [vec![4, 2, 5, 3], vec![5], vec![], vec![1]] {
        *set.borrow_mut() = next;
        run(cx, &[0, 60, 100, 100, 200]);
    }
}

#[gpui::test]
fn only_the_rows_in_view_are_rendered(cx: &mut TestAppContext) {
    let (scroll, seen) = (ScrollHandle::new(), Rc::new(RefCell::new(0..0)));
    let (s, r) = (scroll.clone(), seen.clone());
    let cx = stage(cx, move || {
        let (s, r) = (s.clone(), r.clone());
        with(move |window: &mut Window, _: &mut App| {
            let rows = virtual_rows(&s, 10_000, px(41.0), window);
            *r.borrow_mut() = rows.range.clone();
            let table = Table::new("t")
                .header(head())
                .row(TableRow::spacer("before", rows.before))
                .rows(rows.range.map(row))
                .row(TableRow::spacer("after", rows.after));
            TableContainer::new("c", table)
                .track_scroll(&s)
                .h(px(412.0))
        })
    });
    run(cx, &[16]);
    assert_eq!(*seen.borrow(), 0..16);
    cx.update(|window, _| {
        scroll.set_offset(gpui::point(px(0.0), px(-41.0 * 5000.0)));
        window.refresh();
    });
    run(cx, &[16]);
    assert_eq!(*seen.borrow(), 4994..5016);
}

struct Item {
    name: &'static str,
    children: Vec<Item>,
}

fn item(name: &'static str, children: Vec<Item>) -> Item {
    Item { name, children }
}

/// Home (Rent, Power (Day)), Food (Coffee): what's shown, and the focused row.
fn tree_stage<'a>(cx: &'a mut TestAppContext, shown: &Log<String>) -> &'a mut VisualTestContext {
    let shown = shown.clone();
    stage(cx, move || {
        let shown = shown.clone();
        with(move |window: &mut Window, cx: &mut App| {
            let items = vec![
                item(
                    "home",
                    vec![
                        item("rent", vec![]),
                        item("power", vec![item("day", vec![])]),
                    ],
                ),
                item("food", vec![item("coffee", vec![])]),
            ];
            let tree = use_tree(
                "tree",
                &items,
                |i| i.name.into(),
                |i| &i.children,
                TreeOptions::default(),
                window,
                cx,
            );
            *shown.borrow_mut() = tree.rows.iter().map(|r| r.key.to_string()).collect();
            let mut rows = Vec::new();
            for data in &tree.rows {
                let label = tree.label(data, data.item.name, window, cx);
                let amount = tree.cell(data).numeric().child("1");
                rows.push(tree.row(data).cell(label).cell(amount));
            }
            TableContainer::new("c", Table::new("t").rows(rows))
                .w(px(300.0))
                .max_h(px(110.0))
        })
    })
}

#[gpui::test]
fn the_keyboard_opens_closes_and_moves_through_a_tree(cx: &mut TestAppContext) {
    let shown = log();
    let cx = tree_stage(cx, &shown);
    let all = ["home", "rent", "power", "day", "food", "coffee"];
    assert_eq!(*shown.borrow(), all);
    // Left closes the open row, Right opens it, then goes to its first child.
    press(cx, "tab left");
    assert_eq!(*shown.borrow(), ["home", "food", "coffee"]);
    press(cx, "right right down left");
    assert_eq!(*shown.borrow(), ["home", "rent", "power", "food", "coffee"]);
    // From a closed row, Left goes to its parent.
    press(cx, "left left");
    assert_eq!(*shown.borrow(), ["home", "food", "coffee"]);
    press(cx, "end left left home right");
    assert_eq!(*shown.borrow(), ["home", "rent", "power", "food"]);
}

#[gpui::test]
fn a_tree_row_folds_away_before_it_goes(cx: &mut TestAppContext) {
    let shown = log();
    let cx = tree_stage(cx, &shown);
    cx.update(|_, cx| cx.set_reduce_motion(false));
    // The top row's chevron.
    click(cx, 20.0, 18.0);
    run(cx, &[0, 100]);
    assert_eq!(shown.borrow().len(), 6);
    run(cx, &[121, 0]);
    assert_eq!(*shown.borrow(), ["home", "food", "coffee"]);
    click(cx, 20.0, 18.0);
    run(cx, &[0, 100, 300, 300]);
    assert_eq!(shown.borrow().len(), 6);
}
