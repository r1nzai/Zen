//! A checkbox: Zen's Checkbox.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, Div, ElementId, FontWeight, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Stateful, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Icon, IconName, animated_value, css_shadow,
    interaction::{control_focus, kept, pressed},
    motion::ease,
    styles::{ring, transition},
};

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// A checkbox. The tick draws itself in when checked; `indeterminate` shows a dash. Its children
/// are its label (and `description` a line under it). Space flips it.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    indeterminate: bool,
    invalid: bool,
    disabled: bool,
    label: Option<SharedString>,
    description: Option<AnyElement>,
    children: Vec<AnyElement>,
    on_change: Option<OnChange>,
    selector: Option<String>,
    focusable: bool,
    element: Vec<MapElement>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            indeterminate: false,
            invalid: false,
            disabled: false,
            label: None,
            description: None,
            children: Vec::new(),
            on_change: None,
            selector: None,
            focusable: true,
            element: Vec::new(),
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Shows a dash instead of the tick, e.g. when some of a group are checked.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its accessible name, when it has no label of its own.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A muted line under the label.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// What tests find it by, when its id isn't (an id that tells apart many of a kind).
    pub fn debug_selector(mut self, selector: impl FnOnce() -> String) -> Self {
        self.selector = Some(selector());
        self
    }

    /// Off where the app's own keys move between its controls (a flyout over a list): not a Tab
    /// stop, and a click leaves the keyboard where it is.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Adds to the element it draws what's the app's own, after Zen's look and handlers: keys of
    /// its own, a name for assistive technology from what's around it. Each call adds to the
    /// ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }
}

impl ParentElement for Checkbox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let default = self.default_checked;
        let (checked, store) = kept(&self.id, "checked", self.checked, || default, window, cx);
        let filled = checked || self.indeterminate;
        let tick = if checked { 1.0 } else { 0.0 };
        let tick = animated_value(
            (self.id.clone(), "tick"),
            tick,
            tick,
            300,
            ease::css_out(),
            window,
            cx,
        );
        let enabled = !self.disabled;

        let mut shadows: Vec<_> = focus_visible.then(|| ring(&t)).into_iter().collect();
        if filled {
            shadows.push(css_shadow(
                t.glow.color(0.8 * t.glow_k()),
                0.0,
                0.0,
                14.0,
                -2.0,
                false,
            ));
        }
        let border = if self.invalid {
            t.destructive.color(1.0)
        } else if filled {
            t.primary.color(1.0)
        } else {
            t.tint.color(t.zen_control_edge)
        };
        let hover_border = t.tint.color(t.zen_control_edge_hover);
        let mark = t.primary_foreground.color(1.0);
        let field = transition(
            div()
                .id(self.id.clone())
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(18.0))
                .rounded(px(5.0))
                .border_1()
                .border_color(border)
                .bg(if filled {
                    t.primary.color(1.0)
                } else {
                    t.tint.color(0.04)
                })
                .shadow(shadows),
            200,
        )
        .role(Role::CheckBox)
        .when(self.invalid, |b| b.aria_invalid(true))
        .aria_toggled(match (self.indeterminate, checked) {
            (true, _) => Toggled::Mixed,
            (false, true) => Toggled::True,
            (false, false) => Toggled::False,
        })
        .when_some(self.label, |b, label| b.aria_label(label))
        .when(enabled && !filled && !self.invalid, |b| {
            b.hover(move |s| s.border_color(hover_border))
        })
        .when(enabled && self.focusable, |b| b.track_focus(&focus))
        .when(!enabled, |b| b.layer_opacity(0.5))
        .map(|b| {
            if self.indeterminate {
                b.child(Icon::new(IconName::MinusMicro).size(px(14.0)).color(mark))
            } else {
                // Uncovered from left to right, as if drawn.
                b.child(
                    div()
                        .absolute()
                        .left(px(1.0))
                        .top(px(1.0))
                        .w(px(14.0 * tick))
                        .h(px(14.0))
                        .overflow_hidden()
                        .layer_opacity(tick)
                        .child(Icon::new(IconName::CheckMicro).size(px(14.0)).color(mark)),
                )
            }
        });

        let on_change = self.on_change;
        let toggle = Rc::new(move |window: &mut Window, cx: &mut App| {
            store.update(cx, |v, _| *v = !checked);
            if let Some(handler) = &on_change {
                handler(!checked, window, cx);
            }
            window.refresh();
        });
        let cursor = if enabled {
            CursorStyle::PointingHand
        } else {
            CursorStyle::OperationNotAllowed
        };
        let field = field.cursor(cursor).when(enabled, |b| {
            let (toggle, asked) = (toggle.clone(), toggle.clone());
            b.on_click(move |event, window, cx| {
                cx.stop_propagation();
                if pressed(event) {
                    toggle(window, cx)
                }
            })
            // A screen reader's click arrives as Enter, which a check box leaves alone: it's
            // asked for here instead.
            .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
                asked(window, cx)
            })
        });
        let selector = self.selector.unwrap_or_else(|| self.id.to_string());
        let field = field.debug_selector(move || selector);
        let field = self.element.into_iter().fold(field, |b, f| f(b));
        if self.children.is_empty() {
            return field.into_any_element();
        }
        let focusable = self.focusable;
        div()
            .id((self.id.clone(), "label"))
            .flex()
            .items_start()
            .gap(px(10.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .cursor(cursor)
            .when(!enabled, |l| l.layer_opacity(0.6))
            .when(enabled, |l| {
                l.on_click(move |_, window, cx| {
                    if focusable {
                        focus.focus(window, cx);
                    }
                    toggle(window, cx)
                })
            })
            .child(div().mt(px(1.0)).flex().child(field))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(self.children)
                    .when_some(self.description, |d, description| {
                        d.child(
                            div()
                                .text_size(px(12.0))
                                .line_height(px(16.0))
                                .text_color(t.muted_foreground.color(1.0))
                                .child(description),
                        )
                    }),
            )
            .into_any_element()
    }
}
