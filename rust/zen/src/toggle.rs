//! On/off switch: Zen's Toggle.

use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, IntoElement, RenderOnce, Role, SharedString, Toggled, Window, div,
    hsla, prelude::*, px,
};

use crate::{
    ActiveTheme, css_shadow,
    interaction::{control_focus, kept},
    motion::ease,
    styles::{ring, transition},
};

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A switch. It keeps whether it's on itself (from `default_checked`) unless given `checked`;
/// Space and Enter flip it, as for a switch button.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    on_change: Option<OnChange>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            disabled: false,
            label: None,
            on_change: None,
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its accessible name, when no label beside it says what it's for.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let default = self.default_checked;
        let (on, store) = kept(&self.id, "on", self.checked, || default, window, cx);
        let mut shadows: Vec<_> = focus_visible.then(|| ring(&t)).into_iter().collect();
        if on {
            shadows.push(css_shadow(
                t.glow.color(0.8 * t.glow_k()),
                0.0,
                0.0,
                18.0,
                -2.0,
                false,
            ));
        }
        let black = |a: f32| hsla(0.0, 0.0, 0.0, a);
        let thumb = div()
            .id(crate::child_id(&self.id, 0))
            .size(px(18.0))
            .rounded_full()
            .bg(if on {
                hsla(0.0, 0.0, 1.0, 1.0)
            } else {
                t.zen_thumb_off
            })
            .shadow(vec![
                css_shadow(black(0.1), 0.0, 4.0, 6.0, -1.0, false),
                css_shadow(black(0.1), 0.0, 2.0, 4.0, -2.0, false),
            ])
            .layer_translate(px(if on { 20.0 } else { 0.0 }), px(0.0))
            .transition(std::time::Duration::from_millis(300), ease::out_soft());
        let switch = transition(
            div()
                .id(self.id.clone())
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .w(px(44.0))
                .h(px(24.0))
                .p(px(2.0))
                .rounded_full()
                .border_1()
                .border_color(if on {
                    t.glow.color(0.6)
                } else {
                    t.tint.color(t.zen_control_edge)
                })
                .bg(if on {
                    t.glow.color(0.4)
                } else {
                    t.tint.color(0.06)
                })
                .shadow(shadows),
            300,
        )
        .role(Role::Switch)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .when_some(self.label, |s, label| s.aria_label(label))
        .child(thumb);
        if self.disabled {
            return switch
                .cursor(CursorStyle::OperationNotAllowed)
                .layer_opacity(0.5);
        }
        let on_change = self.on_change;
        switch
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .on_click(move |_, window, cx| {
                store.update(cx, |v, _| *v = !on);
                if let Some(handler) = &on_change {
                    handler(!on, window, cx);
                }
                window.refresh();
            })
    }
}
