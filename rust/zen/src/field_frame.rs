//! A text field's box by itself, for a text box its owner edits itself.

use gpui::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, RenderOnce, Stateful,
    StyleRefinement, Window, prelude::*,
};

use crate::{
    ActiveTheme, FieldSize,
    styles::{FieldLook, MapElement, field_box},
};

/// Zen's text field box around what its owner puts in it, e.g. a text editor of its own and an
/// icon: faintly tinted, the pointer light along its border, glowing while `focused`, red while
/// `invalid`. Its children go inside, in a row. Styled as any element.
#[derive(IntoElement)]
pub struct FieldFrame {
    id: ElementId,
    size: FieldSize,
    look: FieldLook,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    element: Vec<MapElement>,
}

impl FieldFrame {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: FieldSize::default(),
            look: FieldLook::default(),
            style: StyleRefinement::default(),
            children: Vec::new(),
            element: Vec::new(),
        }
    }

    /// Adds to the box it draws what's the app's own, after Zen's look: its keys, what a press
    /// in it does, what tests find it by. Each call adds to the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }

    /// Height, matching Button's: sm (32px), default (40px) or lg (44px).
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// What's in it has the focus: it glows.
    pub fn focused(mut self, focused: bool) -> Self {
        self.look.focused = focused;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.look.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.look.disabled = disabled;
        self
    }

    /// The box itself, Zen's look and what was given so far, for an owner that builds the rest of
    /// it on the div in place (a long chain of handlers that need the owner's context).
    pub fn into_div(self, cx: &App) -> Stateful<Div> {
        let mut frame = field_box(
            self.id,
            &cx.theme().tokens,
            self.size,
            self.look,
            &self.style,
        );
        frame.style().refine(&self.style);
        let frame = frame.children(self.children);
        self.element.into_iter().fold(frame, |frame, f| f(frame))
    }
}

impl gpui::Styled for FieldFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for FieldFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for FieldFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_div(cx)
    }
}
