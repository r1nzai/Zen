//! Tooltips: a window has one, which moves from trigger to trigger.

use std::{collections::HashMap, time::Duration};

use gpui::{
    AnyElement, App, Bounds, Context, DispatchPhase, Div, ElementId, Entity, EntityId, FocusHandle,
    Global, Hitbox, IntoElement, MouseDownEvent, MouseExitEvent, MouseMoveEvent, ParentElement,
    Pixels, Point, RenderOnce, Role, ScrollEvent, Stateful, StyleRefinement, Subscription, Task,
    WeakEntity, Window, WindowId, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Align, Side, TextSize, Theme, ZenTextExt,
    popup::{
        Anchored, Kind, Panel, Placement, Popup, PopupMotion, PopupWidth, Shared, popup_look,
        take_look,
    },
    swap::Swap,
};

/// A pointer moving less than this rests.
const STILL: f64 = 4.0;
/// After the pointer leaves: how long it stays, and how long another opens at once.
const CLOSE_MS: u32 = 100;
const GRACE_MS: u32 = 300;
/// The least it keeps from the window's edges.
const EDGE: f32 = 8.0;

/// A short hint, shown once the pointer rests on its trigger, or at once when the trigger gets
/// keyboard focus. A window shows one at a time: from trigger to trigger it moves on, with no
/// second wait. A click, Escape or scrolling closes it. Its children are the hint, on glass
/// styled as any element. For anything to click or fill in, use Popover.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    trigger: Option<AnyElement>,
    side: Side,
    align: Align,
    offset: f32,
    open_delay_ms: u32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            side: Side::Below,
            align: Align::Center,
            offset: 5.0,
            open_delay_ms: 400,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// What it describes: something that takes focus, so the keyboard shows it too.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Below the trigger (the default), or beside it, as for the icons of a collapsed sidebar.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Centred on the trigger (the default), or lined up with its start or end edge.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap from the trigger, in pixels.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// How long the pointer rests on the trigger before it opens (400 by default).
    pub fn open_delay_ms(mut self, ms: u32) -> Self {
        self.open_delay_ms = ms;
        self
    }
}

impl gpui::Styled for Tooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Tooltip {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

/// One tooltip's trigger, kept from frame to frame.
struct Trigger {
    hint: Entity<Hint>,
    /// Around the trigger: whether it has the focus is found by it.
    scope: FocusHandle,
    delay_ms: u32,
    around: Option<WeakEntity<Popup>>,
    hitbox: Option<Hitbox>,
    hovered: bool,
    focused: bool,
    /// Pressed, or come to with a button down: closed until the pointer leaves.
    shut: bool,
    _gone: Subscription,
}

enum Next {
    Open(EntityId, Point<Pixels>),
    Close,
}

/// A window's tooltip, kept by its triggers.
struct Hint {
    popup: Entity<Popup>,
    /// The trigger it shows for, or did last.
    at: Option<WeakEntity<Trigger>>,
    /// The one it moved on from, and how wide it was there.
    from: Option<(EntityId, Swap, Pixels)>,
    /// What it said there, drawn once more as it leaves. Only for the frame it's from.
    leaving: Option<AnyElement>,
    /// The triggers under the pointer, the innermost last.
    over: Vec<WeakEntity<Trigger>>,
    on_panel: bool,
    next: Option<(Next, Task<()>)>,
    /// While it's there, one opens at once.
    grace: Option<Task<()>>,
    by_focus: bool,
    /// The trigger that got the focus, or `None` as it left, to be acted on.
    focus: Option<Option<WeakEntity<Trigger>>>,
    /// Where its trigger was as it opened, and whether something may have scrolled it since.
    trigger: Bounds<Pixels>,
    stirred: bool,
    settling: bool,
    _watch: [Subscription; 2],
}

#[derive(Default)]
struct Hints(HashMap<WindowId, WeakEntity<Hint>>);

impl Global for Hints {}

impl Hint {
    fn of(window: &mut Window, cx: &mut App) -> Entity<Hint> {
        let id = window.window_handle().window_id();
        let hints = &mut cx.default_global::<Hints>().0;
        if let Some(hint) = hints.get(&id).and_then(|hint| hint.upgrade()) {
            return hint;
        }
        hints.retain(|_, hint| hint.upgrade().is_some());
        let popup = cx.new(|cx| Popup::new(Kind::Tooltip, cx));
        let hint = cx.new(|cx| {
            let this: WeakEntity<Hint> = cx.weak_entity();
            let keys = cx.intercept_keystrokes(move |event, window, cx| {
                let Some(hint) = this.upgrade() else {
                    return;
                };
                if window.window_handle().window_id() != id || !hint.read(cx).is_open(cx) {
                    return;
                }
                hint.update(cx, |h, _| h.stirred = true);
                if event.keystroke.key == "escape" {
                    if let Some(at) = hint.read(cx).at() {
                        at.update(cx, |t, _| t.shut = true);
                    }
                    Hint::close(&hint, window, cx);
                }
            });
            let active = cx.observe_window_activation(window, |_, window, cx| {
                if !window.is_window_active() {
                    let hint = cx.entity();
                    window.defer(cx, move |window, cx| Hint::close(&hint, window, cx));
                }
            });
            Hint {
                popup,
                at: None,
                from: None,
                leaving: None,
                over: Vec::new(),
                on_panel: false,
                next: None,
                grace: None,
                by_focus: false,
                focus: None,
                trigger: Bounds::default(),
                stirred: false,
                settling: false,
                _watch: [keys, active],
            }
        });
        let hints = &mut cx.default_global::<Hints>().0;
        hints.insert(id, hint.downgrade());
        hint
    }

