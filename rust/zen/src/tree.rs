//! Nested items as rows that open and close: Zen's Tree, in a Table.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Instant,
};

use gpui::{
    App, CursorStyle, ElementId, FocusHandle, IntoElement, KeyDownEvent, Pixels, Role,
    SharedString, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, TableCell, TableRow, animated_value, ease,
    styles::transition,
};

const OPEN_MS: f32 = 260.0;
const CLOSE_MS: f32 = 220.0;
/// When an opened row's divider starts to show, and how long it takes.
const LINE_AFTER_MS: f32 = 320.0;
const LINE_MS: f32 = 200.0;

/// One row shown of a tree.
#[derive(Clone, Debug)]
pub struct TreeRowData<'a, T> {
    pub item: &'a T,
    pub key: SharedString,
    /// 0 for top-level rows.
    pub depth: usize,
    pub parent: Option<SharedString>,
    pub has_children: bool,
    pub expanded: bool,
    /// Its place among its siblings, from 1, and how many there are.
    pub position: usize,
    pub siblings: usize,
}

/// A tree's rows to show, in order: a row's children follow it while it's expanded.
pub fn flatten_tree<'a, T>(
    items: &'a [T],
    key: &dyn Fn(&T) -> SharedString,
    children: &dyn Fn(&'a T) -> &'a [T],
    is_expanded: &dyn Fn(&str) -> bool,
) -> Vec<TreeRowData<'a, T>> {
    fn walk<'a, T>(
        list: &'a [T],
        depth: usize,
        parent: Option<&SharedString>,
        read: (
            &dyn Fn(&T) -> SharedString,
            &dyn Fn(&'a T) -> &'a [T],
            &dyn Fn(&str) -> bool,
        ),
        out: &mut Vec<TreeRowData<'a, T>>,
    ) {
        for (i, item) in list.iter().enumerate() {
            let key = (read.0)(item);
            let children = (read.1)(item);
            let expanded = !children.is_empty() && (read.2)(&key);
            out.push(TreeRowData {
                item,
                key: key.clone(),
                depth,
                parent: parent.cloned(),
                has_children: !children.is_empty(),
                expanded,
                position: i + 1,
                siblings: list.len(),
            });
            if expanded {
                walk(children, depth + 1, Some(&key), read, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(items, 0, None, (key, children, is_expanded), &mut out);
    out
}

#[derive(Clone, Copy, Debug)]
pub struct TreeOptions {
    /// Whether rows start open.
    pub expanded: bool,
    pub row_height: Pixels,
    /// How far in each level is.
    pub indent: Pixels,
}

impl Default for TreeOptions {
    fn default() -> Self {
        Self {
            expanded: true,
            row_height: px(36.0),
            indent: px(20.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Open,
    Close,
}

struct Moving {
    key: SharedString,
    way: Way,
    start: Instant,
}

#[derive(Default)]
struct State {
    /// Rows that aren't as they started.
    toggled: HashSet<SharedString>,
    /// Groups opening and closing, in the order they started.
    moving: Vec<Moving>,
    /// The row the tree's one tab stop is on: the last one focused.
    current: Option<SharedString>,
    handles: HashMap<SharedString, FocusHandle>,
}

impl State {
    fn way(&self, key: &str) -> Option<Way> {
        self.moving.iter().find(|m| m.key == key).map(|m| m.way)
    }

    fn start(&mut self, key: &SharedString, way: Way, now: Instant) {
        self.moving.retain(|m| m.key != *key);
        self.moving.push(Moving {
            key: key.clone(),
            way,
            start: now,
        });
    }

    fn flip(&mut self, key: &SharedString) {
        if !self.toggled.remove(key) {
            self.toggled.insert(key.clone());
        }
    }
}

/// Nested `items` as a table's rows, which open and close smoothly: `key` tells them apart and
/// `children` gives those under one. Put its rows in a [`Table`](crate::Table): the tree is one
/// tab stop, whose rows the keyboard moves between. Up and Down go row to row, Home and End to the
/// first and last, Right opens a row (or goes to its first child), Left closes it (or goes to its
/// parent).
///
/// ```ignore
/// let tree = use_tree("plan", &items, |i| i.id.clone(), |i| &i.children, TreeOptions::default(), window, cx);
/// Table::new("plan").rows(tree.rows.iter().map(|row| {
///     tree.row(row)
///         .cell(tree.label(row, row.item.name.clone(), window, cx))
///         .cell(tree.cell(row).numeric().child(row.item.amount.clone()))
/// }))
/// ```
pub fn use_tree<'a, T>(
    id: impl Into<ElementId>,
    items: &'a [T],
    key: impl Fn(&T) -> SharedString,
    children: impl Fn(&'a T) -> &'a [T],
    options: TreeOptions,
    window: &mut Window,
    cx: &mut App,
) -> Tree<'a, T> {
    let id = id.into();
    let state = window
        .use_keyed_state((id.clone(), "tree"), cx, |_, _| {
            Rc::new(RefCell::new(State::default()))
        })
        .read(cx)
        .clone();
    let now = cx.background_executor().now();
    {
        let mut state = state.borrow_mut();
        let state = &mut *state;
        let mut closed = Vec::new();
        state.moving.retain(|m| {
            let ms = now.saturating_duration_since(m.start).as_secs_f32() * 1000.0;
            let done = match m.way {
                Way::Open => ms >= LINE_AFTER_MS + LINE_MS,
                Way::Close => ms >= CLOSE_MS,
            };
            if done && m.way == Way::Close {
                closed.push(m.key.clone());
            }
            !done
        });
        for key in &closed {
            state.flip(key);
        }
        if !state.moving.is_empty() {
            window.request_animation_frame();
        }
    }
    let rows = {
        let state = state.borrow();
        let expanded = |key: &str| state.toggled.contains(key) != options.expanded;
        flatten_tree(items, &key, &children, &expanded)
    };
    let every = flatten_tree(items, &key, &children, &|_| true);
    let parents = every.into_iter().filter(|row| row.has_children);
    let parents = parents.map(|row| row.key).collect();
    {
        let mut state = state.borrow_mut();
        for row in &rows {
            state
                .handles
                .entry(row.key.clone())
                .or_insert_with(|| cx.focus_handle());
        }
        let handles = &state.handles;
        let focused = rows
            .iter()
            .find(|row| handles[&row.key].is_focused(window))
            .map(|row| row.key.clone());
        if focused.is_some() {
            state.current = focused;
        }
        let kept = state.current.take();
        state.current = kept
            .filter(|key| rows.iter().any(|row| row.key == *key))
            .or_else(|| rows.first().map(|row| row.key.clone()));
    }
    Tree {
        id,
        rows,
        parents,
        options,
        state,
        now,
    }
}

/// See [`use_tree`].
pub struct Tree<'a, T> {
    id: ElementId,
    /// The rows to show.
    pub rows: Vec<TreeRowData<'a, T>>,
    parents: Vec<SharedString>,
    options: TreeOptions,
    state: Rc<RefCell<State>>,
    now: Instant,
}

/// What opening or closing something does, to call from a click.
type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// How a row looks as a group over it opens or closes.
#[derive(Clone, Copy)]
pub(crate) struct Fold {
    pub height: Pixels,
    pub opacity: f32,
    /// How much of its divider shows.
    pub line: f32,
    pub moving: bool,
}

impl<T> Tree<'_, T> {
    fn is_open(&self, row: &TreeRowData<T>) -> bool {
        row.expanded && self.state.borrow().way(&row.key) != Some(Way::Close)
    }

    /// Opens or closes a row, its children growing in or shrinking away.
    pub fn toggle(&self, row: &TreeRowData<T>) -> Act {
        let (state, key, expanded) = (self.state.clone(), row.key.clone(), row.expanded);
        Rc::new(move |window, cx| {
            let now = cx.background_executor().now();
            let mut state = state.borrow_mut();
            if state.way(&key) == Some(Way::Close) {
                // Opened again while still closing: it stays, and the rows grow back.
                state.start(&key, Way::Open, now);
            } else if cx.reduce_motion() {
                state.flip(&key);
            } else if expanded {
                state.start(&key, Way::Close, now);
            } else {
                state.start(&key, Way::Open, now);
                state.flip(&key);
            }
            window.refresh();
        })
    }

    /// Opens every row that has children, or closes them all.
    pub fn set_all(&self, expanded: bool) -> Act {
        let (state, start) = (self.state.clone(), self.options.expanded);
        let parents = self.parents.clone();
        Rc::new(move |window, _| {
            let mut state = state.borrow_mut();
            state.moving.clear();
            state.toggled = if expanded == start {
                HashSet::new()
            } else {
                parents.iter().cloned().collect()
            };
            window.refresh();
        })
    }

    fn fold(&self, row: &TreeRowData<T>) -> Fold {
        let height = self.options.row_height - px(1.0);
        let mut fold = Fold {
            height,
            opacity: 1.0,
            line: 1.0,
            moving: false,
        };
        let state = self.state.borrow();
        let over = |key: &SharedString| {
            let mut at = row.parent.clone();
            while let Some(parent) = at {
                if parent == *key {
                    return true;
                }
                let next = self.rows.iter().find(|row| row.key == parent);
                at = next.and_then(|row| row.parent.clone());
            }
            false
        };
        for moving in state.moving.iter().filter(|m| over(&m.key)) {
            let ms = self.now.saturating_duration_since(moving.start);
            let ms = ms.as_secs_f32() * 1000.0;
            match moving.way {
                // The first to close over it: its shrink began with that.
                Way::Close => {
                    let ease = ease::standard();
                    let t = (ms / CLOSE_MS).min(1.0);
                    return Fold {
                        height: height * (1.0 - ease(t)),
                        opacity: 1.0 - ease((t / 0.4).min(1.0)),
                        line: 1.0 - ease::css()((ms / LINE_MS).min(1.0)),
                        moving: true,
                    };
                }
                Way::Open => {
                    let ease = ease::out_soft();
                    let t = (ms / OPEN_MS).min(1.0);
                    let line = ((ms - LINE_AFTER_MS) / LINE_MS).clamp(0.0, 1.0);
                    fold = Fold {
                        height: height * ease(t),
                        opacity: ease(((t - 0.6) / 0.4).max(0.0)),
                        line: ease::css()(line),
                        moving: true,
                    };
                }
            }
        }
        fold
    }

    /// A row of the table: what's in it opens and closes with the groups it's in, and the keyboard
    /// moves from it.
    pub fn row(&self, row: &TreeRowData<T>) -> TableRow {
        let i = self.rows.iter().position(|r| r.key == row.key).unwrap_or(0);
        let state = self.state.borrow();
        let handle = |row: &TreeRowData<T>| state.handles.get(&row.key).cloned();
        let near = |i: Option<usize>| i.and_then(|i| self.rows.get(i)).and_then(handle);
        let parent = self
            .rows
            .iter()
            .find(|r| Some(&r.key) == row.parent.as_ref());
        let parent = parent.and_then(handle);
        let (next, previous) = (near(Some(i + 1)), near(i.checked_sub(1)));
        let (first, last) = (near(Some(0)), near(self.rows.len().checked_sub(1)));
        let open = self.is_open(row);
        let has_children = row.has_children;
        let toggle = self.toggle(row);
        let own = handle(row);
        let on_key = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            // Keys pressed in its cells are theirs.
            if !own.as_ref().is_some_and(|own| own.is_focused(window)) {
                return;
            }
            let to = match event.keystroke.key.as_str() {
                "down" => &next,
                "up" => &previous,
                "home" => &first,
                "end" => &last,
                "right" if has_children && open => &next,
                "left" if !open => &parent,
                "right" if has_children => {
                    toggle(window, cx);
                    &None
                }
                "left" => {
                    toggle(window, cx);
                    &None
                }
                _ => return,
            };
            cx.stop_propagation();
            if let Some(to) = to {
                to.focus(window, cx);
                window.refresh();
            }
        };
        let stop = state.current.as_ref() == Some(&row.key);
        let fold = self.fold(row);
        let focus = handle(row).map(|handle| handle.tab_stop(stop).tab_index(0));
        let (level, position, siblings) = (row.depth + 1, row.position, row.siblings);
        let mut table_row = TableRow::new(row.key.clone());
        table_row.folding = fold.moving;
        table_row.line = fold.line;
        table_row.focus = focus;
        table_row.tree = true;
        table_row.shell = Some(Box::new(move |shell| {
            shell
                .aria_level(level)
                .aria_position_in_set(position)
                .aria_size_of_set(siblings)
                .when(has_children, |shell| shell.aria_expanded(open))
                .on_key_down(on_key)
        }));
        table_row
    }

    /// A cell in a tree's row.
    pub fn cell(&self, row: &TreeRowData<T>) -> TableCell {
        let mut cell = TableCell::new().py_0().whitespace_nowrap();
        cell.fold = Some(self.fold(row));
        cell
    }

    /// The first cell of a tree's row: set in by its depth, with what opens and closes it.
    pub fn label(
        &self,
        row: &TreeRowData<T>,
        content: impl IntoElement,
        window: &mut Window,
        cx: &mut App,
    ) -> TableCell {
        let t = cx.theme().tokens;
        let toggle = if row.has_children {
            let open = self.is_open(row);
            let turn = if open { 90.0 } else { 0.0 };
            let id = ElementId::from((self.id.clone(), row.key.clone()));
            let turn_id = (id.clone(), "turn");
            let turn = animated_value(turn_id, turn, turn, 200, ease::out(), window, cx);
            let m = cx.locale().messages;
            let (foreground, tint) = (t.foreground.color(1.0), t.tint.color(0.08));
            let on_click = self.toggle(row);
            transition(div().id(id), 150)
                .role(Role::Button)
                .aria_label(if open { m.collapse() } else { m.expand() })
                .aria_expanded(open)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .ml(px(-4.0))
                .size(px(24.0))
                .rounded(px(t.radius - 2.0))
                .text_color(t.muted_foreground.color(1.0))
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| s.bg(tint).text_color(foreground))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    on_click(window, cx)
                })
                .child(Icon::new(IconName::ChevronRightMicro).turn(turn))
                .into_any_element()
        } else {
            div()
                .flex_none()
                .ml(px(-4.0))
                .w(px(24.0))
                .into_any_element()
        };
        self.cell(row).child(
            div()
                .flex()
                .min_w_0()
                .flex_1()
                .items_center()
                .gap(px(4.0))
                .pl(self.options.indent * row.depth as f32)
                .child(toggle)
                .child(content),
        )
    }
}
