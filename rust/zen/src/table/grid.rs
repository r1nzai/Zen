//! Lays a table out and paints it, its sticky parts over the rest.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, AvailableSpace, BackdropStyle, Background, BorderStyle, Bounds, Corners,
    Display, Element, ElementId, FlexDirection, FocusHandle, GlobalElementId, Hitbox,
    HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayerEffects, LayoutId, Length, Painted,
    Pixels, Point, Refineable, Role, SharedString, Stateful, Style, StyleRefinement, Window, fill,
    linear_color_stop, linear_gradient, outline, point, prelude::*, px, relative,
};

use super::{
    Part,
    container::View,
    swipe::{Actions, shown},
};
use crate::{ActiveTheme, Motion, Pose, Sortable, ease, sortable::Look};

const MOVE_MS: f32 = 320.0;
const ENTER_MS: f32 = 260.0;
const LEAVE_MS: f32 = 220.0;
/// Rows passing under the header or footer fade into it over this much.
const BAND: Pixels = px(28.0);
/// The frost over them: glass-blur's.
const BLUR: Pixels = px(18.0);
const SATURATION: f32 = 1.4;
const FROST: f32 = 0.6;

/// How a row is filled.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Flow {
    Cells,
    /// One cell across the table, which takes no part in sizing the columns.
    Across,
    Spacer(Pixels),
}

pub(super) struct Row {
    pub id: ElementId,
    pub part: Part,
    pub flow: Flow,
    pub shell: Option<Stateful<gpui::Div>>,
    pub cells: Vec<Cell>,
    pub selected: bool,
    /// At the foot of the panel, whose corners it has.
    pub last: bool,
    pub tree: bool,
    /// Opening or closing, in a tree, which moves its own rows.
    pub folding: bool,
    /// How much of its divider shows.
    pub line: f32,
    pub focus: Option<FocusHandle>,
    pub sorting: Option<Sorting>,
    pub actions: Option<Actions>,
}

/// A row put in order by dragging: by what, its id in that, and how it shows now.
type Sorting = (Sortable, SharedString, Look);

pub(super) struct Cell {
    pub child: Option<AnyElement>,
    pub span: usize,
    pub width: Option<Pixels>,
    pub sticky: bool,
}

/// A column's narrowest and widest content, and the width it asked for.
#[derive(Clone, Copy, Default)]
struct Column {
    min: Pixels,
    max: Pixels,
    fixed: Option<Pixels>,
}

impl Column {
    /// The flex item with which a row shares its room out as a table does. With room to spare,
    /// the columns that asked for no width share it by their widest content; short of it, they
    /// give way by how much narrower they can get.
    fn flex(columns: &[Column]) -> Style {
        // Flex factors that add up to less than 1 don't share out all the room.
        const WHOLE: f32 = 1000.0;
        let (mut basis, mut min, mut grow, mut give) = (px(0.0), px(0.0), px(0.0), px(0.0));
        for column in columns {
            let width = column.fixed.map_or(column.max, |w| w.max(column.min));
            basis += width;
            match column.fixed {
                Some(_) => min += width,
                None => {
                    min += column.min;
                    grow += column.max;
                    give += column.max - column.min;
                }
            }
        }
        let shrink = if basis > px(0.0) { give / basis } else { 0.0 };
        let mut style = Style {
            display: Display::Flex,
            flex_grow: f32::from(grow) * WHOLE,
            flex_shrink: shrink * WHOLE,
            flex_basis: basis.into(),
            ..Style::default()
        };
        style.min_size.width = min.into();
        style
    }
}

/// A table's rows as they were last seen, to move them from there.
#[derive(Default)]
struct Board {
    first: Option<Instant>,
    focused: Option<ElementId>,
    order: Vec<ElementId>,
    seen: HashMap<ElementId, Seen>,
    moving: HashMap<ElementId, Moving>,
    leaving: Vec<(Seen, Instant)>,
}

