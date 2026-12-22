//! Switches between dark and light: Zen's ThemeToggle.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, CursorStyle, ElementId, IntoElement, RenderOnce, Role, Window, canvas, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, Theme, ThemeTarget, interaction::control_focus,
    set_theme, styles::ring, theme_wave,
};

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A button showing the scheme in use, a moon or a sun, that switches the app's theme to the
/// other, the new one spreading from it like a drop of water. `on_change` gets whether it's now
/// dark, e.g. to save it.
///
/// Give it `dark` and the theme is yours: it shows that, and leaves changing it to `on_change`.
/// With a `target` too, it switches the theme of one [`Themed`](crate::Themed) area.
#[derive(IntoElement)]
pub struct ThemeToggle {
    id: ElementId,
    dark: Option<bool>,
    target: Option<ThemeTarget>,
    on_change: Option<OnChange>,
}

impl ThemeToggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            dark: None,
            target: None,
            on_change: None,
        }
    }

    /// Whether the theme it switches is dark, when you keep it.
    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    /// The area whose theme `on_change` switches, when it's not the page. Needs `dark`.
    pub fn target(mut self, target: &ThemeTarget) -> Self {
        self.target = Some(target.clone());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ThemeToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let own = self.dark.is_none();
        let dark = self.dark.unwrap_or(cx.theme().dark);
        let target = self.target;
        let middle = Rc::new(Cell::new(None));
        let measured = middle.clone();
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
            .relative()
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
            .child(
                canvas(
                    move |bounds, _, _| measured.set(Some(bounds.center())),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .on_click(move |_, window, cx| {
                let on_change = on_change.clone();
                theme_wave(
                    middle.get(),
                    target.as_ref(),
                    window,
                    cx,
                    move |window, cx| {
                        if own {
                            set_theme(cx, if dark { Theme::light() } else { Theme::dark() });
                        }
                        if let Some(handler) = &on_change {
                            handler(!dark, window, cx);
                        }
                    },
                );
            })
    }
}
