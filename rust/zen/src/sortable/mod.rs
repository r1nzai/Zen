//! Things put in order by dragging: Zen's Sortable, for lists, trees and table rows.

mod list;
mod tree_model;

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, ElementId, FocusHandle, Hsla, IntoElement,
    KeyDownEvent, Live, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, RenderOnce, Role,
    ScrollHandle, SharedString, StyleRefinement, Styled, Toggled, Window, div, fill, point,
    prelude::*, px, size, svg,
};

use crate::{
    ActiveLocale, ActiveTheme, Messages, TableRow, Tokens, css_shadow, ease, macros::styled_parent,
    styles::ring,
};
use tree_model::{Place, Slot, index_tree, insert_node, nearest_slot, remove_node, tree_slots};

pub use list::SortableList;
pub use tree_model::SortableNode;

/// How long the others take to glide out of the way, and a dropped one to its place.
const GLIDE_MS: f32 = 200.0;
const SETTLE_MS: f32 = 220.0;
const LINE_MS: f32 = 100.0;
/// Within this far of the view's edge, a drag scrolls it, faster nearer the edge.
const EDGE: Pixels = px(48.0);

type OnList = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type OnTree = Rc<dyn Fn(&[SortableNode], &mut Window, &mut App)>;
type Accepts = Rc<dyn Fn(&str, Option<&str>) -> bool>;