#[derive(Clone)]
struct Seen {
    /// From the table's top.
    top: Pixels,
    height: Pixels,
    /// Where the table was when it was painted.
    origin: Point<Pixels>,
    painted: Option<Painted>,
    folding: bool,
}

struct Moving {
    from: Pixels,
    enters: bool,
    start: Instant,
}

pub(super) struct Grid {
    id: ElementId,
    rows: Vec<Row>,
    columns: usize,
    rise: bool,
    /// Its rows come and go as it scrolls.
    windowed: bool,
    tree: bool,
    view: Option<View>,
    style: StyleRefinement,
    board: Rc<RefCell<Board>>,
}

/// A row ready to lay out and paint.
pub(super) struct Placed {
    id: ElementId,
    part: Part,
    element: AnyElement,
    node: LayoutId,
    /// Its place among the rows of its part.
    index: usize,
    folding: bool,
    focus: Option<FocusHandle>,
    sorting: Option<Sorting>,
}

/// Where the sticky parts are, and which have rows under them.
#[derive(Clone, Copy, Default)]
pub(super) struct Edges {
    view: Bounds<Pixels>,
    top: bool,
    bottom: bool,
    /// The header and footer, where they show.
    head: Option<Bounds<Pixels>>,
    foot: Option<Bounds<Pixels>>,
}

impl Grid {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: ElementId,
        rows: Vec<Row>,
        columns: usize,
        rise: bool,
        view: Option<View>,
        style: StyleRefinement,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let board = window
            .use_keyed_state((id.clone(), "rows"), cx, |_, _| {
                Rc::new(RefCell::new(Board::default()))
            })
            .read(cx)
            .clone();
        let spacer = |row: &Row| matches!(row.flow, Flow::Spacer(_));
        Self {
            id,
            windowed: rows.iter().any(spacer),
            tree: rows.iter().any(|row| row.tree),
            rows,
            columns,
            rise,
            view,
            style,
            board,
        }
    }
}

