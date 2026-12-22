//! Pages that change as they're used: what a parity scene, always the same, can't show.

use gpui::{
    AnyElement, App, Entity, FontWeight, IntoElement, SharedString, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px, rgb,
};
use zen::*;

use crate::pages::{demos, row};

/// What a page keeps, and a way to change it that draws it again.
fn kept<T: 'static>(
    key: &'static str,
    first: impl FnOnce() -> T,
    window: &mut Window,
    cx: &mut App,
) -> Entity<T> {
    window.use_keyed_state(key, cx, |_, _| first())
}

fn set<T: 'static>(entity: &Entity<T>, cx: &mut App, change: impl FnOnce(&mut T)) {
    entity.update(cx, |value, cx| {
        change(value);
        cx.notify();
    });
}

#[derive(Clone)]
struct Entry {
    name: &'static str,
    category: &'static str,
    amount: i32,
}

pub fn entries(window: &mut Window, cx: &mut App) -> AnyElement {
    let all = || {
        [
            ("Paycheck", "Salary", 8450),
            ("Rent", "Housing", -1850),
            ("Weekly shop", "Groceries", -164),
            ("Train pass", "Transport", -98),
            ("Dinner out", "Eating out", -72),
            ("Power", "Housing", -61),
            ("Music", "Fun", -11),
        ]
        .map(|(name, category, amount)| Entry {
            name,
            category,
            amount,
        })
        .to_vec()
    };
    let kept = kept("entries", all, window, cx);
    let mut rows = kept.read(cx).clone();
    let sort = use_sort("entries-by", None, window, cx);
    sort.sort(&mut rows, |by: &&str, a, b| match *by {
        "name" => a.name.cmp(b.name),
        "category" => a.category.cmp(b.category),
        _ => a.amount.cmp(&b.amount),
    });
    let selection = use_selection("picked", rows.iter().map(|e| e.name), window, cx);
    let clear = selection.clone();
    let (gone, picked, done) = (kept.clone(), selection.selected(), selection.clone());
    let bar = SelectionBar::new(selection.len(), move |window, _| clear.clear(window)).child(
        Button::new("delete-picked")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Ghost)
            .tone(ButtonTone::Negative)
            .child("Delete")
            .on_click(move |_, window, cx| {
                set(&gone, cx, |all| all.retain(|e| !picked.contains(&e.name)));
                done.clear(window);
            }),
    );
    let table =
        Table::new("live-entries")
            .header(
                TableRow::new("head")
                    .cell(selection.head(cx))
                    .cell(sort.head("name", TableHead::new("Entry")))
                    .cell(sort.head("category", TableHead::new("Category")))
                    .cell(sort.head("amount", TableHead::new("Amount").numeric())),
            )
            .rows(rows.into_iter().map(|entry| {
                let gone = kept.clone();
                let name = entry.name;
                let amount = format!(
                    "{}${}",
                    if entry.amount < 0 { "−" } else { "+" },
                    entry.amount.abs()
                );
                TableRow::new(name)
                    .selected(selection.is_selected(&name))
                    .cell(selection.cell(&name, format!("Select {name}")))
                    .cell(TableCell::new().child(name))
                    .cell(TableCell::new().child(entry.category))
                    .cell(TableCell::new().numeric().child(amount))
                    .swipe_action(TableSwipeAction::new("Delete").negative().on_click(
                        move |_, _, cx| set(&gone, cx, |all| all.retain(|e| e.name != name)),
                    ))
            }));
    let again = kept.clone();
    demos([
        (
            "Sort by a heading; select, with Shift for a run; delete; swipe a row left by touch",
            div()
                .w(px(560.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(TableContainer::new("entries-box", table).label("Entries"))
                .child(bar)
                .into_any_element(),
        ),
        (
            "",
            Button::new("again")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .child("Put them all back")
                .on_click(move |_, _, cx| set(&again, cx, |rows| *rows = all()))
                .into_any_element(),
        ),
    ])
}

pub fn ordering(window: &mut Window, cx: &mut App) -> AnyElement {
    let first = || ["Rent", "Groceries", "Transport", "Holiday", "Savings"].map(SharedString::from);
    let order = kept("order", || first().to_vec(), window, cx);
    let ids = order.read(cx).clone();
    let changed = order.clone();
    let sorting = use_sortable(
        "budgets",
        ids.clone(),
        move |ids: &[SharedString], _: &mut Window, cx: &mut App| {
            set(&changed, cx, |order| *order = ids.to_vec())
        },
        window,
        cx,
    );
    let list = ids
        .into_iter()
        .fold(SortableList::new(&sorting), |list, id| {
            let shown = div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .py(px(4.0))
                .child(sorting.handle(id.clone(), id.clone()))
                .child(id.clone());
            list.item(id, shown)
        });

    let node = |id: &'static str| SortableNode::new(id);
    let plan = kept(
        "plan",
        || {
            vec![
                node("Home").children([node("Mortgage"), node("Power"), node("Water")]),
                node("Food").children([node("Coffee"), node("Weekly shop")]),
                node("Travel").children([node("Train pass")]),
            ]
        },
        window,
        cx,
    );
    let nodes = plan.read(cx).clone();
    let changed = plan.clone();
    let groups = ["Home", "Food", "Travel"];
    let tree = use_sortable_tree(
        "plan-order",
        nodes.clone(),
        move |next: &[SortableNode], _: &mut Window, cx: &mut App| {
            set(&changed, cx, |plan| *plan = next.to_vec())
        },
        window,
        cx,
    )
    .accepts(move |id, parent| groups.contains(&id) == parent.is_none());
    let rows = flatten_tree(&nodes, &|n| n.id.clone(), &|n| &n.children, &|_| true);
    let rows: Vec<_> = rows
        .into_iter()
        .map(|shown| {
            let id = shown.key.clone();
            let group = groups.contains(&id.as_ref());
            let name = div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .pl(px(if group { 0.0 } else { 24.0 }))
                .when(group, |name| name.font_weight(FontWeight::SEMIBOLD))
                .child(tree.handle(id.clone(), id.clone()))
                .child(id.clone());
            let cell = TableCell::new().py(px(4.0)).child(name);
            tree.row(id.clone(), TableRow::new(id).cell(cell))
        })
        .collect();
    demos([
        (
            "SortableList: drag a grip, or Space on one and the arrows",
            list.w(px(300.0)).into_any_element(),
        ),
        (
            "Table rows, between groups",
            TableContainer::new("plan-box", Table::new("plan-table").rows(rows))
                .w(px(420.0))
                .into_any_element(),
        ),
    ])
}

const FILTERS: [&str; 4] = ["Food", "This month", "Card ending 4242", "Amount: $50–$500"];

pub fn filters(window: &mut Window, cx: &mut App) -> AnyElement {
    let kept_filters = kept("filters", || FILTERS.to_vec(), window, cx);
    let chips = kept_filters.read(cx).clone();
    let chips = chips.into_iter().map(|label| {
        let gone = kept_filters.clone();
        FilterChip::new(label, label, move |_, cx| {
            set(&gone, cx, |filters| filters.retain(|f| *f != label))
        })
    });
    let (cleared, again) = (kept_filters.clone(), kept_filters.clone());
    let rent = kept("rent", || SharedString::from("$1,850.00"), window, cx);
    let typed = rent.clone();
    let value = rent.read(cx).clone();
    let files = kept("files", || SharedString::from("Nothing yet"), window, cx);
    let dropped = files.clone();
    demos([
        (
            "FilterBar",
            div()
                .w(px(560.0))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(12.0))
                .child(
                    FilterBar::new("live-filters", chips)
                        .on_clear(move |_, cx| set(&cleared, cx, Vec::clear)),
                )
                .child(
                    Button::new("filters-again")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .child("Put them back")
                        .on_click(move |_, _, cx| {
                            set(&again, cx, |filters| *filters = FILTERS.to_vec())
                        }),
                )
                .into_any_element(),
        ),
        (
            "EditableCell: click it, type, Enter",
            div()
                .w(px(160.0))
                .child(EditableCell::new("rent-cell", value.clone(), {
                    move |close, _, _| {
                        Input::new("rent-input")
                            .default_value(value)
                            .auto_focus()
                            .on_submit(
                                move |text: &SharedString, window: &mut Window, cx: &mut App| {
                                    let text = text.clone();
                                    set(&typed, cx, |value| *value = text);
                                    close(window, cx);
                                },
                            )
                    }
                }))
                .into_any_element(),
        ),
        (
            "FileDrop: drop a file from Explorer",
            row()
                .child(
                    FileDrop::new("live-drop", move |paths, _, cx| {
                        let names = paths.iter().filter_map(|p| p.file_name());
                        let names = names.map(|n| n.to_string_lossy()).collect::<Vec<_>>();
                        let names = SharedString::from(names.join(", "));
                        set(&dropped, cx, |files| *files = names);
                    })
                    .multiple(true)
                    .w(px(360.0))
                    .child("Drop files here, or click to choose"),
                )
                .child(files.read(cx).clone())
                .into_any_element(),
        ),
    ])
}