/// Puts `ids` in order by dragging, or from the keyboard: Space or Enter on a handle picks a thing
/// up, the arrows move it, Space or Enter drops it and Escape puts it back, each step announced.
/// `on_change` hears the new order; draw it from then on.
///
/// Put the things in a [`SortableList`], or make them a table's rows with [`Sortable::row`], each
/// with its [`Sortable::handle`] in it.
pub fn use_sortable<I: Into<SharedString>>(
    id: impl Into<ElementId>,
    ids: impl IntoIterator<Item = I>,
    on_change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Sortable {
    let ids = ids.into_iter().map(Into::into).collect();
    Sortable::new(id.into(), Order::List(ids, Rc::new(on_change)), window, cx)
}

/// Puts things in groups, and groups in groups, in order by dragging: one can go anywhere in its
/// group, into another, or under another thing. While dragging, a glowing line shows where it will
/// land, set in as deep as it'll go, and the group it would join is lit; dragging sideways goes a
/// level in or out. From the keyboard, Left and Right do.
///
/// `nodes` is the tree of ids. Show a row for each one shown, in order (see
/// [`flatten_tree`](crate::flatten_tree)): what's under a closed one isn't shown, and moves with
/// it.
pub fn use_sortable_tree(
    id: impl Into<ElementId>,
    nodes: impl IntoIterator<Item = SortableNode>,
    on_change: impl Fn(&[SortableNode], &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Sortable {
    let nodes = nodes.into_iter().collect();
    let order = Order::Tree(nodes, Rc::new(on_change));
    Sortable::new(id.into(), order, window, cx)
}

#[derive(Clone)]
enum Order {
    List(Vec<SharedString>, OnList),
    Tree(Vec<SortableNode>, OnTree),
}

impl Order {
    fn same(&self, other: &Order) -> bool {
        match (self, other) {
            (Order::List(a, _), Order::List(b, _)) => a == b,
            (Order::Tree(a, _), Order::Tree(b, _)) => a == b,
            _ => false,
        }
    }

    fn tell(&self, window: &mut Window, cx: &mut App) {
        match self {
            Order::List(ids, tell) => tell(ids, window, cx),
            Order::Tree(nodes, tell) => tell(nodes, window, cx),
        }
    }
}

/// See [`use_sortable`] and [`use_sortable_tree`].
#[derive(Clone)]
pub struct Sortable(Rc<RefCell<Inner>>);

struct Inner {
    id: ElementId,
    order: Order,
    accepts: Option<Accepts>,
    indent: Pixels,
    item_height: Option<Pixels>,
    scroll: Option<ScrollHandle>,
    names: HashMap<SharedString, SharedString>,
    handles: HashMap<SharedString, FocusHandle>,
    /// The rows shown as last laid out, in order, from the top of what they're in.
    rows: Vec<Seen>,
    origin: Point<Pixels>,
    drag: Option<Drag>,
    /// Picked up from the keyboard, and the order it was in before.
    lifted: Option<(SharedString, Order)>,
    /// Where the rows were on screen when the order changed, to move them from.
    flip: Option<HashMap<SharedString, Pixels>>,
    moving: HashMap<SharedString, Glide>,
    line: Option<LineGlide>,
    said: Option<(SharedString, SharedString)>,
}

#[derive(Clone)]
struct Seen {
    id: SharedString,
    top: Pixels,
    height: Pixels,
}

impl Seen {
    fn centre(&self) -> Pixels {
        self.top + self.height / 2.0
    }
}

struct Drag {
    id: SharedString,
    /// Where it was taken hold of, from the top of what the rows are in.
    start: Point<Pixels>,
    /// Where the pointer is now, in the window.
    pointer: Point<Pixels>,
    last_frame: Instant,
    plan: Plan,
}

enum Plan {
    List {
        from: usize,
        to: usize,
        /// The room the dragged one takes: its height and the gap after it.
        room: Pixels,
        centres: Vec<Pixels>,
    },
    Tree {
        tree: TreePlan,
        target: Option<Slot>,
    },
}

/// Where a node can go: the tree without it, the rows still shown, and every place allowed among
/// them.
struct TreePlan {
    /// The dragged row and those shown under it.
    carried: Vec<SharedString>,
    rows: Vec<Seen>,
    nodes: Vec<SortableNode>,
    node: SortableNode,
    slots: Vec<Slot>,
    depth: usize,
    place: Place,
}

/// A row moving to `to` from `from`, as an offset from its place.
#[derive(Clone, Copy)]
struct Glide {
    from: Pixels,
    to: Pixels,
    start: Instant,
    ms: f32,
}

impl Glide {
    fn at(&self, now: Instant) -> (Pixels, bool) {
        let t = now.saturating_duration_since(self.start).as_secs_f32() * 1000.0 / self.ms;
        if t >= 1.0 {
            return (self.to, false);
        }
        let way = self.to - self.from;
        (self.from + way * ease::out_soft()(t), true)
    }
}

/// The drop line, from the window's corner.
#[derive(Clone, Copy)]
struct LineGlide {
    from: Bounds<Pixels>,
    to: Bounds<Pixels>,
    start: Instant,
}

impl LineGlide {
    fn at(&self, now: Instant) -> (Bounds<Pixels>, bool) {
        let t = now.saturating_duration_since(self.start).as_secs_f32() * 1000.0 / LINE_MS;
        let e = ease::standard()(t.min(1.0));
        let mix = |a: Pixels, b: Pixels| a + (b - a) * e;
        let (a, b) = (self.from, self.to);
        let at = Bounds {
            origin: point(mix(a.origin.x, b.origin.x), mix(a.origin.y, b.origin.y)),
            size: size(mix(a.size.width, b.size.width), b.size.height),
        };
        (at, t < 1.0)
    }
}

/// How a row shows while it, or another, is moved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Look {
    pub dragged: bool,
    /// Under the dragged one, going along with it.
    pub carried: bool,
    pub lifted: bool,
    /// Where the dragged one would go.
    pub lit: bool,
}

impl Look {
    /// Over the other rows.
    pub fn above(self) -> bool {
        self.dragged || self.carried
    }
}

impl Sortable {
    fn new(id: ElementId, order: Order, window: &mut Window, cx: &mut App) -> Self {
        let first = order.clone();
        let sortable = window
            .use_keyed_state((id.clone(), "sortable"), cx, |_, _| {
                Sortable(Rc::new(RefCell::new(Inner {
                    id,
                    order: first,
                    accepts: None,
                    indent: px(24.0),
                    item_height: None,
                    scroll: None,
                    names: HashMap::new(),
                    handles: HashMap::new(),
                    rows: Vec::new(),
                    origin: Point::default(),
                    drag: None,
                    lifted: None,
                    flip: None,
                    moving: HashMap::new(),
                    line: None,
                    said: None,
                })))
            })
            .read(cx)
            .clone();
        sortable.0.borrow_mut().order = order;
        sortable
    }

    /// Which group takes which thing, in a tree: whether `parent` (`None`: the top) takes `id`.
    /// Unless given, everything goes anywhere.
    pub fn accepts(self, accepts: impl Fn(&str, Option<&str>) -> bool + 'static) -> Self {
        self.0.borrow_mut().accepts = Some(Rc::new(accepts));
        self
    }

    /// How far in a level of the tree is set, 24px unless given: the drop line is set in this far,
    /// and dragging this far sideways goes a level in or out.
    pub fn indent(self, indent: Pixels) -> Self {
        self.0.borrow_mut().indent = indent;
        self
    }

    /// For a list of which only the rows in view are rendered (see
    /// [`virtual_rows`](crate::virtual_rows)): how tall each is, any gap after it included. The
    /// drag then works from the ids instead of the rows on screen.
    pub fn item_height(self, height: Pixels) -> Self {
        self.0.borrow_mut().item_height = Some(height);
        self
    }

    /// What the rows scroll in, which a drag near its edge scrolls. A
    /// [`TableContainer`](crate::TableContainer) says so itself.
    pub fn scroll_in(self, scroll: &ScrollHandle) -> Self {
        self.0.borrow_mut().scroll = Some(scroll.clone());
        self
    }

    /// Names a thing without a handle, a group others go into, to say "2 of 3 in Food".
    pub fn name(&self, id: impl Into<SharedString>, name: impl Into<SharedString>) {
        self.0.borrow_mut().names.insert(id.into(), name.into());
    }

    /// The one being moved, by its handle or from the keyboard: keep it rendered in a list of
    /// which only the rows in view are.
    pub fn moved(&self) -> Option<SharedString> {
        let inner = self.0.borrow();
        let dragged = inner.drag.as_ref().map(|drag| drag.id.clone());
        dragged.or_else(|| inner.lifted.as_ref().map(|lifted| lifted.0.clone()))
    }

    /// What `id` is dragged by: a grip button. `label` names the thing ("Rent"); the button reads
    /// "Reorder Rent".
    pub fn handle(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> SortableHandle {
        let (id, label) = (id.into(), label.into());
        self.name(id.clone(), label.clone());
        SortableHandle {
            sortable: self.clone(),
            id,
            label,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Makes `row` the table row of `id`.
    pub fn row(&self, id: impl Into<SharedString>, mut row: TableRow) -> TableRow {
        row.sorting = Some((self.clone(), id.into()));
        row
    }

    pub(crate) fn is_active(&self) -> bool {
        let inner = self.0.borrow();
        inner.drag.is_some() || inner.flip.is_some() || !inner.moving.is_empty()
    }

    pub(crate) fn is_dragging(&self) -> bool {
        self.0.borrow().drag.is_some()
    }

    pub(crate) fn look(&self, id: &str) -> Look {
        let inner = self.0.borrow();
        let mut look = Look {
            lifted: inner.lifted.as_ref().is_some_and(|lifted| lifted.0 == id),
            ..Look::default()
        };
        if let Some(drag) = &inner.drag {
            look.dragged = drag.id == id;
            if let Plan::Tree { tree, target } = &drag.plan {
                look.carried = !look.dragged && tree.carried.iter().any(|c| c == id);
                let joins = target.as_ref().and_then(|slot| slot.place.parent.as_ref());
                look.lit = joins.is_some_and(|parent| parent == id);
            }
        }
        look
    }

    /// Notes where the rows are laid out now, before any are moved from there, and takes the drag
    /// on a frame. `origin` is the corner of what they're in, `view` the part of it that shows.
    pub(crate) fn follow(
        &self,
        rows: impl IntoIterator<Item = (SharedString, Bounds<Pixels>)>,
        origin: Point<Pixels>,
        view: Bounds<Pixels>,
        scroll: Option<&ScrollHandle>,
        window: &mut Window,
        cx: &App,
    ) {
        let now = cx.background_executor().now();
        let mut inner = self.0.borrow_mut();
        let inner = &mut *inner;
        inner.origin = origin;
        inner.rows = rows
            .into_iter()
            .map(|(id, bounds)| Seen {
                id,
                top: bounds.top() - origin.y,
                height: bounds.size.height,
            })
            .collect();
        if let Some(was) = inner.flip.take() {
            inner.moving.clear();
            for row in inner.rows.iter().filter(|_| !cx.reduce_motion()) {
                let from = was.get(&row.id).map_or(px(0.0), |was| *was - row.top);
                if from != px(0.0) {
                    let glide = Glide {
                        from,
                        to: px(0.0),
                        start: now,
                        ms: SETTLE_MS,
                    };
                    inner.moving.insert(row.id.clone(), glide);
                }
            }
        }
        let scroll = scroll.or(inner.scroll.as_ref()).cloned();
        if let (Some(drag), Some(scroll)) = (&mut inner.drag, scroll) {
            let box_ = scroll.bounds();
            let y = drag.pointer.y;
            let (top, bottom) = (box_.top() + EDGE, box_.bottom() - EDGE);
            let speed = (y - bottom).max(px(0.0)) - (top - y).max(px(0.0));
            // A third of the way in each 60th of a second.
            let frames = now.saturating_duration_since(drag.last_frame);
            let frames = frames.min(Duration::from_millis(50)).as_secs_f32() * 60.0;
            drag.last_frame = now;
            if speed != px(0.0) {
                let mut to = scroll.offset();
                let least = -scroll.max_offset().y;
                to.y = (to.y - speed / 3.0 * frames).clamp(least, px(0.0));
                if to != scroll.offset() {
                    scroll.set_offset(to);
                }
                window.request_animation_frame();
            }
        }
        inner.aim(view, now);
    }

    /// How far a row is from its place.
    pub(crate) fn offset(&self, id: &str, window: &mut Window, cx: &App) -> Pixels {
        let now = cx.background_executor().now();
        let mut inner = self.0.borrow_mut();
        let inner = &mut *inner;
        let none = px(0.0);
        if let Some(drag) = &inner.drag {
            let carried = match &drag.plan {
                Plan::List { .. } => drag.id == id,
                Plan::Tree { tree, .. } => tree.carried.iter().any(|c| c == id),
            };
            if carried {
                return drag.pointer.y - inner.origin.y - drag.start.y;
            }
            let to = inner.room_for(id);
            let was = inner.moving.get(id).map_or(none, |glide| glide.at(now).0);
            let still = cx.reduce_motion();
            let glide = inner.moving.entry(id.to_string().into());
            let glide = glide.or_insert(Glide {
                from: none,
                to: none,
                start: now,
                ms: GLIDE_MS,
            });
            if glide.to != to {
                *glide = Glide {
                    from: if still { to } else { was },
                    to,
                    start: now,
                    ms: GLIDE_MS,
                };
            }
        }
        let Some(glide) = inner.moving.get(id) else {
            return none;
        };
        let (at, going) = glide.at(now);
        if going {
            window.request_animation_frame();
        } else if inner.drag.is_none() {
            inner.moving.remove(id);
        }
        at
    }

    /// Draws the line where the dragged one will land, over the rows.
    pub(crate) fn paint_line(&self, window: &mut Window, cx: &App) {
        let Some(line) = self.0.borrow().line else {
            return;
        };
        let t = &cx.theme().tokens;
        let (at, going) = line.at(cx.background_executor().now());
        if going {
            window.request_animation_frame();
        }
        let (primary, round) = (t.primary.color(1.0), px(1.0));
        let glow = t.glow.color(0.9 * t.glow_k());
        window.paint_layer(|window| {
            let shadow = css_shadow(glow, 0.0, 0.0, 10.0, 0.0, false);
            window.paint_drop_shadows(at, gpui::Corners::all(round), &[shadow]);
            window.paint_quad(fill(at, primary).corner_radii(round));
            let dot = Bounds::new(at.origin - point(px(4.0), px(3.0)), size(px(8.0), px(8.0)));
            window.paint_quad(
                fill(dot, t.background.color(1.0))
                    .corner_radii(px(4.0))
                    .border_widths(px(2.0))
                    .border_color(primary),
            );
        });
    }

    /// Follows the pointer while something is dragged: call it as what the rows are in paints.
    pub(crate) fn listen(&self, window: &mut Window) {
        if !self.is_dragging() {
            return;
        }
        window.set_window_cursor_style(CursorStyle::ClosedHand);
        let sortable = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            if event.pressed_button != Some(MouseButton::Left) {
                // Let go where it wasn't heard.
                sortable.drop(window, cx);
            } else if let Some(drag) = &mut sortable.0.borrow_mut().drag {
                drag.pointer = event.position;
                window.refresh();
            }
        });
        let sortable = self.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                sortable.drop(window, cx);
            }
        });
    }

    fn grab(&self, id: &SharedString, at: Point<Pixels>, window: &mut Window, cx: &App) {
        let mut inner = self.0.borrow_mut();
        let inner = &mut *inner;
        if inner.lifted.is_some() || inner.drag.is_some() {
            return;
        }
        let Some(row) = inner.rows.iter().position(|row| row.id == *id) else {
            return;
        };
        let plan = match &inner.order {
            Order::List(ids, _) => {
                let Some(from) = ids.iter().position(|i| i == id) else {
                    return;
                };
                let rows = &inner.rows;
                let gap = match rows.as_slice() {
                    [a, b, ..] => b.top - a.top - a.height,
                    _ => px(0.0),
                };
                Plan::List {
                    from,
                    to: from,
                    room: inner.item_height.unwrap_or(rows[row].height + gap),
                    centres: rows.iter().map(Seen::centre).collect(),
                }
            }
            Order::Tree(nodes, _) => {
                let Some(tree) = inner.plan(nodes, id) else {
                    return;
                };
                Plan::Tree { tree, target: None }
            }
        };
        inner.moving.clear();
        inner.drag = Some(Drag {
            id: id.clone(),
            start: at - inner.origin,
            pointer: at,
            last_frame: cx.background_executor().now(),
            plan,
        });
        window.refresh();
    }

    fn drop(&self, window: &mut Window, cx: &mut App) {
        let now = cx.background_executor().now();
        let next = {
            let mut inner = self.0.borrow_mut();
            let inner = &mut *inner;
            if inner.drag.is_none() {
                return;
            }
            inner.flip = Some(inner.on_screen(now));
            inner.line = None;
            let Some(drag) = inner.drag.take() else {
                return;
            };
            match (drag.plan, &inner.order) {
                (Plan::List { from, to, .. }, Order::List(ids, tell)) if from != to => {
                    let mut ids = ids.clone();
                    let moved = ids.remove(from);
                    ids.insert(to, moved);
                    Some(Order::List(ids, tell.clone()))
                }
                (Plan::Tree { mut tree, target }, Order::Tree(_, tell)) => {
                    let target = target.filter(|slot| slot.place != tree.place);
                    target.map(|slot| {
                        insert_node(&mut tree.nodes, &slot.place, tree.node);
                        Order::Tree(tree.nodes, tell.clone())
                    })
                }
                _ => None,
            }
        };
        if let Some(next) = next {
            next.tell(window, cx);
        }
        window.refresh();
    }

    /// Tells the new order, the rows moving to their places from where they are.
    fn change(&self, next: Order, window: &mut Window, cx: &mut App) {
        let now = cx.background_executor().now();
        {
            let mut inner = self.0.borrow_mut();
            inner.flip = Some(inner.on_screen(now));
        }
        next.tell(window, cx);
        window.refresh();
    }

    fn key(&self, id: &SharedString, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let m = cx.locale().messages;
        let key = event.keystroke.key.as_str();
        let (order, lifted, name) = {
            let inner = self.0.borrow();
            if inner.drag.is_some() {
                return;
            }
            let name = inner.names.get(id).cloned().unwrap_or_default();
            (inner.order.clone(), inner.lifted.clone(), name)
        };
        window.refresh();
        let say = |text: String| {
            self.0.borrow_mut().said = Some((id.clone(), text.into()));
        };
        let mine = lifted.as_ref().is_some_and(|lifted| lifted.0 == *id);
        match key {
            "space" | "enter" => {
                cx.stop_propagation();
                let Some(place) = self.0.borrow().place_text(&order, id, &*m) else {
                    return;
                };
                if mine {
                    self.0.borrow_mut().lifted = None;
                    say(m.dropped(&name, &place));
                } else if lifted.is_none() {
                    self.0.borrow_mut().lifted = Some((id.clone(), order));
                    say(m.picked_up(&name, &place));
                }
            }
            "escape" if mine => {
                cx.stop_propagation();
                let Some((_, back)) = lifted else {
                    return;
                };
                let place = {
                    let mut inner = self.0.borrow_mut();
                    inner.lifted = None;
                    inner.place_text(&back, id, &*m)
                };
                say(m.put_back(&name, place.as_deref()));
                if !back.same(&order) {
                    self.change(back, window, cx);
                }
            }
            "up" | "down" | "left" | "right" if mine => {
                cx.stop_propagation();
                let next = self.0.borrow().step(id, key);
                let Some(next) = next else {
                    return;
                };
                let place = self.0.borrow().place_text(&next, id, &*m);
                say(m.moved_to(&name, &place.unwrap_or_default()));
                self.change(next, window, cx);
            }
            _ => {}
        }
    }
}

