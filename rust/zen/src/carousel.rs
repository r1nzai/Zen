//! Slides in a row that snaps to each: Zen's Carousel.

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, ElementId, FocusHandle, IntoElement, Live, Pixels,
    RenderOnce, Role, ScrollEvent, ScrollHandle, SharedString, StyleRefinement, TouchPhase, Window,
    canvas, div, point, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, GlassExt, Icon, IconName, css_shadow, ease,
    interaction::control_focus,
    macros::styled_parent,
    scroll::Glide,
    styles::{ring, transition},
};

const DOT_MS: f32 = 300.0;
const DOT: f32 = 6.0;
const LIT: f32 = 20.0;
/// It snaps once it's been still this long.
const STILL: Duration = Duration::from_millis(100);

/// What a carousel's parts share, from [`use_carousel`].
#[derive(Clone)]
pub struct Carousel {
    id: ElementId,
    focus: FocusHandle,
    state: Rc<RefCell<State>>,
}

#[derive(Default)]
struct State {
    scroll: ScrollHandle,
    glide: Glide,
    /// The slide it's gliding to.
    heading: usize,
    /// Where each slide starts, along the scroll.
    starts: Vec<Pixels>,
    index: usize,
    /// How many slides can be at the start edge: the last few may already be in view.
    stops: usize,
    /// Where it was scrolled to when last drawn, and since when.
    seen: Pixels,
    moved: Option<Instant>,
    held: bool,
    dots: Dots,
}

/// The dots' widths as the current one changes.
#[derive(Default)]
struct Dots {
    current: usize,
    from: Vec<f32>,
    start: Option<Instant>,
}

