use gpui::{App, Context, FontWeight, Window, div, prelude::*, px, size};
use gpui_platform::application;

mod display;
use zen::{ActiveTheme, Button, ButtonSize, ButtonVariant, GlassExt};

struct Showcase;

impl Render for Showcase {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let t = theme.tokens;
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.background.color(1.0))
            .text_color(t.foreground.color(1.0))
            .font_family("Geist")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .w(px(420.0))
                    .rounded(px(t.radius + 2.0))
                    .glass(&theme)
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Zen on GPUI"),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(t.muted_foreground.color(1.0))
                            .child("Glass, tokens and buttons."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(Button::new("save", "Save"))
                            .child(
                                Button::new("tonal", "Secondary").variant(ButtonVariant::Secondary),
                            )
                            .child(
                                Button::new("outline", "Outline").variant(ButtonVariant::Outline),
                            )
                            .child(
                                Button::new("ghost", "Ghost")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm),
                            ),
                    ),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        zen::init(cx);
        cx.open_window(
            display::on_secondary_display(size(px(900.0), px(600.0)), cx),
            |_, cx| cx.new(|_| Showcase),
        )
        .detach();
        cx.activate(true);
    });
}
