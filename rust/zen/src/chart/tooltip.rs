use gpui::{
    AnyElement, App, FontWeight, Hsla, IntoElement, LineCap, PathBuilder, PathStyle, Pixels,
    RenderOnce, SharedString, StrokeOptions, StyleRefinement, Window, canvas, div, point,
    prelude::*, px,
};

use crate::{ActiveTheme, GlassExt, TextSize, ZenTextExt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Area,
    Line,
    Bar,
}

/// A stroke as SVG draws one with round caps and joins, dashed by `dashes`.
pub(super) fn stroke(width: f32, dashes: &[Pixels]) -> PathBuilder {
    let stroke = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: gpui::LineJoin::Round,
        ..StrokeOptions::default()
    }));
    if dashes.is_empty() {
        stroke
    } else {
        stroke.dash_array(dashes)
    }
}

/// A series' key: a short line for lines (dashed if the series is), a rounded swatch for bars and
/// areas; `faded` as a bar's dimmed rows are drawn.
pub(super) fn key(color: Hsla, dashed: bool, kind: Kind, faded: bool) -> AnyElement {
    if kind != Kind::Line && !dashed {
        return div()
            .size(px(10.0))
            .flex_none()
            .rounded(px(3.0))
            .bg(color.opacity(if faded { 0.4 } else { 1.0 }))
            .into_any_element();
    }
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let dashes = [px(3.0), px(3.0)];
            let mut line = stroke(2.0, if dashed { &dashes } else { &[] });
            line.move_to(bounds.origin + point(px(0.5), px(2.0)));
            line.line_to(bounds.origin + point(px(11.5), px(2.0)));
            if let Ok(line) = line.build() {
                window.paint_path(line, color);
            }
        },
    )
    .w(px(12.0))
    .h(px(4.0))
    .flex_none()
    .into_any_element()
}

struct CardRow {
    label: SharedString,
    value: SharedString,
    color: Option<Hsla>,
    dashed: bool,
}

/// The tooltip's card: a title and a row for each series, keyed by a short stroke of its colour.
/// Use it in [`Chart::render_tooltip`](super::Chart::render_tooltip) to show rows of your own.
#[derive(IntoElement)]
pub struct ChartTooltipCard {
    title: SharedString,
    rows: Vec<CardRow>,
    style: StyleRefinement,
}

impl ChartTooltipCard {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            rows: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn row(
        self,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        color: Option<Hsla>,
    ) -> Self {
        self.keyed(label.into(), value.into(), color, false)
    }

    pub(super) fn keyed(
        mut self,
        label: SharedString,
        value: SharedString,
        color: Option<Hsla>,
        dashed: bool,
    ) -> Self {
        self.rows.push(CardRow {
            label,
            value,
            color,
            dashed,
        });
        self
    }
}

impl Styled for ChartTooltipCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChartTooltipCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let t = theme.tokens;
        let rows = self.rows.into_iter().map(|row| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_color(t.muted_foreground.color(1.0))
                        .children(row.color.map(|c| key(c, row.dashed, Kind::Line, false)))
                        .child(row.label),
                )
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .child(row.value),
                )
        });
        let mut card = div()
            .glass(&theme)
            .glass_blur()
            .min_w(px(160.0))
            .rounded(px(t.radius + 2.0))
            .px(px(12.0))
            .py(px(10.0))
            .text(TextSize::Xs)
            .text_color(t.foreground.color(1.0))
            .whitespace_nowrap()
            .child(
                div()
                    .mb(px(6.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title),
            )
            .child(div().flex().flex_col().gap(px(4.0)).children(rows));
        card.style().refine(&self.style);
        card
    }
}