/// Slides in a row that scrolls sideways and snaps to each one: swipe, scroll, use the arrow keys
/// once it has focus, or its buttons. Put a [`CarouselContent`] of [`CarouselItem`]s somewhere,
/// then a [`CarouselControls`] of [`CarouselPrevious`], [`CarouselDots`] and [`CarouselNext`] if
/// you want them.
pub fn use_carousel(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Carousel {
    let id = id.into();
    let state = window.use_keyed_state((id.clone(), "carousel"), cx, |_, _| {
        Rc::new(RefCell::new(State::default()))
    });
    let state = state.read(cx).clone();
    let (focus, _) = control_focus(&(id.clone(), "slides").into(), window, cx);
    Carousel { id, focus, state }
}

impl Carousel {
    /// The slide at the start edge.
    pub fn index(&self) -> usize {
        self.state.borrow().index
    }

    /// How many places it can scroll to.
    pub fn stops(&self) -> usize {
        self.state.borrow().stops
    }

    /// Scrolls smoothly to a slide.
    pub fn scroll_to(&self, index: usize, window: &mut Window, cx: &App) {
        let mut state = self.state.borrow_mut();
        if let Some(&start) = state.starts.get(index) {
            state.heading = index;
            let to = point(-start, state.scroll.offset().y);
            state.glide.to(&state.scroll, to, window, cx);
        }
    }

    /// Takes note of the slides as just laid out, and snaps to the nearest once let go.
    fn measure(&self, window: &mut Window, cx: &App) {
        let mut state = self.state.borrow_mut();
        let state = &mut *state;
        let bounds = |i| state.scroll.bounds_for_item(i);
        let first = bounds(0).map_or(px(0.0), |b| b.left());
        let starts: Vec<_> = (0..)
            .map_while(|i| Some(bounds(i)?.left() - first))
            .collect();
        let scrolled = -state.scroll.offset().x;
        let most = state.scroll.max_offset().x;
        let one = px(1.0);
        // A stop at each slide that starts before the end, and the end itself: where the slides
        // don't fill the view evenly, that's short of the next slide's start.
        let stops = starts.iter().filter(|at| **at < most - one).count() + 1;
        let away = |i: usize| f32::from((starts[i].min(most) - scrolled).abs());
        let mut index = (0..stops.min(starts.len()))
            .min_by(|a, b| away(*a).total_cmp(&away(*b)))
            .unwrap_or(0);
        // Scrolled to the end, the last stop is current even if it isn't at the start edge.
        if most > px(0.0) && scrolled >= most - one {
            index = stops - 1;
        }
        let now = cx.background_executor().now();
        if state.index != index || state.stops != stops || state.starts != starts {
            (state.index, state.stops, state.starts) = (index, stops, starts);
            window.request_animation_frame();
        }
        if state.glide.is_going() || state.held {
            (state.seen, state.moved) = (scrolled, None);
        } else if state.seen != scrolled {
            (state.seen, state.moved) = (scrolled, Some(now));
        }
        let Some(moved) = state.moved else {
            return;
        };
        if now.saturating_duration_since(moved) < STILL {
            window.request_animation_frame();
            return;
        }
        state.moved = None;
        let index = self
            .keeps_focus_in_view(state, stops, most, window, cx)
            .unwrap_or(index);
        if let Some(&start) = state.starts.get(index) {
            let to = start.min(most);
            if (to - scrolled).abs() > px(0.5) {
                let to = point(-to, state.scroll.offset().y);
                state.glide.to(&state.scroll, to, window, cx);
                window.request_animation_frame();
            }
        }
    }

    /// The nearest stop that has the whole of what the keyboard's focus is on in the slides: the
    /// nearest of all can cut it off again.
    fn keeps_focus_in_view(
        &self,
        state: &State,
        stops: usize,
        most: Pixels,
        window: &Window,
        cx: &App,
    ) -> Option<usize> {
        let focused = window
            .focused(cx)
            .filter(|_| window.last_input_was_keyboard())
            .filter(|_| {
                self.focus.contains_focused(window, cx) && !self.focus.is_focused(window)
            })?;
        let (at, view) = (window.focus_bounds(&focused)?, state.scroll.bounds());
        let scrolled = -state.scroll.offset().x;
        let half = px(0.5);
        let shows = |to: Pixels| {
            let left = at.left() + scrolled - to;
            left >= view.left() - half && left + at.size.width <= view.right() + half
        };
        let away = |to: Pixels| f32::from((to - scrolled).abs());
        (0..stops.min(state.starts.len()))
            .map(|i| (i, state.starts[i].min(most)))
            .filter(|(_, to)| shows(*to))
            .min_by(|(_, a), (_, b)| away(*a).total_cmp(&away(*b)))
            .map(|(i, _)| i)
    }

    fn listen(&self, window: &mut Window) {
        let state = self.state.clone();
        window.on_mouse_event(move |event: &ScrollEvent, phase, _, _| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let mut state = state.borrow_mut();
            if state.scroll.bounds().contains(&event.position) {
                state.glide.stop();
                state.held = match event.touch_phase {
                    TouchPhase::Started => true,
                    TouchPhase::Moved => state.held,
                    TouchPhase::Ended | TouchPhase::Cancelled => false,
                };
            }
        });
    }
}

/// The scrolling row of slides.
#[derive(IntoElement)]
pub struct CarouselContent {
    carousel: Carousel,
    label: Option<SharedString>,
    gap: Pixels,
    items: Vec<CarouselItem>,
    style: StyleRefinement,
}

