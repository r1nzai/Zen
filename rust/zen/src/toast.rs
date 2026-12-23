use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Corners, CursorStyle, DispatchPhase,
    Edges, Element, ElementId, Entity, FocusHandle, FontWeight, Global, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayerEffects, LayoutId, Live, MouseButton, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, RenderOnce, Role, SharedString, Size, Stateful,
    Style, Subscription, Task, Window, WindowId, div, fill, point, prelude::*, px, size,
};

use crate::{
    ActiveLocale, ActiveTheme, GlassExt, Icon, IconName, TextSize, Tone, ZenTextExt, css_shadow,
    ease,
    interaction::control_focus,
    pointer::edge_light_layer,
    popup::{LEVEL, lift_blur},
    styles::{ring, transition},
    text::MD,
};

/// Names a toast, to update or dismiss it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastId(u64);

type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// A short message in the window's corner, gone by itself: `Toast::new("Saved").show(window, cx)`.
/// A [`Toaster`] near the window's root shows them.
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    tone: Tone,
    action: Option<(SharedString, OnAction)>,
    timeout: Option<u64>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tone: Tone::Default,
            action: None,
            timeout: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A button in it, which also takes it away: "Undo".
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    /// Milliseconds before it goes away: 5000, or 10,000 with an action, to give time to take it.
    /// 0 keeps it until dismissed.
    pub fn timeout(mut self, ms: u64) -> Self {
        self.timeout = Some(ms);
        self
    }

    pub fn show(self, window: &mut Window, cx: &mut App) -> ToastId {
        let deck = Deck::of(window, cx);
        let exited = !window.is_window_hovered();
        let id = deck.update(cx, |deck, _| {
            let id = deck.next;
            deck.next += 1;
            if deck.items.is_empty() {
                deck.exited = exited;
            }
            deck.items.push(Item::new(id, self));
            id
        });
        window.refresh();
        ToastId(id)
    }

    /// Says this instead on toast `id`: all it said is replaced, and its countdown starts afresh
    /// ("Uploading…", then "Uploaded"). Nothing once it's gone.
    pub fn update(self, id: ToastId, window: &mut Window, cx: &mut App) {
        let deck = Deck::of(window, cx);
        deck.update(cx, |deck, _| {
            if let Some(item) = deck.item(id.0).filter(|item| item.leaving.is_none()) {
                item.says = self;
                item.used = Duration::ZERO;
                item.running = None;
            }
        });
        window.refresh();
    }

    /// Takes toast `id` away, as its close button does. Nothing once it's gone.
    pub fn dismiss(id: ToastId, window: &mut Window, cx: &mut App) {
        let deck = Deck::of(window, cx);
        Deck::dismiss(&deck, id.0, Leaving::Fade, window, cx);
    }

    fn ms(&self) -> u64 {
        let default = if self.action.is_some() { 10_000 } else { 5000 };
        self.timeout.unwrap_or(default)
    }
}

/// Those shown; older ones wait, hidden, behind them.
const LIMIT: usize = 3;
const EXIT_MS: u64 = 300;
/// How far each card behind peeks out above the one in front, and how much smaller it is.
const PEEK: f32 = 14.0;
const SHRINK: f32 = 0.05;
/// Between toasts once the deck fans out.
const GAP: f32 = 10.0;
/// A drag this far (px), or this fast (px/ms), throws a toast away.
const SWIPE_DISTANCE: f32 = 60.0;
const SWIPE_SPEED: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaving {
    Fade,
    Swipe,
}

/// A number easing to where it's sent, from wherever it is.
#[derive(Clone, Copy, Default)]
struct Slide {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

impl Slide {
    fn at(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            since: None,
        }
    }

    fn go(&mut self, to: f32, ms: f32, now: Instant) {
        if to != self.to {
            *self = Self {
                from: self.now(ms, now),
                to,
                since: Some(now),
            };
        }
    }

    fn moving(&self, ms: f32, now: Instant) -> bool {
        self.since.is_some_and(|at| millis(at, now) < ms)
    }

    fn now(&self, ms: f32, now: Instant) -> f32 {
        let Some(at) = self.since else {
            return self.to;
        };
        let t = ease::out_soft()((millis(at, now) / ms).min(1.0));
        self.from + (self.to - self.from) * t
    }
}

fn millis(from: Instant, to: Instant) -> f32 {
    to.saturating_duration_since(from).as_secs_f32() * 1000.0
}

