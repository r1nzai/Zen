use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Alert, FieldControl, Icon, IconName, TextSize, Tone, ZenTextExt,
    macros::styled_parent,
};

/// A labelled form control with an optional hint and error. The control inside, however deep,
/// takes the label as its name, the hint or error as its description, and shows the error;
/// clicking the label focuses it. The error shows in place of the hint until it's fixed.
#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    label: SharedString,
    hint: Option<SharedString>,
    error: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Field {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            hint: None,
            error: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Help text under the control.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Error under the control, in place of the hint; marks it invalid.
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }
}

styled_parent!(Field);

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let focus = window
            .use_keyed_state((self.id.clone(), "control"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let control = FieldControl {
            focus: focus.clone(),
            label: Some(self.label.clone()),
            description: self.error.clone().or(self.hint.clone()),
            invalid: self.error.is_some(),
            disabled: false,
        };
        let label = div()
            .id((self.id.clone(), "label"))
            .role(Role::Label)
            .text_size(px(14.0))
            .line_height(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .child(self.label)
            .on_click(move |_, window, cx| focus.focus(window, cx));
        let mut field = div().id(self.id.clone()).flex().flex_col().gap(px(8.0));
        field.style().refine(&self.style);
        field
            .child(label)
            .children(
                self.children
                    .into_iter()
                    .map(|child| control.clone().scope(child)),
            )
            .map(|field| match (self.error, self.hint) {
                (Some(error), _) => field.child(
                    div()
                        .id((self.id, "error"))
                        .role(Role::Alert)
                        .aria_label(error.clone())
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text(TextSize::Xs)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.destructive.color(1.0))
                        .child(Icon::new(IconName::ExclamationTriangleMicro).size(px(14.0)))
                        .child(error),
                ),
                (None, Some(hint)) => field.child(
                    div()
                        .text(TextSize::Xs)
                        .text_color(t.muted_foreground.color(1.0))
                        .child(hint),
                ),
                (None, None) => field,
            })
    }
}

/// A message for a form as a whole: an error or success in a tinted box, or a quiet note.
#[derive(IntoElement, Default)]
pub struct FormMessage {
    tone: Tone,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl FormMessage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

styled_parent!(FormMessage);

impl RenderOnce for FormMessage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut alert = Alert::new()
            .tone(self.tone)
            .plain(self.tone == Tone::Default)
            .children(self.children);
        alert.style().refine(&self.style);
        alert
    }
}
