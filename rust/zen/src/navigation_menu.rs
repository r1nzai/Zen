use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Entity, FocusHandle, FontWeight,
    IntoElement, RenderOnce, Role, SharedString, StyleRefinement, Styled, Task, Window, div, point,
    prelude::*, px,
};

use crate::{
    ActiveTheme, Align, Pose, Side, TextSize, ZenTextExt, child_id, ease,
    interaction::control_focus,
    macros::styled_parent,
    options::field_chevron,
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, PopupWidth, Posed, popup_look},
    styles::{ring, transition},
};

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

enum Leads {
    Link { on_click: OnClick, active: bool },
    Panel { draw: Draw, align: Align },
}

/// One place in a [`NavigationMenu`]: a link, or a label with a panel.
pub struct NavigationMenuItem {
    label: SharedString,
    leads: Leads,
}

impl NavigationMenuItem {
    pub fn link(
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            leads: Leads::Link {
                on_click: Rc::new(on_click),
                active: false,
            },
        }
    }

    /// A label opening a panel: what `draw` gives, usually [`NavigationMenuLink`]s laid out as you
    /// like.
    pub fn panel<E: IntoElement>(
        label: impl Into<SharedString>,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            leads: Leads::Panel {
                draw: Rc::new(move |window, cx| draw(window, cx).into_any_element()),
                align: Align::Start,
            },
        }
    }

    /// Marks the link to the page one is on.
    pub fn active(mut self, on: bool) -> Self {
        if let Leads::Link { active, .. } = &mut self.leads {
            *active = on;
        }
        self
    }

    /// Lines the panel up with its label's start (the default), middle or end.
    pub fn align(mut self, to: Align) -> Self {
        if let Leads::Panel { align, .. } = &mut self.leads {
            *align = to;
        }
        self
    }
}

/// A site's navigation: links, and labels that open panels of links below them, on hover (after
/// `open_delay`; at once while another is open) or with a click or Enter. It has one panel at a
/// time: moving to another label, the panel moves on to it, easing to its place and size as its
/// links change. Escape, a click outside or Tab moving on closes it.
#[derive(IntoElement)]
pub struct NavigationMenu {
    id: ElementId,
    items: Vec<NavigationMenuItem>,
    open_delay: u64,
    close_delay: u64,
    default_open: Option<usize>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl NavigationMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open_delay: 150,
            close_delay: 200,
            default_open: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn item(mut self, item: NavigationMenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// How long the pointer rests on a label before its panel opens, in ms.
    pub fn open_delay(mut self, ms: u64) -> Self {
        self.open_delay = ms;
        self
    }

    /// How long a panel opened by the pointer stays after it leaves, in ms (time to reach it).
    pub fn close_delay(mut self, ms: u64) -> Self {
        self.close_delay = ms;
        self
    }

    /// The item whose panel is open when the menu first appears.
    pub fn default_open(mut self, item: usize) -> Self {
        self.default_open = Some(item);
        self
    }

    /// Names it, when there's more than one navigation on the page.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for NavigationMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Moving on, how far the contents slide the way it goes; the old ones are gone by OUT_MS, the new
/// start at IN_AT. popupMotion.ts's are the same.
const SWAP_MS: f32 = 220.0;
const SWAP_SHIFT: f32 = 12.0;
const SWAP_OUT_MS: f32 = 100.0;
const SWAP_IN_AT: f32 = 60.0;
const PAD: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Over {
    Label(usize),
    Panel,
}

#[derive(Default)]
struct State {
    /// The item whose panel is open, or was last.
    at: usize,
    by_hover: bool,
    /// Closing as the pointer moved on: the focus stays where it is.
    quiet: bool,
    over: Option<Over>,
    timer: Option<Task<()>>,
    /// The item it moved on from, since when, and which way.
    from: Option<(usize, Instant, f32)>,
    held_focus: bool,
    started: bool,
}

/// What the labels and the panel do.
#[derive(Clone)]
struct Nav {
    state: Entity<State>,
    popup: Entity<Popup>,
    labels: Rc<[FocusHandle]>,
    open_delay: u64,
    close_delay: u64,
}

impl Nav {
    fn open(&self, i: usize, by_hover: bool, window: &mut Window, cx: &mut App) {
        let was = self.popup.read(cx).is_open();
        let from = self.state.read(cx).at;
        let middle = |i: usize, window: &Window| {
            let bounds = window.focus_bounds(&self.labels[i]);
            bounds.map_or(px(0.0), |b| b.center().x)
        };
        let way = f32::from(middle(i, window) - middle(from, window)).signum();
        self.state.update(cx, |s, _| {
            s.at = i;
            s.by_hover = by_hover;
            s.timer = None;
            s.from = (was && from != i).then(|| (from, Instant::now(), way));
        });
        if !was {
            Popup::set_open(&self.popup, true, window, cx);
        } else if from != i {
            Popup::hand_off(&self.popup, window, cx);
        }
    }

    fn after(
        &self,
        ms: u64,
        window: &mut Window,
        cx: &mut App,
        then: impl FnOnce(&Nav, &mut Window, &mut App) + 'static,
    ) {
        let nav = self.clone();
        let timer = window.spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(ms))
                .await;
            cx.update(|window, cx| {
                // What follows may set another: this one ends by itself.
                let timer = nav.state.update(cx, |s, _| s.timer.take());
                then(&nav, window, cx);
                if let Some(timer) = timer {
                    timer.detach();
                }
            })
            .ok();
        });
        self.state.update(cx, |s, _| s.timer = Some(timer));
    }

    fn point_in(&self, over: Over, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |s, _| {
            s.over = Some(over);
            s.timer = None;
        });
        let Over::Label(i) = over else {
            return;
        };
        if !self.popup.read(cx).is_open() {
            let ms = self.open_delay;
            self.after(ms, window, cx, move |nav, window, cx| {
                nav.open(i, true, window, cx)
            });
        } else if self.state.read(cx).at != i {
            self.open(i, true, window, cx);
        }
    }

    fn point_out(&self, over: Over, window: &mut Window, cx: &mut App) {
        // It may already be on another.
        if self.state.read(cx).over != Some(over) {
            return;
        }
        let by_hover = self.state.update(cx, |s, _| {
            s.over = None;
            s.timer = None;
            s.by_hover
        });
        if self.popup.read(cx).is_open() && by_hover {
            self.after(self.close_delay, window, cx, |nav, window, cx| {
                nav.state.update(cx, |s, _| s.quiet = true);
                Popup::set_open(&nav.popup, false, window, cx);
            });
        }
    }

    /// A click: opens or closes it, but keeps one the pointer just opened.
    fn toggle(&self, i: usize, window: &mut Window, cx: &mut App) {
        let here = self.popup.read(cx).is_open() && self.state.read(cx).at == i;
        let kept = here
            && self
                .state
                .update(cx, |s, _| std::mem::take(&mut s.by_hover));
        if kept {
            return;
        }
        if here {
            Popup::set_open(&self.popup, false, window, cx);
        } else {
            self.open(i, false, window, cx);
        }
    }
}

