use gpui::{App, Context, Window, WindowOptions, div, prelude::*, px};
use gpui_platform::application;
use zen::{ActiveTheme, Backdrop, Button, Card, CardHeader, CardTitle, Input};

struct Budget {
    saved: bool,
}

impl Render for Budget {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme().tokens;
        div()
            .relative()
            .size_full()
            .bg(t.background.color(1.0))
            .text_color(t.foreground.color(1.0))
            .font_family("Geist")
            .child(Backdrop::dots())
            .child(
                Card::new()
                    .m(px(32.0))
                    .child(CardHeader::new().child(CardTitle::new().child("Budget")))
                    .child(Input::new("name").placeholder("Groceries"))
                    .child(
                        Button::new("save")
                            .mt(px(16.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.saved = true;
                                cx.notify();
                            }))
                            .child(if self.saved { "Saved" } else { "Save changes" }),
                    ),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        // Loads Geist and the theme: once, before the first window.
        zen::init(cx);
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| Budget { saved: false })
        })
        .detach();
    });
}