    fn at(&self) -> Option<Entity<Trigger>> {
        self.at.as_ref()?.upgrade()
    }

    fn is_at(&self, trigger: EntityId) -> bool {
        self.at.as_ref().is_some_and(|at| at.entity_id() == trigger)
    }

    fn is_open(&self, cx: &App) -> bool {
        self.popup.read(cx).is_open()
    }

    /// Acts on what changed once everything has been told of it: the pointer leaves one trigger
    /// and comes to the next in one go, as the focus does.
    fn settle_soon(hint: &Entity<Hint>, window: &mut Window, cx: &mut App) {
        if hint.update(cx, |h, _| std::mem::replace(&mut h.settling, true)) {
            return;
        }
        let hint = hint.clone();
        window.defer(cx, move |window, cx| {
            hint.update(cx, |h, _| h.settling = false);
            Hint::settle(&hint, window, cx);
        });
    }

    fn settle(hint: &Entity<Hint>, window: &mut Window, cx: &mut App) {
        if let Some(focus) = hint.update(cx, |h, _| h.focus.take()) {
            let focused = focus.and_then(|t| t.upgrade());
            if let Some(trigger) = focused.filter(|t| Trigger::may_show(t, window, cx)) {
                return Hint::show(hint, &trigger, true, window, cx);
            }
            if hint.read(cx).by_focus {
                Hint::close(hint, window, cx);
            }
        }
        let innermost = hint.update(cx, |h, _| {
            h.over.retain(|t| t.upgrade().is_some());
            h.over.last().and_then(|t| t.upgrade())
        });
        let over = innermost.filter(|t| !t.read(cx).shut && Trigger::may_show(t, window, cx));
        let h = hint.read(cx);
        let open = h.is_open(cx);
        let Some(trigger) = over else {
            let leaves = open && !h.by_focus && !h.on_panel;
            if !leaves {
                hint.update(cx, |h, _| h.next = None);
            } else if !matches!(h.next, Some((Next::Close, _))) {
                let grace = Hint::after(hint, GRACE_MS, window, cx, |hint, _, cx| {
                    hint.update(cx, |h, _| h.grace = None);
                });
                let close = Hint::after(hint, CLOSE_MS, window, cx, |hint, window, cx| {
                    hint.update(cx, |h, _| h.next = None);
                    Popup::set_open(&hint.read(cx).popup.clone(), false, window, cx);
                });
                hint.update(cx, |h, _| {
                    h.grace = Some(grace);
                    h.next = Some((Next::Close, close));
                });
            }
            return;
        };
        let id = trigger.entity_id();
        if open && h.is_at(id) {
            hint.update(cx, |h, _| (h.next, h.grace) = (None, None));
        } else if open || h.grace.is_some() || trigger.read(cx).delay_ms == 0 {
            Hint::show(hint, &trigger, false, window, cx);
        } else if !matches!(h.next, Some((Next::Open(next, _), _)) if next == id) {
            Hint::wait(hint, &trigger, window, cx);
        }
    }

