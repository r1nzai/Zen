//! Code on a glass panel, with a copy button.

use std::{ops::Range, rc::Rc, time::Duration};

use gpui::{
    App, ClipboardItem, ClipboardKind, CursorStyle, ElementId, FontWeight, Hsla, IntoElement,
    RenderOnce, Role, ScrollHandle, SharedString, StyleRefinement, StyledText, Window, canvas, div,
    linear_color_stop, linear_gradient_stops, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, GlassExt, GlowEdgeExt, Oklch, ScrollArea, TextSize, Theme,
    ZenTextExt, css_shadow,
    interaction::control_focus,
    styles::{ring, transition},
};

const COPIED: Duration = Duration::from_millis(1500);
/// How far the code fades at an edge it carries on past.
const FADE: f32 = 32.0;

/// What a part of the code is, which gives it its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeToken {
    Keyword,
    String,
    Comment,
    Class,
    Property,
    /// A function, a tag.
    Entity,
    /// Text between tags.
    Literal,
    Sign,
    Identifier,
}

impl CodeToken {
    fn color(self, theme: &Theme) -> Hsla {
        let t = &theme.tokens;
        let pick = |dark: Oklch, light: Oklch| if theme.dark { dark } else { light }.color(1.0);
        let oklch = Oklch::new;
        match self {
            CodeToken::Class => t.primary.color(1.0),
            CodeToken::Identifier => t.foreground.color(1.0),
            CodeToken::Sign => t.muted_foreground.color(1.0),
            CodeToken::Literal => t.foreground.color(0.85),
            CodeToken::Property => pick(oklch(0.8, 0.1, 250.0), oklch(0.5, 0.15, 250.0)),
            CodeToken::Entity => pick(oklch(0.78, 0.12, 200.0), oklch(0.5, 0.12, 200.0)),
            CodeToken::String => pick(oklch(0.8, 0.12, 150.0), oklch(0.5, 0.14, 150.0)),
            CodeToken::Keyword => pick(oklch(0.75, 0.14, 330.0), oklch(0.5, 0.2, 330.0)),
            CodeToken::Comment => t.muted_foreground.color(if theme.dark { 0.8 } else { 1.0 }),
        }
    }
}

type Highlight = Rc<dyn Fn(&str, Option<&str>) -> Vec<(Range<usize>, CodeToken)>>;

/// Code on a glass panel whose edge catches the pointer light, with a copy button. Give it a
/// most height and the code scrolls inside. Zen ships no highlighter: pass `highlight` for colours.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    language: Option<SharedString>,
    highlight: Option<Highlight>,
    copyable: bool,
    plain: bool,
    style: StyleRefinement,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl AsRef<str>) -> Self {
        Self {
            id: id.into(),
            code: SharedString::from(code.as_ref().trim().to_string()),
            language: None,
            highlight: None,
            copyable: true,
            plain: false,
            style: StyleRefinement::default(),
        }
    }

    /// Passed to `highlight`.
    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Says which parts of the code are what, in order.
    pub fn highlight(
        mut self,
        f: impl Fn(&str, Option<&str>) -> Vec<(Range<usize>, CodeToken)> + 'static,
    ) -> Self {
        self.highlight = Some(Rc::new(f));
        self
    }

    /// Whether it has a copy button, shown on hover and focus.
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }

    /// With no surface of its own, for code inside a card or panel.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
}