impl Element for Grid {
    type RequestLayoutState = Vec<Placed>;
    type PrepaintState = Edges;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(if self.tree {
            Role::TreeGrid
        } else {
            Role::Table
        })
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<Placed>) {
        let mut columns = vec![Column::default(); self.columns];
        let mut nodes = Vec::with_capacity(self.rows.len());
        for row in &mut self.rows {
            let mut at = 0;
            let mut cells = Vec::with_capacity(row.cells.len());
            // Under the row's id, as they're painted.
            window.with_id(row.id.clone(), |window| {
                for cell in &mut row.cells {
                    let Some(child) = &mut cell.child else {
                        continue;
                    };
                    let node = child.request_layout(window, cx);
                    if row.flow == Flow::Cells && cell.span == 1 {
                        let column = &mut columns[at];
                        let max = window.intrinsic_width(node, AvailableSpace::MaxContent, cx);
                        let min = window.intrinsic_width(node, AvailableSpace::MinContent, cx);
                        column.max = column.max.max(max);
                        column.min = column.min.max(min);
                        if let Some(width) = cell.width {
                            column.fixed = Some(column.fixed.map_or(width, |w| w.max(width)));
                        }
                    }
                    at += cell.span;
                    cells.push(node);
                }
            });
            nodes.push(cells);
        }
        let theme = *cx.theme();
        let t = &theme.tokens;
        let corners = self
            .view
            .as_ref()
            .map(|view| view.corners)
            .unwrap_or_default();
        let mut placed = Vec::with_capacity(self.rows.len());
        let heads = self
            .rows
            .iter()
            .filter(|row| row.part == Part::Head)
            .count();
        for (index, (row, nodes)) in self.rows.drain(..).zip(nodes).enumerate() {
            let Some(shell) = row.shell else {
                continue;
            };
            let mut at = 0;
            let cells = row.cells.into_iter().zip(nodes).map(|(cell, node)| {
                let span = at..(at + cell.span).min(columns.len());
                at += cell.span;
                (cell, node, Column::flex(&columns[span]))
            });
            let focused = row
                .focus
                .as_ref()
                .is_some_and(|focus| focus.is_focused(window) && window.last_input_was_keyboard());
            let line = match (row.part, row.flow) {
                (Part::Body, Flow::Cells) => t.tint.color(0.045),
                (_, Flow::Cells) => t.tint.color(0.07),
                _ => t.tint.color(0.0),
            };
            let look = row
                .sorting
                .as_ref()
                .map(|sorting| sorting.2)
                .unwrap_or_default();
            let cells = Cells {
                cells: cells.collect(),
                part: row.part,
                height: match row.flow {
                    Flow::Spacer(height) => Some(height),
                    _ => None,
                },
                line: line.opacity(row.line),
                divided: row.flow == Flow::Cells,
                lifted: look.lifted.then(|| t.primary.color(0.6)),
                ring: focused.then(|| t.ring.color(0.6)),
                tint: (row.part == Part::Body && row.flow == Flow::Cells).then(|| {
                    if row.selected || look.lifted || look.lit {
                        (t.primary.color(0.09), t.primary.color(0.09))
                    } else {
                        (t.tint.color(0.0), t.tint.color(0.035))
                    }
                }),
                frost: t.card.color(FROST),
                edge: t.tint.color(0.06),
                corners: Corners {
                    top_left: px(0.0),
                    top_right: px(0.0),
                    ..if row.last {
                        corners
                    } else {
                        Corners::default()
                    }
                },
                scroll: self.view.as_ref().map(|view| view.scroll.clone()),
                actions: row.actions,
                aside: px(0.0),
            };
            let mut element = shell.child(cells).into_any_element();
            let node = element.request_layout(window, cx);
            placed.push(Placed {
                id: row.id,
                part: row.part,
                element,
                node,
                index: index.saturating_sub(heads),
                folding: row.folding,
                focus: row.focus,
                sorting: row.sorting,
            });
        }
        let mut style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            ..Style::default()
        };
        style.size.width = relative(1.0).into();
        style.refine(&self.style);
        // As wide as its columns can get at least, whatever it's in.
        let narrowest = Column::flex(&columns).min_size.width;
        style.min_size.width = match (style.min_size.width, narrowest) {
            (Length::Definite(given), Length::Definite(narrowest)) => {
                let rem = window.rem_size();
                let least = |length: gpui::DefiniteLength| length.to_pixels(px(0.0).into(), rem);
                least(given).max(least(narrowest)).into()
            }
            _ => narrowest,
        };
        let nodes: Vec<_> = placed.iter().map(|row| row.node).collect();
        (window.request_layout(style, nodes, cx), placed)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        rows: &mut Vec<Placed>,
        window: &mut Window,
        cx: &mut App,
    ) -> Edges {
        let mut edges = match &self.view {
            None => Edges {
                view: bounds,
                ..Edges::default()
            },
            Some(View { scroll, .. }) => {
                let view = scroll.bounds();
                Edges {
                    view,
                    top: view.top() > bounds.top(),
                    bottom: view.bottom() < bounds.bottom() - px(1.0),
                    ..Edges::default()
                }
            }
        };
        self.follow(bounds, rows, window, cx);
        self.sort(bounds, rows, edges.view, window, cx);
        self.reveal(rows, edges.view, window);
        for row in rows.iter_mut().filter(|row| row.part == Part::Body) {
            row.element.prepaint(window, cx);
        }
        for part in [Part::Head, Part::Foot] {
            let Some(strip) = strip(rows, part, window) else {
                continue;
            };
            let by = stuck(strip, part, bounds, edges);
            let shown = strip + point(px(0.0), by);
            match part {
                Part::Head => edges.head = Some(shown),
                _ => edges.foot = Some(shown),
            }
            window.insert_hitbox(shown, HitboxBehavior::BlockMouseExceptScroll);
            window.with_element_offset(point(px(0.0), by), |window| {
                for row in rows.iter_mut().filter(|row| row.part == part) {
                    row.element.prepaint(window, cx);
                }
            });
        }
        edges
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        rows: &mut Vec<Placed>,
        edges: &mut Edges,
        window: &mut Window,
        cx: &mut App,
    ) {
        let now = cx.background_executor().now();
        let sortable = sorting(rows);
        if let Some(sortable) = &sortable {
            sortable.listen(window);
        }
        let above = |row: &Placed| {
            row.sorting
                .as_ref()
                .is_some_and(|sorting| sorting.2.above())
        };
        for row in rows.iter_mut().filter(|row| row.part == Part::Body) {
            if above(row) {
                continue;
            }
            let mut effects = self.effects(row, now, cx);
            if let Some((sortable, id, _)) = &row.sorting {
                let by = sortable.offset(id, window, cx);
                if by != px(0.0) {
                    effects.get_or_insert_default().translate.y += by;
                }
            }
            let mut painted = None;
            let mut paint = |window: &mut Window| {
                painted = Some(window.record_painted(|window| row.element.paint(window, cx)));
            };
            match effects {
                Some(effects) => {
                    window.request_animation_frame();
                    window.paint_effects(effects, paint);
                }
                None => paint(window),
            }
            if let Some(seen) = self.board.borrow_mut().seen.get_mut(&row.id) {
                seen.painted = painted;
                seen.origin = bounds.origin;
            }
        }
        self.leave(bounds.origin, now, window);

        let fill_color = cx.theme().tokens.card.color(FROST);
        let corners = self
            .view
            .as_ref()
            .map(|view| view.corners)
            .unwrap_or_default();
        let sticky = [
            (Part::Head, edges.head, edges.top),
            (Part::Foot, edges.foot, edges.bottom),
        ];
        for (part, strip, under) in sticky {
            // Rows being dragged go over the header, as over the other rows.
            if part == Part::Foot {
                for row in rows.iter_mut().filter(|row| above(row)) {
                    self.paint_dragged(row, bounds, window, cx);
                }
            }
            if let Some(mut strip) = strip.filter(|_| under) {
                strip.origin.x = edges.view.left();
                strip.size.width = edges.view.size.width;
                frost(strip, part, corners, fill_color, window);
            }
            for row in rows.iter_mut().filter(|row| row.part == part) {
                row.element.paint(window, cx);
            }
        }
        if let Some(sortable) = sortable {
            sortable.paint_line(window, cx);
        }
    }
}