pub fn page_transition(window: &mut Window, cx: &mut App) -> AnyElement {
    let page = kept("page", || SharedString::from("overview"), window, cx);
    let shown = page.read(cx).clone();
    let title = match shown.as_ref() {
        "overview" => "Overview",
        "plan" => "Plan",
        _ => "Reports",
    };
    div()
        .w(px(560.0))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(20.0))
        .child(
            Segmented::new(
                "page-tabs",
                [
                    ("overview", "Overview"),
                    ("plan", "Plan"),
                    ("reports", "Reports"),
                ]
                .map(|(value, label)| SegmentedItem::new(value).child(label)),
            )
            .value(Some(shown.clone()))
            .on_change(move |to, _, cx| {
                let to = to.clone();
                set(&page, cx, |page| *page = to)
            }),
        )
        .child(
            PageTransition::new("pages", shown).w_full().child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(PageHeader::new(title))
                    .children(
                        ["Income", "Spending", "Saved"]
                            .map(|label| Card::new().child(format!("{label} in {title}"))),
                    ),
            ),
        )
        .into_any_element()
}

struct Scene {
    rects: Vec<CanvasItemRect>,
    selected: Vec<SharedString>,
    past: Vec<Vec<CanvasItemRect>>,
}

pub fn canvas(window: &mut Window, cx: &mut App) -> AnyElement {
    let scene = kept(
        "scene",
        || Scene {
            rects: vec![
                CanvasItemRect::new("back", 0.0, 0.0, 640.0, 360.0).locked(),
                CanvasItemRect::new("cam", 404.0, 20.0, 216.0, 122.0),
                CanvasItemRect::new("note", 40.0, 40.0, 220.0, 130.0),
                CanvasItemRect::new("title", 24.0, 252.0, 300.0, 40.0),
                CanvasItemRect::new("goal", 24.0, 304.0, 300.0, 16.0),
            ],
            selected: vec!["title".into()],
            past: Vec::new(),
        },
        window,
        cx,
    );
    let grid = kept("scene-grid", || false, window, cx);
    let gridded = *grid.read(cx);
    let (rects, selected, undoable) = {
        let scene = scene.read(cx);
        let undoable = !scene.past.is_empty();
        (scene.rects.clone(), scene.selected.clone(), undoable)
    };
    let title = rects.iter().find(|r| r.id == "title");
    let title = title.map_or(28.0, |r| r.h * 0.72);
    let violet = rgb(0x7c5cff);
    let (moved, ended, picked, undone) = (scene.clone(), scene.clone(), scene.clone(), scene);
    let designer = Canvas::new("designer", "Scene", (640.0, 360.0), rects)
        .fit()
        .snap(true)
        .grid(gridded.then_some(20.0))
        .on_items_change(move |rects, _, cx| {
            let rects = rects.to_vec();
            set(&moved, cx, |scene| scene.rects = rects)
        })
        .on_items_change_end(move |_, before, _, cx| {
            let before = before.to_vec();
            set(&ended, cx, |scene| scene.past.push(before))
        })
        .selected(selected)
        .on_selected_change(move |ids, _, cx| {
            let ids = ids.to_vec();
            set(&picked, cx, |scene| scene.selected = ids)
        })
        .item(
            CanvasItem::new("back", "Backdrop")
                .rounded(px(10.0))
                .bg(linear_gradient(
                    160.0,
                    linear_color_stop(rgb(0x1b1630), 0.0),
                    linear_color_stop(rgb(0x0b0a12), 0.7),
                )),
        )
        .item(
            CanvasItem::new("cam", "Camera")
                .rounded(px(14.0))
                .bg(violet),
        )
        .item(
            CanvasItem::new("note", "Note")
                .glass(cx.theme())
                .rounded(px(14.0))
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child("Drag me by here")
                .child(Input::new("note-text").w_full().default_value("Type in me")),
        )
        .item(
            CanvasItem::new("title", "Title")
                .flex()
                .items_center()
                .child(
                    div()
                        .text_size(px(title))
                        .line_height(px(title))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::white())
                        .child("Live in 5 minutes"),
                ),
        )
        .item(
            CanvasItem::new("goal", "Sub goal").child(
                div()
                    .size_full()
                    .rounded_full()
                    .bg(gpui::white().opacity(0.1))
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(0.6))
                            .rounded_full()
                            .bg(rgb(0x2bb3a3)),
                    ),
            ),
        );
    div()
        .w(px(760.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            row()
                .child(
                    Button::new("undo")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .disabled(!undoable)
                        .child("Undo")
                        .on_click(move |_, _, cx| {
                            set(&undone, cx, |scene| {
                                if let Some(before) = scene.past.pop() {
                                    scene.rects = before;
                                }
                            })
                        }),
                )
                .child(
                    Checkbox::new("scene-gridded")
                        .checked(gridded)
                        .child("Keep to a grid")
                        .on_change(move |to, _, cx| set(&grid, cx, |grid| *grid = to)),
                ),
        )
        .child(designer)
        .into_any_element()
}
