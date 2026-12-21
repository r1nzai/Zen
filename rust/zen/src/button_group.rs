//! Buttons joined into one: Zen's ButtonGroup.

use gpui::{App, IntoElement, RenderOnce, Styled, Window, div, prelude::*, px};

use crate::{ActiveTheme, Button, Orientation};

/// Buttons sharing edges, rounded only at the ends: a split button, or Previous / Today / Next.
/// Best with outline buttons, whose hairlines meet.
#[derive(IntoElement)]
pub struct ButtonGroup {
    orientation: Orientation,
    buttons: Vec<Button>,
}

impl ButtonGroup {
    pub fn new(buttons: impl IntoIterator<Item = Button>) -> Self {
        Self {
            orientation: Orientation::Horizontal,
            buttons: buttons.into_iter().collect(),
        }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = px(cx.theme().tokens.radius);
        let last = self.buttons.len().saturating_sub(1);
        let vertical = self.orientation == Orientation::Vertical;
        let buttons = self.buttons.into_iter().enumerate().map(|(i, button)| {
            let button = button.rounded_none();
            match (vertical, i == 0, i == last) {
                (false, first, end) => button
                    .when(first, |b| b.rounded_l(radius))
                    .when(end, |b| b.rounded_r(radius))
                    .when(!first, |b| b.ml(px(-1.0))),
                (true, first, end) => button
                    .when(first, |b| b.rounded_t(radius))
                    .when(end, |b| b.rounded_b(radius))
                    .when(!first, |b| b.mt(px(-1.0))),
            }
        });
        div()
            .flex()
            .when(vertical, |g| g.flex_col())
            .children(buttons)
    }
}