const MOVE_MS: f32 = 400.0;
const HEIGHT_MS: f32 = 300.0;

/// Where a card is and how it looks, each easing on its own.
struct Motions {
    y: Slide,
    scale: Slide,
    opacity: Slide,
    /// Down by this much of its own height, as it comes and goes.
    down: Slide,
    /// Across by this much of its own width, thrown away.
    across: Slide,
    /// How much of what's in it shows: nothing on the cards behind.
    body: Slide,
    height: Option<Slide>,
    placed: bool,
}

struct Drag {
    from: Pixels,
    dx: f32,
    at: Instant,
    speed: f32,
}

struct Item {
    id: u64,
    says: Toast,
    /// How much of its time is used up, and since when it's counting down.
    used: Duration,
    running: Option<(Instant, Task<()>)>,
    leaving: Option<Leaving>,
    leaves: Option<Task<()>>,
    natural: f32,
    motions: Motions,
    drag: Option<Drag>,
    swiped: Slide,
}

impl Item {
    fn new(id: u64, says: Toast) -> Self {
        Self {
            id,
            says,
            used: Duration::ZERO,
            running: None,
            leaving: None,
            leaves: None,
            natural: 0.0,
            motions: Motions {
                y: Slide::default(),
                scale: Slide::at(1.0),
                opacity: Slide::at(0.0),
                down: Slide::at(1.0),
                across: Slide::at(0.0),
                body: Slide::at(1.0),
                height: None,
                placed: false,
            },
            drag: None,
            swiped: Slide::at(0.0),
        }
    }

    fn used(&self, now: Instant) -> Duration {
        let running = self.running.as_ref();
        self.used + running.map_or(Duration::ZERO, |(at, _)| now.saturating_duration_since(*at))
    }
}

/// Where a toast sits in the deck.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seat {
    /// How many staying ones are newer.
    index: usize,
    y: f32,
    scale: f32,
    /// The front card's, on those behind it while the deck is closed: only their edges show.
    height: Option<f32>,
}

/// The seats of toasts, oldest first, given each one's height and whether it's staying. One on its
/// way out keeps its place while the rest close up.
fn seats(toasts: &[(f32, bool)], fanned: bool) -> Vec<Seat> {
    let front = toasts.iter().rev().find(|t| t.1).map(|t| t.0);
    let seat = |i: usize| {
        let newer = toasts[i + 1..].iter().filter(|t| t.1);
        let index = newer.clone().count();
        let back = index.min(LIMIT - 1) as f32;
        if fanned {
            let over: f32 = newer.map(|t| t.0).sum();
            return Seat {
                index,
                y: -(over + GAP * index as f32),
                scale: 1.0,
                height: None,
            };
        }
        Seat {
            index,
            y: -PEEK * back,
            scale: 1.0 - SHRINK * back,
            height: front.filter(|_| index > 0),
        }
    };
    (0..toasts.len()).map(seat).collect()
}

/// How tall the deck is.
fn deck_height(toasts: &[(f32, bool)], fanned: bool) -> f32 {
    let shown: Vec<_> = toasts.iter().rev().filter(|t| t.1).take(LIMIT).collect();
    let Some(front) = shown.first() else {
        return 0.0;
    };
    let behind = (shown.len() - 1) as f32;
    if fanned {
        shown.iter().map(|t| t.0).sum::<f32>() + GAP * behind
    } else {
        front.0 + PEEK * behind
    }
}

struct Deck {
    next: u64,
    items: Vec<Item>,
    /// Around them all.
    viewport: FocusHandle,
    /// What takes the focus itself, before their buttons.
    start: FocusHandle,
    /// The room it takes, which holds it open while pointed at.
    area: Bounds<Pixels>,
    height: Slide,
    hovered: bool,
    /// The pointer left the window, wherever it was last.
    exited: bool,
    /// The press went to one of a toast's buttons, not to drag it.
    on_button: bool,
    _keys: Subscription,
}

#[derive(Default)]
struct Decks(HashMap<WindowId, Entity<Deck>>);

impl Global for Decks {}

