//! Charts: Zen's Chart, DonutChart and AllocationBar.

mod allocation;
mod donut;
mod geometry;
mod palette;
mod tooltip;

use std::{cell::RefCell, rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, Bounds, ElementId, FontFeatureTag, FontFeatures, Hsla, IntoElement,
    PathBuilder, Pixels, Point, RenderOnce, Role, SharedString, StyleRefinement, TextAlign,
    TextRun, Window, canvas, deferred, div, fill, linear_color_stop, linear_gradient, point,
    prelude::*, px, size,
};

use crate::{
    ActiveLocale, ActiveTheme, TextSize, Tokens, ZenTextExt, ease,
    interaction::control_focus,
    intl::{Notation, NumberOptions, format_number},
    seen_since,
    styles::ring,
    themed::keep_theme,
};
use geometry::{Curve, Plot, TICK, TOP, runs};
use tooltip::{Kind, key, stroke};

pub use allocation::AllocationBar;
pub use donut::DonutChart;
pub use geometry::nice_ticks;
pub use palette::ChartPalette;
pub use tooltip::ChartTooltipCard;

type Format = Rc<dyn Fn(f64) -> String>;
type Dim = Rc<dyn Fn(usize) -> bool>;
type RenderTooltip = Box<dyn FnOnce(usize, &mut Window, &mut App) -> AnyElement>;

/// A part of a whole: a [`DonutChart`]'s segment, an [`AllocationBar`]'s stretch.
#[derive(Clone, Debug)]
pub struct ChartPart {
    pub(crate) label: SharedString,
    pub(crate) value: f64,
    pub(crate) color: Option<Hsla>,
}

impl ChartPart {
    pub fn new(label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
            color: None,
        }
    }

    /// The palette's next otherwise.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// One series of a [`Chart`]'s values, a value for each row; None for a gap.
#[derive(Clone)]
pub struct ChartSeries {
    kind: Kind,
    label: SharedString,
    values: Vec<Option<f64>>,
    color: Option<Hsla>,
    dashed: bool,
    linear: bool,
    dim: Option<Dim>,
    dim_label: Option<SharedString>,
}

impl ChartSeries {
    fn new<V: Into<Option<f64>>>(
        kind: Kind,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        let values = values.into_iter().map(Into::into);
        Self {
            kind,
            label: label.into(),
            values: values.map(|v| v.filter(|v| v.is_finite())).collect(),
            color: None,
            dashed: false,
            linear: false,
            dim: None,
            dim_label: None,
        }
    }

    /// A line with a soft fill down to the baseline.
    pub fn area<V: Into<Option<f64>>>(
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self::new(Kind::Area, label, values)
    }

    /// A 2px line. Gaps break it, so one series can be split into solid and dashed parts.
    pub fn line<V: Into<Option<f64>>>(
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self::new(Kind::Line, label, values)
    }

    /// Bars, grouped with the other bar series, growing from the baseline.
    pub fn bars<V: Into<Option<f64>>>(
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self::new(Kind::Bar, label, values)
    }

    /// The palette's next otherwise.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Dashed: a projection.
    pub fn dashed(mut self) -> Self {
        self.dashed = self.kind != Kind::Bar;
        self
    }

    /// Straight between points, not smooth.
    pub fn linear(mut self) -> Self {
        self.linear = true;
        self
    }

    /// Rows whose bar is faded: months still to come.
    pub fn dim(mut self, dim: impl Fn(usize) -> bool + 'static) -> Self {
        self.dim = Some(Rc::new(dim));
        self
    }

    /// What the faded bars mean ("Planned"): the legend gets a faded key for it, and shows even
    /// for one series.
    pub fn dim_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dim_label = Some(label.into());
        self
    }
}

/// A marker across the plot of a [`Chart`].
#[derive(Clone)]
pub struct ChartReference {
    at: Place,
    label: Option<SharedString>,
    negative: bool,
    dashed: bool,
}

#[derive(Clone, Copy)]
enum Place {
    Value(f64),
    Row(usize),
}

impl ChartReference {
    /// A horizontal line at a value: zero, a budget.
    pub fn value(value: f64) -> Self {
        Self {
            at: Place::Value(value),
            label: None,
            negative: false,
            dashed: false,
        }
    }

