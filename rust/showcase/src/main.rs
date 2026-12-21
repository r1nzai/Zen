use gpui::{App, Context, FontWeight, Window, WindowBounds, div, prelude::*, px, size};
use gpui_platform::application;

mod display;
use zen::{
    ActiveTheme, Backdrop, Button, ButtonSize, ButtonVariant, GlassExt, GlowEdgeExt, Motion,
    MotionExt,
};

struct Showcase;

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let t = theme.tokens;
        div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.background.color(1.0))
            .text_color(t.foreground.color(1.0))
            .font_family("Geist")
            .child(Backdrop::dots())
            .child(
                div().motion("card", Motion::rise(0)).child(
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
                                .child("Glass, glow edges, motion and the backdrop."),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(Button::new("save").child("Save"))
                                .child(
                                    Button::new("tonal")
                                        .child("Secondary")
                                        .variant(ButtonVariant::Secondary),
                                )
                                .child(
                                    Button::new("outline")
                                        .child("Outline")
                                        .variant(ButtonVariant::Outline),
                                )
                                .child(
                                    Button::new("ghost")
                                        .child("Ghost")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm),
                                ),
                        )
                        .glow_edge(window),
                ),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        zen::init(cx);
        let mut options = display::on_secondary_display(size(px(860.0), px(600.0)), cx);
        // Right of the parity tool's scenes and the browser beside them.
        if let Some(WindowBounds::Windowed(bounds)) = &mut options.window_bounds {
            bounds.origin.x += px(1000.0);
        }
        cx.open_window(options, |_, cx| cx.new(|_| Showcase))
            .detach();
        cx.activate(true);
    });
}
