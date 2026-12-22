//! The bar of sections along the bottom on small screens: Zen's TabBar.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce,
    Role, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Breakpoint, GlassExt, GlowEdgeExt, Icon, IconName, css_shadow, drop_shadow,
    interaction::control_focus, styles::transition,
};

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Glass along the bottom of its (relative) parent, a column per section; hidden from the `md`
/// width up unless `hide_from` says otherwise.
#[derive(IntoElement)]
pub struct TabBar {
    hide_from: Option<Breakpoint>,
    items: Vec<TabBarItem>,
}

/// One section: its icon, its label (children), whether it's current, and what a click does.
pub struct TabBarItem {
    id: ElementId,
    icon: Option<IconName>,
    active: bool,
    children: Vec<AnyElement>,
    on_click: Option<OnClick>,
}

impl TabBarItem {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            active: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for TabBarItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl TabBar {
    /// How much of the bottom it covers: the icon, the label, and the room round them.
    pub const HEIGHT: f32 = 1.0 + 2.0 * 10.0 + 20.0 + 4.0 + 1.5 * 0.68 * 16.0;

    pub fn new(items: impl IntoIterator<Item = TabBarItem>) -> Self {
        Self {
            hide_from: Some(Breakpoint::Md),
            items: items.into_iter().collect(),
        }
    }

    /// From which width it hides (a side nav takes over), or None to always show.
    pub fn hide_from(mut self, breakpoint: Option<Breakpoint>) -> Self {
        self.hide_from = breakpoint;
        self
    }
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.hide_from.is_some_and(|b| b.reached(window)) {
            return div().into_any_element();
        }
        let theme = cx.theme().clone();
        let t = theme.tokens;
        let count = self.items.len() as u16;
        let items: Vec<_> = self
            .items
            .into_iter()
            .map(|item| {
                let (focus, focus_visible) = control_focus(&item.id, window, cx);
                let color = if item.active {
                    t.primary.color(1.0)
                } else {
                    t.muted_foreground.color(1.0)
                };
                let glow = t.glow.color(0.8 * t.glow_k());
                let icon = item.icon.map(|name| {
                    let icon = Icon::new(name).size(px(20.0)).color(color);
                    if item.active {
                        drop_shadow(icon, glow, 0.0, 0.0, 8.0).into_any_element()
                    } else {
                        icon.into_any_element()
                    }
                });
                transition(
                    div()
                        .id(item.id)
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .py(px(10.0))
                        .text_size(px(0.68 * 16.0))
                        .line_height(px(1.5 * 0.68 * 16.0))
                        .text_color(color)
                        .when(focus_visible, |d| {
                            d.shadow(vec![css_shadow(
                                t.ring.color(0.5),
                                0.0,
                                0.0,
                                0.0,
                                2.0,
                                true,
                            )])
                        }),
                    200,
                )
                .role(Role::Link)
                .track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .active(|s| s.layer_scale(0.97))
                .children(icon)
                .children(item.children)
                .when_some(item.on_click, |d, handler| {
                    d.on_click(move |event, window, cx| handler(event, window, cx))
                })
            })
            .collect();
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .glass(&theme)
            .glass_blur()
            .border_0()
            .border_t_1()
            .rounded_none()
            .child(div().grid().grid_cols(count).children(items))
            .glow_edge(window)
            .into_any_element()
    }
}
