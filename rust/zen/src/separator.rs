use gpui::{App, IntoElement, RenderOnce, StyleRefinement, Styled, Window, div, prelude::*, px};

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
        line
    }
}
