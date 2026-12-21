use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FontWeight, IntoElement, RenderOnce,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Tone,
    interaction::control_focus,
    macros::styled_parent,
    styles::{ring, transition},
};

/// A small rounded status that changes in place, e.g. an app's "Saving…", "Saved", "Not saved ·
/// Retry": an icon (a Spinner, a 14px Icon) and a few words. `quiet` fades it back once the news
/// is old. For an action inside it, such as Retry, use StatusPillAction; for a fixed label or
/// count, Badge.
#[derive(IntoElement)]
pub struct StatusPill {
    id: ElementId,
    tone: Tone,
    quiet: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl StatusPill {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: Tone::Default,
            quiet: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Positive in the accent colour (done), negative in red (failed); default is muted (in
    /// progress).
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Faded back into the page: the news is old.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }
}

styled_parent!(StatusPill);

impl RenderOnce for StatusPill {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let clear = gpui::transparent_black();
        let (border, bg, fg) = match (self.quiet, self.tone) {
            (true, _) => (clear, clear, t.muted_foreground.color(1.0)),
            (false, Tone::Default) => (
                t.tint.color(0.1),
                t.tint.color(0.05),
                t.muted_foreground.color(1.0),
            ),
            (false, Tone::Positive) => (
                t.primary.color(0.35),
                t.primary.color(0.12),
                t.primary.color(1.0),
            ),
            (false, Tone::Negative) => (
                t.destructive.color(0.4),
                t.destructive.color(0.1),
                t.destructive.color(1.0),
            ),
        };
        let mut pill = transition(div().id(self.id), 300)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.0))
            .rounded_full()
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .px(px(10.0))
            .py(px(4.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap();
        pill.style().refine(&self.style);
        pill.children(self.children)
    }
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A text button inside a StatusPill, e.g. Retry, in the pill's colour.
#[derive(IntoElement)]
pub struct StatusPillAction {
    id: ElementId,
    on_click: Option<OnClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl StatusPillAction {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

styled_parent!(StatusPillAction);

impl RenderOnce for StatusPillAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let mut action = div()
            .id(self.id)
            .ml(px(2.0))
            .rounded_full()
            .underline_offset(px(2.0))
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus)
            .when(focus_visible, |a| a.shadow(vec![ring(&t)]))
            .when_some(self.on_click, |a, handler| a.on_click(handler));
        action.style().refine(&self.style);
        action.children(self.children)
    }
}
