//! A field that opens a popup: what Select, Combobox and the pickers are while closed.

use gpui::{
    App, CursorStyle, Div, ElementId, FocusHandle, Role, SharedString, Stateful, StyleRefinement,
    Window, prelude::*, px,
};

use crate::{
    ActiveTheme, FieldControl, FieldSize,
    interaction::control_focus,
    styles::{FieldLook, field_box},
};

/// What the component is given of its field; the field around it says the rest.
#[derive(Clone, Default)]
pub(crate) struct FieldProps {
    pub size: FieldSize,
    pub disabled: bool,
    pub invalid: bool,
    pub label: Option<SharedString>,
}

/// The builders those props have on each component.
macro_rules! field_props {
    ($component:ty) => {
        impl $component {
            /// Height, matching Button's: sm (32px), default (40px) or lg (44px).
            pub fn size(mut self, size: $crate::FieldSize) -> Self {
                self.field.size = size;
                self
            }

            pub fn disabled(mut self, disabled: bool) -> Self {
                self.field.disabled = disabled;
                self
            }

            pub fn invalid(mut self, invalid: bool) -> Self {
                self.field.invalid = invalid;
                self
            }

            /// Its name for assistive technology; a Field's label otherwise.
            pub fn aria_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
                self.field.label = Some(label.into());
                self
            }
        }

        impl gpui::Styled for $component {
            fn style(&mut self) -> &mut gpui::StyleRefinement {
                &mut self.style
            }
        }
    };
}
pub(crate) use field_props;

pub(crate) struct FieldTrigger {
    pub focus: FocusHandle,
    /// Focused from the keyboard.
    pub visible: bool,
    pub disabled: bool,
    pub label: Option<SharedString>,
    description: Option<SharedString>,
    size: FieldSize,
    invalid: bool,
}

impl FieldProps {
    pub fn trigger(self, id: &ElementId, window: &mut Window, cx: &mut App) -> FieldTrigger {
        let field = FieldControl::around();
        let around = field.as_ref();
        let (own, _) = control_focus(id, window, cx);
        let focus = around.map_or(own, |f| f.focus.clone().tab_stop(true));
        FieldTrigger {
            visible: focus.is_focused(window) && window.last_input_was_keyboard(),
            focus,
            disabled: self.disabled || around.is_some_and(|f| f.disabled),
            invalid: self.invalid || around.is_some_and(|f| f.invalid),
            label: self.label.or(around.and_then(|f| f.label.clone())),
            description: field.and_then(|f| f.description),
            size: self.size,
        }
    }
}

impl FieldTrigger {
    /// The field, `value` being what it holds in words; `look` styles it before `style` does.
    pub fn shell(
        &self,
        id: ElementId,
        open: bool,
        value: Option<SharedString>,
        style: &StyleRefinement,
        look: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
        cx: &App,
    ) -> Stateful<Div> {
        let states = FieldLook {
            focused: self.visible,
            open,
            invalid: self.invalid,
            disabled: self.disabled,
            border: None,
        };
        let shell = field_box(id, &cx.theme().tokens, self.size, states, style)
            .role(Role::ComboBox)
            .aria_expanded(open)
            .when(self.invalid, |f| f.aria_invalid(true))
            .when_some(self.label.clone(), |f, label| f.aria_label(label))
            .when_some(self.description.clone(), |f, d| f.aria_description(d))
            .when_some(value, |f, value| f.aria_value(value))
            .w_full()
            .justify_between()
            .gap(px(8.0))
            .line_height(px(20.0));
        let mut shell = look(shell);
        shell.style().refine(style);
        if self.disabled {
            shell.cursor(CursorStyle::OperationNotAllowed)
        } else {
            shell
                .track_focus(&self.focus)
                .cursor(CursorStyle::PointingHand)
        }
    }
}
