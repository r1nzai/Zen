use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayerEffects, LayoutId, Pixels, RenderOnce, Role, SharedString, StyleRefinement,
    Window, black, div, fill, prelude::*, px,
};

use super::{ChartPalette, ChartPart, Format, share};
use crate::{
    ActiveLocale, ActiveTheme, Breakpoint, TextSize, ZenTextExt, css_shadow,
    intl::{NumberOptions, NumberStyle, format_number},
    seen_since,
    styles::transition,
};

/// Where a whole went, as one bar split into its parts (income across spending, savings and
/// bills), with a legend of each part's value and share. Pointing at a part, in the bar or the
/// legend, picks it out; screen readers hear every part's value and share. Sweeps in from the
/// start the first time it's seen.
#[derive(IntoElement)]
pub struct AllocationBar {
    id: ElementId,
    label: SharedString,
    parts: Vec<ChartPart>,
    palette: ChartPalette,
    format: Format,
    legend: bool,
    style: StyleRefinement,
}

impl AllocationBar {
    /// `label` is what the whole is, for screen readers: "Income in September".
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        parts: impl IntoIterator<Item = ChartPart>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parts: parts.into_iter().collect(),
            palette: ChartPalette::default(),
            format: Rc::new(|v| v.to_string()),
            legend: true,
            style: StyleRefinement::default(),
        }
    }

    /// Colours for parts that don't give their own.
    pub fn palette(mut self, palette: ChartPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The list of parts under the bar (shown otherwise).
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }
}

impl Styled for AllocationBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AllocationBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = cx.locale().locale.clone();
        let active = window.use_keyed_state((self.id.clone(), "active"), cx, |_, _| None::<usize>);
        let picked = *active.read(cx);
        let count = self.parts.len();
        let total: f64 = self.parts.iter().map(|part| part.value.max(0.0)).sum();
        let percent = |part: &ChartPart| {
            let options = NumberOptions {
                style: NumberStyle::Percent,
                maximum_fraction_digits: Some(0),
                ..NumberOptions::default()
            };
            let share = if total > 0.0 {
                part.value.max(0.0) / total
            } else {
                0.0
            };
            format_number(share, &locale, &options)
        };
        let color = |i: usize| {
            let own = self.parts[i].color;
            own.unwrap_or_else(|| self.palette.color(i, count, &t))
        };
        let hover = |i: usize| {
            let active = active.clone();
            move |hovered: &bool, window: &mut Window, cx: &mut App| {
                active.update(cx, |active, _| match hovered {
                    true => *active = Some(i),
                    false if *active == Some(i) => *active = None,
                    false => {}
                });
                window.refresh();
            }
        };
        let dimmed = |i: usize| picked.is_some_and(|picked| picked != i);
        let drawn = || {
            let parts = self.parts.iter().enumerate();
            parts.filter(|(_, part)| part.value > 0.0)
        };

        let (since, probe) = seen_since((self.id.clone(), "seen"), window, cx);
        let along = match since {
            _ if cx.reduce_motion() => 1.0,
            None => 0.0,
            since => share(since, 0.0, 900.0),
        };
        if since.is_some() && along < 1.0 {
            window.request_animation_frame();
        }
        let whole = |value: f64| (value / total.max(f64::MIN_POSITIVE)) as f32 * 1000.0;
        let bar = drawn().map(|(i, part)| {
            let color = color(i);
            transition(div().id(("part", i)), 200)
                .h_full()
                .min_w(px(4.0))
                .flex_basis(px(0.0))
                .flex_shrink_1()
                .map(|mut stretch| {
                    stretch.style().flex_grow = Some(whole(part.value));
                    stretch
                })
                .bg(color)
                .layer_opacity(if dimmed(i) { 0.35 } else { 1.0 })
                .shadow(if picked == Some(i) {
                    vec![css_shadow(color, 0.0, 0.0, 16.0, 0.0, false)]
                } else {
                    Vec::new()
                })
                .on_hover(hover(i))
        });
        let said = drawn().map(|(_, part)| {
            let value = (self.format)(part.value);
            format!("{}: {value}, {}", part.label, percent(part))
        });
        let said = said.collect::<Vec<_>>().join("; ");
        let bar = div()
            .id((self.id.clone(), "bar"))
            .role(Role::Image)
            .aria_label(format!("{}. {said}", self.label))
            .relative()
            .flex()
            .h(px(12.0))
            .gap(px(2.0))
            .overflow_hidden()
            .rounded_full()
            .children(bar);
        let swept = gpui::cubic_bezier(0.3, 0.7, 0.2, 1.0)(along);

        let legend = self.legend.then(|| {
            let parts = self.parts.iter().enumerate().map(|(i, part)| {
                transition(div().id(("key", i)), 200)
                    .flex()
                    .items_center()
                    .min_w_0()
                    .gap(px(8.0))
                    .layer_opacity(if dimmed(i) { 0.5 } else { 1.0 })
                    .on_hover(hover(i))
                    .child(div().size(px(10.0)).flex_none().rounded_full().bg(color(i)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(part.label.clone()),
                    )
                    .child(div().tabular_nums().child((self.format)(part.value)))
                    .child(
                        div()
                            .w(px(40.0))
                            .text_right()
                            .tabular_nums()
                            .text_color(t.muted_foreground.color(1.0))
                            .child(percent(part)),
                    )
            });
            let columns = if Breakpoint::Sm.reached(window) { 2 } else { 1 };
            div()
                .grid()
                .grid_cols(columns)
                .gap_x(px(24.0))
                .gap_y(px(6.0))
                .text(TextSize::Sm)
                .children(parts)
        });
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_col()
            .gap(px(12.0));
        root.style().refine(&self.style);
        root.child(probe)
            .child(Swept {
                child: bar.into_any_element(),
                along: swept,
            })
            .children(legend)
    }
}

/// Shows this much of its child, from its start.
struct Swept {
    child: AnyElement,
    along: f32,
}

impl Element for Swept {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        mut bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let whole = bounds;
        bounds.size.width *= self.along;
        let mask = ContentMask { bounds };
        // Cut by the bar's round ends, however narrow the parts there are.
        window.with_content_mask(Some(mask), |window| {
            window.paint_masked_effects(
                LayerEffects::default(),
                |window| self.child.paint(window, cx),
                |window| {
                    window.paint_quad(fill(whole, black()).corner_radii(whole.size.height / 2.0))
                },
            );
        });
    }
}
