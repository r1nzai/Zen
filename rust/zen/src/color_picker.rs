use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, Div, ElementId, Entity, IntoElement, Point, RenderOnce, Role,
    SharedString, StyleRefinement, Window, div, hsla, linear_color_stop, linear_gradient,
    linear_gradient_stops, prelude::*, px, relative, transparent_black,
};

use crate::{
    ActiveLocale, ActiveTheme, Input, Slider, ZenTextExt,
    color::{Hsv, css_shadow, parse_hex},
    field_trigger::{FieldProps, field_props},
    interaction::{OneOf, control_focus, kept},
    options::field_chevron,
    pickers::opens,
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, popup_look},
    sliding::{Drag, drag_plane},
    styles::{placeholder, ring, spread},
    swatches::{checkered, over, swatch},
};

const WIDTH: f32 = 256.0;
const GAP: f32 = 12.0;
const BLACK: Hsv = Hsv {
    h: 0.0,
    s: 0.0,
    v: 0.0,
    a: 1.0,
};

type OnColor = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A colour to pick in one press.
#[derive(Clone, Debug)]
pub struct ColorSwatch {
    pub label: SharedString,
    /// Hex, like the picker's value.
    pub value: SharedString,
}

impl ColorSwatch {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// What the panel and the picker both take.
#[derive(Clone, Default)]
struct ColorProps {
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnColor>,
    on_commit: Option<OnColor>,
    alpha: bool,
    swatches: Vec<ColorSwatch>,
}

macro_rules! color_props {
    ($component:ty) => {
        impl $component {
            /// "#rrggbb", or "#rrggbbaa" with `alpha`, when you keep it; None for no colour yet.
            pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
                self.color.value = Some(value.map(Into::into));
                self
            }

            /// The first colour, when it keeps its own. None by default.
            pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
                self.color.default_value = Some(value.into());
                self
            }

            /// Every change, while dragging too.
            pub fn on_change(
                mut self,
                f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.color.on_change = Some(Rc::new(f));
                self
            }

            /// Once a change is made: let go of the area or a slider, a key, a hex entered, a
            /// swatch picked.
            pub fn on_commit(
                mut self,
                f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.color.on_commit = Some(Rc::new(f));
                self
            }

            /// Offers opacity; values may then be "#rrggbbaa".
            pub fn alpha(mut self) -> Self {
                self.color.alpha = true;
                self
            }

            /// Colours to pick in one press, such as your theme's.
            pub fn swatches(mut self, swatches: impl IntoIterator<Item = ColorSwatch>) -> Self {
                self.color.swatches = swatches.into_iter().collect();
                self
            }
        }
    };
}

/// The value as this picker keeps it: lower-case, and opaque without `alpha`; None when it isn't a
/// colour.
fn normalize(value: &str, alpha: bool) -> Option<SharedString> {
    let mut hsv = Hsv::from_hex(value)?;
    if !alpha {
        hsv.a = 1.0;
    }
    Some(hsv.to_hex().into())
}

/// Everything ColorPicker opens: a saturation and brightness area, hue and opacity sliders, the
/// hex, and your swatches. Use it on its own, or in a popup of yours. Values are hex: "#rrggbb",
/// or "#rrggbbaa" with `alpha`.
#[derive(IntoElement)]
pub struct ColorPanel {
    id: ElementId,
    color: ColorProps,
    style: StyleRefinement,
}

color_props!(ColorPanel);

impl gpui::Styled for ColorPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Kept as HSV, so the hue survives greys and black, where hex has none.
struct Shown {
    hsv: Hsv,
    /// The value last given.
    seen: Option<SharedString>,
    /// The hex as typed, until it's entered.
    draft: Option<SharedString>,
}

/// Changes the colour, and says so.
#[derive(Clone)]
struct Setter {
    shown: Entity<Shown>,
    store: Entity<Option<SharedString>>,
    on_change: Option<OnColor>,
    on_commit: Option<OnColor>,
    alpha: bool,
}

impl Setter {
    fn set(&self, change: impl FnOnce(&mut Hsv), window: &mut Window, cx: &mut App) {
        let hex: SharedString = self.shown.update(cx, |shown, _| {
            change(&mut shown.hsv);
            if !self.alpha {
                shown.hsv.a = 1.0;
            }
            shown.hsv.to_hex().into()
        });
        self.store.update(cx, |v, _| *v = Some(hex.clone()));
        if let Some(f) = &self.on_change {
            f(&hex, window, cx);
        }
        window.refresh();
    }

    fn commit(&self, window: &mut Window, cx: &mut App) {
        if let Some(f) = &self.on_commit {
            let hex = self.shown.read(cx).hsv.to_hex().into();
            f(&hex, window, cx);
        }
    }

