//! Rows and columns of data: Zen's Table.

mod container;
mod grid;
mod selection;
mod sort;
mod swipe;
mod virtual_rows;

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, FontWeight, IntoElement,
    Pixels, Refineable, RenderOnce, Role, SharedString, Stateful, StyleRefinement, Styled, Window,
    div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, Sortable, TextSize, Tokens, ZenTextExt,
    interaction::control_focus, macros::styled_parent, styles::ring, tree::Fold,
};
use container::View;
use grid::{Cell, Flow, Grid, Row};

pub use container::TableContainer;
pub use selection::{Selection, SelectionBar, use_selection};
pub use sort::{SortDirection, TableSort, use_sort};
pub use swipe::TableSwipeAction;
pub use virtual_rows::{VirtualList, virtual_columns, virtual_rows};

type OnSort = Rc<dyn Fn(&mut Window, &mut App)>;
type Shell = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;
type OnRowClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Which part of the table a row is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Head,
    Body,
    Foot,
}

/// Rows and columns, laid out as a browser lays out a table: each column as wide as its widest
/// cell, and the room left shared among them in proportion. Put it in a [`TableContainer`] for the
/// glass panel and scrolling, where the header and footer stay in view.
///
/// When rows are added, removed or put in another order, the others slide to their new places, new
/// ones fade in, and those that went fade out where they were.
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    head: Vec<TableRow>,
    body: Vec<TableRow>,
    foot: Vec<TableRow>,
    rise: bool,
    view: Option<View>,
    style: StyleRefinement,
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            head: Vec::new(),
            body: Vec::new(),
            foot: Vec::new(),
            rise: false,
            view: None,
            style: StyleRefinement::default(),
        }
    }

    /// A row of headings: it stays at the top as the rows scroll under it.
    pub fn header(mut self, row: TableRow) -> Self {
        self.head.push(row);
        self
    }

    pub fn row(mut self, row: impl Into<TableRow>) -> Self {
        self.body.push(row.into());
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.body.extend(rows);
        self
    }

    /// A row that stays at the bottom as the others scroll under it: totals, balances.
    pub fn footer(mut self, row: TableRow) -> Self {
        self.foot.push(row);
        self
    }

    /// The rows rise into view one after another when the table first shows.
    pub fn rise(mut self) -> Self {
        self.rise = true;
        self
    }
}

impl Styled for Table {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let columns = |rows: &[TableRow]| rows.iter().map(TableRow::columns).max().unwrap_or(0);
        let columns = columns(&self.head)
            .max(columns(&self.body))
            .max(columns(&self.foot));
        let count = self.body.len();
        let square = self.foot.is_empty();
        let parts = [
            (Part::Head, self.head),
            (Part::Body, self.body),
            (Part::Foot, self.foot),
        ];
        let mut rows = Vec::new();
        for (part, those) in parts {
            for (i, row) in those.into_iter().enumerate() {
                let last = part == Part::Body && square && i + 1 == count;
                rows.push(row.build(&self.id, part, last, columns, &t, window, cx));
            }
        }
        Grid::new(
            self.id, rows, columns, self.rise, self.view, self.style, window, cx,
        )
    }
}

enum Fill {
    Cells(Vec<TableCell>),
    /// One cell across the table.
    Across(AnyElement),
    Spacer(Pixels),
}

/// A row of cells, which light up together under the pointer. What it's styled with (a text colour,
/// a weight) its cells take on.
pub struct TableRow {
    id: ElementId,
    fill: Fill,
    selected: bool,
    on_click: Option<OnRowClick>,
    style: StyleRefinement,
    /// In a tree: whether it's opening or closing, how much of its divider shows, its place in the
    /// focus order, and what else it is.
    pub(crate) tree: bool,
    pub(crate) folding: bool,
    pub(crate) line: f32,
    pub(crate) focus: Option<FocusHandle>,
    pub(crate) shell: Option<Shell>,
    pub(crate) sorting: Option<(Sortable, SharedString)>,
    actions: Vec<TableSwipeAction>,
}

