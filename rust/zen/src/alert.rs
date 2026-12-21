use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{ActiveTheme, Icon, IconName, TextSize, Tone, ZenTextExt, macros::styled_parent};

/// A short message in the flow of the page: information, success or a problem.
#[derive(IntoElement, Default)]
pub struct Alert {
    tone: Tone,
    plain: bool,
    title: Option<AnyElement>,
    icon: Option<Option<AnyElement>>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Alert {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Just the coloured text, without the box.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    /// A bold first line; the children become the muted body under it.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Replaces the tone's icon; `None` shows none.
    pub fn icon(mut self, icon: Option<AnyElement>) -> Self {
        self.icon = Some(icon);
        self
    }
}

styled_parent!(Alert);

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let muted = t.muted_foreground.color(1.0);
        let (icon, border, bg, fg) = match self.tone {
            Tone::Default => (
                IconName::InformationCircleMicro,
                t.tint.color(0.08),
                t.tint.color(0.03),
                muted,
            ),
            Tone::Positive => (
                IconName::CheckMicro,
                t.primary.color(0.3),
                t.primary.color(0.1),
                t.primary.color(1.0),
            ),
            Tone::Negative => (
                IconName::ExclamationTriangleMicro,
                t.destructive.color(0.35),
                t.destructive.color(0.1),
                t.destructive.color(1.0),
            ),
        };
        let icon = self
            .icon
            .unwrap_or_else(|| Some(Icon::new(icon).size(px(14.0)).into_any_element()));
        let mut alert = div()
            .flex()
            .items_start()
            .gap(px(8.0))
            .text(TextSize::Sm)
            .text_color(fg)
            .when(!self.plain, |alert| {
                alert
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .px(px(12.0))
                    .py(px(8.0))
            });
        alert.style().refine(&self.style);
        alert
            .children(icon.map(|icon| div().mt(px(2.0)).flex().flex_none().child(icon)))
            .child(match self.title {
                Some(title) => div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(px(4.0))
                    .child(div().font_weight(FontWeight::MEDIUM).child(title))
                    .child(div().text_color(muted).children(self.children)),
                None => div().min_w_0().children(self.children),
            })
    }
}