impl Deck {
    fn of(window: &mut Window, cx: &mut App) -> Entity<Deck> {
        let here = window.window_handle().window_id();
        if let Some(deck) = cx.default_global::<Decks>().0.get(&here) {
            return deck.clone();
        }
        // F8 goes to the notifications while there are any, as in native apps.
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if event.keystroke.key != "f8" || window.window_handle().window_id() != here {
                return;
            }
            let deck = Deck::of(window, cx);
            let d = deck.read(cx);
            if d.items.iter().any(|item| item.leaving.is_none()) {
                d.start.clone().focus(window, cx);
                cx.stop_propagation();
            }
        });
        let deck = cx.new(|cx| Deck {
            next: 0,
            items: Vec::new(),
            viewport: cx.focus_handle(),
            start: cx.focus_handle(),
            area: Bounds::default(),
            height: Slide::default(),
            hovered: false,
            exited: false,
            on_button: false,
            _keys: keys,
        });
        let open: Vec<_> = cx.windows().iter().map(|w| w.window_id()).collect();
        let decks = &mut cx.default_global::<Decks>().0;
        decks.retain(|id, _| open.contains(id));
        decks.insert(here, deck.clone());
        deck
    }

    fn item(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    fn dismiss(deck: &Entity<Deck>, id: u64, how: Leaving, window: &mut Window, cx: &mut App) {
        let weak = deck.downgrade();
        let gone = window.spawn(cx, async move |cx| {
            let wait = Duration::from_millis(EXIT_MS);
            cx.background_executor().timer(wait).await;
            let removed = weak.update(cx, |deck, _| {
                let at = deck.items.iter().position(|item| item.id == id)?;
                Some(deck.items.remove(at))
            });
            cx.update(|window, _| window.refresh()).ok();
            // It holds this task: let that end by itself.
            if let Ok(Some(Item {
                leaves: Some(task), ..
            })) = removed
            {
                task.detach();
            }
        });
        deck.update(cx, |deck, _| {
            if let Some(item) = deck.item(id).filter(|item| item.leaving.is_none()) {
                item.leaving = Some(how);
                item.leaves = Some(gone);
                item.running = None;
                item.drag = None;
            }
        });
        window.refresh();
    }

    /// Runs the countdowns, or holds them.
    fn count_down(deck: &Entity<Deck>, held: bool, window: &mut Window, cx: &mut App) {
        let now = cx.background_executor().now();
        let mut starts = Vec::new();
        deck.update(cx, |deck, _| {
            for item in &mut deck.items {
                let ms = item.says.ms();
                if item.leaving.is_some() {
                    continue;
                }
                if held || ms == 0 {
                    item.used = item.used(now);
                    item.running = None;
                } else if item.running.is_none() {
                    let left = Duration::from_millis(ms).saturating_sub(item.used);
                    starts.push((item.id, left));
                }
            }
        });
        for (id, left) in starts {
            let weak = deck.downgrade();
            let timer = window.spawn(cx, async move |cx| {
                cx.background_executor().timer(left).await;
                cx.update(|window, cx| {
                    let Some(deck) = weak.upgrade() else {
                        return;
                    };
                    // Dismissing drops its timer, which is this.
                    let timer = deck.update(cx, |deck, _| deck.item(id)?.running.take());
                    Deck::dismiss(&deck, id, Leaving::Fade, window, cx);
                    if let Some((_, timer)) = timer {
                        timer.detach();
                    }
                })
                .ok();
            });
            deck.update(cx, |deck, _| {
                if let Some(item) = deck.item(id) {
                    item.running = Some((now, timer));
                }
            });
        }
    }
}

/// Whether the focus is in the window's toasts.
pub(crate) fn has_focus(window: &Window, cx: &App) -> bool {
    let id = window.window_handle().window_id();
    let deck = cx.try_global::<Decks>().and_then(|decks| decks.0.get(&id));
    deck.is_some_and(|deck| deck.read(cx).viewport.contains_focused(window, cx))
}

/// Shows the window's toasts, over everything: put one near the root of each window. They stack in
/// a deck in the corner, newest in front with up to two peeking out behind; it fans out while
/// pointed at or focused (F8), and the countdowns wait meanwhile. Swipe a toast right to dismiss it.
#[derive(IntoElement)]
pub struct Toaster {
    bottom: f32,
}

impl Default for Toaster {
    fn default() -> Self {
        Self::new()
    }
}

impl Toaster {
    pub fn new() -> Self {
        Self { bottom: 0.0 }
    }