impl Inner {
    /// Where each row is on screen, any offset included, from the top of what they're in.
    fn on_screen(&self, now: Instant) -> HashMap<SharedString, Pixels> {
        let dragged = self.drag.as_ref().map(|drag| {
            let by = drag.pointer.y - self.origin.y - drag.start.y;
            let ids = match &drag.plan {
                Plan::List { .. } => std::slice::from_ref(&drag.id),
                Plan::Tree { tree, .. } => &tree.carried,
            };
            (ids, by)
        });
        let rows = self.rows.iter().map(|row| {
            let by = match &dragged {
                Some((ids, by)) if ids.contains(&row.id) => *by,
                _ => {
                    let glide = self.moving.get(&row.id);
                    glide.map_or(px(0.0), |glide| glide.at(now).0)
                }
            };
            (row.id.clone(), row.top + by)
        });
        rows.collect()
    }

    /// Where the dragged one would go now.
    fn aim(&mut self, view: Bounds<Pixels>, now: Instant) {
        let Some(drag) = &mut self.drag else {
            return;
        };
        let by = drag.pointer - self.origin - drag.start;
        match &mut drag.plan {
            Plan::List {
                from,
                to,
                room,
                centres,
            } => {
                let Order::List(ids, _) = &self.order else {
                    return;
                };
                if self.item_height.is_some() {
                    let steps = (by.y / *room).trunc() as isize;
                    let last = ids.len().saturating_sub(1);
                    *to = from.saturating_add_signed(steps).min(last);
                } else {
                    let centre = centres[*from] + by.y;
                    let mut at = *from;
                    while at + 1 < centres.len() && centre > centres[at + 1] {
                        at += 1;
                    }
                    while at > 0 && centre < centres[at - 1] {
                        at -= 1;
                    }
                    *to = at;
                }
            }
            Plan::Tree { tree, target } => {
                let pointer = drag.pointer.y - self.origin.y;
                let gap = tree.rows.iter().filter(|r| r.centre() < pointer).count();
                let depth = tree.depth as isize + (by.x / self.indent).round() as isize;
                *target = nearest_slot(&tree.slots, gap, depth).cloned();
                self.line = target.as_ref().map(|slot| {
                    let edge = match tree.rows.get(slot.gap) {
                        Some(row) => row.top,
                        None => tree.rows.last().map_or(px(0.0), |r| r.top + r.height),
                    };
                    let inset = self.indent * slot.depth as f32 + px(8.0);
                    let width = view.size.width - inset - px(8.0);
                    let to = Bounds {
                        origin: point(view.left() + inset, self.origin.y + edge - px(1.0)),
                        size: size(width.max(px(0.0)), px(2.0)),
                    };
                    match self.line {
                        None => LineGlide {
                            from: to,
                            to,
                            start: now,
                        },
                        Some(line) if line.to == to => line,
                        Some(line) => LineGlide {
                            from: line.at(now).0,
                            to,
                            start: now,
                        },
                    }
                });
            }
        }
    }