    /// A dashed vertical line at a row: today.
    pub fn row(row: usize) -> Self {
        Self {
            at: Place::Row(row),
            dashed: true,
            ..Self::value(0.0)
        }
    }

    /// Text beside a vertical line, such as "Today".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// For a line that warns: below zero.
    pub fn negative(mut self) -> Self {
        self.negative = true;
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }
}

/// A chart on one axis: areas, lines and bars over rows (months, say), with a recessive grid, a
/// crosshair and a tooltip listing every series at the pointer (or the keyboard: focus it and use
/// the arrow keys), and a legend for two or more series. Series draw in as they're first seen.
#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    label: SharedString,
    rows: Vec<SharedString>,
    titles: Option<Vec<SharedString>>,
    series: Vec<ChartSeries>,
    references: Vec<ChartReference>,
    summary: Option<SharedString>,
    height: Pixels,
    format_y: Option<Format>,
    render_tooltip: Option<RenderTooltip>,
    legend: Option<bool>,
    palette: ChartPalette,
    style: StyleRefinement,
}

impl Chart {
    /// `label` names it for screen readers; `rows` are the labels along the x axis.
    pub fn new<R: Into<SharedString>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        rows: impl IntoIterator<Item = R>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            rows: rows.into_iter().map(Into::into).collect(),
            titles: None,
            series: Vec::new(),
            references: Vec::new(),
            summary: None,
            height: px(240.0),
            format_y: None,
            render_tooltip: None,
            legend: None,
            palette: ChartPalette::default(),
            style: StyleRefinement::default(),
        }
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        self.series.push(series);
        self
    }

    pub fn reference(mut self, reference: ChartReference) -> Self {
        self.references.push(reference);
        self
    }

    /// The rows' names in the tooltip, where they're longer than along the axis.
    pub fn tooltip_titles<T: Into<SharedString>>(
        mut self,
        titles: impl IntoIterator<Item = T>,
    ) -> Self {
        self.titles = Some(titles.into_iter().map(Into::into).collect());
        self
    }

    /// A sentence on what the chart shows, for screen readers.
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// Its height with the axis labels, without the legend: 240 otherwise.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// The axis' values and the tooltip's: compact numbers (1.2K) otherwise.
    pub fn format_y(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_y = Some(Rc::new(format));
        self
    }

    /// Your own tooltip for a row: build it from a [`ChartTooltipCard`].
    pub fn render_tooltip<E: IntoElement>(
        mut self,
        render: impl FnOnce(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_tooltip = Some(Box::new(|row, window, cx| {
            render(row, window, cx).into_any_element()
        }));
        self
    }

    /// Whether the legend shows: for two or more series, or a series' `dim_label`, otherwise.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = Some(legend);
        self
    }

    /// Colours for series that don't give their own.
    pub fn palette(mut self, palette: ChartPalette) -> Self {
        self.palette = palette;
        self
    }
}

impl Styled for Chart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What's pointed at, kept from frame to frame.
#[derive(Default)]
struct Pointed {
    bounds: Bounds<Pixels>,
    row: Option<usize>,
    y: Option<f32>,
    focused: bool,
    /// How much of each row's bars shows beside the one pointed at, and where the tooltip was.
    dims: Vec<f32>,
    dimmed: Option<Instant>,
    tip: Option<(Point<f32>, Point<f32>, Instant)>,
}

fn share(since: Option<Instant>, delay: f32, ms: f32) -> f32 {
    let ms_since = |at: Instant| at.elapsed().as_secs_f32() * 1000.0;
    since.map_or(1.0, |at| ((ms_since(at) - delay) / ms).clamp(0.0, 1.0))
}

impl Pointed {
    fn point(&mut self, row: Option<usize>, y: Option<f32>, rows: usize) -> bool {
        if (self.row, self.y) == (row, y) {
            return false;
        }
        if self.row != row {
            self.dims = (0..rows).map(|i| self.dim(i)).collect();
            self.dimmed = Some(Instant::now());
        }
        (self.row, self.y) = (row, y);
        true
    }

    fn dim(&self, row: usize) -> f32 {
        let to = match self.row {
            Some(pointed) if pointed != row => 0.7,
            _ => 1.0,
        };
        let from = self.dims.get(row).copied().unwrap_or(1.0);
        from + (to - from) * ease::standard()(share(self.dimmed, 0.0, 200.0))
    }