impl TableRow {
    /// `id` tells the row from the others as they come, go and change places.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            fill: Fill::Cells(Vec::new()),
            selected: false,
            on_click: None,
            style: StyleRefinement::default(),
            tree: false,
            folding: false,
            line: 1.0,
            focus: None,
            shell: None,
            sorting: None,
            actions: Vec::new(),
        }
    }

    /// An empty row `height` tall, standing in for the rows scrolled out of view (see
    /// [`virtual_rows`]). With one, the rows don't slide or fade as they come and go.
    pub fn spacer(id: impl Into<ElementId>, height: Pixels) -> Self {
        Self {
            fill: Fill::Spacer(height),
            ..Self::new(id)
        }
    }

    pub fn cell(mut self, cell: impl Into<TableCell>) -> Self {
        if let Fill::Cells(cells) = &mut self.fill {
            cells.push(cell.into());
        }
        self
    }

    pub fn cells<C: Into<TableCell>>(self, cells: impl IntoIterator<Item = C>) -> Self {
        cells.into_iter().fold(self, Self::cell)
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// An action behind the row at its end: swipe the row to its start to bring them out, back (or
    /// tap it) to put them away. They also come out when focused, for the keyboard.
    pub fn swipe_action(mut self, action: TableSwipeAction) -> Self {
        self.actions.push(action);
        self
    }

    fn columns(&self) -> usize {
        match &self.fill {
            Fill::Cells(cells) => cells.iter().map(|cell| cell.span).sum(),
            _ => 0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        self,
        table: &ElementId,
        part: Part,
        last: bool,
        columns: usize,
        t: &Tokens,
        window: &mut Window,
        cx: &mut App,
    ) -> Row {
        let mut shell = div()
            .id(self.id.clone())
            .role(Role::Row)
            .w_full()
            .hover(|s| s);
        if self.selected {
            shell = shell.aria_selected(true);
        }
        if let Some(focus) = &self.focus {
            shell = shell.track_focus(focus);
        }
        if let Some(more) = self.shell {
            shell = more(shell);
        }
        if let Some(handler) = self.on_click {
            shell = shell
                .cursor(CursorStyle::PointingHand)
                .on_click(move |event, window, cx| handler(event, window, cx));
        }
        let scope: ElementId = (table.clone(), format!("{:?}", self.id)).into();
        let actions = (!self.actions.is_empty())
            .then(|| swipe::Actions::new(scope.clone(), self.actions, window, cx));
        let (flow, cells) = match self.fill {
            Fill::Spacer(height) => (Flow::Spacer(height), Vec::new()),
            Fill::Across(child) => {
                let cell = Cell {
                    child: Some(child),
                    span: columns.max(1),
                    width: None,
                    sticky: false,
                };
                (Flow::Across, vec![cell])
            }
            Fill::Cells(cells) => {
                let mut at = 0;
                let cells = cells.into_iter().map(|cell| {
                    let column = at;
                    at += cell.span;
                    cell.build(&scope, part, column, &self.style, t, window, cx)
                });
                (Flow::Cells, cells.collect())
            }
        };
        Row {
            id: self.id,
            part,
            flow,
            shell: Some(shell),
            cells,
            selected: self.selected,
            last,
            tree: self.tree,
            folding: self.folding,
            line: self.line,
            focus: self.focus,
            actions,
            sorting: self.sorting.map(|(sortable, id)| {
                let look = sortable.look(&id);
                (sortable, id, look)
            }),
        }
    }
}

/// One row across the table, for "nothing here" messages.
#[derive(Default)]
pub struct TableEmpty {
    children: Vec<AnyElement>,
}

impl TableEmpty {
    /// Reads "Nothing here yet." unless given children.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for TableEmpty {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl From<TableEmpty> for TableRow {
    fn from(empty: TableEmpty) -> Self {
        Self {
            fill: Fill::Across(Nothing(empty.children).into_any_element()),
            ..Self::new("zen-empty")
        }
    }
}

#[derive(IntoElement)]
struct Nothing(Vec<AnyElement>);

impl RenderOnce for Nothing {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let message = self
            .0
            .is_empty()
            .then(|| cx.locale().messages.nothing_here());
        div()
            .w_full()
            .px(px(12.0))
            .py(px(32.0))
            .text(TextSize::Sm)
            .text_center()
            .text_color(cx.theme().tokens.muted_foreground.color(1.0))
            .children(message)
            .children(self.0)
    }
}

/// A cell. In a header it's a plain cell in the headings' row, in a footer a medium one; use
/// [`TableHead`] for a heading.
#[derive(Default)]
pub struct TableCell {
    heading: Option<Heading>,
    numeric: bool,
    sticky: bool,
    span: usize,
    width: Option<Pixels>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    pub(crate) fold: Option<Fold>,
}

impl TableCell {
    pub fn new() -> Self {
        Self {
            span: 1,
            ..Self::default()
        }
    }

    /// An empty cell `width` wide, standing in for the columns scrolled out of view (see
    /// [`virtual_columns`]).
    pub fn spacer(width: Pixels) -> Self {
        Self::new().column_width(width).px_0()
    }

    /// Aligned to the end, in digits of one width.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// Stays in view at the start when the table scrolls sideways.
    pub fn sticky(mut self) -> Self {
        self.sticky = true;
        self
    }

    /// Takes the place of `columns` cells.
    pub fn col_span(mut self, columns: usize) -> Self {
        self.span = columns.max(1);
        self
    }