    /// Opens at `trigger` once the pointer has rested there.
    fn wait(hint: &Entity<Hint>, trigger: &Entity<Trigger>, window: &mut Window, cx: &mut App) {
        let (weak, ms) = (trigger.downgrade(), trigger.read(cx).delay_ms);
        let timer = Hint::after(hint, ms, window, cx, move |hint, window, cx| {
            hint.update(cx, |h, _| h.next = None);
            // Scrolling may have taken it from under the pointer.
            let there = weak.upgrade().filter(|t| {
                let hitbox = t.read(cx).hitbox.as_ref();
                hitbox.is_some_and(|h| h.is_hovered(window)) && Trigger::may_show(t, window, cx)
            });
            if let Some(trigger) = there {
                Hint::show(hint, &trigger, false, window, cx);
            }
        });
        let next = Next::Open(trigger.entity_id(), window.mouse_position());
        hint.update(cx, |h, _| h.next = Some((next, timer)));
    }

    fn after(
        hint: &Entity<Hint>,
        ms: u32,
        window: &mut Window,
        cx: &mut App,
        then: impl FnOnce(&Entity<Hint>, &mut Window, &mut App) + 'static,
    ) -> Task<()> {
        let hint = hint.downgrade();
        window.spawn(cx, async move |cx| {
            let wait = Duration::from_millis(ms.into());
            cx.background_executor().timer(wait).await;
            cx.update(|window, cx| {
                // Later than this task, which `then` may drop.
                window.defer(cx, move |window, cx| {
                    if let Some(hint) = hint.upgrade() {
                        then(&hint, window, cx);
                    }
                });
            })
            .ok();
        })
    }

    /// Opens at `trigger`, or moves on to it from where it still shows.
    fn show(
        hint: &Entity<Hint>,
        trigger: &Entity<Trigger>,
        by_focus: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let popup = hint.read(cx).popup.clone();
        let showed = popup.read(cx).visible(cx.reduce_motion());
        let t = trigger.read(cx);
        let bounds = t.hitbox.as_ref().map(|h| h.bounds).unwrap_or_default();
        let around = t.around.clone();
        let moves_on = hint.update(cx, |h, cx| {
            let was = h.at.replace(trigger.downgrade());
            let old = popup.read(cx);
            h.from = was
                .filter(|was| showed && was.entity_id() != trigger.entity_id())
                .filter(|_| !old.bounds().is_empty())
                .map(|was| {
                    let swap = Swap::between(h.trigger, bounds);
                    (was.entity_id(), swap, old.width())
                });
            (h.next, h.grace) = (None, None);
            h.by_focus = by_focus;
            h.trigger = bounds;
            h.stirred = false;
            h.from.is_some()
        });
        popup.update(cx, |p, _| p.set_parent(around));
        Popup::set_open(&popup, true, window, cx);
        if moves_on {
            Popup::hand_off(&popup, window, cx);
        }
    }

