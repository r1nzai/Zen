use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, hsla, linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::{ActiveTheme, color::Shadow, css_shadow};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    /// Tonal: a soft fill in the accent colour, for the second action beside a primary one.
    Secondary,
    /// Clear with a hairline border.
    Outline,
    Ghost,
}

/// Heights match the fields', size for size, so they line up in a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A button in one of Zen's styles.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (height, pad, text) = match self.size {
            ButtonSize::Default => (40.0, 16.0, 14.0),
            ButtonSize::Sm => (32.0, 12.0, 12.0),
            ButtonSize::Lg => (44.0, 24.0, 14.0),
        };
        let glow = |y: f32, blur: f32, spread: f32, a: f32| {
            Shadow {
                x: 0.0,
                y,
                blur,
                spread,
                color: t.glow.color(a),
            }
            .to_gpui()
        };
        let top_light = |a: f32| css_shadow(hsla(0.0, 0.0, 1.0, a), 0.0, 1.0, 0.0, 0.0, true);
        let k = t.glow_k();

        let base = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(px(height))
            .px(px(pad))
            .rounded(px(t.radius))
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(self.label);

        let styled =
            match self.variant {
                ButtonVariant::Default => {
                    base.bg(t.primary.color(1.0))
                        .text_color(t.primary_foreground.color(1.0))
                        .child(div().absolute().inset_0().rounded(px(t.radius)).bg(
                            linear_gradient(
                                180.0,
                                linear_color_stop(hsla(0.0, 0.0, 1.0, 0.16), 0.0),
                                linear_color_stop(hsla(0.0, 0.0, 1.0, 0.0), 1.0),
                            ),
                        ))
                        .shadow(vec![
                            glow(0.0, 0.0, 1.0, 0.55),
                            glow(0.0, 22.0, -6.0, 0.7 * k),
                            top_light(0.3),
                        ])
                        .hover(move |s| {
                            s.shadow(vec![
                                glow(0.0, 0.0, 1.0, 0.8),
                                glow(0.0, 28.0, -4.0, 0.85 * k),
                                top_light(0.35),
                            ])
                        })
                }
                ButtonVariant::Secondary => base
                    .bg(t.primary.color(0.15))
                    .text_color(t.foreground.color(1.0))
                    .border_1()
                    .border_color(t.primary.color(0.25))
                    .hover(move |s| s.bg(t.primary.color(0.25))),
                ButtonVariant::Outline => base
                    .bg(t.tint.color(0.03))
                    .text_color(t.foreground.color(1.0))
                    .border_1()
                    .border_color(t.tint.color(0.1))
                    .hover(move |s| s.bg(t.tint.color(0.07)).border_color(t.tint.color(0.2))),
                ButtonVariant::Ghost => base
                    .text_color(t.muted_foreground.color(1.0))
                    .hover(move |s| s.bg(t.tint.color(0.06)).text_color(t.foreground.color(1.0))),
            };

        if self.disabled {
            return styled.opacity(0.5);
        }
        let styled = styled.cursor_pointer();
        match self.on_click {
            Some(handler) => styled.on_click(handler),
            None => styled,
        }
    }
}