impl RenderOnce for NavigationMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let state = window.use_keyed_state((self.id.clone(), "nav"), cx, |_, _| State::default());
        let focuses: Vec<_> = (0..self.items.len())
            .map(|i| control_focus(&child_id(&self.id, i), window, cx))
            .collect();
        let labels: Rc<[FocusHandle]> = focuses.iter().map(|f| f.0.clone()).collect();
        let closed = {
            let (state, labels) = (state.clone(), labels.clone());
            move |open: bool, window: &mut Window, cx: &mut App| {
                if open {
                    return;
                }
                let (at, quiet) = state.update(cx, |s, _| {
                    s.by_hover = false;
                    (s.at, std::mem::take(&mut s.quiet))
                });
                if !quiet && window.focused(cx).is_none() {
                    labels[at].focus(window, cx);
                }
            }
        };
        let popup = Popup::of(&self.id, Kind::Auto, Some(Rc::new(closed)), window, cx);
        let nav = Nav {
            state: state.clone(),
            popup: popup.clone(),
            labels: labels.clone(),
            open_delay: self.open_delay,
            close_delay: self.close_delay,
        };
        if !state.read(cx).started {
            state.update(cx, |s, _| s.started = true);
            if let Some(i) = self.default_open {
                nav.open(i, false, window, cx);
            }
        }

        let open = popup.read(cx).is_open();
        let at = state.read(cx).at.min(self.items.len().saturating_sub(1));
        // Tab moving on past the panel closes it.
        let holds = open
            && (labels.get(at).is_some_and(|l| l.is_focused(window))
                || popup.read(cx).panel.contains_focused(window, cx));
        if state.read(cx).held_focus && open && !holds && window.focused(cx).is_some() {
            let popup = popup.clone();
            window.defer(cx, move |window, cx| {
                Popup::set_open(&popup, false, window, cx)
            });
        }
        state.update(cx, |s, _| s.held_focus = holds);

        let mut panels = Vec::new();
        let mut align = Align::Start;
        let row = self
            .items
            .into_iter()
            .zip(focuses)
            .enumerate()
            .map(|(i, (item, (focus, visible)))| {
                let foreground = t.foreground.color(1.0);
                let part = child_id(&self.id, i);
                let label = transition(div().id(part.clone()), 150)
                    .track_focus(&focus)
                    .aria_label(item.label.clone())
                    .cursor(CursorStyle::PointingHand)
                    .h(px(36.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.0))
                    .rounded(px(t.radius))
                    .px(px(12.0))
                    .text(TextSize::Sm)
                    .text_color(t.muted_foreground.color(1.0))
                    .shadow(visible.then(|| ring(&t)).into_iter().collect())
                    .hover(move |s| s.text_color(foreground))
                    .child(item.label);
                match item.leads {
                    Leads::Link { on_click, active } => {
                        panels.push(None);
                        label
                            .role(Role::Link)
                            .aria_current(active)
                            .when(active, |l| l.text_color(foreground))
                            .on_click(move |event, window, cx| on_click(event, window, cx))
                            .into_any_element()
                    }
                    Leads::Panel { draw, align: to } => {
                        panels.push(Some(draw));
                        let here = open && at == i;
                        if at == i {
                            align = to;
                        }
                        let (hovers, clicks) = (nav.clone(), nav.clone());
                        let label = label
                            .role(Role::Button)
                            .aria_expanded(here)
                            .when(here, |l| l.bg(t.tint.color(0.07)).text_color(foreground))
                            .on_click(move |_, window, cx| clicks.toggle(i, window, cx))
                            .child(field_chevron(&part, here, window, cx));
                        // Around the label: what takes clicks counts as left while it's pressed.
                        div()
                            .id((part, "hover"))
                            .flex_none()
                            .on_hover(move |on, window, cx| {
                                let over = Over::Label(i);
                                if *on {
                                    hovers.point_in(over, window, cx)
                                } else {
                                    hovers.point_out(over, window, cx)
                                }
                            })
                            .child(label)
                            .into_any_element()
                    }
                }
            })
            .collect::<Vec<_>>();
        let mut bar = div()
            .id((self.id.clone(), "bar"))
            .role(Role::Navigation)
            .when_some(self.label, |bar, label| bar.aria_label(label))
            .flex()
            .items_center()
            .gap(px(2.0));
        bar.style().refine(&self.style);

        let place = Placement {
            side: Side::Below,
            align,
            offset: 8.0,
            width: PopupWidth::Auto,
            level: 0.0,
        };
        let id = self.id.clone();
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            bar.children(row),
            move |window, cx| {
                let draw = |i: usize, window: &mut Window, cx: &mut App| {
                    let draw = panels.get(i)?.as_ref()?;
                    Some(draw(window, cx))
                };
                let shell = popup_look(div().id((id, "panel")), cx.theme())
                    .p(px(PAD))
                    .on_hover(move |on, window, cx| {
                        if *on {
                            nav.point_in(Over::Panel, window, cx)
                        } else {
                            nav.point_out(Over::Panel, window, cx)
                        }
                    });
                let mut children: Vec<_> = draw(at, window, cx).into_iter().collect();
                let from = state.read(cx).from.filter(|_| !cx.reduce_motion());
                if let Some((was, since, way)) = from {
                    let ms = since.elapsed().as_secs_f32() * 1000.0;
                    let ease = |t: f32| ease::out_soft()(t.clamp(0.0, 1.0));
                    let slid = ease(ms / SWAP_MS);
                    let pose = |opacity: f32, x: f32| Pose {
                        opacity,
                        translate: point(px(x), px(0.0)),
                        ..Pose::REST
                    };
                    if ms < SWAP_MS {
                        let shown = ease((ms - SWAP_IN_AT) / (SWAP_MS - SWAP_IN_AT));
                        let shift = SWAP_SHIFT * way;
                        children = children
                            .into_iter()
                            .map(|child| {
                                let pose = pose(shown, shift * (1.0 - slid));
                                Posed { child, pose }.into_any_element()
                            })
                            .collect();
                        let gone = 1.0 - ease(ms / SWAP_OUT_MS);
                        if gone > 0.0
                            && let Some(old) = draw(was, window, cx)
                        {
                            let child = div()
                                .id("leaving")
                                .absolute()
                                .top_0()
                                .left_0()
                                .p(px(PAD))
                                .child(old)
                                .into_any_element();
                            let pose = pose(gone, -shift * slid);
                            children.push(Posed { child, pose }.into_any_element());
                        }
                    }
                }
                Panel {
                    shell,
                    children,
                    rows: false,
                }
            },
        )
        .against(labels.get(at).cloned())
    }
}