    /// The tooltip on its way to `to`.
    fn tip(&mut self, to: Point<f32>, still: bool, window: &Window) -> Point<f32> {
        const MS: f32 = 75.0;
        let at = |(from, to, start): (Point<f32>, Point<f32>, Instant)| {
            let t = ease::standard()(share(Some(start), 0.0, MS));
            point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t)
        };
        let tip = match self.tip {
            Some(tip) if tip.1 == to || still => (tip.0, to, tip.2),
            Some(tip) => (at(tip), to, Instant::now()),
            None => (to, to, Instant::now()),
        };
        self.tip = Some(tip);
        if still {
            return to;
        }
        if share(Some(tip.2), 0.0, MS) < 1.0 {
            window.request_animation_frame();
        }
        at(tip)
    }
}

impl RenderOnce for Chart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = cx.locale();
        let m = locale.messages.clone();
        let locale = locale.locale.clone();
        let format = self.format_y.clone().unwrap_or_else(|| {
            Rc::new(move |v| {
                let options = NumberOptions {
                    notation: Notation::Compact,
                    maximum_fraction_digits: Some(1),
                    ..NumberOptions::default()
                };
                format_number(v, &locale, &options)
            })
        });
        let state = window.use_keyed_state((self.id.clone(), "pointed"), cx, |_, _| {
            Rc::new(RefCell::new(Pointed::default()))
        });
        let state = state.read(cx).clone();
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let (since, probe) = seen_since((self.id.clone(), "seen"), window, cx);
        let n = self.rows.len();
        {
            let mut state = state.borrow_mut();
            let focused = focus.is_focused(window);
            if std::mem::replace(&mut state.focused, focused) && !focused {
                state.point(None, None, n);
            }
        }

        let marks = Rc::new(self.marks(&format, &t));
        let titles = self.titles.as_ref().unwrap_or(&self.rows);
        let said = |i: usize| {
            let values = marks.series.iter().filter_map(|s| {
                let value = s.values.get(i).copied().flatten()?;
                Some(format!("{} {}", s.label, format(value)))
            });
            format!("{}: {}", titles[i], values.collect::<Vec<_>>().join(", "))
        };
        // The values as a table, for a screen reader.
        let table = div()
            .id((self.id.clone(), "table"))
            .role(Role::Table)
            .aria_label(self.label.clone())
            .absolute()
            .size_0()
            .children((0..n).map(|i| {
                div()
                    .id(("row", i))
                    .role(Role::Row)
                    .aria_label(said(i))
                    .absolute()
                    .size_0()
            }));

        let shown = state.borrow();
        let (row, width) = (shown.row.filter(|r| *r < n), shown.bounds.size.width);
        let pointer = shown.y;
        drop(shown);
        let height = f32::from(self.height);
        let tooltip = row.filter(|_| width > px(0.0)).map(|row| {
            let width = f32::from(width);
            let x = marks.plot(width).x(row);
            let y = (pointer.unwrap_or(TOP) - 20.0).max(0.0).min(height - 80.0);
            let at =
                state
                    .borrow_mut()
                    .tip(point(x.round(), y.round()), cx.reduce_motion(), window);
            let card = match self.render_tooltip {
                Some(render) => render(row, window, cx),
                None => {
                    let card = ChartTooltipCard::new(titles[row].clone());
                    let series = marks.series.iter();
                    let valued = series.filter_map(|s| Some((s, s.values.get(row)?.as_ref()?)));
                    let card = valued.fold(card, |card, (s, value)| {
                        let value = SharedString::from(format(*value));
                        card.keyed(s.label.clone(), value, Some(s.color), s.dashed)
                    });
                    card.into_any_element()
                }
            };
            // Beside the crosshair: past the middle on its left, changing side at once.
            let beside = div().absolute().top_0();
            let beside = if x > width / 2.0 {
                beside.right(px(12.0))
            } else {
                beside.left(px(12.0))
            };
            let tip = div()
                .absolute()
                .left(px(at.x))
                .top(px(at.y))
                .size_0()
                .child(beside.child(card))
                .into_any_element();
            deferred(keep_theme(tip, cx))
        });
        if tooltip.is_none() {
            state.borrow_mut().tip = None;
        }

        let legend = self.legend.unwrap_or_else(|| {
            marks.series.len() > 1 || marks.series.iter().any(|s| s.dim_label.is_some())
        });
        let legend = legend.then(|| {
            div()
                .id((self.id.clone(), "legend"))
                .role(Role::List)
                .aria_label(m.legend())
                .flex()
                .flex_wrap()
                .gap_x(px(16.0))
                .gap_y(px(4.0))
                .text(TextSize::Xs)
                .text_color(t.muted_foreground.color(1.0))
                .children(marks.keys())
        });

        let still = cx.reduce_motion();
        let (placed, drawn, moved, left) =
            (state.clone(), state.clone(), state.clone(), state.clone());
        let (keys, on_move) = (state, marks.clone());
        let plot = div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(m.read_chart(&self.label))
            .when_some(row, |plot, row| plot.aria_value(said(row)))
            .track_focus(&focus)
            .relative()
            .w_full()
            .h(self.height)
            .rounded(px(t.radius))
            .when(focus_visible, |plot| plot.shadow(vec![ring(&t)]))
            .on_mouse_move(move |event, window, _| {
                let mut state = moved.borrow_mut();
                let at = event.position - state.bounds.origin;
                let plot = on_move.plot(state.bounds.size.width.into());
                let y = f32::from(at.y).round();
                if state.point(plot.row_at(at.x.into()), Some(y), n) {
                    window.refresh();
                }
            })
            .on_hover(move |hovered, window, _| {
                if !hovered && left.borrow_mut().point(None, None, n) {
                    window.refresh();
                }
            })
            .on_key_down(move |event, window, cx| {
                let mut state = keys.borrow_mut();
                let last = n.saturating_sub(1);
                let to = match (event.keystroke.key.as_str(), state.row) {
                    ("escape", Some(_)) => None,
                    _ if n == 0 => return,
                    ("home", _) | ("right", None) => Some(0),
                    ("end", _) | ("left", None) => Some(last),
                    ("right", Some(row)) => Some((row + 1).min(last)),
                    ("left", Some(row)) => Some(row.saturating_sub(1)),
                    _ => return,
                };
                cx.stop_propagation();
                window.prevent_default();
                state.point(to, None, n);
                window.refresh();
            })
            .child(probe)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let mut state = placed.borrow_mut();
                        if state.bounds.size != bounds.size {
                            window.request_animation_frame();
                        }
                        state.bounds = bounds;
                    },
                    move |bounds, _, window, cx| {
                        let since = if still { None } else { Some(since) };
                        marks.paint(bounds, since, &drawn.borrow(), window, cx);
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children(tooltip);
        let mut figure = div()
            .id("figure")
            .role(Role::Figure)
            .aria_label(self.label)
            .when_some(self.summary, |figure, summary| {
                figure.aria_description(summary)
            })
            .relative()
            .flex()
            .flex_col()
            .gap(px(12.0));
        figure.style().refine(&self.style);
        figure.children(legend).child(plot).child(table)
    }
}

