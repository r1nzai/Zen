use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, IntoElement, RenderOnce, SharedString, StyleRefinement, Window,
    div, prelude::*, px,
};

use crate::{
    ActiveTheme, ZenTextExt,
    editor::OnText,
    input::TextProps,
    interaction::kept,
    intl::to_ascii_digits,
    styles::{edge_cover, given_corners, glow_focus, transition},
};

/// A one-time code (sign-in, verification): a box per character. It's one real field under the
/// boxes, so typing, pasting and deleting all work as in any field. `on_complete` gets the code
/// once every box is filled.
#[derive(IntoElement)]
pub struct CodeInput {
    id: ElementId,
    length: usize,
    value: Option<SharedString>,
    default_value: SharedString,
    on_change: Option<OnText>,
    on_complete: Option<OnText>,
    allowed: Rc<dyn Fn(char) -> bool>,
    disabled: bool,
    invalid: bool,
    label: Option<SharedString>,
    focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl CodeInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            length: 6,
            value: None,
            default_value: SharedString::default(),
            on_change: None,
            on_complete: None,
            allowed: Rc::new(|c| c.is_ascii_digit()),
            disabled: false,
            invalid: false,
            label: None,
            focus: None,
            style: StyleRefinement::default(),
        }
    }

    /// How many characters (boxes). Default 6.
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Called with the code when the last box is filled.
    pub fn on_complete(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_complete = Some(Rc::new(f));
        self
    }

    /// Whether a character counts; digits by default. Others typed or pasted are dropped.
    pub fn allowed(mut self, allowed: impl Fn(char) -> bool + 'static) -> Self {
        self.allowed = Rc::new(allowed);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Its name for assistive technology; a Field's label otherwise.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl gpui::Styled for CodeInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CodeInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let length = self.length;
        let filled = value.chars().count();
        let mut text = TextProps {
            label: self.label,
            focus: self.focus,
            invalid: self.invalid,
            ..TextProps::default()
        };
        text.options.value = Some(value.clone());
        text.options.disabled = self.disabled;
        // Typing goes on from the end, whichever box is pressed.
        text.options.at_end = true;
        let (on_change, on_complete, allowed) = (self.on_change, self.on_complete, self.allowed);
        let was = value.clone();
        text.options.on_change = Some(Rc::new(move |typed, window, cx| {
            let next: SharedString = to_ascii_digits(typed)
                .chars()
                .filter(|c| allowed(*c))
                .take(length)
                .collect::<String>()
                .into();
            window.refresh();
            if next == was {
                return;
            }
            store.update(cx, |v, _| *v = next.clone());
            if let Some(f) = &on_change {
                f(&next, window, cx);
            }
            if next.chars().count() == length
                && filled != length
                && let Some(f) = &on_complete
            {
                f(&next, window, cx);
            }
        }));
        let control = text.resolve(&self.id, window, cx);
        let look = control.look;
        let caret = control.editor.read(cx).caret_on();
        let chars: Vec<char> = value.chars().collect();
        let mut root = control
            .attach(div().id(self.id.clone()), cx)
            .relative()
            .flex()
            .flex_none()
            .gap(px(8.0))
            .when(look.disabled, |d| d.layer_opacity(0.5));
        root.style().refine(&self.style);
        root.children((0..length).map(|i| {
            let next = i == filled || (i == length - 1 && filled == length);
            let active = look.focused && next;
            let id = crate::child_id(&self.id, i);
            let (under, over) = if active {
                (t.glow.color(0.0), t.glow.color(0.6))
            } else {
                (t.glow.color(0.22), t.glow.color(0.0))
            };
            let over = if look.invalid {
                t.destructive.color(0.6)
            } else {
                over
            };
            transition(
                div()
                    .id(id.clone())
                    .relative()
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(under)
                    .bg(t.tint.color(if active { 0.05 } else { 0.035 }))
                    .shadow(if active { glow_focus(&t) } else { Vec::new() })
                    .child(edge_cover(
                        id,
                        given_corners(&StyleRefinement::default(), px(t.radius)),
                        over,
                    )),
                200,
            )
            .flex()
            .items_center()
            .justify_center()
            .w(px(40.0))
            .h(px(48.0))
            .font_mono()
            .text_size(px(18.0))
            .line_height(px(28.0))
            .children(chars.get(i).map(|c| c.to_string()))
            .when(active && i == filled && caret, |b| {
                b.child(
                    div()
                        .absolute()
                        .w(px(1.0))
                        .h(px(20.0))
                        .bg(t.foreground.color(1.0)),
                )
            })
        }))
        // The field itself, unseen: where typing goes and an input method looks.
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(0.0)
                .child(control.text()),
        )
    }
}
