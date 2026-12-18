use gpui::{
    App, Bounds, Context, FontWeight, Window, WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use gpui_platform::application;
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
                    .child(div().text_size(px(18.0)).font_weight(FontWeight::SEMIBOLD).child("Zen on GPUI"))
                    .child(div().text_size(px(14.0)).text_color(t.muted_foreground.color(1.0)).child("Glass, tokens and buttons."))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(Button::new("save", "Save"))
                            .child(Button::new("tonal", "Secondary").variant(ButtonVariant::Secondary))
                            .child(Button::new("outline", "Outline").variant(ButtonVariant::Outline))
                            .child(Button::new("ghost", "Ghost").variant(ButtonVariant::Ghost).size(ButtonSize::Sm)),
                    ),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        zen::init(cx);
        // ZEN_AT=x,y places the window, e.g. on a second display.
        let origin = std::env::var("ZEN_AT")
            .ok()
            .and_then(|v| v.split_once(',').map(|(x, y)| (x.trim().parse().ok(), y.trim().parse().ok())))
            .and_then(|(x, y)| Some(point(px(x?), px(y?))));
        let bounds = match origin {
            Some(origin) => Bounds { origin, size: size(px(900.0), px(600.0)) },
            None => Bounds::centered(None, size(px(900.0), px(600.0)), cx),
        };
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Showcase),
        )
        .detach();
        cx.activate(true);
    });
}
