use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, StyleRefinement, Window,
    div, prelude::*, px,
};

use crate::{
    ActiveTheme, Align, Side,
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, PopupWidth, popup_look},
};

/// A preview of what a link points to, e.g. a person or an account: a glass card shown after the
/// pointer rests on the link (`open_delay`), or while it has keyboard focus, and kept while the
/// pointer or focus is on the card. Escape hides it. Everything in it should be reachable by
/// following the link too. Its children are the card's.
#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    trigger: Option<AnyElement>,
    open_ms: u32,
    close_ms: u32,
    align: Align,
    offset: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl HoverCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            open_ms: 500,
            close_ms: 200,
            align: Align::Start,
            offset: 8.0,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// What the card previews, usually a Button in the Link variant.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// How long the pointer rests on the trigger before the card shows. Default 500.
    pub fn open_delay_ms(mut self, ms: u32) -> Self {
        self.open_ms = ms;
        self
    }

    /// How long it stays after the pointer leaves, so the pointer can reach it. Default 200.
    pub fn close_delay_ms(mut self, ms: u32) -> Self {
        self.close_ms = ms;
        self
    }

    /// Lined up with the trigger's start (the default) or end edge, or centred on it.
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

impl gpui::Styled for HoverCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for HoverCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for HoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kind = Kind::Hover {
            open_ms: self.open_ms,
            close_ms: self.close_ms,
        };
        let popup = Popup::of(&self.id, kind, None, window, cx);
        let place = Placement {
            side: Side::Below,
            align: self.align,
            offset: self.offset,
            width: PopupWidth::Auto,
            level: 0.0,
            edge: 0.0,
        };
        let (id, style, children) = (self.id.clone(), self.style, self.children);
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            self.trigger.unwrap_or_else(|| div().into_any_element()),
            move |_, cx| {
                let mut shell = popup_look(div().id((id, "panel")), cx.theme())
                    .w(px(288.0))
                    .p(px(16.0));
                shell.style().refine(&style);
                Panel {
                    shell,
                    children,
                    rows: true,
                }
            },
        )
    }
}