impl CarouselContent {
    pub fn new(carousel: &Carousel) -> Self {
        Self {
            carousel: carousel.clone(),
            label: None,
            gap: px(16.0),
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// What a screen reader calls the slides together: "Savings goals".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The room between slides.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into();
        self
    }

    pub fn item(mut self, item: CarouselItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CarouselItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for CarouselContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages.clone();
        let carousel = self.carousel;
        let scroll = {
            let state = carousel.state.borrow();
            state.glide.step(&state.scroll, window, cx);
            state.scroll.clone()
        };
        let focused = carousel.focus.is_focused(window) && window.last_input_was_keyboard();
        let count = self.items.len();
        let items = self.items.into_iter().enumerate().map(|(i, item)| {
            let mut slide = div()
                .id(("slide", i))
                .role(Role::Group)
                .aria_role_description(m.slide())
                .aria_label(m.slide_of(i as i64 + 1, count as i64))
                .flex_none()
                .min_w_0()
                .w_full();
            slide.style().refine(&item.style);
            slide.children(item.children)
        });
        let (keys, measured, drawn) = (carousel.clone(), carousel.clone(), carousel.clone());
        let mut root = div()
            .id((carousel.id.clone(), "slides"))
            .role(Role::Group)
            .aria_role_description(m.carousel())
            .when_some(self.label, |root, label| root.aria_label(label))
            .aria_live(Live::Polite)
            .track_focus(&carousel.focus)
            .relative()
            .rounded(px(t.radius + 2.0))
            .when(focused, |root| root.shadow(vec![ring(&t)]))
            .on_key_down(move |event, window, cx| {
                let index = {
                    let state = keys.state.borrow();
                    // Pressed again on its way, it goes on from where it's going.
                    if state.glide.is_going() {
                        state.heading
                    } else {
                        state.index
                    }
                };
                let to = match event.keystroke.key.as_str() {
                    "left" => index.checked_sub(1),
                    "right" => Some(index + 1).filter(|to| *to < keys.stops()),
                    _ => return,
                };
                if let Some(to) = to {
                    cx.stop_propagation();
                    keys.scroll_to(to, window, cx);
                }
            });
        root.style().refine(&self.style);
        root.child(
            div()
                .id((carousel.id, "view"))
                .flex()
                .gap(self.gap)
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&scroll)
                .children(items),
        )
        .child(
            canvas(
                move |_, window: &mut Window, cx: &mut App| measured.measure(window, cx),
                move |_, _, window, _| drawn.listen(window),
            )
            .absolute()
            .size_0(),
        )
    }
}

impl Styled for CarouselContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One slide: it's announced as which of how many. It's as wide as the carousel unless given a
/// width (a third, for three in view).
#[derive(Default)]
pub struct CarouselItem {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl CarouselItem {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(CarouselItem);

/// The row under the slides: [`CarouselPrevious`] at the start, [`CarouselNext`] at the end,
/// [`CarouselDots`] between.
#[derive(IntoElement, Default)]
pub struct CarouselControls {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl CarouselControls {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(CarouselControls);

impl RenderOnce for CarouselControls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut row = div()
            .mt(px(12.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0));
        row.style().refine(&self.style);
        row.children(self.children)
    }
}

/// Scrolls back one slide: a round glass button, gone at the first (keeping its place, so the
/// controls don't shift), and not there at all when nothing scrolls.
#[derive(IntoElement)]
pub struct CarouselPrevious(Carousel);

impl CarouselPrevious {
    pub fn new(carousel: &Carousel) -> Self {
        Self(carousel.clone())
    }
}

impl RenderOnce for CarouselPrevious {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (to, label) = (
            self.0.index().checked_sub(1),
            cx.locale().messages.previous_slide(),
        );
        arrow(self.0, to, label, IconName::ChevronLeft, window, cx)
    }
}

/// Scrolls on one slide: a round glass button, gone at the last, and not there when nothing
/// scrolls.
#[derive(IntoElement)]
pub struct CarouselNext(Carousel);

impl CarouselNext {
    pub fn new(carousel: &Carousel) -> Self {
        Self(carousel.clone())
    }
}

impl RenderOnce for CarouselNext {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let to = Some(self.0.index() + 1).filter(|to| *to < self.0.stops());
        let label = cx.locale().messages.next_slide();
        arrow(self.0, to, label, IconName::ChevronRight, window, cx)
    }
}

