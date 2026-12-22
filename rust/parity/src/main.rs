//! Renders parity fixtures to PNGs: `zen-parity <out-dir> [name…]`.
//! `zen-parity --show <name>…` opens each in a window and leaves them there, to look at.

#[path = "../../showcase/src/display.rs"]
mod display;
mod fixtures;

use std::path::PathBuf;

use gpui::{App, Context, Entity, Window, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use zen::ActiveTheme;

/// The scenes' images: the contour lines the web's parity scenes use too.
struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok((path == "topo.svg").then_some(
            include_bytes!("../../../tokens/assets/topo.svg")
                .as_slice()
                .into(),
        ))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(vec!["topo.svg".into()])
    }
}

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
    if std::env::args().nth(1).is_some_and(|a| a == "--show") {
        return show(
            std::env::args()
                .skip(2)
                .map(|name| {
                    fixtures::NAMES
                        .iter()
                        .copied()
                        .find(|n| *n == name)
                        .expect("a known fixture")
                })
                .collect(),
        );
    }
    let out = PathBuf::from(args.next().expect("usage: zen-parity <out-dir> [name…]"));
    let wanted: Vec<String> = args.collect();
    let names: Vec<&'static str> = fixtures::NAMES
        .iter()
        .copied()
        .filter(|n| wanted.is_empty() || wanted.iter().any(|w| w == n))
        .collect();
    std::fs::create_dir_all(&out).expect("the output directory");

    application().with_assets(Assets).run(move |cx: &mut App| {
        zen::init(cx);
        let options = WindowOptions {
            titlebar: None,
            ..display::on_secondary_display(size(px(fixtures::WIDTH), px(fixtures::HEIGHT)), cx)
        };
        cx.open_window(options, move |window, cx| {
            // Its bounds count its frame on Windows; the scenes fill what's inside it.
            window.resize(size(px(fixtures::WIDTH), px(fixtures::HEIGHT)));
            let view = cx.new(|_| Scene { names, at: 0, out });
            capture(view.clone(), window);
            view
        })
        .detach();
    });
}

/// One window per scene, down the secondary display.
fn show(names: Vec<&'static str>) {
    application().with_assets(Assets).run(move |cx: &mut App| {
        zen::init(cx);
        for (row, name) in names.into_iter().enumerate() {
            let mut options =
                display::on_secondary_display(size(px(fixtures::WIDTH), px(fixtures::HEIGHT)), cx);
            if let Some(WindowBounds::Windowed(bounds)) = &mut options.window_bounds {
                bounds.origin.y += px(row as f32 * (fixtures::HEIGHT + 48.0));
            }
            cx.open_window(options, move |_, cx| {
                cx.new(|_| Scene {
                    names: vec![name],
                    at: 0,
                    out: PathBuf::new(),
                })
            })
            .detach();
        }
    });
}

// Once layout, text and entry animations have settled (as Edge's capture lets virtual time run
// on), then the next scene, or quit.
fn capture(view: Entity<Scene>, window: &mut Window) {
    window.on_next_frame(move |window, _| settle(view, window, std::time::Instant::now()));
}

fn settle(view: Entity<Scene>, window: &mut Window, since: std::time::Instant) {
    window.on_next_frame(move |window, _| {
        if since.elapsed() < std::time::Duration::from_millis(1500) {
            window.refresh();
            return settle(view, window, since);
        }
        window.on_next_frame(move |window, cx| {
            let frame = window.render_to_image().expect("the frame renders");
            let (width, height) = (frame.size().width.0 as u32, frame.size().height.0 as u32);
            let image = image::RgbaImage::from_raw_bgra(width, height, frame.into_bytes())
                .expect("the bytes fill the frame");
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