    /// What's along the window's bottom for the toasts to clear (a TabBar, a PlayerBar), in pixels.
    pub fn bottom(mut self, height: f32) -> Self {
        self.bottom = height;
        self
    }
}

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let deck = Deck::of(window, cx);
        DeckElement {
            deck,
            bottom: self.bottom,
        }
    }
}

struct ToneLook {
    icon: IconName,
    ring: Hsla,
    badge: Hsla,
    ink: Hsla,
    bar: Hsla,
    glow: gpui::BoxShadow,
}

/// The card's glass, its edge in the tone's colour with the tone's glow.
pub(crate) fn card_look(shell: Stateful<gpui::Div>, tone: Tone, cx: &App) -> Stateful<gpui::Div> {
    let look = tone_look(tone, cx);
    let mut shell = shell
        .relative()
        .glass(cx.theme())
        .glass_blur()
        .border_color(look.ring)
        .rounded(card_radius(cx));
    if let Some(shadows) = &mut shell.style().box_shadow
        && let Some(own) = shadows.last_mut()
    {
        *own = look.glow;
    }
    shell
}

/// The pointer's light along the card's edge.
pub(crate) fn card_light(cx: &App) -> impl IntoElement + use<> {
    edge_light_layer(Corners::all(card_radius(cx)), Edges::all(px(1.0)))
        .absolute()
        .inset_0()
}

fn card_radius(cx: &App) -> Pixels {
    px(cx.theme().tokens.radius + 6.0)
}

fn tone_look(tone: Tone, cx: &App) -> ToneLook {
    let t = &cx.theme().tokens;
    let glow = |color: Hsla| css_shadow(color, 0.0, 18.0, 50.0, -18.0, false);
    let k = t.glow_k();
    match tone {
        Tone::Positive => ToneLook {
            icon: IconName::CheckMicro,
            ring: t.primary.color(0.3),
            badge: t.primary.color(0.15),
            ink: t.primary.color(1.0),
            bar: t.primary.color(1.0),
            glow: glow(t.glow.color(0.55 * k)),
        },
        Tone::Negative => ToneLook {
            icon: IconName::ExclamationTriangleMicro,
            ring: t.destructive.color(0.4),
            badge: t.destructive.color(0.1),
            ink: t.destructive.color(1.0),
            bar: t.destructive.color(1.0),
            glow: glow(t.destructive.color(0.55 * k)),
        },
        Tone::Default => ToneLook {
            icon: IconName::InformationCircleMicro,
            ring: t.tint.color(0.1),
            badge: t.tint.color(0.08),
            ink: t.foreground.color(1.0),
            bar: t.muted_foreground.color(1.0),
            glow: t.toast_shadow.to_gpui(),
        },
    }
}

type Press = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a toast says, and its buttons when it can be `used`.
fn body(
    deck: &Entity<Deck>,
    id: u64,
    says: &Toast,
    used: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let t = cx.theme().tokens;
    let look = tone_look(says.tone, cx);
    let button = |key: &'static str, window: &mut Window, cx: &mut App, press: Press| {
        let id = ElementId::from((ElementId::from(("toast", id)), key));
        let (focus, visible) = control_focus(&id, window, cx);
        let deck = deck.clone();
        transition(div().id(id), 150)
            .role(Role::Button)
            .cursor(CursorStyle::PointingHand)
            .rounded(px(t.radius))
            .shadow(visible.then(|| ring(&t)).into_iter().collect())
            .when(used, |b| {
                b.track_focus(&focus)
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        deck.update(cx, |deck, _| deck.on_button = true);
                    })
                    .on_click(move |_, window, cx| press(window, cx))
            })
    };
    let away = |deck: &Entity<Deck>| {
        let deck = deck.clone();
        move |window: &mut Window, cx: &mut App| Deck::dismiss(&deck, id, Leaving::Fade, window, cx)
    };
    let action = says.action.clone().map(|(label, act)| {
        let away = away(deck);
        let press: Press = Rc::new(move |window, cx| {
            act(window, cx);
            away(window, cx);
        });
        let lit = t.tint.color(0.12);
        button("action", window, cx, press)
            .aria_label(label.clone())
            .mt(px(8.0))
            .self_start()
            .border_1()
            .border_color(t.tint.color(0.1))
            .bg(t.tint.color(0.06))
            .hover(move |s| s.bg(lit))
            .px(px(12.0))
            .py(px(4.0))
            .text(TextSize::Xs)
            .font_weight(FontWeight::MEDIUM)
            .child(label)
    });
    let (lit, foreground) = (t.tint.color(0.07), t.foreground.color(1.0));
    let close = button("close", window, cx, Rc::new(away(deck)))
        .aria_label(cx.locale().messages.dismiss())
        .absolute()
        .right(px(10.0))
        .top(px(18.0))
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .text_color(t.muted_foreground.color(1.0))
        .hover(move |s| s.bg(lit).text_color(foreground))
        .child(Icon::new(IconName::XMarkMicro).size(px(14.0)));
    div()
        .relative()
        .w_full()
        .flex()
        // A title alone sits level with the icon.
        .map(|d| match says.description.is_some() || action.is_some() {
            true => d.items_start(),
            false => d.items_center(),
        })
        .gap(px(12.0))
        .p(px(14.0))
        .pr(px(40.0))
        .text_color(t.card_foreground.color(1.0))
        .child(
            div()
                .mt(px(2.0))
                .size(px(32.0))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(look.badge)
                .text_color(look.ink)
                .child(Icon::new(look.icon).size(px(16.0))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(2.0))
                .pt(px(2.0))
                .text(TextSize::Sm)
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(says.title.clone()),
                )
                .children(says.description.clone().map(|said| {
                    let muted = t.muted_foreground.color(1.0);
                    div().text_color(muted).child(said)
                }))
                .children(action),
        )
        .child(close)
        .into_any_element()
}