fn arrow(
    carousel: Carousel,
    to: Option<usize>,
    label: SharedString,
    icon: IconName,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if carousel.stops() < 2 {
        return div().into_any_element();
    }
    let theme = *cx.theme();
    let t = theme.tokens;
    let id = ElementId::from((carousel.id.clone(), label.clone()));
    let (focus, focus_visible) = control_focus(&id, window, cx);
    let (button, hovered) = (div().id(id), t.tint.color(0.08));
    // Still there to focus when it has nowhere to go, so the focus isn't lost at the end.
    let opacity = match to {
        Some(_) => 1.0,
        None if focus_visible => 0.4,
        None => 0.0,
    };
    let button = transition(button, 150)
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(36.0))
        .rounded_full()
        .glass(&theme)
        .glass_blur()
        .text_color(t.foreground.color(1.0))
        .layer_opacity(opacity)
        .hover(move |s| s.bg(hovered))
        .cursor(match to {
            Some(_) => CursorStyle::PointingHand,
            None => CursorStyle::OperationNotAllowed,
        })
        .on_click(move |_, window, cx| {
            if let Some(to) = to {
                carousel.scroll_to(to, window, cx);
            }
        })
        .child(Icon::new(icon).size(px(16.0)));
    if focus_visible {
        // Its glass keeps its own shadows under the ring.
        let ring = div()
            .absolute()
            .inset(px(-1.0))
            .rounded_full()
            .shadow(vec![ring(&t)]);
        return button.relative().child(ring).into_any_element();
    }
    button.into_any_element()
}

/// A dot for each place it can scroll to, the current one drawn out long and lit; each goes there.
#[derive(IntoElement)]
pub struct CarouselDots(Carousel);

impl CarouselDots {
    pub fn new(carousel: &Carousel) -> Self {
        Self(carousel.clone())
    }
}

impl Dots {
    /// How long each dot is now.
    fn follow(&mut self, current: usize, stops: usize, window: &Window, cx: &App) -> Vec<f32> {
        let now = cx.background_executor().now();
        if self.current != current {
            self.from = self.at(stops, now);
            self.current = current;
            self.start = (!cx.reduce_motion()).then_some(now);
        }
        self.from.resize_with(stops, || DOT);
        if self.start.is_some_and(|start| going(start, now) < 1.0) {
            window.request_animation_frame();
        }
        self.at(stops, now)
    }

    fn at(&self, stops: usize, now: Instant) -> Vec<f32> {
        let t = self
            .start
            .map_or(1.0, |start| ease::standard()(going(start, now)));
        (0..stops)
            .map(|i| {
                let to = if i == self.current { LIT } else { DOT };
                let from = self.from.get(i).copied().unwrap_or(to);
                from + (to - from) * t
            })
            .collect()
    }
}

fn going(start: Instant, now: Instant) -> f32 {
    let ms = now.saturating_duration_since(start).as_secs_f32() * 1000.0;
    (ms / DOT_MS).min(1.0)
}

impl RenderOnce for CarouselDots {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = self.0;
        let (index, stops) = (carousel.index(), carousel.stops());
        if stops < 2 {
            return div().into_any_element();
        }
        let t = cx.theme().tokens;
        let m = cx.locale().messages.clone();
        let widths = {
            let mut state = carousel.state.borrow_mut();
            state.dots.follow(index, stops, window, cx)
        };
        let dots = widths.into_iter().enumerate().map(|(i, width)| {
            let id = ElementId::from((carousel.id.clone(), format!("dot-{i}")));
            let (focus, focus_visible) = control_focus(&id, window, cx);
            let lit = i == index;
            let glow = css_shadow(t.glow.color(0.7 * t.glow_k()), 0.0, 0.0, 10.0, 0.0, false);
            let ring = focus_visible.then(|| ring(&t));
            let shadows = lit.then_some(glow).into_iter().chain(ring).collect();
            let hovered = t.tint.color(0.4);
            let group = SharedString::from(format!("{id:?}"));
            let carousel = carousel.clone();
            div()
                .id(id.clone())
                .group(group.clone())
                .role(Role::Button)
                .aria_label(m.go_to_slide(i as i64 + 1))
                .aria_current(lit)
                .track_focus(&focus)
                .p(px(4.0))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| carousel.scroll_to(i, window, cx))
                .child(
                    transition(div().id((id, "dot")), 300)
                        .w(px(width))
                        .h(px(DOT))
                        .rounded_full()
                        .bg(if lit {
                            t.primary.color(1.0)
                        } else {
                            t.tint.color(0.25)
                        })
                        .shadow(shadows)
                        .when(!lit, |dot| dot.group_hover(group, move |s| s.bg(hovered))),
                )
        });
        let dots: Vec<_> = dots.collect();
        div()
            .flex()
            .justify_center()
            .gap(px(2.0))
            .children(dots)
            .into_any_element()
    }
}
