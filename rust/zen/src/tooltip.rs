use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Role, StyleRefinement,
    Window, div, prelude::*,
};

use crate::{
    ActiveTheme, Align, Side,
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, PopupWidth, popup_look},
};

/// A short hint shown while the pointer is over its trigger or the trigger has keyboard focus;
/// Escape hides it. Its children are the hint, on glass styled as any element (`px_3()`,
/// `text_xs()`). For anything to click or fill in, use Popover.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    trigger: Option<AnyElement>,
    side: Side,
    align: Align,
    offset: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            side: Side::Below,
            align: Align::Center,
            offset: 5.0,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// What it describes: something that takes focus, so the keyboard shows it too.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Below the trigger (the default), or beside it, as for the icons of a collapsed sidebar.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Centred on the trigger (the default), or lined up with its start or end edge.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap from the trigger, in pixels.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }
}

impl gpui::Styled for Tooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Tooltip {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kind = Kind::Hover {
            open_ms: 0,
            close_ms: 100,
        };
        let popup = Popup::of(&self.id, kind, None, window, cx);
        let place = Placement {
            side: self.side,
            align: self.align,
            offset: self.offset,
            width: match self.side {
                Side::Below => PopupWidth::AtLeast,
                Side::Beside => PopupWidth::Auto,
            },
            level: 0.0,
        };
        let (id, style, children) = (self.id.clone(), self.style, self.children);
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Fade,
            self.trigger.unwrap_or_else(|| div().into_any_element()),
            move |_, cx| {
                let mut shell = popup_look(div().id((id, "panel")), cx.theme()).role(Role::Tooltip);
                shell.style().refine(&style);
                Panel {
                    shell,
                    children,
                    rows: false,
                }
            },
        )
    }
}

/// A tooltip's card by itself, with no trigger or hover of its own: for an owner that shows it
/// itself, e.g. in GPUI's own `.tooltip(...)`. Its children are the hint, on Zen's glass styled
/// as any element (`px_3()`, `text_xs()`).
#[derive(IntoElement)]
pub struct TooltipCard {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl TooltipCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl gpui::Styled for TooltipCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TooltipCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for TooltipCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut card = popup_look(div().id(self.id), cx.theme()).role(Role::Tooltip);
        card.style().refine(&self.style);
        card.children(self.children)
    }
}