fn sorting(rows: &[Placed]) -> Option<Sortable> {
    let mut sorting = rows.iter().filter_map(|row| row.sorting.as_ref());
    sorting.next().map(|sorting| sorting.0.clone())
}

/// The header or footer frosting the rows under it, which fade out as they reach it.
fn frost(
    strip: Bounds<Pixels>,
    part: Part,
    corners: Corners<Pixels>,
    color: Hsla,
    window: &mut Window,
) {
    let (corners, band, turn) = if part == Part::Head {
        let corners = Corners {
            bottom_left: px(0.0),
            bottom_right: px(0.0),
            ..corners
        };
        (corners, strip.bottom_left(), 180.0)
    } else {
        let corners = Corners {
            top_left: px(0.0),
            top_right: px(0.0),
            ..corners
        };
        (corners, strip.origin - point(px(0.0), BAND), 0.0)
    };
    window.paint_backdrop(strip, corners, BLUR, SATURATION);
    window.paint_quad(fill(strip, color).corner_radii(corners));
    let fade: Background = linear_gradient(
        turn,
        linear_color_stop(color, 0.0),
        linear_color_stop(color.opacity(0.0), 1.0),
    );
    let band = Bounds::new(band, gpui::size(strip.size.width, BAND));
    window.paint_quad(fill(band, fade));
}

/// The header's or footer's rows together, where they'd be if they didn't stick.
fn strip(rows: &[Placed], part: Part, window: &mut Window) -> Option<Bounds<Pixels>> {
    let mut rows = rows.iter().filter(|row| row.part == part);
    let first = window.layout_bounds(rows.next()?.node);
    Some(rows.fold(first, |strip, row| {
        strip.union(&window.layout_bounds(row.node))
    }))
}

