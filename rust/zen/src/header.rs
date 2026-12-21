use gpui::{
    AnyElement, App, FocusHandle, FontWeight, IntoElement, RenderOnce, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, GlowEdgeExt, TextSize, ZenTextExt,
    macros::styled_parent,
    styles,
    text::{MD, at_least},
};

/// A bar across the top of the window: the page colour, translucent and heavily blurred, over a
/// hairline. Keep it on top of the content that scrolls under it.
///
/// With `skip_to`, its first stop for the keyboard is a "Skip to content" link, hidden until
/// focused, that moves focus past the bar's links to the page's main content (WCAG 2.4.1).
#[derive(IntoElement, Default)]
pub struct Header {
    skip_to: Option<FocusHandle>,
    skip_label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Header {
    pub fn new() -> Self {
        Self::default()
    }

    /// Where "Skip to content" moves focus: the main content's handle.
    pub fn skip_to(mut self, main: FocusHandle) -> Self {
        self.skip_to = Some(main);
        self
    }

    /// The skip link's text, in place of the messages' "Skip to content".
    pub fn skip_label(mut self, label: impl Into<SharedString>) -> Self {
        self.skip_label = Some(label.into());
        self
    }
}

styled_parent!(Header);

impl RenderOnce for Header {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let md = at_least(window, MD);
        let skip = self.skip_to.map(|main| {
            let label = self
                .skip_label
                .unwrap_or_else(|| cx.locale().messages.skip_to_content());
            let (focus, _) = crate::interaction::control_focus(&"zen-skip".into(), window, cx);
            let focused = focus.is_focused(window);
            div()
                .id("zen-skip")
                .track_focus(&focus)
                .on_click(move |_, window, cx| main.focus(window, cx))
                .absolute()
                .left(px(16.0))
                .top(px(8.0))
                .when(!focused, |link| link.layer_opacity(0.0))
                .rounded(px(t.radius))
                .bg(t.primary.color(1.0))
                .text_color(t.primary_foreground.color(1.0))
                .text(TextSize::Sm)
                .font_weight(FontWeight::MEDIUM)
                .px(px(12.0))
                .py(px(8.0))
                .shadow(vec![styles::ring(&t)])
                .child(label)
        });
        let mut inner = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(if md { 24.0 } else { 16.0 }))
            .px(px(if md { 24.0 } else { 16.0 }))
            .py(px(if md { 12.0 } else { 10.0 }));
        inner.style().refine(&self.style);
        div()
            .relative()
            .border_b_1()
            .border_color(t.tint.color(0.05))
            .bg(t.background.color(0.6))
            .backdrop_blur(px(24.0))
            .children(skip)
            .child(inner.children(self.children))
            .glow_edge(window)
    }
}