    /// How wide its column is, at least as wide as what's in it.
    pub fn column_width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        self,
        scope: &ElementId,
        part: Part,
        column: usize,
        row: &StyleRefinement,
        t: &Tokens,
        window: &mut Window,
        cx: &mut App,
    ) -> Cell {
        let id = ElementId::from((scope.clone(), format!("cell-{column}")));
        let mut cell = div()
            .id(("cell", column))
            .role(match self.heading {
                Some(_) => Role::ColumnHeader,
                None => Role::Cell,
            })
            .aria_column_index(column)
            // Fills its place in the row, what's in it in the middle.
            .flex_grow_1()
            .min_w_0()
            .flex()
            .flex_col()
            .justify_center()
            .px(px(12.0))
            .py(px(10.0))
            .text(TextSize::Sm)
            .when(self.numeric, |cell| cell.items_end().text_right());
        cell = match part {
            Part::Foot => cell
                .min_h(px(35.0))
                .py_0()
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap(),
            _ => cell,
        };
        if self.numeric && self.heading.is_none() {
            cell = cell.tabular_nums();
        }
        if self.heading.is_some() {
            cell = cell
                .text(TextSize::Xs)
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .letter_spacing(0.05)
                .whitespace_nowrap()
                .text_color(t.muted_foreground.color(1.0));
        }
        cell.style().text.refine(&row.text);
        cell.style().refine(&self.style);
        let cell = match self.heading {
            None => match self.fold {
                None => cell.children(self.children),
                Some(fold) => cell.child(
                    div()
                        .w_full()
                        .h(fold.height)
                        .flex()
                        .items_center()
                        .when(self.numeric, |cell| cell.justify_end())
                        .when(fold.moving, |cell| {
                            cell.overflow_hidden().layer_opacity(fold.opacity)
                        })
                        .children(self.children),
                ),
            },
            Some(heading) => {
                let direction = match heading.direction {
                    Some(SortDirection::Asc) => Some(gpui::SortDirection::Ascending),
                    Some(SortDirection::Desc) => Some(gpui::SortDirection::Descending),
                    None => None,
                };
                let content = heading.render(id, self.numeric, self.children, t, window, cx);
                cell.when_some(direction, |cell, direction| cell.aria_sort(direction))
                    .child(content)
            }
        };
        Cell {
            child: Some(cell.into_any_element()),
            span: self.span,
            width: self.width,
            sticky: self.sticky,
        }
    }
}

styled_parent!(TableCell);

/// A column's heading, in small spaced capitals. With [`Self::on_sort`], a button that shows which
/// way the rows are sorted.
pub struct TableHead {
    cell: TableCell,
    heading: Heading,
}

struct Heading {
    label: SharedString,
    direction: Option<SortDirection>,
    on_sort: Option<OnSort>,
}

impl TableHead {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            cell: TableCell::new(),
            heading: Heading {
                label: label.into(),
                direction: None,
                on_sort: None,
            },
        }
    }

    /// Aligned to the end, over numbers.
    pub fn numeric(mut self) -> Self {
        self.cell = self.cell.numeric();
        self
    }

    /// Stays in view at the start when the table scrolls sideways.
    pub fn sticky(mut self) -> Self {
        self.cell = self.cell.sticky();
        self
    }

    pub fn col_span(mut self, columns: usize) -> Self {
        self.cell = self.cell.col_span(columns);
        self
    }

    /// How wide the column is, at least as wide as what's in it.
    pub fn column_width(mut self, width: impl Into<Pixels>) -> Self {
        self.cell = self.cell.column_width(width);
        self
    }

    pub fn sort_direction(mut self, direction: Option<SortDirection>) -> Self {
        self.heading.direction = direction;
        self
    }

    pub fn on_sort(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.heading.on_sort = Some(Rc::new(handler));
        self
    }
}

impl Styled for TableHead {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.cell.style
    }
}

impl ParentElement for TableHead {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.cell.children.extend(elements);
    }
}

impl From<TableHead> for TableCell {
    fn from(head: TableHead) -> Self {
        Self {
            heading: Some(head.heading),
            ..head.cell
        }
    }
}

impl Heading {
    fn render(
        self,
        id: ElementId,
        numeric: bool,
        children: Vec<AnyElement>,
        t: &Tokens,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let label = SharedString::from(self.label.to_uppercase());
        let Some(on_sort) = self.on_sort else {
            return div().child(label).children(children).into_any_element();
        };
        let (focus, focus_visible) = control_focus(&id, window, cx);
        let foreground = t.foreground.color(1.0);
        let arrow = self.direction.map(|direction| {
            Icon::new(match direction {
                SortDirection::Asc => IconName::ChevronUp,
                SortDirection::Desc => IconName::ChevronDown,
            })
            .size(px(12.0))
            .stroke_width(2.5)
        });
        // `align-middle` sets the button this much lower than the line it's on.
        div()
            .pt(px(0.8125))
            .flex()
            .child(
                div()
                    .id(id)
                    .role(Role::Button)
                    .aria_label(self.label)
                    .track_focus(&focus)
                    .flex()
                    .when(numeric, |button| button.flex_row_reverse())
                    .items_center()
                    .gap(px(4.0))
                    .rounded(px(2.0))
                    .cursor(CursorStyle::PointingHand)
                    .hover(move |s| s.text_color(foreground))
                    .when(focus_visible, |button| button.shadow(vec![ring(t)]))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_sort(window, cx)
                    })
                    .child(label)
                    .children(children)
                    .child(div().flex().w(px(12.0)).children(arrow)),
            )
            .into_any_element()
    }
}