/// A series with its colour decided.
struct Drawn {
    kind: Kind,
    label: SharedString,
    values: Vec<Option<f64>>,
    color: Hsla,
    dashed: bool,
    linear: bool,
    dim: Option<Dim>,
    dim_label: Option<SharedString>,
}

/// Everything a chart draws, whatever its size.
struct Marks {
    series: Vec<Drawn>,
    references: Vec<ChartReference>,
    rows: Vec<SharedString>,
    ticks: Vec<f64>,
    tick_labels: Vec<SharedString>,
    height: f32,
}

impl Chart {
    fn marks(&self, format: &Format, t: &Tokens) -> Marks {
        let count = self.series.len();
        let series = self.series.iter().enumerate().map(|(i, s)| Drawn {
            kind: s.kind,
            label: s.label.clone(),
            values: s.values.iter().copied().take(self.rows.len()).collect(),
            color: s.color.unwrap_or_else(|| self.palette.color(i, count, t)),
            dashed: s.dashed,
            linear: s.linear,
            dim: s.dim.clone(),
            dim_label: s.dim_label.clone(),
        });
        let series: Vec<_> = series.collect();
        // Every value drawn, and the baseline when something is filled down to it.
        let mut values: Vec<f64> = series
            .iter()
            .flat_map(|s| s.values.iter().copied().flatten())
            .collect();
        values.extend(self.references.iter().filter_map(|r| match r.at {
            Place::Value(value) => Some(value),
            Place::Row(_) => None,
        }));
        if series.iter().any(|s| s.kind != Kind::Line) {
            values.push(0.0);
        }
        let ticks = match values.as_slice() {
            [] => nice_ticks(0.0, 1.0, 5),
            values => nice_ticks(
                values.iter().copied().fold(f64::INFINITY, f64::min),
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                5,
            ),
        };
        Marks {
            series,
            references: self.references.clone(),
            rows: self.rows.clone(),
            tick_labels: ticks.iter().map(|v| format(*v).into()).collect(),
            ticks,
            height: self.height.into(),
        }
    }
}

