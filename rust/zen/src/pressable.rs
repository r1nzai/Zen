use gpui::{App, CursorStyle, Div, Role, SharedString, Stateful, prelude::*};

use crate::{ActiveTheme, styles::ring};

/// Makes a box of your own (a cover, a tile) a button.
pub trait PressableExt: Sized {
    /// A button called `label`: a Tab stop with Zen's focus ring, pressed with Enter and Space as
    /// with a click, and said as a button. Give it what it does with `on_click`, and another
    /// `role` or a `track_focus` of its own after this if it needs one.
    fn pressable(self, label: impl Into<SharedString>, cx: &App) -> Self;
}

impl PressableExt for Stateful<Div> {
    fn pressable(self, label: impl Into<SharedString>, cx: &App) -> Self {
        let ring = ring(&cx.theme().tokens);
        self.role(Role::Button)
            .aria_label(label)
            .tab_index(0)
            .cursor(CursorStyle::PointingHand)
            .focus_visible(move |s| s.shadow(vec![ring]))
    }
}