/// A row in a navigation menu's panel: a link, with a line about it if there's a `description`.
#[derive(IntoElement)]
pub struct NavigationMenuLink {
    id: ElementId,
    description: Option<SharedString>,
    active: bool,
    on_click: Option<OnClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NavigationMenuLink {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            description: None,
            active: false,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The page it leads to is the one you're on.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

styled_parent!(NavigationMenuLink);

impl RenderOnce for NavigationMenuLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, visible) = control_focus(&self.id, window, cx);
        let lit = t.tint.color(0.06);
        let mut link = transition(div().id(self.id), 150)
            .role(Role::Link)
            .aria_current(self.active)
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .rounded(px(t.radius))
            .px(px(12.0))
            .py(px(8.0))
            .text(TextSize::Sm)
            .shadow(visible.then(|| ring(&t)).into_iter().collect())
            .map(|l| {
                if self.active {
                    l.bg(t.primary.color(0.1))
                } else {
                    l.hover(move |s| s.bg(lit))
                }
            })
            .when_some(self.on_click, |l, f| {
                l.on_click(move |event, window, cx| f(event, window, cx))
            });
        link.style().refine(&self.style);
        match self.description {
            Some(description) => link
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .children(self.children),
                )
                .child(
                    div()
                        .text(TextSize::Xs)
                        .line_height(px(16.5))
                        .text_color(t.muted_foreground.color(1.0))
                        .child(description),
                ),
            None => link.children(self.children),
        }
    }
}