/// How far a strip has moved to stay in view.
fn stuck(strip: Bounds<Pixels>, part: Part, table: Bounds<Pixels>, edges: Edges) -> Pixels {
    let none = px(0.0);
    match part {
        Part::Head => (edges.view.top() - strip.top())
            .max(none)
            .min(table.bottom() - strip.bottom()),
        Part::Foot => -(strip.bottom() - edges.view.bottom())
            .max(none)
            .min(strip.top() - table.top()),
        Part::Body => none,
    }
}

impl Grid {
    /// Notes where the rows are now, and starts moving those that have come, gone or changed
    /// places.
    fn follow(&self, table: Bounds<Pixels>, rows: &[Placed], window: &mut Window, cx: &App) {
        let now = cx.background_executor().now();
        let still = self.windowed || cx.reduce_motion();
        let mut board = self.board.borrow_mut();
        let board = &mut *board;
        let first = board.first.is_none();
        board.first.get_or_insert(now);
        let new = |row: &&Placed| row.folding && !board.seen.contains_key(&row.id);
        let gone =
            |(id, seen): (&ElementId, &Seen)| seen.folding && !rows.iter().any(|row| row.id == *id);
        // A tree moves its own rows as they open and close.
        let folding = rows.iter().any(|row| new(&row)) || board.seen.iter().any(gone);
        let folds: Vec<_> = rows
            .iter()
            .filter(|row| row.part == Part::Body)
            .map(|row| row.folding)
            .collect();
        let body: Vec<_> = rows
            .iter()
            .filter(|row| row.part == Part::Body)
            .map(|row| {
                let place = window.layout_bounds(row.node);
                (
                    row.id.clone(),
                    (place.top() - table.top(), place.size.height),
                )
            })
            .collect();
        let changed = body.iter().map(|(id, _)| id).ne(board.order.iter());
        let mut before = std::mem::take(&mut board.seen);
        for ((id, (top, height)), folding_now) in body.iter().zip(folds) {
            let was = before.remove(id);
            if changed && !still && !first && !folding {
                let motion = match &was {
                    None => Some((px(0.0), true)),
                    Some(was) if was.top != *top => Some((was.top - *top, false)),
                    Some(_) => None,
                };
                if let Some((from, enters)) = motion {
                    let start = now;
                    board.moving.insert(
                        id.clone(),
                        Moving {
                            from,
                            enters,
                            start,
                        },
                    );
                }
            }
            let seen = Seen {
                top: *top,
                height: *height,
                origin: table.origin,
                painted: None,
                folding: folding_now,
            };
            board.seen.insert(id.clone(), seen);
        }
        // The last rows gone, the table's empty: nothing slides up into their place.
        let kept = board.order.iter().any(|id| board.seen.contains_key(id));
        if changed && kept && !still && !folding {
            let gone = before.into_values().map(|seen| (seen, now));
            board.leaving.extend(gone);
        }
        if changed {
            board.order = body.into_iter().map(|(id, _)| id).collect();
        }
    }

    /// Tells what puts the rows in order where they are; it moves them, not the table, while they
    /// are being put in order.
    fn sort(
        &self,
        bounds: Bounds<Pixels>,
        rows: &[Placed],
        view: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) {
        let Some(sortable) = sorting(rows) else {
            return;
        };
        let places: Vec<_> = rows
            .iter()
            .filter_map(|row| {
                let id = row.sorting.as_ref()?.1.clone();
                Some((id, window.layout_bounds(row.node)))
            })
            .collect();
        if sortable.is_active() {
            self.board.borrow_mut().moving.clear();
        }
        let scroll = self.view.as_ref().map(|view| &view.scroll);
        sortable.follow(places, bounds.origin, view, scroll, window, cx);
    }

