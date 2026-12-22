//! A few short options side by side, one chosen: Zen's Segmented.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Toggled, Window, div, prelude::*, px, quad,
};

use crate::{
    ActiveTheme, GlowEdgeExt,
    indicator::indicator,
    interaction::{OnChoose, OneOf},
    styles::{ring, transition},
};

/// Options in a pill-shaped track, the chosen one under a box that slides to it. Arrow keys
/// move and choose; Tab reaches only the chosen one.
#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    disabled: bool,
    items: Vec<SegmentedItem>,
    on_change: Option<OnChoose>,
}

/// One option: its value and what it shows.
pub struct SegmentedItem {
    value: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl SegmentedItem {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for SegmentedItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Segmented {
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = SegmentedItem>) -> Self {
        Self {
            id: id.into(),
            label: None,
            aria_label: None,
            value: None,
            default_value: None,
            disabled: false,
            items: items.into_iter().collect(),
            on_change: None,
        }
    }

    /// Its name for assistive technology, when a heading beside it already shows it.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Shown above, naming the options.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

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

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let group = OneOf::new(
            &self.id,
            self.items.iter().map(|i| i.value.clone()).collect(),
            self.items
                .iter()
                .map(|i| !(i.disabled || self.disabled))
                .collect(),
            self.value,
            self.default_value,
            self.on_change,
            window,
            cx,
        );
        let keyboard = window.last_input_was_keyboard();
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));

        let items: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                let on = group.chosen == Some(i);
                let usable = group.enabled(i);
                let focus = group.focus(i);
                let focus_visible = focus.is_focused(window) && keyboard;
                let item = transition(
                    div()
                        .id(crate::child_id(&self.id, i))
                        .relative()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px_3()
                        .py(px(6.0))
                        .rounded(px(t.radius))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if on { foreground } else { muted })
                        .shadow(focus_visible.then(|| ring(&t)).into_iter().collect()),
                    300,
                )
                .role(Role::RadioButton)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .aria_position_in_set(i + 1)
                .aria_size_of_set(group.len())
                .children(item.children);
                if !usable {
                    return item
                        .cursor(CursorStyle::OperationNotAllowed)
                        .layer_opacity(0.5);
                }
                let (pick, keys) = (group.clone(), group.clone());
                item.track_focus(&focus)
                    .cursor(CursorStyle::PointingHand)
                    .hover(move |s| s.text_color(foreground))
                    .active(|s| s.layer_scale(0.97))
                    .on_click(move |_, window, cx| pick.pick(i, window, cx))
                    .on_key_down(move |event, window, cx| keys.on_key(i, event, window, cx))
            })
            .collect();

        let target = Rc::new(Cell::new(None));
        let chosen = group.chosen;
        let (fill, edge, radius) = (t.primary.color(0.15), t.primary.color(0.4), t.radius);
        let track = div()
            .relative()
            .flex()
            .flex_wrap()
            .gap_1()
            .p_1()
            .rounded(px(t.radius + 2.0))
            .border_1()
            .border_color(t.tint.color(0.1))
            .bg(t.tint.color(0.03))
            .on_children_prepainted({
                let target = target.clone();
                move |bounds, _, _| target.set(chosen.and_then(|i| bounds.get(i + 1).copied()))
            })
            .child(indicator(
                self.id.clone(),
                target,
                window,
                cx,
                move |at, _, window, _| {
                    window.paint_quad(quad(
                        at,
                        px(radius),
                        fill,
                        px(1.0),
                        edge,
                        Default::default(),
                    ))
                },
            ))
            .children(items)
            .glow_edge(window);
        div()
            .id(self.id)
            .role(Role::RadioGroup)
            .when_some(self.aria_label.or(self.label.clone()), |group, label| {
                group.aria_label(label)
            })
            .flex()
            .flex_col()
            .items_start()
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
            .child(track)
    }
}
