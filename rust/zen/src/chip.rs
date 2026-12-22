use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, IntoElement, RenderOnce, Role,
    StyleRefinement, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme,
    interaction::control_focus,
    macros::styled_parent,
    styles::{ring, transition},
};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A small rounded button that can be pressed in, for quick picks beside a field (e.g. common
/// tenures): `pressed` marks the one matching the field. For exactly one of a few options, use
/// Segmented.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    pressed: bool,
    disabled: bool,
    on_click: Option<OnClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pressed: false,
            disabled: false,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

styled_parent!(Chip);

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let (border, bg, fg) = if self.pressed {
            (
                t.primary.color(0.4),
                t.primary.color(0.15),
                t.foreground.color(1.0),
            )
        } else {
            (
                t.tint.color(0.1),
                gpui::transparent_black(),
                t.muted_foreground.color(1.0),
            )
        };
        let (hover_border, foreground) = (t.tint.color(0.2), t.foreground.color(1.0));
        let pressed = self.pressed;
        let mut chip = transition(div().id(self.id), 150)
            .role(Role::Button)
            .aria_toggled(if pressed {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex()
            .flex_none()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .px(px(12.0))
            .py(px(4.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .whitespace_nowrap()
            .when(focus_visible, |c| c.shadow(vec![ring(&t)]))
            .track_focus(&focus);
        chip = if self.disabled {
            chip.cursor(CursorStyle::OperationNotAllowed)
        } else {
            chip.cursor(CursorStyle::PointingHand)
                .when(!pressed, |c| {
                    c.hover(move |s| s.border_color(hover_border).text_color(foreground))
                })
                .active(|s| s.layer_scale(0.97))
                .when_some(self.on_click, |c, handler| c.on_click(handler))
        };
        chip.style().refine(&self.style);
        chip.children(self.children)
    }
}
