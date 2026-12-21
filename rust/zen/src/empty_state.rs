use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{ActiveTheme, TextSize, ZenTextExt, css_shadow, macros::styled_parent};

/// What a list or page shows when there is nothing in it yet, and what to do about it.
#[derive(IntoElement)]
pub struct EmptyState {
    icon: Option<AnyElement>,
    title: AnyElement,
    description: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl EmptyState {
    pub fn new(title: impl IntoElement) -> Self {
        Self {
            icon: None,
            title: title.into_any_element(),
            description: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Shown in a glowing tile; a 24px icon fits it.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }
}

styled_parent!(EmptyState);

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let mut state = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .px(px(24.0))
            .py(px(40.0))
            .text_center();
        state.style().refine(&self.style);
        state
            .children(self.icon.map(|icon| {
                div()
                    .mb(px(4.0))
                    .size(px(48.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(t.radius + 6.0))
                    .text_color(t.primary.color(1.0))
                    .bg(t.primary.color(0.1))
                    .shadow(vec![
                        css_shadow(t.primary.color(0.25), 0.0, 0.0, 0.0, 1.0, true),
                        css_shadow(t.glow.color(0.6 * t.glow_k()), 0.0, 0.0, 32.0, -6.0, false),
                    ])
                    .child(icon)
            }))
            .child(
                div()
                    .text(TextSize::Base)
                    .font_weight(FontWeight::SEMIBOLD)
                    .tracking_tight()
                    .text_color(t.foreground.color(1.0))
                    .child(self.title),
            )
            .children(self.description.map(|description| {
                div()
                    .max_w(px(384.0))
                    .text(TextSize::Sm)
                    .line_height(px(24.0))
                    .text_color(t.muted_foreground.color(1.0))
                    .child(description)
            }))
            .when(!self.children.is_empty(), |state| {
                state.child(
                    div()
                        .mt(px(8.0))
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap(px(8.0))
                        .children(self.children),
                )
            })
    }
}