    /// Takes the hex typed, if it's a colour, and drops it if not.
    fn enter(&self, window: &mut Window, cx: &mut App) {
        let Some(draft) = self.shown.update(cx, |shown, _| shown.draft.take()) else {
            return;
        };
        window.refresh();
        let current = self.shown.read(cx).seen.clone();
        let next = normalize(&draft, self.alpha).filter(|n| current.as_ref() != Some(n));
        if let Some(hsv) = next.and_then(|n| Hsv::from_hex(&n)) {
            self.set(|to| *to = hsv, window, cx);
            self.commit(window, cx);
        }
    }
}

impl ColorPanel {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: ColorProps::default(),
            style: StyleRefinement::default(),
        }
    }

    fn rows(self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let m = cx.locale().messages;
        let ColorProps {
            value,
            default_value,
            on_change,
            on_commit,
            alpha,
            swatches,
        } = self.color;
        let (given, store) = kept(&self.id, "value", value, || default_value, window, cx);
        let value = given.and_then(|v| normalize(&v, alpha));
        let shown = window.use_keyed_state((self.id.clone(), "shown"), cx, |_, _| Shown {
            hsv: BLACK,
            seen: None,
            draft: None,
        });
        shown.update(cx, |shown, _| {
            if shown.seen != value {
                shown.seen = value.clone();
                if let Some(hsv) = value
                    .as_ref()
                    .filter(|v| ***v != *shown.hsv.to_hex())
                    .and_then(|v| Hsv::from_hex(v))
                {
                    shown.hsv = hsv;
                }
            }
        });
        let (hsv, draft) = {
            let shown = shown.read(cx);
            (shown.hsv, shown.draft.clone())
        };
        let to = Setter {
            shown,
            store,
            on_change,
            on_commit,
            alpha,
        };
        let commit = |to: &Setter| {
            let to = to.clone();
            move |_: f64, window: &mut Window, cx: &mut App| to.commit(window, cx)
        };

        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let mut rows = vec![area(part("area"), hsv, to.clone(), window, cx).into_any_element()];
        let (hue, says) = (to.clone(), m.clone());
        rows.push(
            Slider::new(part("hue"))
                .label(m.hue())
                .range(0.0, 359.0)
                .value((hsv.h as f64).round())
                .value_text(move |h| says.hue_value(h as i64))
                .track(rainbow())
                .thumb_color(pure(hsv.h))
                .on_change(move |h, window, cx| hue.set(|to| to.h = h as f32, window, cx))
                .on_commit(commit(&to))
                .into_any_element(),
        );
        if alpha {
            let (opacity, says) = (to.clone(), m.clone());
            let opaque: gpui::Hsla = Hsv { a: 1.0, ..hsv }.color().into();
            let fade = linear_gradient(
                90.0,
                linear_color_stop(opaque.alpha(0.0), 0.0),
                linear_color_stop(opaque, 1.0),
            );
            rows.push(
                Slider::new(part("opacity"))
                    .label(m.opacity())
                    .value((hsv.a as f64 * 100.0).round())
                    .value_text(move |a| says.opacity_value(a as i64))
                    .track(
                        over()
                            .child(checkered(transparent_black(), Styled::rounded_full))
                            .child(over().rounded_full().bg(fade)),
                    )
                    .thumb_color(opaque)
                    .on_change(move |a, window, cx| {
                        opacity.set(|to| to.a = a as f32 / 100.0, window, cx)
                    })
                    .on_commit(commit(&to))
                    .into_any_element(),
            );
        }
        rows.push(hex_field(
            part("hex"),
            draft.or(value.clone()),
            &to,
            window,
            cx,
        ));
        if !swatches.is_empty() {
            rows.push(swatch_row(
                part("swatches"),
                swatches,
                value,
                to,
                window,
                cx,
            ));
        }
        rows
    }
}

impl RenderOnce for ColorPanel {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = std::mem::take(&mut self.style);
        let mut panel = div().flex().flex_col().gap(px(GAP)).w(px(WIDTH));
        panel.style().refine(&style);
        panel.children(self.rows(window, cx))
    }
}

/// The hue at its brightest.
fn pure(hue: f32) -> gpui::Hsla {
    hsla(hue / 360.0, 1.0, 0.5, 1.0)
}

/// Every hue across the track, in two halves: a gradient takes four stops.
fn rainbow() -> Div {
    let half = |hues: [f32; 4]| {
        let stops: Vec<_> = hues
            .iter()
            .enumerate()
            .map(|(i, h)| linear_color_stop(pure(*h), i as f32 / 3.0))
            .collect();
        div()
            .h_full()
            .flex_1()
            .bg(linear_gradient_stops(90.0, &stops))
    };
    over()
        .flex()
        .child(half([0.0, 60.0, 120.0, 180.0]).rounded_l_full())
        .child(half([180.0, 240.0, 300.0, 360.0]).rounded_r_full())
}

