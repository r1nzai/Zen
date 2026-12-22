use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window,
    div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, TextSize, ZenTextExt, interaction::control_focus,
    styles,
};

/// Where a page sits: its parents as links, then the page itself (the last, `current`).
#[derive(IntoElement)]
pub struct Breadcrumbs {
    crumbs: Vec<Breadcrumb>,
}

impl Breadcrumbs {
    pub fn new(crumbs: impl IntoIterator<Item = Breadcrumb>) -> Self {
        Self {
            crumbs: crumbs.into_iter().collect(),
        }
    }
}

/// One crumb: a link, or with `current`, the page you're on (not a link).
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    label: SharedString,
    current: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl Breadcrumb {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            current: false,
            on_click: None,
        }
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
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

impl RenderOnce for Breadcrumbs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().tokens.muted_foreground;
        let mut list = div()
            .id("crumbs")
            .role(Role::Navigation)
            .aria_label(cx.locale().messages.breadcrumb())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .text(TextSize::Sm)
            .text_color(muted.color(1.0));
        for (i, crumb) in self.crumbs.into_iter().enumerate() {
            if i > 0 {
                list = list.child(
                    div().flex().child(
                        Icon::new(IconName::ChevronRightMicro)
                            .size(px(14.0))
                            .color(muted.color(0.6)),
                    ),
                );
            }
            list = list.child(div().flex().min_w_0().child(crumb));
        }
        list
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let label = self.label.clone();
        let crumb = div()
            .id(self.id)
            .track_focus(&focus)
            .truncate()
            .rounded(px(t.radius - 4.0))
            .when(focus_visible, |c| c.shadow(vec![styles::ring(&t)]))
            .child(self.label);
        if self.current {
            return styles::transition(crumb, 150)
                .role(Role::Label)
                .aria_label(label)
                .aria_current(true)
                .text_color(t.foreground.color(1.0))
                .font_weight(FontWeight::MEDIUM);
        }
        let on_click = self.on_click;
        styles::transition(crumb, 150)
            .role(Role::Link)
            .aria_label(label)
            .cursor_pointer()
            .hover(|c| c.text_color(t.foreground.color(1.0)))
            .when_some(on_click, |c, handler| {
                c.on_click(move |e, w, cx| handler(e, w, cx))
            })
    }
}
