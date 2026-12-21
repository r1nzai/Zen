//! Choose one of a list: Zen's RadioGroup and Radio.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Toggled, Window, cubic_bezier, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Orientation, css_shadow,
    interaction::{OnChoose, OneOf},
    styles::{ring, transition},
};

/// A group of round radios, one chosen. Arrow keys move and choose within it; Tab reaches only
/// the chosen one. It keeps its choice itself (from `default_value`) unless given `value`.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    label: Option<SharedString>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    disabled: bool,
    orientation: Orientation,
    radios: Vec<Radio>,
    on_change: Option<OnChoose>,
}

/// One option: its value, its label (children) and an optional muted description.
pub struct Radio {
    value: SharedString,
    disabled: bool,
    description: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Radio {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            description: None,
            children: Vec::new(),
        }
    }

    /// Can't be chosen, and the arrow keys skip it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }
}

impl ParentElement for Radio {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>, radios: impl IntoIterator<Item = Radio>) -> Self {
        Self {
            id: id.into(),
            label: None,
            value: None,
            default_value: None,
            disabled: false,
            orientation: Orientation::Vertical,
            radios: radios.into_iter().collect(),
            on_change: None,
        }
    }

    /// Shown above the options, naming the group.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The chosen option when you keep it, or None for none yet.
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

    /// Options in a column (the default) or wrapping in a row.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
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

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let group = OneOf::new(
            &self.id,
            self.radios.iter().map(|r| r.value.clone()).collect(),
            self.radios
                .iter()
                .map(|r| !(r.disabled || self.disabled))
                .collect(),
            self.value,
            self.default_value,
            self.on_change,
            window,
            cx,
        );
        let keyboard = window.last_input_was_keyboard();
        let glow = t.glow_k();

        let radios = self.radios.into_iter().enumerate().map(|(i, radio)| {
            let on = group.chosen == Some(i);
            let focus = group.focus(i);
            let focus_visible = focus.is_focused(window) && keyboard;
            let mut shadows: Vec<_> = focus_visible.then(|| ring(&t)).into_iter().collect();
            if on {
                shadows.push(css_shadow(
                    t.glow.color(0.8 * glow),
                    0.0,
                    0.0,
                    14.0,
                    -3.0,
                    false,
                ));
            }
            let hover_border = t.tint.color(t.zen_control_edge_hover);
            let usable = group.enabled(i);
            let id = crate::child_id(&self.id, i);
            let pick = {
                let group = group.clone();
                move |window: &mut Window, cx: &mut App| group.pick(i, window, cx)
            };
            let circle = transition(
                div()
                    .id(id.clone())
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(18.0))
                    .rounded_full()
                    .border_1()
                    .border_color(if on {
                        t.primary.color(1.0)
                    } else {
                        t.tint.color(t.zen_control_edge)
                    })
                    .bg(t.tint.color(0.04))
                    .shadow(shadows),
                200,
            )
            .role(Role::RadioButton)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .aria_position_in_set(i + 1)
            .aria_size_of_set(group.len())
            .when(usable && !on, |c| {
                c.hover(move |s| s.border_color(hover_border))
            })
            .when(usable, |c| {
                let (pick, group) = (pick.clone(), group.clone());
                c.track_focus(&focus)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        pick(window, cx);
                    })
                    .on_key_down(move |event, window, cx| group.on_key(i, event, window, cx))
            })
            .child(
                div()
                    .id((id.clone(), "dot"))
                    .absolute()
                    .size(px(8.0))
                    .rounded_full()
                    .bg(t.primary.color(1.0))
                    .shadow(vec![css_shadow(
                        t.glow.color(0.9 * glow),
                        0.0,
                        0.0,
                        8.0,
                        0.0,
                        false,
                    )])
                    .layer_scale(if on { 1.0 } else { 0.0 })
                    .transition(
                        std::time::Duration::from_millis(200),
                        cubic_bezier(0.3, 1.6, 0.5, 1.0),
                    ),
            );
            div()
                .id((id, "label"))
                .flex()
                .items_start()
                .gap(px(10.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .cursor(if usable {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::OperationNotAllowed
                })
                .when(!usable, |l| l.layer_opacity(0.6))
                .when(usable, |l| {
                    l.on_click(move |_, window, cx| pick(window, cx))
                })
                .child(div().mt(px(1.0)).flex().child(circle))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .children(radio.children)
                        .when_some(radio.description, |d, description| {
                            d.child(
                                div()
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(t.muted_foreground.color(1.0))
                                    .child(description),
                            )
                        }),
                )
        });

        let options = div()
            .id((self.id.clone(), "options"))
            .flex()
            .role(Role::RadioGroup)
            .when_some(self.label.clone(), |g, label| g.aria_label(label))
            .map(|g| match self.orientation {
                Orientation::Vertical => g.flex_col().gap(px(10.0)),
                Orientation::Horizontal => g.flex_wrap().gap_x(px(20.0)).gap_y(px(8.0)),
            })
            .children(radios);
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
            .child(options)
    }
}