fn longest(labels: &[SharedString]) -> usize {
    // As JavaScript counts a string's length.
    let lengths = labels.iter().map(|label| label.encode_utf16().count());
    lengths.max().unwrap_or(0)
}

#[derive(Clone, Copy)]
enum Anchored {
    Start,
    Middle,
    End,
}

/// Draws an axis label, its baseline at `at`.
fn write(
    text: &SharedString,
    at: Point<Pixels>,
    anchored: Anchored,
    tabular: bool,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    let mut font = window.text_style().font();
    if tabular {
        font.features = FontFeatures::new([(FontFeatureTag::expect_valid(*b"tnum"), 1)]);
    }
    let run = TextRun {
        len: text.len(),
        font,
        color,
        ..TextRun::default()
    };
    let line = window
        .text_system()
        .shape_line(text.clone(), px(TICK), &[run], None);
    let left = match anchored {
        Anchored::Start => px(0.0),
        Anchored::Middle => line.width / 2.0,
        Anchored::End => line.width,
    };
    // The baseline goes on a whole pixel.
    let scale = window.scale_factor();
    let baseline = px((f32::from(at.y) * scale).round() / scale);
    let origin = point(at.x - left, baseline - line.ascent);
    let height = line.ascent + line.descent;
    line.paint(origin, height, TextAlign::Left, None, window, cx)
        .ok();
}

impl Marks {
    fn plot(&self, width: f32) -> Plot {
        let bars = self.series.iter().filter(|s| s.kind == Kind::Bar).count();
        Plot::new(
            (width, self.height),
            self.rows.len(),
            bars,
            self.ticks.clone(),
            longest(&self.tick_labels),
        )
    }