impl gpui::Styled for CodeBlock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How far the code fades at its start and end, `at` of the way through its scroll.
fn fades(at: f32) -> (f32, f32) {
    (
        FADE * (at / 0.05).clamp(0.0, 1.0),
        FADE * ((1.0 - at) / 0.05).clamp(0.0, 1.0),
    )
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let t = theme.tokens;
        let m = cx.locale().messages;
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        // Known once laid out.
        let overflow =
            window.use_keyed_state((self.id.clone(), "overflow"), cx, |_, _| (px(0.0), px(0.0)));
        let (most_x, most_y) = *overflow.read(cx);
        let measured = scroll.clone();
        let measure = canvas(
            move |_, window, cx| {
                let most = measured.max_offset();
                if *overflow.read(cx) != (most.x, most.y) {
                    overflow.update(cx, |o, cx| {
                        *o = (most.x, most.y);
                        cx.notify();
                    });
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        );
        let width = f32::from(scroll.bounds().size.width);
        let mask = (most_x > px(0.5) && width > 0.0).then(|| {
            let (left, right) = fades((-scroll.offset().x / most_x).clamp(0.0, 1.0));
            linear_gradient_stops(
                90.0,
                &[
                    linear_color_stop(gpui::transparent_black(), 0.0),
                    linear_color_stop(gpui::black(), left / width),
                    linear_color_stop(gpui::black(), 1.0 - right / width),
                    linear_color_stop(gpui::transparent_black(), 1.0),
                ],
            )
        });
        let scrolls = most_x > px(0.5) || most_y > px(0.5);
        let pre = ElementId::from((self.id.clone(), "code"));
        let (focus, focus_visible) = control_focus(&pre, window, cx);
        let text = StyledText::new(self.code.clone());
        let text = match &self.highlight {
            Some(highlight) => {
                let mut style = window.text_style();
                style.refine(&div().font_mono().style().text);
                let base = t.foreground.color(1.0);
                let mut runs = Vec::new();
                let mut at = 0;
                let mut run = |to: usize, color| {
                    if to > at {
                        style.color = color;
                        runs.push(style.to_run(to - at));
                        at = to;
                    }
                };
                for (part, token) in highlight(&self.code, self.language.as_deref()) {
                    run(part.start, base);
                    run(part.end, token.color(&theme));
                }
                run(self.code.len(), base);
                text.with_runs(runs)
            }
            None => text,
        };
        let keyed = scroll.clone();
        let area = div()
            .id(pre)
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .font_mono()
            .text_size(px(14.0))
            .line_height(px(24.0))
            .text_color(t.foreground.color(1.0))
            .when_some(mask, |d, mask| d.mask_image(mask))
            // While it scrolls, keyboards need to reach it to scroll it too.
            .when(scrolls, |d| {
                d.track_focus(&focus).on_key_down(move |event, window, cx| {
                    let page = keyed.bounds().size.height * 0.875;
                    let (x, y) = match event.keystroke.key.as_str() {
                        "left" => (px(40.0), px(0.0)),
                        "right" => (px(-40.0), px(0.0)),
                        "up" => (px(0.0), px(40.0)),
                        "down" => (px(0.0), px(-40.0)),
                        "pageup" => (px(0.0), page),
                        "pagedown" => (px(0.0), -page),
                        _ => return,
                    };
                    let (at, most) = (keyed.offset(), keyed.max_offset());
                    let to = gpui::point(
                        (at.x + x).clamp(-most.x, px(0.0)),
                        (at.y + y).clamp(-most.y, px(0.0)),
                    );
                    if to != at {
                        cx.stop_propagation();
                        keyed.set_offset(to);
                        window.refresh();
                    }
                })
            })
            .child(
                ScrollArea::new((self.id.clone(), "area"))
                    .both()
                    .track_scroll(&scroll)
                    .flex()
                    .flex_1()
                    .child(
                        div()
                            .flex_none()
                            .p(px(20.0))
                            .whitespace_nowrap()
                            .child(text),
                    ),
            )
            .child(measure.absolute().size_full())
            .when(focus_visible && scrolls, |d| {
                d.child(div().absolute().inset_0().shadow(vec![css_shadow(
                    t.ring.color(0.5),
                    0.0,
                    0.0,
                    0.0,
                    2.0,
                    true,
                )]))
            });
        let copy = self
            .copyable
            .then(|| copy_button(&self.id, self.code.clone(), window, cx, &theme, &*m));
        let mut block = div().relative().flex().flex_col();
        if !self.plain {
            block = block
                .glass(&theme)
                .rounded(px(t.radius + 2.0))
                .overflow_hidden();
        }
        block.style().refine(&self.style);
        let block = block.group("code").child(area).children(copy);
        if self.plain {
            block.into_any_element()
        } else {
            block.glow_edge(window).into_any_element()
        }
    }
}

fn copy_button(
    id: &ElementId,
    code: SharedString,
    window: &mut Window,
    cx: &mut App,
    theme: &Theme,
    m: &dyn crate::Messages,
) -> impl IntoElement + use<> {
    let t = theme.tokens;
    let button = ElementId::from((id.clone(), "copy"));
    let (focus, focus_visible) = control_focus(&button, window, cx);
    // Copying again starts the wait over.
    let copied = window.use_keyed_state((id.clone(), "copied"), cx, |_, _| None::<gpui::Task<()>>);
    let done = copied.read(cx).is_some();
    let (hover, foreground) = (t.tint.color(0.07), t.foreground.color(1.0));
    let shown = done || focus_visible;
    let button = div()
        .id(button)
        .absolute()
        .top(px(10.0))
        .right(px(10.0))
        .rounded(px(t.radius))
        .px(px(10.0))
        .py(px(4.0))
        .text(TextSize::Xs)
        .font_weight(FontWeight::MEDIUM)
        .text_color(if done {
            t.primary.color(1.0)
        } else {
            t.muted_foreground.color(1.0)
        })
        .layer_opacity(if shown { 1.0 } else { 0.0 })
        .group_hover("code", |s| s.layer_opacity(1.0))
        .hover(move |s| {
            let s = s.bg(hover);
            if done { s } else { s.text_color(foreground) }
        })
        .shadow(focus_visible.then(|| ring(&t)).into_iter().collect());
    transition(button, 150)
        .role(Role::Button)
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .child(if done { m.copied() } else { m.copy() })
        .on_click(move |_, window, cx| {
            cx.write_clipboard(
                ClipboardKind::Standard,
                ClipboardItem::new_string(code.to_string()),
            );
            let weak = copied.downgrade();
            let wait = window.spawn(cx, async move |cx| {
                cx.background_executor().timer(COPIED).await;
                let task = weak.update(cx, |copied, cx| {
                    cx.notify();
                    copied.take()
                });
                cx.update(|window, _| window.refresh()).ok();
                // It holds this task: let that end by itself.
                if let Ok(Some(task)) = task {
                    task.detach();
                }
            });
            copied.update(cx, |copied, _| *copied = Some(wait));
            window.refresh();
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_fades_only_where_it_carries_on() {
        assert_eq!(fades(0.0), (0.0, FADE));
        assert_eq!(fades(0.5), (FADE, FADE));
        assert_eq!(fades(1.0), (FADE, 0.0));
    }
}
