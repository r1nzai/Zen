use std::rc::Rc;

use gpui::{
    App, CursorStyle, Div, ElementId, Entity, FocusHandle, IntoElement, KeyDownEvent, MouseButton,
    RenderOnce, Role, SharedString, Stateful, StyleRefinement, TextAlign, Window, div, prelude::*,
};

use crate::{
    ActiveTheme, FieldControl, FieldSize,
    editor::{Editor, EditorElement, EditorOptions},
    styles::{FieldLook, field_box},
};

/// What Input, Textarea and InputGroupInput share: the text, and what they say of it.
macro_rules! text_control {
    ($component:ty) => {
        impl $component {
            /// The text, when you hold it: typing only shows once it comes back here.
            pub fn value(mut self, value: impl Into<gpui::SharedString>) -> Self {
                self.text.options.value = Some(value.into());
                self
            }

            /// What it starts with, when it keeps its own text.
            pub fn default_value(mut self, value: impl Into<gpui::SharedString>) -> Self {
                self.text.default = value.into();
                self
            }

            pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> Self {
                self.text.options.placeholder = placeholder.into();
                self
            }

            pub fn on_change(
                mut self,
                on_change: impl Fn(&gpui::SharedString, &mut gpui::Window, &mut gpui::App) + 'static,
            ) -> Self {
                self.text.options.on_change = Some(std::rc::Rc::new(on_change));
                self
            }

            /// Called with the text on Enter (Ctrl+Enter, in a Textarea).
            pub fn on_submit(
                mut self,
                on_submit: impl Fn(&gpui::SharedString, &mut gpui::Window, &mut gpui::App) + 'static,
            ) -> Self {
                self.text.options.on_submit = Some(std::rc::Rc::new(on_submit));
                self
            }

            pub fn disabled(mut self, disabled: bool) -> Self {
                self.text.options.disabled = disabled;
                self
            }

            pub fn read_only(mut self, read_only: bool) -> Self {
                self.text.options.read_only = read_only;
                self
            }

            /// The most it holds, in UTF-16 units, as HTML's maxlength.
            pub fn max_length(mut self, max_length: usize) -> Self {
                self.text.options.max_length = Some(max_length);
                self
            }

            pub fn invalid(mut self, invalid: bool) -> Self {
                self.text.invalid = invalid;
                self
            }

            /// Its name for assistive technology; a Field's label otherwise.
            pub fn aria_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
                self.text.label = Some(label.into());
                self
            }

            /// A handle to focus it with; a Field's otherwise, or one of its own.
            pub fn track_focus(mut self, focus: &gpui::FocusHandle) -> Self {
                self.text.focus = Some(focus.clone());
                self
            }

            /// Takes the focus when it's first shown: an editor just opened.
            pub fn auto_focus(mut self) -> Self {
                self.text.auto_focus = true;
                self
            }
        }
    };
}
pub(crate) use text_control;

/// A text control's props, resolved against the field around it.
#[derive(Clone, Default)]
pub(crate) struct TextProps {
    pub options: EditorOptions,
    pub default: SharedString,
    pub invalid: bool,
    pub label: Option<SharedString>,
    pub focus: Option<FocusHandle>,
    pub auto_focus: bool,
    /// Sees each key first, and says whether it took it.
    pub on_key: Option<OnKey>,
    /// What it is, when it isn't plain text.
    pub role: Option<Role>,
}

pub(crate) type OnKey = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) -> bool>;

pub(crate) struct TextControl {
    pub editor: Entity<Editor>,
    pub look: FieldLook,
    label: Option<SharedString>,
    description: Option<SharedString>,
    options: EditorOptions,
    on_key: Option<OnKey>,
    role: Role,
}

impl TextProps {
    pub fn resolve(self, id: &ElementId, window: &mut Window, cx: &mut App) -> TextControl {
        let field = FieldControl::around();
        let mut options = self.options;
        options.disabled |= field.as_ref().is_some_and(|f| f.disabled);
        let focus = self.focus.or(field.as_ref().map(|f| f.focus.clone()));
        let default = self.default;
        let editor = Editor::of(id, focus, || default, options.clone(), window, cx);
        let focused = editor.read(cx).focus.is_focused(window);
        if self.auto_focus {
            let fresh = window.use_keyed_state((id.clone(), "fresh"), cx, |_, _| true);
            if fresh.update(cx, |fresh, _| std::mem::take(fresh)) {
                let focus = editor.read(cx).focus.clone();
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
        }
        let role = if options.multiline {
            Role::MultilineTextInput
        } else if options.masked {
            Role::PasswordInput
        } else {
            Role::TextInput
        };
        TextControl {
            on_key: self.on_key,
            role: self.role.unwrap_or(role),
            look: FieldLook {
                open: false,
                focused,
                invalid: self.invalid || field.as_ref().is_some_and(|f| f.invalid),
                disabled: options.disabled,
                border: None,
            },
            label: self.label.or(field.as_ref().and_then(|f| f.label.clone())),
            description: field.and_then(|f| f.description),
            editor,
            options,
        }
    }
}

impl TextControl {
    /// Makes `element` the control: focused by a click, typed and dragged in.
    pub fn attach(&self, element: Stateful<Div>, cx: &App) -> Stateful<Div> {
        let options = &self.options;
        let editor = &self.editor;
        let text = editor.read(cx).text();
        let element = element
            .role(self.role)
            .when(self.look.invalid, |e| e.aria_invalid(true))
            .when_some(self.label.clone(), |e, label| e.aria_label(label))
            .when_some(self.description.clone(), |e, d| e.aria_description(d))
            .when(!options.masked, |e| e.aria_value(text))
            .when(!options.placeholder.is_empty(), |e| {
                e.aria_placeholder(options.placeholder.clone())
            });
        if options.disabled {
            return element.cursor(CursorStyle::OperationNotAllowed);
        }
        let on_key = self.on_key.clone();
        let (press, keys) = (editor.clone(), editor.clone());
        element
            .key_context("TextField")
            .track_focus(&editor.read(cx).focus)
            .cursor(if options.read_only {
                CursorStyle::Arrow
            } else {
                CursorStyle::IBeam
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                press.update(cx, |editor, cx| editor.press(event, window, cx));
            })
            .on_key_down(move |event, window, cx| {
                // An input method has the keys while it's composing.
                let composing = keys.read(cx).buffer.marked.is_some();
                let taken = !composing && on_key.as_ref().is_some_and(|f| f(event, window, cx));
                if taken || keys.update(cx, |editor, cx| editor.key(event, window, cx)) {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            })
    }

    pub fn text(&self) -> EditorElement {
        EditorElement::new(self.editor.clone())
    }
}

/// A one-line text field.
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    size: FieldSize,
    pub(crate) text: TextProps,
    style: StyleRefinement,
}

impl Input {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: FieldSize::Default,
            text: TextProps::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Height, matching Button's: sm (32px), default (40px) or lg (44px).
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Shows bullets for what's typed.
    pub fn password(mut self) -> Self {
        self.text.options.masked = true;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.text.options.align = align;
        self
    }
}

text_control!(Input);

impl gpui::Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let control = self.text.resolve(&self.id, window, cx);
        let mut field = control
            .attach(
                field_box(self.id, &t, self.size, control.look, &self.style),
                cx,
            )
            .w_full()
            .line_height(gpui::px(20.0))
            .child(div().flex_1().min_w_0().child(control.text()));
        field.style().refine(&self.style);
        field
    }
}