    /// Scrolls a row the keyboard has just moved to into view, between the header and the footer.
    fn reveal(&self, rows: &[Placed], view: Bounds<Pixels>, window: &mut Window) {
        let focused = rows
            .iter()
            .find(|row| row.focus.as_ref().is_some_and(|f| f.is_focused(window)));
        let id = focused.map(|row| row.id.clone());
        if std::mem::replace(&mut self.board.borrow_mut().focused, id.clone()) == id {
            return;
        }
        let (Some(row), Some(own)) = (focused, &self.view) else {
            return;
        };
        if !window.last_input_was_keyboard() {
            return;
        }
        let mut height = |part| strip(rows, part, window).map_or(px(0.0), |s| s.size.height);
        let (top, bottom) = (
            view.top() + height(Part::Head),
            view.bottom() - height(Part::Foot),
        );
        let place = window.layout_bounds(row.node);
        let by = (top - place.top()).max(px(0.0)) - (place.bottom() - bottom).max(px(0.0));
        if by != px(0.0) {
            let scroll = &own.scroll;
            let limit = -scroll.max_offset().y;
            let mut to = scroll.offset();
            to.y = (to.y + by).clamp(limit, px(0.0));
            scroll.set_offset(to);
            window.request_animation_frame();
        }
    }

    /// A row on its way with the pointer, frosting what it passes over.
    fn paint_dragged(
        &self,
        row: &mut Placed,
        table: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((sortable, id, _)) = &row.sorting else {
            return;
        };
        let place = self.board.borrow();
        let place = place.seen.get(&row.id).map(|seen| (seen.top, seen.height));
        let (top, height) = place.unwrap_or_default();
        let bounds = Bounds {
            origin: table.origin + point(px(0.0), top),
            size: gpui::size(table.size.width, height),
        };
        let effects = LayerEffects {
            translate: point(px(0.0), sortable.offset(id, window, cx)),
            backdrop: Some(BackdropStyle {
                bounds,
                corner_radii: Corners::default(),
                blur: BLUR,
                saturation: SATURATION,
            }),
            ..LayerEffects::default()
        };
        let card = cx.theme().tokens.card.color(0.8);
        window.paint_effects(effects, |window| {
            window.paint_quad(fill(bounds, card));
            row.element.paint(window, cx);
        });
    }

    fn effects(&self, row: &Placed, now: Instant, cx: &App) -> Option<LayerEffects> {
        let mut board = self.board.borrow_mut();
        let ms = |start: Instant| now.saturating_duration_since(start).as_secs_f32() * 1000.0;
        let pose = |pose: Pose| {
            Some(LayerEffects {
                opacity: pose.opacity,
                translate: pose.translate,
                ..LayerEffects::default()
            })
        };
        if let Some(moving) = board.moving.get(&row.id) {
            let ms = ms(moving.start);
            if moving.enters && ms < ENTER_MS {
                let t = ease::css_out()(ms / ENTER_MS);
                return pose(Pose {
                    opacity: t,
                    translate: point(px(0.0), px(-6.0 * (1.0 - t))),
                    ..Pose::REST
                });
            }
            if !moving.enters && ms < MOVE_MS {
                let t = ease::out_soft()(ms / MOVE_MS);
                return pose(Pose {
                    translate: point(px(0.0), moving.from * (1.0 - t)),
                    ..Pose::REST
                });
            }
            board.moving.remove(&row.id);
        }
        if !self.rise || cx.reduce_motion() {
            return None;
        }
        let since = ms(board.first?);
        let motion = Motion::rise_list(row.index)?;
        let whole = Duration::from_millis((motion.delay_ms + motion.duration_ms) as u64);
        (since < whole.as_secs_f32() * 1000.0)
            .then(|| pose(motion.at(since)))
            .flatten()
    }

