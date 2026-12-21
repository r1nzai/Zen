//! Renders parity fixtures to PNGs: `zen-parity <out-dir> [name…]`.
//! `zen-parity --show <name>` opens one in a window and leaves it there, to look at.

#[path = "../../showcase/src/display.rs"]
mod display;
mod fixtures;

use std::path::PathBuf;

use gpui::{App, Context, Entity, Window, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use zen::ActiveTheme;

struct Scene {
    names: Vec<&'static str>,
    at: usize,
    out: PathBuf,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        fixtures::stage(
            &theme.tokens,
            fixtures::fixture(self.names[self.at], &theme).expect("a known fixture"),
        )
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if let Some(name) = std::env::args()
        .nth(1)
        .filter(|a| a == "--show")
        .and(std::env::args().nth(2))
    {
        return show(
            fixtures::NAMES
                .into_iter()
                .find(|n| *n == name)
                .expect("a known fixture"),
        );
    }
    let out = PathBuf::from(args.next().expect("usage: zen-parity <out-dir> [name…]"));
    let wanted: Vec<String> = args.collect();
    let names: Vec<&'static str> = fixtures::NAMES
        .into_iter()
        .filter(|n| wanted.is_empty() || wanted.iter().any(|w| w == n))
        .collect();
    std::fs::create_dir_all(&out).expect("the output directory");

    application().run(move |cx: &mut App| {
        zen::init(cx);
        let options = WindowOptions {
            titlebar: None,
            ..display::on_secondary_display(size(px(fixtures::WIDTH), px(fixtures::HEIGHT)), cx)
        };
        cx.open_window(options, move |window, cx| {
            let view = cx.new(|_| Scene { names, at: 0, out });
            capture(view.clone(), window);
            view
        })
        .detach();
    });
}

fn show(name: &'static str) {
    application().run(move |cx: &mut App| {
        zen::init(cx);
        let options =
            display::on_secondary_display(size(px(fixtures::WIDTH), px(fixtures::HEIGHT)), cx);
        cx.open_window(options, move |_, cx| {
            cx.new(|_| Scene {
                names: vec![name],
                at: 0,
                out: PathBuf::new(),
            })
        })
        .detach();
    });
}

// Two frames on, so layout and text have settled; then the next scene, or quit.
fn capture(view: Entity<Scene>, window: &mut Window) {
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |window, cx| {
            let image = window.render_to_image().expect("the frame renders");
            let scale = window.scale_factor();
            let (w, h) = (
                (fixtures::WIDTH * scale).round() as u32,
                (fixtures::HEIGHT * scale).round() as u32,
            );
            let image = image::imageops::crop_imm(
                &image,
                0,
                0,
                w.min(image.width()),
                h.min(image.height()),
            )
            .to_image();
            let more = view.update(cx, |scene, cx| {
                let name = scene.names[scene.at];
                image
                    .save(scene.out.join(format!("{name}.png")))
                    .expect("the PNG saves");
                println!(
                    "{name} {}x{} scale {scale} at {:?}",
                    image.width(),
                    image.height(),
                    window.bounds()
                );
                let more = scene.at + 1 < scene.names.len();
                if more {
                    scene.at += 1;
                    cx.notify();
                }
                more
            });
            if more {
                capture(view, window);
            } else {
                cx.quit();
            }
        });
    });
}