    fn keys(&self) -> Vec<AnyElement> {
        let entry = |id: String, key: AnyElement, label: &SharedString| {
            div()
                .id(SharedString::from(id))
                .role(Role::ListItem)
                .aria_label(label.clone())
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(key)
                .child(label.clone())
                .into_any_element()
        };
        let mut keys: Vec<_> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let key = key(s.color, s.dashed, s.kind, false);
                entry(format!("key-{i}"), key, &s.label)
            })
            .collect();
        // A faded key for each name given to faded bars: once, however many series share it.
        let mut named: Vec<&SharedString> = Vec::new();
        for s in &self.series {
            if let Some(label) = s.dim_label.as_ref().filter(|label| !named.contains(label)) {
                named.push(label);
                let key = key(s.color, false, Kind::Bar, true);
                keys.push(entry(format!("faded-{label}"), key, label));
            }
        }
        keys
    }

    /// `seen` is when the chart was first on screen, for its marks to draw in from; None for no
    /// motion.
    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        seen: Option<Option<Instant>>,
        pointed: &Pointed,
        window: &mut Window,
        cx: &mut App,
    ) {
        let t = cx.theme().tokens;
        let plot = self.plot(bounds.size.width.into());
        let origin = bounds.origin;
        let to = |x: f32, y: f32| origin + point(px(x), px(y));
        // Held at its start until seen.
        let along = |delay: f32, ms: f32| match seen {
            None => 1.0,
            Some(None) => 0.0,
            Some(since) => share(since, delay, ms),
        };
        let pointed_row = pointed.row.filter(|row| *row < self.rows.len());
        let last_bar = (self.rows.len().saturating_sub(1) as f32 * 25.0).min(400.0);
        let drawing = matches!(seen, Some(Some(_)))
            && (along(0.0, 900.0) < 1.0 || along(last_bar, 600.0) < 1.0);
        if drawing || share(pointed.dimmed, 0.0, 200.0) < 1.0 {
            window.request_animation_frame();
        }

        let muted = t.muted_foreground.color(1.0);
        let across = |y: f32, dashes: &[Pixels], color: Hsla, window: &mut Window| {
            hairline(
                [to(plot.left, y), to(plot.left + plot.width, y)],
                dashes,
                color,
                window,
            );
        };
        for (value, label) in plot.ticks.iter().zip(&self.tick_labels) {
            let y = plot.y(*value);
            across(y, &[], t.tint.color(0.07), window);
            let at = to(plot.left - 8.0, y + TICK * 0.32);
            write(label, at, Anchored::End, true, muted, window, cx);
        }
        let last = self.rows.len().saturating_sub(1);
        let every = plot.label_every(longest(&self.rows));
        for (i, label) in self.rows.iter().enumerate().step_by(every) {
            let anchored = match i {
                _ if plot.banded => Anchored::Middle,
                0 => Anchored::Start,
                i if i == last => Anchored::End,
                _ => Anchored::Middle,
            };
            let at = to(plot.x(i), self.height - 8.0);
            write(label, at, anchored, false, muted, window, cx);
        }

        let down = |x: f32, dashes: &[Pixels], color: Hsla, window: &mut Window| {
            hairline(
                [to(x, TOP), to(x, TOP + plot.height)],
                dashes,
                color,
                window,
            );
        };
        let has_bars = self.series.iter().any(|s| s.kind == Kind::Bar);
        if let Some(row) = pointed_row {
            let x = plot.x(row);
            if has_bars {
                let band = Bounds::new(
                    to(x - plot.step / 2.0, TOP),
                    size(px(plot.step), px(plot.height)),
                );
                window.paint_quad(fill(band, t.tint.color(0.04)));
            } else {
                down(x, &[], t.glow.color(0.4), window);
            }
        }

        let base = plot.base();
        let bars = self.series.iter().filter(|s| s.kind == Kind::Bar);
        for (k, s) in bars.enumerate() {
            for (i, value) in s.values.iter().enumerate() {
                let Some(value) = *value else {
                    continue;
                };
                let grown = ease::out_soft()(along((i as f32 * 25.0).min(400.0), 600.0));
                let faded = s.dim.as_ref().is_some_and(|dim| dim(i));
                let alpha = if faded { 0.35 } else { 0.9 } * pointed.dim(i);
                let tall = plot.y(value) - base;
                let color = s.color.opacity(alpha);
                bar(
                    to(plot.bar_x(i, k), base),
                    plot.bar,
                    tall,
                    grown,
                    color,
                    window,
                );
            }
        }

        for s in self.series.iter().filter(|s| s.kind != Kind::Bar) {
            for run in runs(&s.values) {
                let points = run.filter_map(|i| Some((plot.x(i), plot.y(s.values[i]?))));
                let curve = Curve::new(points.collect(), !s.linear);
                line(&curve, s, base, origin, &along, window);
            }
        }

        for reference in &self.references {
            let color = if reference.negative {
                t.destructive.color(0.45)
            } else {
                t.muted_foreground.color(0.6)
            };
            let dashes = [px(3.0), px(4.0)];
            let dashes: &[Pixels] = if reference.dashed { &dashes } else { &[] };
            match reference.at {
                Place::Value(value) => across(plot.y(value), dashes, color, window),
                Place::Row(row) if row < self.rows.len() => {
                    let x = plot.x(row);
                    down(x, dashes, color, window);
                    let Some(label) = &reference.label else {
                        continue;
                    };
                    // Left of the line, or right of it where the plot has no room on the left:
                    // it would run into the axis' labels.
                    let long = label.encode_utf16().count() as f32 * TICK * 0.6;
                    let right = x - 6.0 - long < plot.left;
                    let (by, anchored) = if right {
                        (6.0, Anchored::Start)
                    } else {
                        (-6.0, Anchored::End)
                    };
                    let at = to(x + by, TOP + 4.0 + TICK * 0.7);
                    write(label, at, anchored, false, muted, window, cx);
                }
                Place::Row(_) => {}
            }
        }

        // Where the crosshair meets each line, ringed in the surface's colour.
        if let Some(row) = pointed_row {
            for s in self.series.iter().filter(|s| s.kind != Kind::Bar) {
                if let Some(value) = s.values.get(row).copied().flatten() {
                    let at = to(plot.x(row), plot.y(value));
                    disc(at, 5.0, t.card.color(1.0), window);
                    disc(at, 3.0, s.color, window);
                }
            }
        }
    }
}

