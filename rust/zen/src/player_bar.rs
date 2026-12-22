use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, Role, SharedString, StyleRefinement,
    Window, div, prelude::*, px,
};

use crate::{ActiveTheme, GlassExt, GlowEdgeExt, TabBar, macros::styled_parent};

/// What's playing, along the bottom of its (relative) box: a glass bar for the cover, the title,
/// the controls and a SeekBar, laid out as you like.
#[derive(IntoElement)]
pub struct PlayerBar {
    id: ElementId,
    on_tab_bar: bool,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl PlayerBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_tab_bar: false,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Whether there's a TabBar under it, for it to sit on.
    pub fn on_tab_bar(mut self, on_tab_bar: bool) -> Self {
        self.on_tab_bar = on_tab_bar;
        self
    }

    /// Its name for assistive technology, e.g. "Now playing".
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

styled_parent!(PlayerBar);

impl RenderOnce for PlayerBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let under = if self.on_tab_bar { TabBar::HEIGHT } else { 0.0 };
        let mut bar = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(under))
            .flex()
            .items_center()
            .gap(px(16.0))
            .px(px(16.0))
            .py(px(12.0))
            .glass(&theme)
            .glass_blur()
            .border_0()
            .border_t_1();
        bar.style().refine(&self.style);
        bar.id(self.id)
            .role(Role::Region)
            .when_some(self.label, |b, label| b.aria_label(label))
            .children(self.children)
            .glow_edge(window)
    }
}