    /// Closes at once, with no grace for the next.
    fn close(hint: &Entity<Hint>, window: &mut Window, cx: &mut App) {
        let popup = hint.update(cx, |h, _| {
            (h.next, h.grace) = (None, None);
            h.by_focus = false;
            h.popup.clone()
        });
        Popup::set_open(&popup, false, window, cx);
    }
}

impl Trigger {
    fn new(hint: Entity<Hint>, window: &Window, cx: &mut Context<Self>) -> Self {
        let id = cx.entity_id();
        Self {
            scope: cx.focus_handle(),
            delay_ms: 0,
            around: None,
            hitbox: None,
            hovered: false,
            focused: false,
            shut: false,
            _gone: cx.on_release_in(window, move |t, window, cx| {
                if t.hint.read(cx).is_at(id) {
                    Hint::close(&t.hint, window, cx);
                }
                Hint::settle_soon(&t.hint, window, cx);
            }),
            hint,
        }
    }

    /// None opens on a trigger whose own menu is open.
    fn may_show(trigger: &Entity<Trigger>, window: &Window, cx: &mut App) -> bool {
        let scope = trigger.read(cx).scope.clone();
        !Popup::open_in(&scope, window, cx)
    }

    fn follow(trigger: &Entity<Trigger>, hitbox: Hitbox, window: &mut Window, cx: &mut App) {
        let id = trigger.entity_id();
        let origin = hitbox.bounds.origin;
        let (hint, focused) = trigger.update(cx, |t, cx| {
            t.hitbox = Some(hitbox.clone());
            let focused = t.scope.contains_focused(window, cx);
            let was = std::mem::replace(&mut t.focused, focused);
            (t.hint.clone(), (was != focused).then_some(focused))
        });
        if let Some(focused) = focused {
            // Keyboard focus only: a click focusing the trigger shouldn't pop it open.
            let shows = focused && window.last_input_was_keyboard();
            let heard = hint.update(cx, |h, _| {
                if shows {
                    h.focus = Some(Some(trigger.downgrade()));
                } else if !focused && h.is_at(id) && h.focus.is_none() {
                    h.focus = Some(None);
                }
                h.focus.is_some()
            });
            if heard {
                Hint::settle_soon(&hint, window, cx);
            }
        }
        let h = hint.read(cx);
        if h.is_at(id) && h.stirred && h.trigger.origin != origin && h.is_open(cx) {
            let hint = hint.clone();
            window.defer(cx, move |window, cx| {
                // The focus may have moved it on meanwhile.
                if hint.read(cx).is_at(id) && hint.read(cx).stirred {
                    Hint::close(&hint, window, cx);
                }
            });
        }

        let (moves, weak) = (hitbox.clone(), trigger.downgrade());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && let Some(trigger) = weak.upgrade()
            {
                let on = moves.is_hovered(window);
                Trigger::point(&trigger, on, event.pressed_button.is_some(), window, cx);
            }
        });
        let weak = trigger.downgrade();
        window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && let Some(trigger) = weak.upgrade()
            {
                Trigger::point(&trigger, false, false, window, cx);
            }
        });
        let weak = trigger.downgrade();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            let Some(trigger) = weak.upgrade().filter(|_| phase == DispatchPhase::Capture) else {
                return;
            };
            if hitbox.is_hovered_at(event.position, window) {
                trigger.update(cx, |t, _| t.shut = true);
                Hint::settle_soon(&hint, window, cx);
            }
            let h = hint.read(cx);
            let on_panel = h.is_open(cx) && h.popup.read(cx).bounds().contains(&event.position);
            if h.is_at(id) && !on_panel {
                Hint::close(&hint, window, cx);
            }
        });
        let hint = trigger.read(cx).hint.clone();
        if hint.read(cx).is_at(id) {
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    hint.update(cx, |h, _| h.stirred = true);
                }
            });
        }
    }

    /// The pointer moved, onto the trigger or not, with a button `down` or not.
    fn point(trigger: &Entity<Trigger>, on: bool, down: bool, window: &mut Window, cx: &mut App) {
        let id = trigger.entity_id();
        let hint = trigger.read(cx).hint.clone();
        let was = trigger.update(cx, |t, _| std::mem::replace(&mut t.hovered, on));
        let mut changed = was != on;
        if changed {
            trigger.update(cx, |t, _| t.shut = on && down);
            hint.update(cx, |h, _| {
                h.over.retain(|t| t.entity_id() != id);
                if on {
                    h.over.push(trigger.downgrade());
                }
            });
        }
        let h = hint.read(cx);
        if h.is_at(id) {
            let bounds = h.popup.read(cx).bounds();
            let on_panel = !on && h.is_open(cx) && bounds.contains(&window.mouse_position());
            changed |= h.on_panel != on_panel;
            hint.update(cx, |h, _| h.on_panel = on_panel);
        }
        let h = hint.read(cx);
        if on && !changed {
            match h.next {
                Some((Next::Open(next, from), _))
                    if next == id && (window.mouse_position() - from).magnitude() > STILL =>
                {
                    Hint::wait(&hint, trigger, window, cx)
                }
                None => changed = !h.is_open(cx),
                _ => {}
            }
        }
        if changed {
            Hint::settle_soon(&hint, window, cx);
        }
    }
}

