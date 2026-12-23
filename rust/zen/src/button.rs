use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, FontWeight, Hsla,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, Stateful, StyleRefinement, Styled, Toggled,
    Window, div, hsla, linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::{
    ActiveTheme, Spinner, css_shadow,
    interaction::control_focus,
    motion::ease,
    pointer::edge_light_layer,
    styles::{corners, ring, spread, top_light},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    /// Tonal: a soft fill in the accent colour, for the second action beside a primary one.
    Secondary,
    /// Clear with a hairline border that catches the pointer light, like cards.
    Outline,
    Ghost,
    /// Inline in running text: no padding, the text's own size, underlined when pointed at.
    Link,
}

/// Negative for a destructive action: a Default button filled red, an Outline one outlined and
/// written in red, a Ghost one red when pointed at, a Link red. Muted and Inherit are for links: muted (and always underlined, to read as a
/// link), or in the surrounding text's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonTone {
    #[default]
    Default,
    Muted,
    Inherit,
    Negative,
}

/// Heights match the fields', size for size, so they line up in a row; the Icon sizes are
/// squares for a lone icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
    Icon,
    IconSm,
    IconLg,
    /// A small square inside a row (e.g. "add item"), rounded-md.
    IconXs,
    /// A small text button inside a row or a list, as high as IconXs, with Sm's text, so a row
    /// of them lines up with the text around it (Cancel and Undo beside a running copy).
    Xs,
}

impl ButtonSize {
    fn height(self) -> f32 {
        match self {
            ButtonSize::Default | ButtonSize::Icon => 40.0,
            ButtonSize::Sm | ButtonSize::IconSm => 32.0,
            ButtonSize::Lg | ButtonSize::IconLg => 44.0,
            ButtonSize::IconXs | ButtonSize::Xs => 24.0,
        }
    }

    fn padding(self) -> f32 {
        match self {
            ButtonSize::Default => 16.0,
            ButtonSize::Sm => 12.0,
            ButtonSize::Lg => 24.0,
            ButtonSize::Xs => 8.0,
            _ => 0.0,
        }
    }