/// Saturation across, brightness up.
fn area(
    id: ElementId,
    hsv: Hsv,
    to: Setter,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = cx.theme().tokens;
    let m = cx.locale().messages;
    let (focus, focus_visible) = control_focus(&id, window, cx);
    let percent = |x: f32| (x * 100.0).round();
    let round = px(t.radius);
    let layer = || over().rounded(round);
    let (black, white) = (hsla(0.0, 0.0, 0.0, 1.0), hsla(0.0, 0.0, 1.0, 1.0));
    let stops = |angle, from, to| {
        linear_gradient(
            angle,
            linear_color_stop(from, 0.0),
            linear_color_stop(to, 1.0),
        )
    };
    let point_at = to.clone();
    let drag = drag_plane(id.clone(), 0.0, window, cx, move |phase, at, window, cx| {
        if matches!(phase, Drag::Over | Drag::Out) {
            return false;
        }
        let Point { x, y } = at.map(|v| v.clamp(0.0, 1.0));
        point_at.set(|to| (to.s, to.v) = (x, 1.0 - y), window, cx);
        if phase == Drag::End {
            point_at.commit(window, cx);
        }
        true
    });
    div()
        .id(id)
        .role(Role::Slider)
        .aria_label(m.saturation_brightness())
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(100.0)
        .aria_numeric_value(percent(hsv.s) as f64)
        .aria_value(m.saturation_brightness_value(percent(hsv.s) as i64, percent(hsv.v) as i64))
        .track_focus(&focus)
        .cursor(CursorStyle::Crosshair)
        .relative()
        .h(px(160.0))
        .rounded(round)
        .shadow(focus_visible.then(|| ring(&t)).into_iter().collect())
        .child(layer().bg(stops(90.0, white, pure(hsv.h))))
        .child(
            layer()
                .bg(stops(0.0, black, black.alpha(0.0)))
                .shadow(vec![css_shadow(
                    t.tint.color(0.1),
                    0.0,
                    0.0,
                    0.0,
                    1.0,
                    true,
                )]),
        )
        .child(drag)
        .child(
            div()
                .absolute()
                .left(relative(hsv.s))
                .top(relative(1.0 - hsv.v))
                .size(px(16.0))
                .ml(px(-8.0))
                .mt(px(-8.0))
                .rounded_full()
                .border_2()
                .border_color(white)
                .bg(Hsv { a: 1.0, ..hsv }.color())
                .shadow(vec![
                    spread(black.alpha(0.3), 1.0),
                    css_shadow(black.alpha(0.35), 0.0, 0.0, 12.0, 0.0, false),
                ]),
        )
        .on_key_down(move |event, window, cx| {
            let keys = event.keystroke.modifiers;
            let (x, y) = match event.keystroke.key.as_str() {
                "left" => (-1.0, 0.0),
                "right" => (1.0, 0.0),
                "down" => (0.0, -1.0),
                "up" => (0.0, 1.0),
                _ => return,
            };
            if keys.control || keys.alt || keys.platform {
                return;
            }
            let by = if keys.shift { 10.0 } else { 1.0 };
            let step = |x: f32, d: f32| ((x * 100.0 + d * by).round() / 100.0).clamp(0.0, 1.0);
            cx.stop_propagation();
            window.prevent_default();
            to.set(
                |to| (to.s, to.v) = (step(to.s, x), step(to.v, y)),
                window,
                cx,
            );
            to.commit(window, cx);
        })
}

fn hex_field(
    id: ElementId,
    text: Option<SharedString>,
    to: &Setter,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (focus, _) = control_focus(&id, window, cx);
    let (typed, blur, enter) = (to.shown.clone(), to.clone(), to.clone());
    let mut field = Input::new(id)
        .aria_label(cx.locale().messages.hex())
        .track_focus(&focus)
        .value(text.unwrap_or_default())
        .on_change(move |text, window, cx| {
            typed.update(cx, |shown, _| shown.draft = Some(text.clone()));
            window.refresh();
        })
        .h(px(36.0))
        .font_mono()
        .tabular_nums();
    field.text.options.on_focus = Some(Rc::new(move |focused, window, cx| {
        if !focused {
            blur.enter(window, cx);
        }
    }));
    field.text.on_key = Some(Rc::new(move |event, window, cx| {
        if event.keystroke.key == "enter" {
            enter.enter(window, cx);
        }
        false
    }));
    field.into_any_element()
}