/// A tooltip's card: a popup's glass with room for a line or two of small text.
fn card(id: ElementId, width: Pixels, style: &StyleRefinement, theme: &Theme) -> Stateful<Div> {
    let mut card = popup_look(div().id(id), theme)
        .role(Role::Tooltip)
        .px(px(10.0))
        .py(px(6.0))
        .max_w(width.min(px(320.0)))
        .text(TextSize::Xs);
    card.style().refine(style);
    card
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hint = Hint::of(window, cx);
        let popup = hint.read(cx).popup.clone();
        let trigger = window.use_keyed_state((self.id.clone(), "tooltip"), cx, |window, cx| {
            Trigger::new(hint.clone(), window, cx)
        });
        trigger.update(cx, |t, _| {
            t.delay_ms = self.open_delay_ms;
            t.around = Popup::around().map(|p| p.downgrade());
        });
        let id = trigger.entity_id();
        let here = hint.read(cx).is_at(id);
        let place = Placement {
            side: self.side,
            align: self.align,
            offset: self.offset,
            width: PopupWidth::Auto,
            level: 0.0,
            edge: EDGE,
        };
        let (style, mut children) = (self.style, self.children);

        let from = hint.read(cx).from;
        if let Some((_, swap, width)) = from.filter(|(from, ..)| *from == id && !here)
            && swap.leaving()
            && !cx.reduce_motion()
        {
            let mut old = card(
                (self.id.clone(), "leaving").into(),
                width,
                &style,
                cx.theme(),
            )
            .absolute()
            .top_0()
            .left_0()
            .w(width);
            take_look(&mut old);
            let old = old.children(std::mem::take(&mut children));
            hint.update(cx, |h, _| h.leaving = Some(old.into_any_element()));
            let hint = hint.clone();
            window.defer(cx, move |_, cx| hint.update(cx, |h, _| h.leaving = None));
        }

        let panel = (self.id.clone(), "panel").into();
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Fade,
            self.trigger.unwrap_or_else(|| div().into_any_element()),
            move |window, cx| {
                let edges = window.viewport_size().width - px(EDGE * 2.0);
                let shell = card(panel, edges, &style, cx.theme());
                let old = hint.update(cx, |h, _| h.leaving.take());
                let swap = hint.read(cx).from.filter(|_| !cx.reduce_motion());
                Panel {
                    shell,
                    children: match swap {
                        Some((_, swap, _)) => swap.pose(children, old),
                        None => children,
                    },
                    rows: false,
                }
            },
        )
        .shared(Shared {
            scope: trigger.read(cx).scope.clone(),
            here,
            follow: Box::new(move |hitbox, window, cx| {
                Trigger::follow(&trigger, hitbox, window, cx)
            }),
        })
    }
}

/// A tooltip's card by itself, with no trigger or hover of its own: for an owner that shows it
/// itself, e.g. in GPUI's own `.tooltip(...)`. Its children are the hint, on Zen's glass styled
/// as any element.
#[derive(IntoElement)]
pub struct TooltipCard {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl TooltipCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl gpui::Styled for TooltipCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TooltipCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for TooltipCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        card(self.id, px(320.0), &self.style, cx.theme()).children(self.children)
    }
}