    /// How far a row stands aside for the dragged one.
    fn room_for(&self, id: &str) -> Pixels {
        let none = px(0.0);
        let Some(Plan::List { from, to, room, .. }) = self.drag.as_ref().map(|drag| &drag.plan)
        else {
            return none;
        };
        let Order::List(ids, _) = &self.order else {
            return none;
        };
        match ids.iter().position(|i| i == id) {
            Some(i) if *from < i && i <= *to => -*room,
            Some(i) if *to <= i && i < *from => *room,
            _ => none,
        }
    }

    fn plan(&self, nodes: &[SortableNode], id: &SharedString) -> Option<TreePlan> {
        let info = index_tree(nodes);
        let own = info.get(id)?.clone();
        let from = self.rows.iter().position(|row| row.id == *id)?;
        // It carries the rows shown under it.
        let under = self.rows[from + 1..]
            .iter()
            .take_while(|row| info.get(&row.id).is_some_and(|i| i.depth > own.depth));
        let end = from + 1 + under.count();
        let mut rows = self.rows.clone();
        let carried = rows.drain(from..end).map(|row| row.id).collect();
        let mut rest = nodes.to_vec();
        let node = remove_node(&mut rest, id)?;
        let ids: Vec<_> = rows.iter().map(|row| row.id.clone()).collect();
        let accepts = self.accepts.clone();
        let slots = tree_slots(&rest, &ids, |parent| {
            accepts.as_ref().is_none_or(|accepts| accepts(id, parent))
        });
        Some(TreePlan {
            carried,
            rows,
            nodes: rest,
            node,
            slots,
            depth: own.depth,
            place: Place {
                parent: own.parent,
                index: own.position - 1,
            },
        })
    }

