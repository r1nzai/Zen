use gpui::{
    AnyElement, App, CursorStyle, ElementId, IntoElement, MouseButton, RenderOnce, StyleRefinement,
    Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, FieldControl, FieldSize, TextSize, ZenTextExt,
    input::{TextProps, text_control},
    macros::styled_parent,
    styles::{FieldLook, field_box},
};

/// A field with slots: compose an InputGroupInput with InputGroupAddons before or after it (a
/// currency symbol, an icon, a unit, a button, a menu trigger). The whole group looks like one
/// field and glows while anything in it has focus; clicking an addon's text focuses the input.
#[derive(IntoElement)]
pub struct InputGroup {
    id: ElementId,
    size: FieldSize,
    invalid: bool,
    disabled: bool,
    pub(crate) border: Option<gpui::Hsla>,
    pub(crate) description: Option<gpui::SharedString>,
    pub(crate) auto_focus: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl InputGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: FieldSize::Default,
            invalid: false,
            disabled: false,
            border: None,
            description: None,
            auto_focus: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Shows the field in its error state.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Disables its input, and dims it all.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Height, matching Button's: sm (32px), default (40px) or lg (44px).
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

styled_parent!(InputGroup);

impl RenderOnce for InputGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let around = FieldControl::around();
        let handle = |key: &'static str, window: &mut Window, cx: &mut App| {
            window
                .use_keyed_state((self.id.clone(), key), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        };
        let (group, own) = (handle("group", window, cx), handle("input", window, cx));
        let mut field = around.unwrap_or(FieldControl {
            focus: own,
            label: None,
            description: None,
            invalid: false,
            disabled: false,
        });
        field.invalid |= self.invalid;
        field.disabled |= self.disabled;
        field.description = self.description.or(field.description);
        if self.auto_focus {
            let input = field.focus.clone();
            window.defer(cx, move |window, cx| input.focus(window, cx));
        }
        let look = FieldLook {
            open: false,
            focused: group.contains_focused(window, cx),
            invalid: field.invalid,
            disabled: field.disabled,
            border: self.border,
        };
        let (input, disabled) = (field.focus.clone(), field.disabled);
        let mut shell = field_box(self.id, &t, self.size, look, &self.style)
            .track_focus(&group)
            .w_full()
            .gap(px(6.0))
            .cursor(if disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::IBeam
            })
            // Controls in addons take their own presses first; the rest focuses the input.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !window.default_prevented() {
                    window.prevent_default();
                    if !disabled {
                        input.focus(window, cx);
                    }
                }
            });
        shell.style().refine(&self.style);
        shell.children(
            self.children
                .into_iter()
                .map(|child| field.clone().scope(child)),
        )
    }
}

/// The input inside an InputGroup: borderless, filling the space between the addons.
#[derive(IntoElement)]
pub struct InputGroupInput {
    id: ElementId,
    pub(crate) text: TextProps,
    style: StyleRefinement,
}

impl InputGroupInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: TextProps::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Shows bullets for what's typed.
    pub fn password(mut self) -> Self {
        self.text.options.masked = true;
        self
    }
}

text_control!(InputGroupInput);

impl gpui::Styled for InputGroupInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InputGroupInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let control = self.text.resolve(&self.id, window, cx);
        let mut input = control
            .attach(div().id(self.id), cx)
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .h_full()
            .text(TextSize::Sm)
            .child(div().flex_1().min_w_0().child(control.text()));
        input.style().refine(&self.style);
        input
    }
}

/// Content before or after the input: text, an icon, a button or a menu trigger.
#[derive(IntoElement, Default)]
pub struct InputGroupAddon {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl InputGroupAddon {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(InputGroupAddon);

impl RenderOnce for InputGroupAddon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let mut addon = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .text(TextSize::Sm)
            .text_color(t.muted_foreground.color(1.0));
        addon.style().refine(&self.style);
        addon.children(self.children)
    }
}