struct DeckElement {
    deck: Entity<Deck>,
    bottom: f32,
}

impl DeckElement {
    fn float(&mut self, window: &mut Window, cx: &mut App) {
        let deck = self.deck.clone();
        let view = window.viewport_size();
        let now = cx.background_executor().now();
        let wide = f32::from(view.width) >= MD;
        let width = if wide {
            px(384.0)
        } else {
            view.width - px(32.0)
        };
        let bottom = view.height - px(self.bottom + if wide { 20.0 } else { 16.0 });
        let left = view.width - px(16.0) - width;

        let d = deck.read(cx);
        let staying = d.items.iter().filter(|item| item.leaving.is_none()).count();
        let focused = d.viewport.contains_focused(window, cx);
        let mouse = window.mouse_position();
        // Over a drag it stays open, wherever the pointer is.
        let dragged = d.items.iter().any(|item| item.drag.is_some());
        let hovered = staying > 0 && (dragged || d.area.contains(&mouse) && !d.exited);
        let fanned = staying > 0 && (hovered || focused);
        deck.update(cx, |deck, _| deck.hovered = hovered);
        Deck::count_down(&deck, fanned, window, cx);

        let says: Vec<_> = deck
            .read(cx)
            .items
            .iter()
            .map(|item| (item.id, item.says.clone(), item.leaving))
            .collect();
        let mut newer = staying;
        let mut bodies = Vec::new();
        for (id, says, leaving) in &says {
            newer -= usize::from(leaving.is_none());
            let used = leaving.is_none() && newer < LIMIT;
            let mut body = body(&deck, *id, says, used, window, cx);
            let free = size(
                AvailableSpace::Definite(width - px(2.0)),
                AvailableSpace::MaxContent,
            );
            let height = body.layout_as_root(free, window, cx).height;
            bodies.push((body, f32::from(height), used));
        }

        let still = cx.reduce_motion();
        let heights: Vec<_> = bodies
            .iter()
            .zip(&says)
            .map(|((_, height, _), (_, _, leaving))| (*height, leaving.is_none()))
            .collect();
        let seats = seats(&heights, fanned);
        let tall = deck_height(&heights, fanned);
        let area = deck.update(cx, |deck, _| {
            deck.height.go(tall, HEIGHT_MS, now);
            let height = if still {
                tall
            } else {
                deck.height.now(HEIGHT_MS, now)
            };
            let height = px(height);
            deck.area = Bounds::new(point(left, bottom - height), size(width, height));
            for ((item, seat), (_, natural, _)) in deck.items.iter_mut().zip(&seats).zip(&bodies) {
                item.natural = *natural;
                item.place(seat, now, still);
            }
            deck.area
        });
        if !still && deck.read(cx).moving(now) {
            window.request_animation_frame();
        }

        let mut cards = Vec::new();
        for ((body, _, used), (id, says, _)) in bodies.into_iter().zip(says) {
            let deck_now = deck.read(cx);
            let Some(item) = deck_now.items.iter().find(|item| item.id == id) else {
                continue;
            };
            let pose = item.pose(now, f32::from(width));
            if pose.opacity <= 0.0 && !used {
                continue;
            }
            let ms = says.ms();
            let left_over = (ms > 0).then(|| {
                let spent = item.used(now).as_secs_f32() * 1000.0;
                (1.0 - spent / ms as f32).max(0.0)
            });
            cards.push(card(
                &deck, id, &says, used, pose, width, left_over, body, window, cx,
            ));
        }
        let mut shown = Shown {
            deck: deck.clone(),
            area: (staying > 0).then(|| {
                let start = deck.read(cx).start.clone();
                div()
                    .id("notifications")
                    .role(Role::Region)
                    .aria_label(cx.locale().messages.notifications())
                    .track_focus(&start)
                    .occlude()
                    .size_full()
                    .into_any_element()
            }),
            at: area,
            bottom,
            cards,
        }
        .into_any_element();
        shown.layout_as_root(view.map(AvailableSpace::Definite), window, cx);
        window.defer_draw(shown, Point::default(), LEVEL * 100, None);
    }
}

