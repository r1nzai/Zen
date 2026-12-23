//! Tables, trees and lists to put in order, used as a person does.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::*;
use gpui::{
    App, Modifiers, ParentElement, ScrollHandle, SharedString, Styled, TestAppContext,
    VisualTestContext, Window, div, px,
};
use zen::*;

fn row(id: usize) -> TableRow {
    TableRow::new(id).cell(TableCell::new().child(format!("Row {id}")))
}

#[gpui::test]
fn a_heading_sorts_reverses_and_clears(cx: &mut TestAppContext) {
    let shown = Rc::new(RefCell::new(Vec::new()));
    let s = shown.clone();
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    cx.run_until_parked_with_frame();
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
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
    cx.run_until_parked_with_frame();
    // The second column's button is under the first column, which is where it was.
    click(cx, 20.0, 30.0);
    assert_eq!(*clicked.borrow(), [0]);
}

#[gpui::test]
fn rows_come_go_and_change_places(cx: &mut TestAppContext) {
    let set = Rc::new(RefCell::new(vec![1, 2, 3, 4]));
    let s = set.clone();
    let cx = &mut stage(cx, move || {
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
    let cx = &mut stage(cx, move || {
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
fn tree_stage(cx: &mut TestAppContext, shown: &Log<String>) -> VisualTestContext {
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
    let cx = &mut tree_stage(cx, &shown);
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
    let cx = &mut tree_stage(cx, &shown);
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

#[gpui::test]
fn panels_are_resized_by_pointer_and_keyboard(cx: &mut TestAppContext) {
    let layouts = log();
    let l = layouts.clone();
    let cx = &mut stage(cx, move || {
        let l = l.clone();
        ResizablePanelGroup::new("g")
            .panel(
                ResizablePanel::new("a")
                    .default_size(30.0)
                    .min_size(20.0)
                    .max_size(50.0),
            )
            .panel(ResizablePanel::new("b"))
            .on_layout(move |sizes, _, _| l.borrow_mut().push(sizes.to_vec()))
            .w(px(201.0))
            .h(px(100.0))
    });
    drag(cx, 60.0, &[70.0, 80.0, 400.0], 50.0);
    assert_eq!(
        *layouts.borrow(),
        [[35.0, 65.0], [40.0, 60.0], [50.0, 50.0]]
    );
    layouts.borrow_mut().clear();
    // It has the focus now.
    press(cx, "left home left end");
    assert_eq!(
        *layouts.borrow(),
        [[45.0, 55.0], [20.0, 80.0], [50.0, 50.0]]
    );
}

/// Four rows 40px tall in a list, with their handles at the start.
fn list_stage(
    cx: &mut TestAppContext,
    order: &Rc<RefCell<Vec<SharedString>>>,
) -> VisualTestContext {
    let order = order.clone();
    stage(cx, move || {
        let order = order.clone();
        with(move |window: &mut Window, cx: &mut App| {
            let ids = order.borrow().clone();
            let on_change = move |ids: &[SharedString], _: &mut Window, _: &mut App| {
                *order.borrow_mut() = ids.to_vec();
            };
            let sorting = use_sortable("s", ids.clone(), on_change, window, cx);
            ids.into_iter()
                .fold(SortableList::new(&sorting), |list, id| {
                    let row = div()
                        .h(px(40.0))
                        .child(sorting.handle(id.clone(), id.clone()));
                    list.item(id, row)
                })
                .w(px(200.0))
        })
    })
}

fn order(ids: &str) -> Rc<RefCell<Vec<SharedString>>> {
    let ids = ids.chars().map(|c| c.to_string().into());
    Rc::new(RefCell::new(ids.collect()))
}

fn read(order: &Rc<RefCell<Vec<SharedString>>>) -> String {
    order.borrow().concat()
}

#[gpui::test]
fn a_list_is_put_in_order_by_dragging(cx: &mut TestAppContext) {
    let set = order("abcd");
    let cx = &mut list_stage(cx, &set);
    // Past the middle of the next is where it takes its place.
    hold(cx, (16.0, 20.0), &[(16.0, 40.0), (16.0, 59.0)]);
    let_go(cx, 16.0, 59.0);
    assert_eq!(read(&set), "abcd");
    hold(cx, (16.0, 20.0), &[(16.0, 40.0), (16.0, 105.0)]);
    assert_eq!(read(&set), "abcd");
    let_go(cx, 16.0, 105.0);
    assert_eq!(read(&set), "bcad");
    hold(cx, (16.0, 140.0), &[(16.0, 100.0), (16.0, -50.0)]);
    let_go(cx, 16.0, -50.0);
    assert_eq!(read(&set), "dbca");
}

#[gpui::test]
fn a_list_is_put_in_order_from_the_keyboard(cx: &mut TestAppContext) {
    let set = order("abcd");
    let cx = &mut list_stage(cx, &set);
    // Arrows do nothing until it's picked up; the focus goes along.
    press(cx, "tab down space down down space down");
    assert_eq!(read(&set), "bcad");
    press(cx, "enter up up up escape");
    assert_eq!(read(&set), "bcad");
    press(cx, "enter up enter");
    assert_eq!(read(&set), "bacd");
}

#[gpui::test]
fn a_dragged_row_and_its_neighbours_move_and_settle(cx: &mut TestAppContext) {
    let set = order("abcd");
    let cx = &mut list_stage(cx, &set);
    cx.update(|_, cx| cx.set_reduce_motion(false));
    hold(cx, (16.0, 20.0), &[(16.0, 70.0)]);
    run(cx, &[0, 100, 100, 100]);
    let_go(cx, 16.0, 70.0);
    run(cx, &[0, 100, 100, 100]);
    assert_eq!(read(&set), "bacd");
}

/// home (rent, power), food (coffee) as a table's rows, 41px each, under no header.
fn planner_stage(
    cx: &mut TestAppContext,
    nodes: &Rc<RefCell<Vec<SortableNode>>>,
) -> VisualTestContext {
    let nodes = nodes.clone();
    stage(cx, move || {
        let nodes = nodes.clone();
        with(move |window: &mut Window, cx: &mut App| {
            let tree = nodes.borrow().clone();
            let on_change = move |next: &[SortableNode], _: &mut Window, _: &mut App| {
                *nodes.borrow_mut() = next.to_vec();
            };
            let groups = |id: &str| id == "home" || id == "food";
            let sorting = use_sortable_tree("s", tree.clone(), on_change, window, cx)
                .accepts(move |id, parent| groups(id) == parent.is_none());
            let rows = flatten_tree(&tree, &|n| n.id.clone(), &|n| &n.children, &|_| true);
            let rows = rows.into_iter().map(|row| {
                let handle = sorting.handle(row.key.clone(), row.key.clone());
                let cell = TableCell::new().py(px(4.0)).child(handle);
                sorting.row(row.key.clone(), TableRow::new(row.key).cell(cell))
            });
            let rows: Vec<_> = rows.collect();
            TableContainer::new("c", Table::new("t").rows(rows)).w(px(300.0))
        })
    })
}

fn plan() -> Rc<RefCell<Vec<SortableNode>>> {
    let n = |id: &'static str| SortableNode::new(id);
    Rc::new(RefCell::new(vec![
        n("home").children([n("rent"), n("power")]),
        n("food").children([n("coffee")]),
    ]))
}

fn written(nodes: &[SortableNode]) -> String {
    let nodes = nodes.iter().map(|node| match node.children.as_slice() {
        [] => node.id.to_string(),
        children => format!("{}({})", node.id, written(children)),
    });
    nodes.collect::<Vec<_>>().join(" ")
}

#[gpui::test]
fn table_rows_are_dragged_into_other_groups(cx: &mut TestAppContext) {
    let nodes = plan();
    let cx = &mut planner_stage(cx, &nodes);
    assert_eq!(written(&nodes.borrow()), "home(rent power) food(coffee)");
    // Rent, to under coffee's middle: into food, after coffee.
    let y = |row: f32| 1.0 + 41.0 * (row + 0.5);
    hold(cx, (30.0, y(1.0)), &[(30.0, y(2.0)), (30.0, y(4.3))]);
    let_go(cx, 30.0, y(4.3));
    assert_eq!(written(&nodes.borrow()), "home(power) food(coffee rent)");
    // Food with what's in it, to the top.
    hold(cx, (30.0, y(2.0)), &[(30.0, y(1.0)), (30.0, 5.0)]);
    let_go(cx, 30.0, 5.0);
    assert_eq!(written(&nodes.borrow()), "food(coffee rent) home(power)");
    // Under the one over it, a level in.
    hold(cx, (30.0, y(2.0)), &[(40.0, y(2.0)), (54.0, y(2.0))]);
    let_go(cx, 54.0, y(2.0));
    assert_eq!(written(&nodes.borrow()), "food(coffee(rent)) home(power)");
}

#[gpui::test]
fn table_rows_are_moved_between_groups_from_the_keyboard(cx: &mut TestAppContext) {
    let nodes = plan();
    let cx = &mut planner_stage(cx, &nodes);
    press(cx, "tab tab space down");
    assert_eq!(written(&nodes.borrow()), "home(power rent) food(coffee)");
    press(cx, "right");
    assert_eq!(written(&nodes.borrow()), "home(power(rent)) food(coffee)");
    press(cx, "left down");
    assert_eq!(written(&nodes.borrow()), "home(power) food(rent coffee)");
    press(cx, "escape");
    assert_eq!(written(&nodes.borrow()), "home(rent power) food(coffee)");
}

/// Two rows with Delete behind the first, and what happens to them.
fn swiped(cx: &mut TestAppContext) -> (VisualTestContext, Log<&'static str>) {
    let said = log();
    let s = said.clone();
    let cx = stage(cx, move || {
        let (deleted, clicked) = (s.clone(), s.clone());
        let first = row(1)
            .on_click(move |_, _, _| clicked.borrow_mut().push("row"))
            .swipe_action(
                TableSwipeAction::new("Delete")
                    .negative()
                    .on_click(move |_, _, _| deleted.borrow_mut().push("delete")),
            );
        div()
            .w(px(300.0))
            .child(Table::new("t").row(first).row(row(2)))
    });
    (cx, said)
}

#[gpui::test]
fn a_swiped_row_shows_its_actions_until_tapped(cx: &mut TestAppContext) {
    let (mut cx, said) = swiped(cx);
    let cx = &mut cx;
    // Nothing is behind the row before.
    click(cx, 290.0, 20.0);
    assert_eq!(said.take(), ["row"]);

    let out = [(200.0, 20.0), (185.0, 20.0), (150.0, 22.0), (130.0, 22.0)];
    swipe(cx, &out, 200);
    click(cx, 290.0, 20.0);
    assert_eq!(said.take(), ["delete"]);
    // An action done, they go away.
    click(cx, 290.0, 20.0);
    assert_eq!(said.take(), ["row"]);

    swipe(cx, &out, 200);
    click(cx, 40.0, 20.0);
    assert!(said.take().is_empty());
    click(cx, 290.0, 20.0);
    assert_eq!(said.take(), ["row"]);
}

#[gpui::test]
fn only_a_far_or_quick_swipe_to_the_start_opens_a_row(cx: &mut TestAppContext) {
    let (mut cx, said) = swiped(cx);
    let cx = &mut cx;
    let mut opens = |path: &[(f32, f32)], ms| {
        swipe(cx, path, ms);
        said.borrow_mut().clear();
        click(cx, 290.0, 20.0);
        said.take() == ["delete"]
    };
    assert!(opens(&[(200.0, 20.0), (185.0, 20.0), (170.0, 20.0)], 10));
    assert!(!opens(&[(200.0, 20.0), (185.0, 20.0), (175.0, 20.0)], 200));
    assert!(!opens(&[(100.0, 20.0), (120.0, 20.0), (180.0, 20.0)], 200));
    // Mostly down: scrolling.
    assert!(!opens(&[(200.0, 10.0), (190.0, 25.0), (100.0, 25.0)], 200));
}

#[gpui::test]
fn a_rows_actions_come_out_for_the_keyboard(cx: &mut TestAppContext) {
    let (mut cx, said) = swiped(cx);
    let cx = &mut cx;
    press(cx, "tab");
    click(cx, 290.0, 20.0);
    assert_eq!(said.take(), ["delete"]);
    press(cx, "enter");
    assert_eq!(said.take(), ["delete"]);
}

#[gpui::test]
fn only_the_columns_in_view_are_drawn(cx: &mut TestAppContext) {
    let drawn = log();
    let d = drawn.clone();
    let scroll = ScrollHandle::new();
    let s = scroll.clone();
    let cx = &mut stage(cx, move || {
        let (d, s) = (d.clone(), s.clone());
        with(move |window: &mut Window, _: &mut App| {
            let columns = virtual_columns(&s, 100, px(100.0), window);
            let kept = columns.clone().keep(Some(50));
            d.borrow_mut().push((columns.range.clone(), kept.range));
            let row = TableRow::new("r")
                .cell(TableCell::spacer(columns.before))
                .cells(columns.range.clone().map(|c| {
                    let cell = TableCell::new().column_width(px(100.0));
                    cell.child(format!("{c}"))
                }))
                .cell(TableCell::spacer(columns.after));
            div()
                .w(px(302.0))
                .child(TableContainer::new("c", Table::new("t").row(row)).track_scroll(&s))
        })
    });
    run(cx, &[16, 16]);
    assert_eq!(drawn.take().pop(), Some((0..5, 0..51)));
    assert_eq!(f32::from(scroll.max_offset().x), 9700.0);
    scroll.set_offset(at(-2050.0, 0.0));
    run(cx, &[16]);
    assert_eq!(drawn.take().pop(), Some((18..26, 18..51)));
}

/// An item's highlight as a layer fills the item it's under; a focused selection shows in the
/// accent and an unfocused one doesn't.
#[gpui::test]
fn an_item_highlight_layer_fills_its_item(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, div, px};
    let cx = &mut stage(cx, || {
        with(|_, cx| {
            div()
                .debug_selector(|| "row".into())
                .relative()
                .w(px(200.0))
                .h(px(28.0))
                .child(
                    ItemHighlight::new()
                        .selected(true)
                        .focused(true)
                        .layer(cx)
                        .debug_selector(|| "wash".into()),
                )
        })
    });
    assert_eq!(cx.debug_bounds("wash"), cx.debug_bounds("row"));
    cx.update(|_, cx| {
        assert_ne!(
            ItemHighlight::selection(true, cx),
            ItemHighlight::selection(false, cx)
        );
    });
}

/// A column's heading over a list its owner draws: the label in capitals, and an arrow while the
/// list is sorted by it.
#[gpui::test]
fn a_column_head_shows_its_label_and_the_sort(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, div, px};
    let cx = &mut stage(cx, || {
        with(|_, cx| {
            div()
                .flex()
                .h(px(28.0))
                .child(
                    ColumnHead::new("name", "Name")
                        .sorted(Some(true))
                        .primary(true)
                        .into_owned_div(cx)
                        .debug_selector(|| "name".into())
                        .w(px(200.0)),
                )
                .child(
                    ColumnHead::new("size", "Size")
                        .numeric(true)
                        .into_owned_div(cx)
                        .debug_selector(|| "size".into())
                        .w(px(80.0)),
                )
        })
    });
    let name = cx.debug_bounds("name").expect("drawn");
    let size = cx.debug_bounds("size").expect("drawn");
    assert_eq!(name.size.width, px(200.0));
    assert_eq!(size.left(), name.right());
}
