//! A column's heading over a long list its owner draws (a file manager's Details view): Zen's
//! table heading, in small spaced capitals, with the way the list is sorted by it. Its owner lays
//! the headings out, sizes and moves the columns, and says what a press does.
//! [`TableHead`](crate::TableHead) is the heading of a [`Table`](crate::Table)'s own column.

use gpui::{
    App, Div, ElementId, FontWeight, ParentElement, SharedString, Stateful, Styled, div,
    prelude::*, px,
};

use crate::{ActiveTheme, Icon, IconName, TextSize, ZenTextExt};

/// One column's heading. The label shows in capitals; the name it is read by stays as given.
pub struct ColumnHead {
    id: ElementId,
    label: SharedString,
    sorted: Option<bool>,
    place: Option<usize>,
    primary: bool,
    numeric: bool,
    sortable: bool,
}

impl ColumnHead {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            sorted: None,
            place: None,
            primary: false,
            numeric: false,
            sortable: false,
        }
    }

    /// The list is sorted by this column: `Some(true)` going up, `Some(false)` going down.
    pub fn sorted(mut self, ascending: Option<bool>) -> Self {
        self.sorted = ascending;
        self
    }

    /// With the list sorted by several columns, this one's place among them (from 1).
    pub fn place(mut self, place: Option<usize>) -> Self {
        self.place = place;
        self
    }

    /// The column the list is sorted by first: it reads a little stronger.
    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }

    /// Aligned to the end, over numbers.
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// A press sorts by it: it lights up under the pointer.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// The heading, for its owner to size and to build on in place (its press, its drag).
    pub fn into_owned_div(self, cx: &App) -> Stateful<Div> {
        let t = cx.theme().tokens;
        let foreground = t.foreground.color(1.0);
        let arrow = self.sorted.map(|ascending| {
            Icon::new(if ascending {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .size(px(12.0))
            .stroke_width(2.5)
        });
        let place = self.place.map(|place| {
            div()
                .flex_none()
                .text_color(t.muted_foreground.color(0.7))
                .child(place.to_string())
        });
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(4.0))
            .when(self.numeric, |head| head.justify_end())
            .text(TextSize::Xs)
            .font_weight(if self.primary {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .letter_spacing(0.05)
            .whitespace_nowrap()
            .text_color(if self.sorted.is_some() {
                foreground
            } else {
                t.muted_foreground.color(1.0)
            })
            .when(self.sortable, |head| {
                head.cursor_pointer()
                    .hover(move |s| s.text_color(foreground))
            })
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(self.label.to_uppercase())),
            )
            .children(arrow)
            .children(place)
    }
}
