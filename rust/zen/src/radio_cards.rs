//! Choose one of a few options that show themselves: Zen's RadioCards and RadioCard.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StyleRefinement, Styled, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme,
    interaction::{OnChoose, OneOf},
    styles::{ring, spread, transition},
};

/// Bordered cards, one chosen: a radio group underneath. Style it to lay the cards out (a grid,
/// a row).
#[derive(IntoElement)]
pub struct RadioCards {
    id: ElementId,
    label: Option<SharedString>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    disabled: bool,
    cards: Vec<RadioCard>,
    on_change: Option<OnChoose>,
    style: StyleRefinement,
}

/// One option: its value and what the card shows.
pub struct RadioCard {
    value: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

crate::macros::styled_parent!(RadioCard);

impl RadioCard {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RadioCards {
    pub fn new(id: impl Into<ElementId>, cards: impl IntoIterator<Item = RadioCard>) -> Self {
        Self {
            id: id.into(),
            label: None,
            value: None,
            default_value: None,
            disabled: false,
            cards: cards.into_iter().collect(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Shown above the cards, naming the group.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The chosen card when you keep it, or None for none yet.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for RadioCards {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RadioCards {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let group = OneOf::new(
            &self.id,
            self.cards.iter().map(|c| c.value.clone()).collect(),
            self.cards
                .iter()
                .map(|c| !(c.disabled || self.disabled))
                .collect(),
            self.value,
            self.default_value,
            self.on_change,
            window,
            cx,
        );
        let keyboard = window.last_input_was_keyboard();
        let cards = self.cards.into_iter().enumerate().map(|(i, card)| {
            let on = group.chosen == Some(i);
            let focus = group.focus(i);
            let mut shadows = Vec::new();
            if focus.is_focused(window) && keyboard {
                shadows.push(ring(&t));
            }
            if on {
                shadows.push(spread(t.primary.color(0.15), 3.0));
            }
            let hover_border = t.tint.color(0.2);
            let mut element = transition(
                div()
                    .id(crate::child_id(&self.id, i))
                    .relative()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p(px(10.0))
                    .rounded(px(t.radius + 2.0))
                    .border_1()
                    .border_color(if on {
                        t.primary.color(0.6)
                    } else {
                        t.tint.color(0.1)
                    })
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(FontWeight::MEDIUM)
                    .shadow(shadows),
                200,
            )
            .role(Role::RadioButton)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .aria_position_in_set(i + 1)
            .aria_size_of_set(group.len());
            element.style().refine(&card.style);
            let element = element.children(card.children);
            if !group.enabled(i) {
                return element
                    .cursor(CursorStyle::OperationNotAllowed)
                    .layer_opacity(0.6);
            }
            let (pick, keys) = (group.clone(), group.clone());
            element
                .track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .when(!on, |c| c.hover(move |s| s.border_color(hover_border)))
                .active(|s| s.layer_scale(0.97))
                .on_click(move |_, window, cx| pick.pick(i, window, cx))
                .on_key_down(move |event, window, cx| keys.on_key(i, event, window, cx))
        });
        let mut options = div()
            .id((self.id.clone(), "options"))
            .role(Role::RadioGroup)
            .when_some(self.label.clone(), |g, label| g.aria_label(label));
        options.style().refine(&self.style);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .when_some(self.label, |g, label| {
                g.child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::MEDIUM)
                        .child(label),
                )
            })
            .child(options.children(cards))
    }
}
