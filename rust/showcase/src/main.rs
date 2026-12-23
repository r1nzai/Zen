//! Every component, to look at and use.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{App, Context, ScrollHandle, Window, div, prelude::*, px, size};
use gpui_platform::application;
use zen::{
    ActiveTheme, Backdrop, GlassExt, Motion, MotionExt, PageHeader, ScrollArea, SideNav,
    SideNavGroup, SideNavLink, ThemeToggle, Toaster,
};

mod display;
#[path = "../../parity/src/fixtures.rs"]
#[allow(dead_code)]
mod fixtures;
mod live;
mod pages;
mod parts;

struct Showcase {
    at: (usize, usize),
    scroll: ScrollHandle,
}

struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let svg: &[u8] = match path {
            "topo.svg" => include_bytes!("../../../tokens/assets/topo.svg"),
            "shuffle.svg" => include_bytes!("../assets/shuffle.svg"),
            _ => return Ok(None),
        };
        Ok(Some(svg.into()))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(vec!["topo.svg".into(), "shuffle.svg".into()])
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let t = theme.tokens;
        let at = self.at;
        let groups = pages::GROUPS.iter().enumerate().map(|(g, (title, pages))| {
            let links: Vec<_> = pages
                .iter()
                .enumerate()
                .map(|(p, (name, ..))| {
                    SideNavLink::new(*name)
                        .active(at == (g, p))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.at = (g, p);
                            this.scroll = ScrollHandle::new();
                            cx.notify();
                        }))
                        .child(*name)
                })
                .collect();
            SideNavGroup::new().title(*title).children(links)
        });
        let sidebar = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(232.0))
            .h_full()
            .glass(&theme)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(24.0))
                    .py(px(12.0))
                    .child("Zen for GPUI")
                    .child(ThemeToggle::new("theme")),
            )
            .child(
                ScrollArea::new("nav").flex_1().min_h_0().child(
                    SideNav::new("pages")
                        .aria_label("Components")
                        .p(px(12.0))
                        .children(groups),
                ),
            );
        let (name, about, draw) = pages::GROUPS[at.0].1[at.1];
        let page = div()
            .id(name)
            .p(px(32.0))
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(PageHeader::new(name).lead(about))
            .child(draw(window, cx));
        div()
            .relative()
            .size_full()
            .bg(t.background.color(1.0))
            .text_color(t.foreground.color(1.0))
            .font_family("Geist")
            .text_size(px(14.0))
            .line_height(px(20.0))
            .child(Backdrop::contours("topo.svg"))
            .child(
                div().absolute().inset_0().flex().child(sidebar).child(
                    ScrollArea::new("page")
                        .track_scroll(&self.scroll)
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .child(div().motion(name, Motion::rise(0)).child(page)),
                ),
            )
            .child(Toaster::new())
    }
}

fn main() {
    // `zen-showcase Dialogs` starts there.
    let wanted = std::env::args().nth(1).unwrap_or_default();
    let at = pages::GROUPS
        .iter()
        .enumerate()
        .find_map(|(g, (_, pages))| {
            let p = pages.iter().position(|(name, ..)| *name == wanted)?;
            Some((g, p))
        })
        .unwrap_or_default();
    application().with_assets(Assets).run(move |cx: &mut App| {
        zen::init(cx);
        let options = display::on_secondary_display(size(px(1160.0), px(820.0)), cx);
        cx.open_window(options, move |_, cx| {
            cx.new(|_| Showcase {
                at,
                scroll: ScrollHandle::new(),
            })
        })
        .detach();
        cx.activate(true);
    });
}
