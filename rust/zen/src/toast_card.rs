//! A toast's card by itself, and a bar for how far a job is: for an app that places, stacks and
//! times its own toasts (a file manager's progress and errors, each with its own keys), in Zen's
//! look. [`Toaster`](crate::Toaster) is the deck that does all of that itself.

use gpui::{
    AnyElement, App, Corners, Div, Edges, ElementId, IntoElement, RenderOnce, Stateful,
    StyleRefinement, Window, div, prelude::*, px, relative,
};

use crate::{ActiveTheme, GlassExt, Tone, macros::styled_parent, pointer::edge_light_layer};

type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;
type MapFill = Box<dyn FnOnce(Div) -> Div>;

/// A toast's card: Zen's glass, its edge in the tone's colour with the tone's glow, and the
/// pointer's light along it. What it says, its buttons, and how it is read out are its owner's.
#[derive(IntoElement)]
pub struct ToastCard {
    id: ElementId,
    tone: Tone,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    element: Vec<MapElement>,
}

impl ToastCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: Tone::Default,
            style: StyleRefinement::default(),
            children: Vec::new(),
            element: Vec::new(),
        }
    }

    /// Positive for what went well, negative for what failed.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Adds to the card what's the app's own, after Zen's look: how it is read out, its keys,
    /// what tests find it by. Each call adds to the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }

    /// The card itself, for an owner that builds the rest of it on the div in place.
    pub fn into_div(self, cx: &App) -> Stateful<Div> {
        let look = crate::toast::tone_look(self.tone, cx);
        let radius = px(cx.theme().tokens.radius + 6.0);
        let mut card = div()
            .id(self.id)
            .relative()
            .glass(cx.theme())
            .glass_blur()
            .border_color(look.ring)
            .rounded(radius);
        if let Some(shadows) = &mut card.style().box_shadow
            && let Some(own) = shadows.last_mut()
        {
            *own = look.glow;
        }
        card.style().refine(&self.style);
        let card = card.children(self.children).child(
            edge_light_layer(Corners::all(radius), Edges::all(px(1.0)))
                .absolute()
                .inset_0(),
        );
        self.element.into_iter().fold(card, |card, f| f(card))
    }
}

styled_parent!(ToastCard);

impl RenderOnce for ToastCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_div(cx)
    }
}

/// How far a job is: a thin bar filled `value` of the way (0 to 1), grey while `paused`. Its
/// owner says how it is read out (a share, or none while it can't tell).
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    value: f32,
    paused: bool,
    style: StyleRefinement,
    element: Vec<MapElement>,
    fill: Vec<MapFill>,
}

impl ProgressBar {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: if value.is_nan() {
                0.0
            } else {
                value.clamp(0.0, 1.0)
            },
            paused: false,
            style: StyleRefinement::default(),
            element: Vec::new(),
            fill: Vec::new(),
        }
    }

    /// The job waits: the fill turns grey.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Adds to the bar what's the app's own: how it is read out, what tests find it by.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }

    /// The same for its filled part.
    pub fn fill_element(mut self, f: impl FnOnce(Div) -> Div + 'static) -> Self {
        self.fill.push(Box::new(f));
        self
    }
}

impl gpui::Styled for ProgressBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let fill = div()
            .h_full()
            .rounded_full()
            .bg(if self.paused {
                t.muted_foreground.color(0.6)
            } else {
                t.primary.color(1.0)
            })
            .w(relative(self.value));
        let fill = self.fill.into_iter().fold(fill, |fill, f| f(fill));
        let mut bar = div()
            .id(self.id)
            .h(px(4.0))
            .rounded_full()
            .bg(t.tint.color(0.1))
            .overflow_hidden();
        bar.style().refine(&self.style);
        let bar = bar.child(fill);
        self.element.into_iter().fold(bar, |bar, f| f(bar))
    }
}