fn swatch_row(
    id: ElementId,
    swatches: Vec<ColorSwatch>,
    value: Option<SharedString>,
    to: Setter,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let t = cx.theme().tokens;
    let alpha = to.alpha;
    let chosen = value.and_then(|value| {
        let same = |s: &&ColorSwatch| normalize(&s.value, alpha).as_ref() == Some(&value);
        swatches.iter().find(same).map(|s| s.value.clone())
    });
    let group = OneOf::new(
        &id,
        swatches.iter().map(|s| s.value.clone()).collect(),
        vec![true; swatches.len()],
        Some(chosen),
        None,
        Some(Rc::new(move |value: &SharedString, window, cx| {
            if let Some(hsv) = Hsv::from_hex(value) {
                to.set(|to| *to = hsv, window, cx);
                to.commit(window, cx);
            }
        })),
        window,
        cx,
    );
    let edge = css_shadow(t.tint.color(0.12), 0.0, 0.0, 0.0, 1.0, true);
    let circles: Vec<_> = swatches
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let color = parse_hex(&s.value).map_or(transparent_black(), Into::into);
            let fill = checkered(color, Styled::rounded_full);
            swatch(
                &id,
                &group,
                i,
                s.label,
                Some(edge.clone()),
                fill,
                window,
                cx,
            )
        })
        .collect();
    div()
        .id(id)
        .role(Role::RadioGroup)
        .aria_label(cx.locale().messages.swatches())
        .flex()
        .flex_wrap()
        .gap(px(6.0))
        .children(circles)
        .into_any_element()
}

/// A field showing a colour and its hex that opens a ColorPanel: drag or use the arrow keys in the
/// area, slide the hue (and opacity, with `alpha`), type a hex or pick a swatch. Works in a Field
/// like any input.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    color: ColorProps,
    default_open: bool,
    placeholder: Option<SharedString>,
    field: FieldProps,
    style: StyleRefinement,
}

color_props!(ColorPicker);
field_props!(ColorPicker);

impl ColorPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: ColorProps::default(),
            default_open: false,
            placeholder: None,
            field: FieldProps::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Shown while there's no colour. "Pick a colour" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let field = self.field.trigger(&self.id, window, cx);
        let mut color = self.color;
        let default = color.default_value.take();
        let (given, store) = kept(
            &self.id,
            "value",
            color.value.take(),
            || default,
            window,
            cx,
        );
        let value = given.and_then(|v| normalize(&v, color.alpha));
        let popup = Popup::of(&self.id, Kind::Auto, None, window, cx);
        Popup::follow(&popup, &self.id, None, self.default_open, window, cx);
        let open = popup.read(cx).is_open();
        let square = px(t.radius - 2.0);
        let chip = div()
            .relative()
            .flex_none()
            .size(px(20.0))
            .when_some(value.as_deref().and_then(parse_hex), |c, color| {
                c.child(checkered(color.into(), move |d| d.rounded(square)))
            })
            .child(over().rounded(square).shadow(vec![css_shadow(
                t.tint.color(0.15),
                0.0,
                0.0,
                0.0,
                1.0,
                true,
            )]));
        let text = div().min_w_0().truncate();
        let text = match &value {
            Some(hex) => text.font_mono().tabular_nums().child(hex.clone()),
            None => text
                .text_color(placeholder(&t))
                .child(self.placeholder.unwrap_or_else(|| m.pick_colour())),
        };
        let trigger = field
            .shell(self.id.clone(), open, value.clone(), &self.style, |f| f, cx)
            .role(Role::Button)
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(10.0))
                    .child(chip)
                    .child(text),
            )
            .child(field_chevron(&self.id, open, window, cx))
            .when(!field.disabled, |f| opens(f, &popup));

        let id = self.id.clone();
        let on_change = color.on_change.take();
        color.value = Some(value);
        color.on_change = Some(Rc::new(move |hex, window, cx| {
            store.update(cx, |v, _| *v = Some(hex.clone()));
            if let Some(f) = &on_change {
                f(hex, window, cx);
            }
            window.refresh();
        }));
        let place = Placement {
            offset: 4.0,
            ..Placement::default()
        };
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            trigger,
            move |window, cx| {
                let panel = ColorPanel {
                    id: (id.clone(), "color").into(),
                    color,
                    style: StyleRefinement::default(),
                };
                Panel {
                    shell: popup_look(div().id((id, "panel")), cx.theme())
                        .role(Role::Dialog)
                        .aria_label(m.choose_colour())
                        .flex()
                        .flex_col()
                        .gap(px(GAP))
                        .w(px(WIDTH + 2.0 * 13.0))
                        .p(px(12.0)),
                    children: panel.rows(window, cx),
                    rows: true,
                }
            },
        )
    }
}
