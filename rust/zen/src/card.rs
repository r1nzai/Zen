use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Stateful,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, GlassExt, GlowEdgeExt, TextSize, Tone, ZenTextExt,
    macros::styled_parent,
    text::{MD, SM, at_least},
};

type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// A glass panel that groups related content.
#[derive(IntoElement, Default)]
pub struct Card {
    id: Option<ElementId>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    element: Vec<MapElement>,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    /// Names the card, so it can scroll, take the keys or be found: see [`Self::element`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Adds to a named card (see [`Self::id`]) what's the app's own, after Zen's look: how it
    /// is read out, its keys, its scrolling, what tests find it by. Each call adds to the ones
    /// before; a card with no id has nothing for them to act on and drops them.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }
}

styled_parent!(Card);

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut card = div()
            .glass(&theme)
            .rounded(px(theme.tokens.radius + 2.0))
            .p(px(if at_least(window, MD) { 20.0 } else { 16.0 }))
            .text_color(theme.tokens.card_foreground.color(1.0));
        card.style().refine(&self.style);
        let card = card.children(self.children);
        match self.id {
            Some(id) => {
                let card = self
                    .element
                    .into_iter()
                    .fold(card.id(id), |card, f| f(card));
                card.glow_edge(window).into_any_element()
            }
            None => card.glow_edge(window).into_any_element(),
        }
    }
}

/// A card's top row: title on one side, actions on the other.
#[derive(IntoElement, Default)]
pub struct CardHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl CardHeader {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(CardHeader);

impl RenderOnce for CardHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut header = div()
            .mb(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0));
        header.style().refine(&self.style);
        header.children(self.children)
    }
}

#[derive(IntoElement, Default)]
pub struct CardTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl CardTitle {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(CardTitle);

impl RenderOnce for CardTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut title = div()
            .text(TextSize::Base)
            .font_weight(FontWeight::SEMIBOLD)
            .tracking_tight();
        title.style().refine(&self.style);
        title.children(self.children)
    }
}

#[derive(IntoElement, Default)]
pub struct CardDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl CardDescription {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(CardDescription);

impl RenderOnce for CardDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut description = div()
            .text(TextSize::Xs)
            .text_color(cx.theme().tokens.muted_foreground.color(1.0));
        description.style().refine(&self.style);
        description.children(self.children)
    }
}

/// One figure with its label, as a small card.
#[derive(IntoElement)]
pub struct Stat {
    label: SharedString,
    value: AnyElement,
    hint: Option<AnyElement>,
    tone: Tone,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Stat {
    pub fn new(label: impl Into<SharedString>, value: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            value: value.into_any_element(),
            hint: None,
            tone: Tone::Default,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn hint(mut self, hint: impl IntoElement) -> Self {
        self.hint = Some(hint.into_any_element());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

styled_parent!(Stat);

impl RenderOnce for Stat {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let t = &theme.tokens;
        let muted = t.muted_foreground.color(1.0);
        let sm = at_least(window, SM);
        let md = at_least(window, MD);
        let label = div()
            .text(if sm { TextSize::Xs } else { TextSize::Xs2 })
            .text_color(muted)
            .tracking_widest()
            .truncate()
            .child(self.label.to_uppercase());
        let value = div()
            .text(if md {
                TextSize::Xl2
            } else if sm {
                TextSize::Xl
            } else {
                TextSize::Lg
            })
            .font_weight(FontWeight::SEMIBOLD)
            .tracking_tight()
            .tabular_nums()
            .truncate()
            .map(|value| match self.tone {
                Tone::Default => value,
                Tone::Positive => value.text_color(t.primary.color(1.0)).text_glow(t),
                Tone::Negative => value.text_color(t.destructive.color(1.0)),
            })
            .child(self.value);
        let mut stat = div()
            .glass(&theme)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .rounded(px(t.radius + 2.0))
            .p(px(if md { 16.0 } else { 14.0 }));
        stat.style().refine(&self.style);
        stat.child(label)
            .child(value)
            .children(
                self.hint
                    .map(|hint| div().text(TextSize::Xs).text_color(muted).child(hint)),
            )
            .children(self.children)
            .glow_edge(window)
    }
}

/// Stats side by side: two across on phones, three from `sm`.
#[derive(IntoElement, Default)]
pub struct StatRow {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl StatRow {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(StatRow);

impl RenderOnce for StatRow {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let sm = at_least(window, SM);
        let count = self.children.len();
        let mut row = div()
            .grid()
            .grid_cols(if sm { 3 } else { 2 })
            .gap(px(if at_least(window, MD) { 16.0 } else { 12.0 }));
        row.style().refine(&self.style);
        // On phones an odd last stat takes the whole row rather than leave a hole.
        row.children(self.children.into_iter().enumerate().map(|(i, child)| {
            let span = if !sm && count % 2 == 1 && i == count - 1 {
                2
            } else {
                1
            };
            div()
                .grid()
                .grid_cols(1)
                .min_w_0()
                .col_span(span)
                .child(child)
        }))
    }
}