    fn square(self) -> bool {
        self.padding() == 0.0
    }
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// A button in one of Zen's styles. Its children are its content (text, an Icon); style it
/// further as any element (rounded_full(), a width), which goes over its own look.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    tone: ButtonTone,
    disabled: bool,
    loading: bool,
    popup_open: Option<bool>,
    pressed: Option<bool>,
    color: Option<Hsla>,
    label: Option<SharedString>,
    description: Option<SharedString>,
    selector: Option<String>,
    focus: Option<FocusHandle>,
    focusable: bool,
    on_click: Vec<OnClick>,
    element: Vec<MapElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            tone: ButtonTone::Default,
            disabled: false,
            loading: false,
            popup_open: None,
            pressed: None,
            color: None,
            label: None,
            description: None,
            selector: None,
            focus: None,
            focusable: true,
            on_click: Vec::new(),
            element: Vec::new(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn tone(mut self, tone: ButtonTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a spinner and disables the button while an action runs.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Holds the hover look while the popup it opens is open.
    pub fn popup_open(mut self, open: bool) -> Self {
        self.popup_open = Some(open);
        self
    }

    /// Says it's a toggle, on or off: a like button, say. It looks the same either way.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Its text colour where the variant's would be (a primary ghost button: hover still turns
    /// it to the foreground).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Its name for assistive technology. Text inside it isn't read on its own, so a button with
    /// text gives the text here too, and one with only an icon says what it does.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A handle to focus it with, from elsewhere; make it a tab stop to keep it one.
    /// More for assistive technology, read after its name (what a toast's Undo undoes).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What tests find it by, when its id isn't (an id that tells apart many of a kind).
    pub fn debug_selector(mut self, selector: impl FnOnce() -> String) -> Self {
        self.selector = Some(selector());
        self
    }

    /// Off for a toolbar's buttons, which its own keys move between: not a Tab stop, and a click
    /// leaves the keyboard where it is (on the list being worked on). A `focus_handle` given to
    /// it can still be focused from code.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn focus_handle(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// Adds to the element it draws what's the app's own, after Zen's look and handlers: keys of
    /// its own, a tooltip it draws itself, a hint for assistive technology. Each call adds to
    /// the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }

    /// Called when it's pressed, after any handler set before.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click.push(Box::new(handler));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let enabled = !self.disabled && !self.loading;
        let given = self.focus.is_some();
        let (focus, focus_visible) = match self.focus {
            Some(handle) => {
                let visible = handle.is_focused(window) && window.last_input_was_keyboard();
                (handle, visible)
            }
            None => control_focus(&self.id, window, cx),
        };
        let link = self.variant == ButtonVariant::Link;
        let negative = self.tone == ButtonTone::Negative;
        let radius = px(match () {
            _ if link => t.radius - 4.0,
            _ if matches!(self.size, ButtonSize::IconXs | ButtonSize::Xs) => t.radius - 2.0,
            _ => t.radius,
        });
        // Its own, or those it's been given: what's drawn over it follows them.
        let corners = corners(&self.style, radius, window.rem_size());
        let k = t.glow_k();
        let glow =
            |blur: f32, spread: f32, color: Hsla| css_shadow(color, 0.0, 0.0, blur, spread, false);
        let ring = focus_visible.then(|| ring(&t));
        let with_ring = |mut shadows: Vec<_>| {
            shadows.splice(0..0, ring.clone());
            shadows
        };

        let foreground = t.foreground.color(1.0);
        let (fg, hover_fg) = match self.variant {
            ButtonVariant::Default => {
                let fg = self.color.unwrap_or(if negative {
                    t.destructive_foreground.color(1.0)
                } else {
                    t.primary_foreground.color(1.0)
                });
                (fg, fg)
            }
            ButtonVariant::Outline if negative => {
                let fg = self.color.unwrap_or(t.destructive.color(1.0));
                (fg, fg)
            }
            ButtonVariant::Secondary | ButtonVariant::Outline => {
                let fg = self.color.unwrap_or(foreground);
                (fg, fg)
            }
            ButtonVariant::Ghost => (
                self.color.unwrap_or(t.muted_foreground.color(1.0)),
                if negative {
                    t.destructive.color(1.0)
                } else {
                    foreground
                },
            ),
            ButtonVariant::Link => match (self.color, self.tone) {
                (Some(color), _) => (color, color),
                (None, ButtonTone::Muted) => (t.muted_foreground.color(1.0), foreground),
                (None, ButtonTone::Inherit) => {
                    let inherited = window.text_style().color;
                    (inherited, inherited)
                }
                (None, ButtonTone::Negative) => {
                    (t.destructive.color(1.0), t.destructive.color(1.0))
                }
                (None, ButtonTone::Default) => (t.primary.color(1.0), t.primary.color(1.0)),
            },
        };

        let selector = self.selector.unwrap_or_else(|| self.id.to_string());
        let mut button = div()
            .id(self.id.clone())
            // Tests find it by its id.
            .debug_selector(move || selector)
            .role(Role::Button)
            .when_some(self.label.clone(), |b, label| b.aria_label(label))
            .when_some(self.description, |b, about| b.aria_description(about))
            .when_some(self.popup_open, |b, open| b.aria_expanded(open))
            .when_some(self.pressed, |b, on| b.aria_toggled(Toggled::from(on)))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded(radius)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(fg)
            .transition(std::time::Duration::from_millis(200), ease::out());
        button = match (link, self.size) {
            (true, _) => button.max_w_full().overflow_hidden().text_ellipsis(),
            (false, ButtonSize::Sm | ButtonSize::Xs) => {
                button.text_size(px(12.0)).line_height(px(16.0))
            }
            (false, _) => button.text_size(px(14.0)).line_height(px(20.0)),
        };
        if !link {
            let height = px(self.size.height());
            button = if self.size.square() {
                button.size(height)
            } else {
                button.h(height).px(px(self.size.padding()))
            };
        }

        let hovered = self.popup_open == Some(true);
        let white = |a: f32| hsla(0.0, 0.0, 1.0, a);
        match self.variant {
            ButtonVariant::Default if negative => {
                let shadows = with_ring(vec![
                    spread(t.destructive.color(0.6), 1.0),
                    glow(22.0, -8.0, t.destructive.color(0.7 * k)),
                ]);
                let hover_bg = t.destructive.color(1.0);
                button = button
                    .bg(t.destructive.color(if hovered { 1.0 } else { 0.9 }))
                    .shadow(shadows)
                    .when(enabled, |b| b.hover(move |s| s.bg(hover_bg)));
            }
            ButtonVariant::Default => {
                let shadows = |h: f32| {
                    with_ring(vec![
                        spread(t.glow.color(0.55 + 0.25 * h), 1.0),
                        glow(
                            22.0 + 6.0 * h,
                            -6.0 + 2.0 * h,
                            t.glow.color((0.7 + 0.15 * h) * k),
                        ),
                        top_light(0.3 + 0.05 * h),
                    ])
                };
                let hover = shadows(1.0);
                button = button
                    .bg(t.primary.color(1.0))
                    .shadow(shadows(if hovered { 1.0 } else { 0.0 }))
                    .when(enabled, |b| b.hover(move |s| s.shadow(hover)))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded_tl(corners.top_left)
                            .rounded_tr(corners.top_right)
                            .rounded_br(corners.bottom_right)
                            .rounded_bl(corners.bottom_left)
                            .bg(linear_gradient(
                                180.0,
                                linear_color_stop(white(0.16), 0.0),
                                linear_color_stop(white(0.0), 1.0),
                            )),
                    );
            }
            ButtonVariant::Secondary => {
                let hover_bg = t.primary.color(0.25);
                button = button
                    .bg(t.primary.color(if hovered { 0.25 } else { 0.15 }))
                    .shadow(with_ring(vec![css_shadow(
                        t.primary.color(0.25),
                        0.0,
                        0.0,
                        0.0,
                        1.0,
                        true,
                    )]))
                    .when(enabled, |b| b.hover(move |s| s.bg(hover_bg)));
            }
            ButtonVariant::Outline => {
                // Negative: the same outline in red, for what opens something destructive
                // without shouting next to the other buttons.
                let (rest_bg, hover_bg, rest_border, hover_border) = if negative {
                    (
                        t.destructive.color(0.03),
                        t.destructive.color(0.1),
                        t.destructive.color(0.5),
                        t.destructive.color(0.8),
                    )
                } else {
                    (
                        t.tint.color(0.03),
                        t.tint.color(0.07),
                        t.tint.color(0.1),
                        t.tint.color(0.2),
                    )
                };
                button = button
                    .bg(if hovered { hover_bg } else { rest_bg })
                    .border_1()
                    .border_color(if hovered { hover_border } else { rest_border })
                    .shadow(with_ring(vec![]))
                    .when(enabled, |b| {
                        b.hover(move |s| s.bg(hover_bg).border_color(hover_border))
                    })
                    .child(
                        edge_light_layer(corners, gpui::Edges::all(px(1.0)))
                            .absolute()
                            .inset_0(),
                    );
            }
            ButtonVariant::Ghost => {
                let hover_bg = if negative {
                    t.destructive.color(0.1)
                } else {
                    t.tint.color(0.06)
                };
                button = button
                    .when(hovered, |b| b.bg(hover_bg).text_color(hover_fg))
                    .shadow(with_ring(vec![]))
                    .when(enabled, |b| {
                        b.hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    });
            }
            ButtonVariant::Link => {
                let muted = self.tone == ButtonTone::Muted;
                button = button
                    .shadow(with_ring(vec![]))
                    .when(muted || hovered, |b| b.underline_offset(px(4.0)))
                    .when(enabled, |b| {
                        b.hover(move |s| s.underline_offset(px(4.0)).text_color(hover_fg))
                    });
            }
        }

        button.style().refine(&self.style);
        let button = button
            .when(self.loading, |b| b.child(Spinner::new()))
            .children(self.children);
        let maps = self.element;
        let element = move |button: Stateful<Div>| maps.into_iter().fold(button, |b, f| f(b));
        if !enabled {
            // Disabled with the keyboard on it (a button that starts what it waits for), it keeps
            // the keyboard, out of Tab's way, rather than leaving nothing focused.
            let button = button.layer_opacity(0.5);
            let button = match given {
                true => button.track_focus(&focus.tab_stop(false)),
                false => button,
            };
            return element(button);
        }
        let button = match (self.focusable, given) {
            (true, _) => button.track_focus(&focus.tab_stop(true)),
            (false, true) => button.track_focus(&focus.tab_stop(false)),
            (false, false) => button,
        };
        let button = button
            .cursor(CursorStyle::PointingHand)
            .when(!link, |b| b.active(|s| s.layer_scale(0.97)));
        let button = self
            .on_click
            .into_iter()
            .fold(button, |button, handler| button.on_click(handler));
        element(button)
    }
}