fn hairline(ends: [Point<Pixels>; 2], dashes: &[Pixels], color: Hsla, window: &mut Window) {
    let mut line = PathBuilder::stroke(px(1.0));
    if !dashes.is_empty() {
        line = line.dash_array(dashes);
    }
    line.move_to(ends[0]);
    line.line_to(ends[1]);
    if let Ok(line) = line.build() {
        window.paint_path(line, color);
    }
}

fn disc(at: Point<Pixels>, radius: f32, color: Hsla, window: &mut Window) {
    let radius = px(radius);
    let mut disc = PathBuilder::fill();
    let (left, right) = (point(at.x - radius, at.y), point(at.x + radius, at.y));
    disc.move_to(left);
    for to in [right, left] {
        disc.arc_to(point(radius, radius), px(0.0), false, true, to);
    }
    disc.close();
    if let Ok(disc) = disc.build() {
        window.paint_path(disc, color);
    }
}

/// A bar from its baseline, `tall` high (negative for up), with a rounded far end; `grown` of it.
fn bar(at: Point<Pixels>, width: f32, tall: f32, grown: f32, color: Hsla, window: &mut Window) {
    if tall == 0.0 || grown == 0.0 {
        return;
    }
    let radius = 4f32.min(width / 2.0).min(tall.abs());
    let inner = tall - radius * tall.signum();
    let to = |x: f32, y: f32| at + point(px(x), px(y * grown));
    let mut bar = PathBuilder::fill();
    bar.move_to(to(0.0, 0.0));
    bar.line_to(to(0.0, inner));
    bar.curve_to(to(radius, tall), to(0.0, tall));
    bar.line_to(to(width - radius, tall));
    bar.curve_to(to(width, inner), to(width, tall));
    bar.line_to(to(width, 0.0));
    bar.close();
    if let Ok(bar) = bar.build() {
        window.paint_path(bar, color);
    }
}

fn line(
    curve: &Curve,
    series: &Drawn,
    base: f32,
    origin: Point<Pixels>,
    along: &impl Fn(f32, f32) -> f32,
    window: &mut Window,
) {
    let area = series.kind == Kind::Area;
    let faded = ease::css_out()(along(0.0, 800.0));
    if area && faded > 0.0 {
        let (first, last) = curve.ends();
        let mut fill = PathBuilder::fill();
        curve.trace(&mut fill, origin);
        fill.line_to(origin + point(px(last.0), px(base)));
        fill.line_to(origin + point(px(first.0), px(base)));
        fill.close();
        if let Ok(fill) = fill.build() {
            let top = if series.dashed { 0.16 } else { 0.32 };
            let gradient = linear_gradient(
                180.0,
                linear_color_stop(series.color.opacity(top * faded), 0.0),
                linear_color_stop(series.color.opacity(0.0), 1.0),
            );
            window.paint_path(fill, gradient);
        }
    }
    let width = if area && !series.dashed { 2.5 } else { 2.0 };
    // Solid lines draw themselves in; dashed ones, whose dashes are the pattern, fade in.
    let drawn = gpui::cubic_bezier(0.3, 0.7, 0.2, 1.0)(along(0.0, 900.0));
    let (mut path, color) = if series.dashed {
        let dashes = [px(5.0), px(5.0)];
        (stroke(width, &dashes), series.color.opacity(faded))
    } else if drawn < 1.0 {
        let whole = curve.length();
        let dashes = [px(whole * drawn), px(whole * 2.0)];
        (stroke(width, &dashes), series.color)
    } else {
        (stroke(width, &[]), series.color)
    };
    if color.a == 0.0 || drawn == 0.0 {
        return;
    }
    curve.trace(&mut path, origin);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