    /// Fades out the rows that have gone, where they were.
    fn leave(&self, origin: Point<Pixels>, now: Instant, window: &mut Window) {
        let mut leaving = std::mem::take(&mut self.board.borrow_mut().leaving);
        leaving.retain_mut(|(seen, start)| {
            let t = now.saturating_duration_since(*start).as_secs_f32() * 1000.0 / LEAVE_MS;
            let Some(painted) = seen.painted.take().filter(|_| t < 1.0) else {
                return false;
            };
            let t = ease::css_in()(t);
            let effects = LayerEffects {
                opacity: 1.0 - t,
                translate: origin - seen.origin - point(px(12.0 * t), px(0.0)),
                ..LayerEffects::default()
            };
            window.paint_effects(effects, |window| {
                seen.painted = window.paint_again(&painted);
            });
            window.request_animation_frame();
            true
        });
        self.board.borrow_mut().leaving = leaving;
    }
}

/// A row's cells, the sticky ones over the others.
struct Cells {
    cells: Vec<(Cell, LayoutId, Style)>,
    part: Part,
    height: Option<Pixels>,
    line: Hsla,
    divided: bool,
    /// The row's colour at rest and under the pointer.
    tint: Option<(Hsla, Hsla)>,
    frost: Hsla,
    /// The lines along a picked-up row's top and bottom.
    lifted: Option<Hsla>,
    /// The focused row's outline.
    ring: Option<Hsla>,
    /// The line along a sticky cell's end.
    edge: Hsla,
    corners: Corners<Pixels>,
    scroll: Option<gpui::ScrollHandle>,
    /// What's behind the row at its end, and how far aside the row is for it.
    actions: Option<Actions>,
    aside: Pixels,
}

impl Element for Cells {
    type RequestLayoutState = Vec<LayoutId>;
    /// The row's hitbox, and where each cell is.
    type PrepaintState = (Hitbox, Vec<Bounds<Pixels>>, bool);

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        let mut nodes: Vec<_> = self
            .cells
            .iter()
            .map(|(_, node, style)| window.request_layout(style.clone(), [*node], cx))
            .collect();
        if let Some(actions) = &mut self.actions {
            nodes.push(actions.element.request_layout(window, cx));
        }
        let mut style = Style {
            display: Display::Flex,
            ..Style::default()
        };
        style.size.width = relative(1.0).into();
        if let Some(height) = self.height {
            style.size.height = height.into();
        } else if self.divided {
            match self.part {
                Part::Foot => style.padding.top = px(1.0).into(),
                _ => style.padding.bottom = px(1.0).into(),
            }
        }
        (
            window.request_layout(style, nodes.iter().copied(), cx),
            nodes,
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        nodes: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let row = nodes.get(..self.cells.len()).unwrap_or_default();
        let Some(actions) = &mut self.actions else {
            return self.place(bounds, row, window, cx);
        };
        let width = window.layout_bounds(nodes[self.cells.len()]).size.width;
        self.aside = actions.follow(width, window, cx);
        let mask = gpui::ContentMask {
            bounds: shown(bounds, self.aside),
        };
        window.with_content_mask(Some(mask), |window| actions.element.prepaint(window, cx));
        let by = point(-self.aside, px(0.0));
        window.with_element_offset(by, |window| self.place(bounds + by, row, window, cx))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Vec<LayoutId>,
        state: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(actions) = &mut self.actions {
            actions.listen(state.0.clone(), window);
            let mask = gpui::ContentMask {
                bounds: shown(bounds, self.aside),
            };
            window.with_content_mask(Some(mask), |window| {
                actions.element.paint(window, cx);
                let mut line = mask.bounds;
                line.origin.y = bounds.bottom() - px(1.0);
                line.size.height = px(1.0);
                window.paint_quad(fill(line, self.line));
            });
        }
        self.draw(bounds - point(self.aside, px(0.0)), state, window, cx);
    }
}

