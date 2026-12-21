//! Switches between dark and light: Zen's ThemeToggle.

use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, IntoElement, RenderOnce, Role, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, Theme, interaction::control_focus, set_theme,
    styles::ring,
};

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A button showing the scheme in use, a moon or a sun, that switches the app's theme to the
/// other. `on_change` gets whether it's now dark, e.g. to save it.
#[derive(IntoElement)]
pub struct ThemeToggle {
    id: ElementId,
    on_change: Option<OnChange>,
}

impl ThemeToggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_change: None,
        }
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ThemeToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Theme { tokens: t, dark } = *cx.theme();
        let m = cx.locale().messages;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let (hover_bg, foreground) = (t.tint.color(0.06), t.foreground.color(1.0));
        let on_change = self.on_change;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(if dark {
                m.switch_to_light()
            } else {
                m.switch_to_dark()
            })
            .track_focus(&focus)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_10()
            .rounded(px(t.radius))
            .text_color(t.muted_foreground.color(1.0))
            .shadow(focus_visible.then(|| ring(&t)).into_iter().collect())
            .cursor(CursorStyle::PointingHand)
            .hover(move |s| s.bg(hover_bg).text_color(foreground))
            .child(
                Icon::new(if dark {
                    IconName::MoonMicro
                } else {
                    IconName::SunMicro
                })
                .size(px(16.0)),
            )
            .on_click(move |_, window, cx| {
                set_theme(cx, if dark { Theme::light() } else { Theme::dark() });
                if let Some(handler) = &on_change {
                    handler(!dark, window, cx);
                }
            })
    }
}