    /// The order with the lifted one a step on, by an arrow key.
    fn step(&self, id: &SharedString, key: &str) -> Option<Order> {
        match &self.order {
            Order::List(ids, tell) => {
                let at = ids.iter().position(|i| i == id)?;
                let to = match key {
                    "up" => at.checked_sub(1)?,
                    "down" => Some(at + 1).filter(|&to| to < ids.len())?,
                    _ => return None,
                };
                let mut ids = ids.clone();
                ids.swap(at, to);
                Some(Order::List(ids, tell.clone()))
            }
            Order::Tree(nodes, tell) => {
                let mut plan = self.plan(nodes, id)?;
                let here = plan.slots.iter().find(|slot| slot.place == plan.place)?;
                let to = match key {
                    "left" | "right" => {
                        let depth = if key == "right" {
                            here.depth + 1
                        } else {
                            here.depth.checked_sub(1)?
                        };
                        let mut slots = plan.slots.iter();
                        slots.find(|slot| slot.gap == here.gap && slot.depth == depth)
                    }
                    _ => {
                        // The nearest gap that way with a place in it, as near this depth as it
                        // allows.
                        let gaps = plan.slots.iter().map(|slot| slot.gap);
                        let gap = if key == "up" {
                            gaps.filter(|&gap| gap < here.gap).max()
                        } else {
                            gaps.filter(|&gap| gap > here.gap).min()
                        };
                        nearest_slot(&plan.slots, gap?, here.depth as isize)
                    }
                }?
                .place
                .clone();
                insert_node(&mut plan.nodes, &to, plan.node);
                Some(Order::Tree(plan.nodes, tell.clone()))
            }
        }
    }