struct Pose {
    y: f32,
    scale: f32,
    opacity: f32,
    x: f32,
    down: f32,
    body: f32,
    height: f32,
}

impl Item {
    fn place(&mut self, seat: &Seat, now: Instant, still: bool) {
        let m = &mut self.motions;
        if !m.placed {
            m.placed = true;
            m.y = Slide::at(seat.y);
            m.scale = Slide::at(seat.scale);
            m.body = Slide::at(if seat.height.is_some() { 0.0 } else { 1.0 });
        }
        let gone = self.leaving.is_some() || seat.index >= LIMIT;
        m.y.go(seat.y, MOVE_MS, now);
        m.scale.go(seat.scale, MOVE_MS, now);
        m.opacity.go(if gone { 0.0 } else { 1.0 }, MOVE_MS, now);
        let down = if self.leaving == Some(Leaving::Fade) {
            0.35
        } else {
            0.0
        };
        m.down.go(down, MOVE_MS, now);
        let thrown = self.leaving == Some(Leaving::Swipe);
        m.across.go(if thrown { 1.0 } else { 0.0 }, MOVE_MS, now);
        let behind = seat.index > 0 && seat.height.is_some();
        m.body.go(if behind { 0.0 } else { 1.0 }, HEIGHT_MS, now);
        match (&mut m.height, seat.height) {
            (Some(slide), Some(height)) => slide.go(height, MOVE_MS, now),
            (height, to) => *height = to.map(Slide::at),
        }
        if still {
            for slide in [
                &mut m.y,
                &mut m.scale,
                &mut m.opacity,
                &mut m.down,
                &mut m.across,
                &mut m.body,
                &mut self.swiped,
            ] {
                *slide = Slide::at(slide.to);
            }
            if let Some(height) = &mut m.height {
                *height = Slide::at(height.to);
            }
        }
    }

    fn pose(&self, now: Instant, width: f32) -> Pose {
        let m = &self.motions;
        let height = m.height.map(|height| height.now(MOVE_MS, now));
        // Without one it's as tall as what's in it, and its border.
        let height = height.unwrap_or(self.natural + 2.0);
        let swiped = match &self.drag {
            // Back the other way there's nowhere to go: it only gives a little.
            Some(drag) if drag.dx < 0.0 => drag.dx / 6.0,
            Some(drag) => drag.dx,
            None => self.swiped.now(MOVE_MS, now),
        };
        Pose {
            y: m.y.now(MOVE_MS, now),
            scale: m.scale.now(MOVE_MS, now),
            opacity: m.opacity.now(MOVE_MS, now),
            x: swiped + m.across.now(MOVE_MS, now) * width,
            down: m.down.now(MOVE_MS, now) * height,
            body: m.body.now(HEIGHT_MS, now),
            height,
        }
    }
}

impl Deck {
    fn moving(&self, now: Instant) -> bool {
        self.height.moving(HEIGHT_MS, now)
            || self.items.iter().any(|item| {
                let m = &item.motions;
                // The countdown's bar shrinks all the while.
                item.running.is_some()
                    || m.height.is_some_and(|height| height.moving(MOVE_MS, now))
                    || [
                        m.y,
                        m.scale,
                        m.opacity,
                        m.down,
                        m.across,
                        m.body,
                        item.swiped,
                    ]
                    .iter()
                    .any(|slide| slide.moving(MOVE_MS, now))
            })
    }
}

