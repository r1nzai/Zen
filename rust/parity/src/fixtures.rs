//! The scenes in docs/app/parity/fixtures.tsx, drawn by Zen for GPUI.

use gpui::{
    AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, hsla, linear_color_stop,
    linear_gradient, px, relative,
};
use zen::{GlassExt, Oklch, Tokens, css_shadow};

pub const WIDTH: f32 = 480.0;
pub const HEIGHT: f32 = 360.0;

fn color_tokens(t: &Tokens) -> [Oklch; 18] {
    [
        t.background,
        t.foreground,
        t.card,
        t.popover,
        t.primary,
        t.primary_foreground,
        t.secondary,
        t.muted,
        t.muted_foreground,
        t.accent,
        t.destructive,
        t.destructive_foreground,
        t.border,
        t.input,
        t.ring,
        t.glow,
        t.glow_2,
        t.tint,
    ]
}

fn row() -> Div {
    div().flex().gap(px(16.0)).items_start()
}

fn colors(t: &Tokens) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .w(px(6.0 * 48.0 + 5.0 * 8.0))
        .children(color_tokens(t).map(|c| div().size(px(48.0)).bg(c.color(1.0))))
        .into_any_element()
}

fn radii(t: &Tokens) -> [f32; 5] {
    [
        t.radius - 4.0,
        t.radius - 2.0,
        t.radius,
        t.radius + 2.0,
        9999.0,
    ]
}

fn borders(t: &Tokens) -> AnyElement {
    let boxed = |r: f32| div().w(px(72.0)).h(px(56.0)).rounded(px(r));
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(row().children(radii(t).map(|r| {
            boxed(r)
                .border_1()
                .border_color(t.tint.color(0.1))
                .bg(t.tint.color(0.03))
        })))
        .child(row().children(radii(t).map(|r| {
            boxed(r)
                .border_2()
                .border_color(t.ring.color(0.5))
                .bg(t.primary.color(0.15))
        })))
        .into_any_element()
}

fn shadows(t: &Tokens) -> AnyElement {
    let boxed = || {
        div()
            .w(px(120.0))
            .h(px(88.0))
            .rounded(px(t.radius))
            .bg(t.card.color(1.0))
    };
    row()
        .gap(px(32.0))
        .pt(px(24.0))
        .child(boxed().shadow(vec![t.glass_shadow.to_gpui()]))
        .child(boxed().shadow(vec![t.popup_shadow.to_gpui()]))
        .child(boxed().shadow(vec![
            css_shadow(hsla(0.0, 0.0, 1.0, 0.06), 0.0, 1.0, 0.0, 0.0, true),
            css_shadow(t.glow.color(0.55), 0.0, 0.0, 0.0, 1.0, false),
            css_shadow(t.glow.color(0.7), 0.0, 0.0, 22.0, -6.0, false),
        ]))
        .into_any_element()
}

fn gradients(t: &Tokens) -> AnyElement {
    let boxed = || div().w(px(200.0)).h(px(120.0)).rounded(px(t.radius));
    row()
        .child(boxed().bg(linear_gradient(
            180.0,
            linear_color_stop(t.card.color(0.82), 0.0),
            linear_color_stop(t.card.color(0.7), 1.0),
        )))
        .child(
            boxed().relative().bg(t.primary.color(1.0)).child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(t.radius))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(hsla(0.0, 0.0, 1.0, 0.16), 0.0),
                        linear_color_stop(hsla(0.0, 0.0, 1.0, 0.0), 1.0),
                    )),
            ),
        )
        .into_any_element()
}

fn text(t: &Tokens) -> AnyElement {
    let line = |size: f32| div().text_size(px(size)).line_height(relative(1.4));
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .text_color(t.foreground.color(1.0))
        .children(
            [12.0, 14.0, 16.0, 20.0, 24.0].map(|s| line(s).child(format!("Glass tokens {s}"))),
        )
        .children([400u16, 500, 600, 700].map(|w| {
            line(16.0)
                .font_weight(FontWeight(w as f32))
                .child(format!("Weight {w} Hamburgefonts"))
        }))
        .child(
            div()
                .text_size(px(32.0))
                .font_weight(FontWeight::SEMIBOLD)
                .letter_spacing(-0.025)
                .line_height(relative(1.2))
                .child("Tight heading"),
        )
        .child(
            line(14.0)
                .text_color(t.muted_foreground.color(1.0))
                .child("Muted text in the muted colour"),
        )
        .into_any_element()
}

fn behind(t: &Tokens) -> [AnyElement; 5] {
    let blob = |left: f32, top: f32, size: f32, color: gpui::Hsla| {
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .size(px(size))
            .rounded(px(9999.0))
            .bg(color)
            .into_any_element()
    };
    [
        blob(20.0, 30.0, 120.0, t.primary.color(1.0)),
        blob(170.0, 120.0, 90.0, t.glow_2.color(1.0)),
        blob(300.0, 20.0, 110.0, t.destructive.color(1.0)),
        div()
            .absolute()
            .left(px(40.0))
            .top(px(190.0))
            .w(px(400.0))
            .h(px(24.0))
            .bg(t.foreground.color(0.8))
            .into_any_element(),
        div()
            .absolute()
            .left(px(60.0))
            .top(px(250.0))
            .text_size(px(28.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.foreground.color(1.0))
            .child("Behind the glass")
            .into_any_element(),
    ]
}

fn glass(theme: &zen::Theme) -> AnyElement {
    let t = &theme.tokens;
    let card = |left: f32| {
        div()
            .absolute()
            .left(px(left))
            .top(px(60.0))
            .w(px(200.0))
            .h(px(240.0))
            .rounded(px(t.radius + 2.0))
            .glass(theme)
    };
    div()
        .absolute()
        .inset_0()
        .children(behind(t))
        .child(card(16.0))
        .child(card(248.0).glass_blur())
        .into_any_element()
}

pub fn fixture(name: &str, theme: &zen::Theme) -> Option<AnyElement> {
    let t = &theme.tokens;
    Some(match name {
        "colors" => colors(t),
        "borders" => borders(t),
        "shadows" => shadows(t),
        "gradients" => gradients(t),
        "text" => text(t),
        "glass" => glass(theme),
        _ => return None,
    })
}

pub const NAMES: [&str; 6] = ["colors", "borders", "shadows", "gradients", "text", "glass"];

pub fn stage(t: &Tokens, content: impl IntoElement) -> Div {
    div()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .p(px(16.0))
        .overflow_hidden()
        .bg(t.background.color(1.0))
        .font_family("Geist")
        .child(content)
}