    /// "2 of 5", or "2 of 3 in Food".
    fn place_text(&self, order: &Order, id: &SharedString, m: &dyn Messages) -> Option<String> {
        match order {
            Order::List(ids, _) => {
                let at = ids.iter().position(|i| i == id)?;
                Some(m.place(at as i64 + 1, ids.len() as i64))
            }
            Order::Tree(nodes, _) => {
                let info = index_tree(nodes).remove(id)?;
                let (at, of) = (info.position as i64, info.siblings as i64);
                let group = info.parent.and_then(|parent| self.names.get(&parent));
                Some(match group {
                    Some(group) => m.place_in(at, of, group),
                    None => m.place(at, of),
                })
            }
        }
    }
}

/// See [`Sortable::handle`].
#[derive(IntoElement)]
pub struct SortableHandle {
    sortable: Sortable,
    id: SharedString,
    label: SharedString,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

styled_parent!(SortableHandle);

const GRIP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="currentColor"><circle cx="5.5" cy="4" r="1.25"/><circle cx="10.5" cy="4" r="1.25"/><circle cx="5.5" cy="8" r="1.25"/><circle cx="10.5" cy="8" r="1.25"/><circle cx="5.5" cy="12" r="1.25"/><circle cx="10.5" cy="12" r="1.25"/></svg>"#;

impl RenderOnce for SortableHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let (list, focus, said) = {
            let mut inner = self.sortable.0.borrow_mut();
            let focus = inner.handles.entry(self.id.clone());
            let focus = focus.or_insert_with(|| cx.focus_handle().tab_stop(true));
            let focus = focus.clone();
            let said = inner.said.clone().filter(|said| said.0 == self.id);
            (inner.id.clone(), focus, said)
        };
        let focus_visible = focus.is_focused(window) && window.last_input_was_keyboard();
        let lifted = self.sortable.look(&self.id).lifted;
        let foreground = t.foreground.color(1.0);
        let (grabs, keys) = (self.sortable.clone(), self.sortable);
        let (grabbed, held) = (self.id.clone(), focus.clone());
        let id = ElementId::from((list, self.id.clone()));
        let own = self.id;
        let mut handle = div()
            .id(id.clone())
            .role(Role::Button)
            .aria_label(m.reorder(&self.label))
            .aria_toggled(if lifted {
                Toggled::True
            } else {
                Toggled::False
            })
            .track_focus(&focus)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(32.0))
            .rounded(px(t.radius - 2.0))
            .text_color(t.muted_foreground.color(1.0))
            .cursor(CursorStyle::OpenHand)
            .hover(move |s| s.text_color(foreground))
            .when(focus_visible, |handle| handle.shadow(vec![ring(&t)]))
            .drag_by_touch()
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                cx.stop_propagation();
                held.focus(window, cx);
                grabs.grab(&grabbed, event.position, window, cx);
            })
            .on_key_down(move |event, window, cx| keys.key(&own, event, window, cx));
        handle.style().refine(&self.style);
        let handle = if self.children.is_empty() {
            handle.child(svg().data(GRIP.as_bytes()).size(px(16.0)).flex_none())
        } else {
            handle.children(self.children)
        };
        // What has just happened to it, for a screen reader.
        handle.when_some(said, |handle, said| {
            handle.child(
                div()
                    .id((id, "said"))
                    .role(Role::Label)
                    .aria_live(Live::Assertive)
                    .aria_label(said.1)
                    .absolute()
                    .size_0(),
            )
        })
    }
}

/// A picked-up thing's outline.
fn lifted_ring(t: &Tokens) -> Hsla {
    t.primary.color(0.6)
}
