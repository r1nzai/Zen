//! A few short options side by side, one chosen: Zen's Segmented.

use std::{cell::Cell, rc::Rc};

type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

use gpui::{
    AnyElement, App, CursorStyle, Div, ElementId, FontWeight, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Stateful, Toggled, Window, div, prelude::*, px, quad,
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
    focusable: bool,
    fill: bool,
    items: Vec<SegmentedItem>,
    on_change: Option<OnChoose>,
}

/// One option: its value and what it shows.
pub struct SegmentedItem {
    value: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
    selector: Option<String>,
    element: Vec<MapElement>,
}

impl SegmentedItem {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            children: Vec::new(),
            selector: None,
            element: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What tests find it by.
    pub fn debug_selector(mut self, selector: impl FnOnce() -> String) -> Self {
        self.selector = Some(selector());
        self
    }

    /// Adds to the element it draws what's the app's own, after Zen's look and handlers: keys of
    /// its own, a tooltip, a size of its own (an icon-only option in a toolbar). Each call adds
    /// to the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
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
            focusable: true,
            fill: false,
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

    /// Off in a toolbar whose own keys move between its controls: no option is a Tab stop, and a
    /// click leaves the keyboard where it is.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// As wide as what holds it, its options sharing the width evenly (a flyout's sort order).
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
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
        let (focusable, fills) = (self.focusable, self.fill);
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
                let el = transition(
                    div()
                        .id(crate::child_id(&self.id, i))
                        .relative()
                        .flex()
                        .items_center()
                        .when(fills, |d| d.flex_1().min_w_0().justify_center())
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
                .children(item.children)
                .when_some(item.selector, |d, selector| {
                    d.debug_selector(move || selector)
                });
                let maps = item.element;
                let element = move |el: Stateful<Div>| maps.into_iter().fold(el, |el, f| f(el));
                if !usable {
                    return element(
                        el.cursor(CursorStyle::OperationNotAllowed)
                            .layer_opacity(0.5),
                    );
                }
                let (pick, keys) = (group.clone(), group.clone());
                let el = match focusable {
                    true => el
                        .track_focus(&focus)
                        .on_key_down(move |event, window, cx| keys.on_key(i, event, window, cx)),
                    false => el,
                };
                element(
                    el.cursor(CursorStyle::PointingHand)
                        .hover(move |s| s.text_color(foreground))
                        .active(|s| s.layer_scale(0.97))
                        .on_click(move |_, window, cx| match focusable {
                            true => pick.pick(i, window, cx),
                            false => pick.choose(i, window, cx),
                        }),
                )
            })
            .collect();

        let target = Rc::new(Cell::new(None));
        let chosen = group.chosen;
        let (fill, edge, radius) = (t.primary.color(0.15), t.primary.color(0.4), t.radius);
        let track = div()
            .relative()
            .flex()
            .when(fills, |d| d.w_full())
            .when(!fills, |d| d.flex_wrap())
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
            .when(fills, |d| d.w_full())
            .when(!fills, |d| d.items_start())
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
