//! The glass panel a table scrolls in.

use gpui::{
    App, Corners, ElementId, IntoElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StyleRefinement, Styled, Window, canvas, div, point, prelude::*, px,
};

use super::Table;
use crate::{
    ActiveTheme, GlassExt, GlowEdgeExt,
    interaction::control_focus,
    scroll::{BAR, Glide, Gutters, bars},
};

/// How far an arrow key scrolls, and Page Down in views.
const LINE: Pixels = px(40.0);
const PAGE: f32 = 0.875;

/// What a table in a container scrolls in.
pub(super) struct View {
    pub scroll: ScrollHandle,
    /// The panel's corners, on the sides without a scrollbar: the header and footer have them too.
    pub corners: Corners<Pixels>,
}

/// The panel a table scrolls in: glass with an edge that catches the pointer light, like a Card.
/// Give it a `max_h` to scroll up and down; it scrolls sideways when the table is wider. The
/// header, the footer and a sticky first column stay in view, clear until rows pass under them,
/// then frosted.
#[derive(IntoElement)]
pub struct TableContainer {
    id: ElementId,
    table: Table,
    label: Option<SharedString>,
    scroll: Option<ScrollHandle>,
    style: StyleRefinement,
}

impl TableContainer {
    pub fn new(id: impl Into<ElementId>, table: Table) -> Self {
        Self {
            id: id.into(),
            table,
            label: None,
            scroll: None,
            style: StyleRefinement::default(),
        }
    }

    /// Its accessible name; makes it a region the keyboard can scroll.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A handle to scroll it with, and to ask where it is (see
    /// [`virtual_rows`](super::virtual_rows)).
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

impl Styled for TableContainer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TableContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let t = &theme.tokens;
        let radius = px(t.radius + 2.0);
        let own =
            window.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new());
        let scroll = self.scroll.unwrap_or_else(|| own.read(cx).clone());
        let glide = window.use_keyed_state((self.id.clone(), "glide"), cx, |_, _| Glide::default());
        let gutters = Gutters::of(&self.id, window, cx);
        let shown = *gutters.0.read(cx);
        let room = |shown: bool| if shown { px(BAR) } else { px(0.0) };
        let mut table = self.table;
        table.view = Some(View {
            scroll: scroll.clone(),
            corners: {
                let round = |square: bool| if square { px(0.0) } else { radius - px(1.0) };
                Corners {
                    top_left: round(false),
                    top_right: round(shown.x),
                    bottom_left: round(shown.y),
                    bottom_right: round(shown.x || shown.y),
                }
            },
        });

        let mut view = div()
            .id((self.id.clone(), "view"))
            .min_h_0()
            .track_scroll(&scroll)
            .overflow_scroll();
        let mut ringed = false;
        if let Some(label) = self.label {
            let (focus, focus_visible) = control_focus(&self.id, window, cx);
            ringed = focus_visible;
            let (keys, scroll, held) = (glide.clone(), scroll.clone(), focus.clone());
            view = view
                .role(Role::Region)
                .aria_label(label)
                .track_focus(&focus)
                .on_key_down(move |event, window, cx| {
                    if !held.is_focused(window) || event.keystroke.modifiers.control {
                        return;
                    }
                    let page = scroll.bounds().size.height * PAGE;
                    let far = scroll.max_offset();
                    let by = |x, y| keys.read(cx).target(&scroll) - point(x, y);
                    let none = px(0.0);
                    let to = match event.keystroke.key.as_str() {
                        "down" => by(none, LINE),
                        "up" => by(none, -LINE),
                        "right" => by(LINE, none),
                        "left" => by(-LINE, none),
                        "pagedown" => by(none, page),
                        "pageup" => by(none, -page),
                        "space" if event.keystroke.modifiers.shift => by(none, -page),
                        "space" => by(none, page),
                        "home" => by(none, -far.y * 2.0),
                        "end" => by(none, far.y * 2.0),
                        _ => return,
                    };
                    cx.stop_propagation();
                    keys.read(cx).to(&scroll, to, window, cx);
                });
        }
        let ring = t.ring.color(0.5);
        let moved = scroll.clone();
        let mut panel = div()
            .id(self.id.clone())
            .relative()
            .glass(&theme)
            .rounded(radius)
            .flex()
            .flex_col()
            .text_color(t.foreground.color(1.0));
        panel.style().refine(&self.style);
        panel
            .child(
                canvas(
                    move |_, window, cx| glide.read(cx).step(&moved, window, cx),
                    |_, _, _, _| {},
                )
                .absolute(),
            )
            .child(
                div()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .pr(room(shown.x))
                    .pb(room(shown.y))
                    .child(view.child(table)),
            )
            .child(bars(self.id, scroll, true, true, gutters, 0.0, window, cx))
            .when(ringed, |panel| {
                panel.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(radius - px(1.0))
                        .border_2()
                        .border_color(ring),
                )
            })
            .glow_edge(window)
    }
}