struct Card {
    shell: AnyElement,
    size: Size<Pixels>,
    body: AnyElement,
    pose: Pose,
    effects: Option<LayerEffects>,
    /// How much of the bar is left, and its colour.
    bar: Option<(f32, Hsla)>,
}

#[allow(clippy::too_many_arguments)]
fn card(
    deck: &Entity<Deck>,
    id: u64,
    says: &Toast,
    used: bool,
    pose: Pose,
    width: Pixels,
    left_over: Option<f32>,
    body: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> Card {
    let said = match &says.description {
        Some(more) => format!("{}. {more}", says.title).into(),
        None => says.title.clone(),
    };
    let negative = says.tone == Tone::Negative;
    let shell = div()
        .id(("toast", id))
        .role(if negative { Role::Alert } else { Role::Status })
        .aria_label(said)
        .aria_live(if negative {
            Live::Assertive
        } else {
            Live::Polite
        })
        .size_full();
    let mut shell = card_look(shell, says.tone, cx);
    let bounds = size(width, px(pose.height));
    let moved = pose.scale != 1.0 || pose.opacity < 1.0 || pose.x != 0.0 || pose.down != 0.0;
    let effects = moved.then(|| LayerEffects {
        opacity: pose.opacity,
        scale: size(pose.scale, pose.scale),
        translate: point(px(pose.x), px(pose.down)),
        backdrop: lift_blur(&mut shell, Bounds::new(Point::default(), bounds), window),
        ..LayerEffects::default()
    });
    let press = deck.clone();
    let shell = shell.child(card_light(cx)).when(used, |shell| {
        shell.occlude().drag_by_touch().on_mouse_down(
            MouseButton::Left,
            move |event, window, cx| {
                let start = press.read(cx).start.clone();
                let now = cx.background_executor().now();
                if press.update(cx, |deck, _| std::mem::take(&mut deck.on_button)) {
                    return;
                }
                start.focus(window, cx);
                press.update(cx, |deck, _| {
                    if let Some(item) = deck.item(id) {
                        item.drag = Some(Drag {
                            from: event.position.x,
                            dx: 0.0,
                            at: now,
                            speed: 0.0,
                        });
                    }
                });
                window.refresh();
            },
        )
    });
    Card {
        shell: shell.into_any_element(),
        size: bounds,
        body,
        pose,
        effects,
        bar: left_over.map(|left| (left, tone_look(says.tone, cx).bar.opacity(0.6))),
    }
}

/// The deck's room, and the toasts in it, oldest first.
struct Shown {
    deck: Entity<Deck>,
    area: Option<AnyElement>,
    at: Bounds<Pixels>,
    bottom: Pixels,
    cards: Vec<Card>,
}

impl Shown {
    fn bounds(&self, card: &Card) -> Bounds<Pixels> {
        let y = self.bottom - card.size.height + px(card.pose.y);
        Bounds::new(point(self.at.left(), y), card.size)
    }
}

impl Element for Shown {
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
        let mut style = Style::default();
        style.size = window.viewport_size().map(Into::into);
        (window.request_layout(style, None, cx), ())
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
        let viewport = self.deck.read(cx).viewport.clone();
        window.set_focus_handle(&viewport, cx);
        if let Some(area) = &mut self.area {
            let free = self.at.size.map(AvailableSpace::Definite);
            area.prepaint_as_root(self.at.origin, free, window, cx);
        }
        for i in 0..self.cards.len() {
            let bounds = self.bounds(&self.cards[i]);
            let card = &mut self.cards[i];
            let free = bounds.size.map(AvailableSpace::Definite);
            card.shell.prepaint_as_root(bounds.origin, free, window, cx);
            let inside = bounds.inset(px(1.0));
            window.with_content_mask(Some(ContentMask { bounds: inside }), |window| {
                card.body.prepaint_at(inside.origin, window, cx)
            });
            if let Some(effects) = &mut card.effects {
                effects.origin = point(bounds.center().x, bounds.bottom());
                if let Some(backdrop) = &mut effects.backdrop {
                    backdrop.bounds = bounds;
                }
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.listen(window);
        if let Some(area) = &mut self.area {
            area.paint(window, cx);
        }
        let radius = px(cx.theme().tokens.radius + 5.0);
        for i in 0..self.cards.len() {
            let bounds = self.bounds(&self.cards[i]);
            let card = &mut self.cards[i];
            let effects = card.effects.take();
            let inside = bounds.inset(px(1.0));
            let mut draw = |window: &mut Window| {
                card.shell.paint(window, cx);
                let mut inner = |window: &mut Window| {
                    window.with_content_mask(Some(ContentMask { bounds: inside }), |window| {
                        window.with_grayscale_text(|window| card.body.paint(window, cx));
                    });
                    if let Some((left, color)) = card.bar {
                        // Cut by the card's corners.
                        let bar = Bounds::new(
                            point(inside.left(), inside.bottom() - px(2.0)),
                            size(inside.size.width * left, px(2.0)),
                        );
                        window.paint_masked_effects(
                            LayerEffects::default(),
                            |window| window.paint_quad(fill(bar, color)),
                            |window| {
                                let shape = fill(inside, gpui::black());
                                window.paint_quad(shape.corner_radii(radius));
                            },
                        );
                    }
                };
                if card.pose.body < 1.0 {
                    let faded = LayerEffects {
                        opacity: card.pose.body,
                        ..LayerEffects::default()
                    };
                    window.paint_effects(faded, inner);
                } else {
                    inner(window);
                }
            };
            match effects {
                Some(effects) => window.paint_effects(effects, draw),
                None => draw(window),
            }
        }
    }
}

impl Shown {
    fn listen(&self, window: &mut Window) {
        let deck = self.deck.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let now = cx.background_executor().now();
            let changed = deck.update(cx, |deck, _| {
                deck.exited = false;
                let over = deck.area.contains(&event.position);
                let mut changed = over != deck.hovered;
                for item in &mut deck.items {
                    if let Some(drag) = &mut item.drag {
                        let dx = f32::from(event.position.x - drag.from);
                        drag.speed = (dx - drag.dx) / millis(drag.at, now).max(1.0);
                        (drag.dx, drag.at) = (dx, now);
                        changed = true;
                    }
                }
                changed
            });
            if changed {
                window.refresh();
            }
        });
        let deck = self.deck.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let thrown = deck.update(cx, |deck, _| {
                deck.on_button = false;
                let item = deck.items.iter_mut().find(|item| item.drag.is_some())?;
                let drag = item.drag.take()?;
                let thrown = drag.dx > SWIPE_DISTANCE || drag.dx > 0.0 && drag.speed > SWIPE_SPEED;
                let dx = if drag.dx < 0.0 {
                    drag.dx / 6.0
                } else {
                    drag.dx
                };
                item.swiped = Slide::at(dx);
                Some((item.id, thrown))
            });
            match thrown {
                Some((id, true)) => Deck::dismiss(&deck, id, Leaving::Swipe, window, cx),
                Some((id, false)) => {
                    let now = cx.background_executor().now();
                    deck.update(cx, |deck, _| {
                        if let Some(item) = deck.item(id) {
                            item.swiped.go(0.0, MOVE_MS, now);
                        }
                    });
                    window.refresh();
                }
                None => {}
            }
        });
        let deck = self.deck.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, _, window, cx| {
            deck.update(cx, |deck, _| deck.exited = true);
            if deck.read(cx).hovered {
                window.refresh();
            }
        });
    }
}

impl Element for DeckElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("toaster".into())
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
        let style = Style {
            position: gpui::Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, None, cx), ())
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
        if !self.deck.read(cx).items.is_empty() {
            self.float(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_deck_peeks_and_an_open_one_fans_out() {
        let toasts = [(50.0, true), (60.0, true), (70.0, false), (80.0, true)];
        let closed = seats(&toasts, false);
        assert_eq!(
            closed.iter().map(|s| (s.index, s.y)).collect::<Vec<_>>(),
            [(2, -28.0), (1, -14.0), (1, -14.0), (0, 0.0)]
        );
        assert_eq!((closed[0].height, closed[3].height), (Some(80.0), None));
        assert_eq!(deck_height(&toasts, false), 108.0);
        let open = seats(&toasts, true);
        // One on its way out leaves no gap for itself.
        assert_eq!(
            open.iter().map(|s| s.y).collect::<Vec<_>>(),
            [-160.0, -90.0, -90.0, 0.0]
        );
        assert_eq!(deck_height(&toasts, true), 210.0);
        assert_eq!(deck_height(&[(50.0, false)], false), 0.0);
    }
}
