//! A popup's panel by itself: the glass a popover, a flyout or a command palette sits on, for an
//! app that places and opens its own (a toolbar's flyout, a list of running jobs). Its owner says
//! where it goes, when it closes and what it holds. [`Popover`](crate::Popover) is the popup that
//! does all of that itself.

use gpui::{App, Div, ElementId, Stateful, div, prelude::*};

use crate::{ActiveTheme, popup::popup_look};

/// The panel: Zen's popover glass, its blur, radius and shadow. Build the rest on it in place.
pub struct PopupPanel;

impl PopupPanel {
    pub fn into_div(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
        popup_look(div().id(id.into()), cx.theme())
    }
}
