//! A popup's panel by itself: the glass a popover, a flyout or a command palette sits on, for an
//! app that places and opens its own (a toolbar's flyout, a list of tasks under way). Its owner says
//! where it goes, when it closes and what it holds. [`Popover`](crate::Popover) is the popup that
//! does all of that itself.

use gpui::{App, Div, ElementId, Stateful, Styled, div, prelude::*};

use crate::{ActiveTheme, popup::popup_look};

/// The panel: Zen's popover glass, its blur, radius and shadow. Build the rest on it in place.
pub struct PopupPanel;

impl PopupPanel {
    pub fn into_div(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
        popup_look(div().id(id.into()), cx.theme())
    }

    /// The same panel on an element the owner already has, such as a chip that follows the
    /// pointer while something is dragged.
    pub fn on<E: Styled>(element: E, cx: &App) -> E {
        popup_look(element, cx.theme())
    }
}