impl Cells {
    fn place(
        &mut self,
        bounds: Bounds<Pixels>,
        nodes: &[LayoutId],
        window: &mut Window,
        cx: &mut App,
    ) -> (Hitbox, Vec<Bounds<Pixels>>, bool) {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let mut places: Vec<_> = nodes
            .iter()
            .map(|&node| {
                let mut place = window.layout_bounds(node);
                place.origin.y = bounds.top();
                place.size.height = bounds.size.height;
                place
            })
            .collect();
        let left = self
            .scroll
            .as_ref()
            .map_or(bounds.left(), |scroll| scroll.bounds().left());
        let under = left > bounds.left();
        let mut covered = left;
        for ((cell, ..), place) in self.cells.iter().zip(&mut places) {
            if cell.sticky && place.left() < left {
                let by = (left - place.left()).min(bounds.right() - place.right());
                place.origin.x += by;
                covered = covered.max(place.right());
            }
        }
        // What's scrolled under a sticky cell can't be used through it.
        let mut clear = window.content_mask();
        if under && covered > clear.bounds.left() {
            let right = clear.bounds.right();
            clear.bounds.origin.x = covered.min(right);
            clear.bounds.size.width = right - clear.bounds.origin.x;
        }
        for sticky in [false, true] {
            for (((cell, ..), &node), place) in self.cells.iter_mut().zip(nodes.iter()).zip(&places)
            {
                let Some(child) = cell.child.as_mut().filter(|_| cell.sticky == sticky) else {
                    continue;
                };
                let by = point(place.left() - window.layout_bounds(node).left(), px(0.0));
                let mask = (!sticky).then_some(clear);
                window.with_element_offset(by, |window| {
                    window.with_content_mask(mask, |window| {
                        child.prepaint(window, cx);
                    })
                });
            }
        }
        (hitbox, places, under)
    }

    fn draw(
        &mut self,
        bounds: Bounds<Pixels>,
        (hitbox, places, under): &mut (Hitbox, Vec<Bounds<Pixels>>, bool),
        window: &mut Window,
        cx: &mut App,
    ) {
        let tint = self.tint.map(|(rest, hovered)| {
            if hitbox.is_hovered(window) {
                hovered
            } else {
                rest
            }
        });
        if let Some(tint) = tint.filter(|tint| tint.a > 0.0) {
            window.paint_quad(fill(bounds, tint).corner_radii(self.corners));
        }
        for (cell, ..) in self.cells.iter_mut().filter(|(cell, ..)| !cell.sticky) {
            if let Some(child) = &mut cell.child {
                child.paint(window, cx);
            }
        }
        let sticky = self.cells.iter_mut().zip(places.iter());
        for ((cell, ..), place) in sticky.filter(|((cell, ..), _)| cell.sticky) {
            if *under {
                window.paint_backdrop(*place, Corners::default(), BLUR, SATURATION);
                window.paint_quad(fill(*place, self.frost));
                if let Some(tint) = tint.filter(|tint| tint.a > 0.0) {
                    window.paint_quad(fill(*place, tint));
                }
            }
            if self.part != Part::Head {
                let mut edge = *place;
                edge.origin.x = place.right() - px(1.0);
                edge.size.width = px(1.0);
                window.paint_quad(fill(edge, self.edge));
            }
            if let Some(child) = &mut cell.child {
                child.paint(window, cx);
            }
        }
        if self.line.a > 0.0 {
            let mut line = bounds;
            line.size.height = px(1.0);
            if self.part != Part::Foot {
                line.origin.y = bounds.bottom() - px(1.0);
                // Within the panel's corners, half a pixel up.
                let short = |radius: Pixels| {
                    let r = f32::from(radius);
                    px(r - (r - 0.25).max(0.0).sqrt().min(r))
                };
                let (left, right) = (
                    short(self.corners.bottom_left),
                    short(self.corners.bottom_right),
                );
                line.origin.x += left;
                line.size.width -= left + right;
            }
            window.paint_quad(fill(line, self.line));
        }
        if let Some(color) = self.lifted {
            for y in [bounds.top(), bounds.bottom() - px(3.0)] {
                let line = Bounds::new(
                    point(bounds.left(), y),
                    gpui::size(bounds.size.width, px(2.0)),
                );
                window.paint_quad(fill(line, color));
            }
        }
        if let Some(ring) = self.ring {
            window.paint_quad(outline(bounds, ring, BorderStyle::Solid).border_widths(px(2.0)));
        }
    }
}
