use gpui::{
    App, ElementId, IntoElement, RenderOnce, Role, StyleRefinement, Styled, Window, div,
    prelude::*, px,
};

use crate::ActiveTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// A hairline between groups of content, across (the default) or upright (it takes its
/// container's height).
#[derive(IntoElement, Default)]
pub struct Separator {
    orientation: Orientation,
    id: Option<ElementId>,
    style: StyleRefinement,
}

impl Separator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn vertical() -> Self {
        Self {
            orientation: Orientation::Vertical,
            ..Self::default()
        }
    }

    /// Screen readers hear of it, as a divider between groups; it's only visual otherwise.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Styled for Separator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let line = div().flex_none().bg(t.tint.color(0.09));
        let mut line = match self.orientation {
            Orientation::Horizontal => line.h(px(1.0)).w_full(),
            Orientation::Vertical => line.w(px(1.0)).self_stretch(),
        };
        line.style().refine(&self.style);
        match self.id {
            Some(id) => line
                .id(id)
                .role(Role::Splitter)
                .aria_orientation(match self.orientation {
                    Orientation::Horizontal => gpui::Orientation::Horizontal,
                    Orientation::Vertical => gpui::Orientation::Vertical,
                })
                .into_any_element(),
            None => line.into_any_element(),
        }
    }
}
