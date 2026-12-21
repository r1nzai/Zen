//! Tabs and their panels: Zen's Tabs, TabList, Tab and TabPanel.

use std::{rc::Rc, time::Instant};

use gpui::{
    AnyElement, App, Bounds, ContentMask, CursorStyle, Display, Element, ElementId, FlexDirection,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, RenderOnce,
    Role, SharedString, Style, StyleRefinement, Window, cubic_bezier, div, point, prelude::*, px,
    quad, size,
};

use crate::{
    ActiveTheme, GlowEdgeExt,
    indicator::{Target, indicator},
    interaction::{kept, step},
    pills::{pill_indicator, pill_item, pill_track},
    styles::ring,
};

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// The tab list's look: an underline that slides under the active tab, or a pill track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Underline,
    Pills,
}

/// Tabs over panels: the active tab's panel shows, sliding in from the side of the tab it came
/// from as the last slides out. Arrow keys, Home and End move between tabs and open them.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    variant: TabsVariant,
    value: Option<SharedString>,
    default_value: SharedString,
    tabs: Vec<Tab>,
    panels: Vec<TabPanel>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

/// One tab: the value it opens and its label.
pub struct Tab {
    value: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
}

/// The panel shown while its value's tab is active.
pub struct TabPanel {
    value: SharedString,
    children: Vec<AnyElement>,
}

impl Tab {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl TabPanel {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for Tab {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl ParentElement for TabPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, tabs: impl IntoIterator<Item = Tab>) -> Self {
        Self {
            id: id.into(),
            variant: TabsVariant::Underline,
            value: None,
            default_value: SharedString::default(),
            tabs: tabs.into_iter().collect(),
            panels: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn panels(mut self, panels: impl IntoIterator<Item = TabPanel>) -> Self {
        self.panels = panels.into_iter().collect();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Tabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The tab the panels last changed from, and when.
struct Seen {
    value: SharedString,
    before: Option<(SharedString, Instant)>,
}

const SLIDE_MS: f32 = 300.0;

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let default = self.default_value;
        let (current, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let seen = window.use_keyed_state((self.id.clone(), "seen"), cx, |_, _| Seen {
            value: current.clone(),
            before: None,
        });
        let before = seen.update(cx, |seen, _| {
            if seen.value != current {
                let last = std::mem::replace(&mut seen.value, current.clone());
                seen.before = Some((last, Instant::now()));
            }
            seen.before.clone()
        });

        let values: Rc<[SharedString]> = self.tabs.iter().map(|t| t.value.clone()).collect();
        let enabled: Rc<[bool]> = self.tabs.iter().map(|t| !t.disabled).collect();
        let handles: Rc<[_]> = values
            .iter()
            .map(|v| {
                window
                    .use_keyed_state((self.id.clone(), v.clone()), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            })
            .collect();
        let active = values.iter().position(|v| *v == current);
        let select: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let (values, on_change) = (values.clone(), self.on_change.clone());
            Rc::new(move |i, window, cx| {
                let v = values[i].clone();
                store.update(cx, |s, _| *s = v.clone());
                if let Some(handler) = &on_change {
                    handler(&v, window, cx);
                }
                window.refresh();
            })
        };
        let keyboard = window.last_input_was_keyboard();
        let pills = self.variant == TabsVariant::Pills;
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));

        let tabs: Vec<_> = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(i, tab)| {
                let on = active == Some(i);
                let focus = handles[i].clone().tab_stop(on);
                let focus_ring = focus.is_focused(window) && keyboard;
                let id = crate::child_id(&self.id, i);
                let item = if pills {
                    pill_item(id, &t, on, focus_ring)
                } else {
                    div()
                        .id(id)
                        .px_3()
                        .py_2()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .whitespace_nowrap()
                        .text_color(if on { foreground } else { muted })
                        .shadow(focus_ring.then(|| ring(&t)).into_iter().collect())
                        .cursor(CursorStyle::PointingHand)
                        .hover(move |s| s.text_color(foreground))
                };
                let item = item
                    .role(Role::Tab)
                    .aria_selected(on)
                    .children(tab.children);
                if tab.disabled {
                    return item.cursor(CursorStyle::OperationNotAllowed);
                }
                let (select, keys, handles, enabled) = (
                    select.clone(),
                    select.clone(),
                    handles.clone(),
                    enabled.clone(),
                );
                item.track_focus(&focus)
                    .on_click(move |_, window, cx| select(i, window, cx))
                    .on_key_down(move |event, window, cx| {
                        let to = match event.keystroke.key.as_str() {
                            "right" => step(i, 1, &enabled),
                            "left" => step(i, -1, &enabled),
                            "home" => enabled.iter().position(|&e| e),
                            "end" => enabled.iter().rposition(|&e| e),
                            _ => return,
                        };
                        cx.stop_propagation();
                        if let Some(to) = to {
                            handles[to].focus(window, cx);
                            keys(to, window, cx);
                        }
                    })
            })
            .collect();

        let target = Target::default();
        let list = if pills {
            pill_track(&t, &target, active)
                .child(pill_indicator(self.id.clone(), target, window, cx))
                .children(tabs)
                .glow_edge(window)
                .into_any_element()
        } else {
            let bar = t.primary.color(1.0);
            let underline = indicator(self.id.clone(), target.clone(), window, cx, {
                move |item, track, window, _| {
                    let at = Bounds::new(
                        point(item.left(), track.bottom() - px(1.0)),
                        size(item.size.width, px(2.0)),
                    );
                    window.paint_quad(quad(at, px(0.0), bar, px(0.0), bar, Default::default()));
                }
            });
            div()
                .relative()
                .flex()
                .gap_1()
                .border_b_1()
                .border_color(t.border.color(1.0))
                .on_children_prepainted(move |bounds, _, _| {
                    target.set(active.and_then(|i| bounds.get(i + 1).copied()))
                })
                .child(underline)
                .children(tabs)
                .into_any_element()
        };

        let mut panels = self.panels;
        let take = |panels: &mut Vec<TabPanel>, value: &SharedString| {
            panels
                .iter()
                .position(|p| p.value == *value)
                .map(|i| panels.swap_remove(i))
        };
        let shown = take(&mut panels, &current);
        let slide = before.and_then(|(last, at)| {
            let p = at.elapsed().as_secs_f32() * 1000.0 / SLIDE_MS;
            (p < 1.0 && !cx.reduce_motion()).then_some((last, p))
        });
        let panel_focus = window
            .use_keyed_state((self.id.clone(), "panel"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let panel_ring = panel_focus.is_focused(window) && keyboard;
        let ring_color = t.ring.color(0.5);
        let panel = |panel: TabPanel, focus: bool| {
            div()
                .id((self.id.clone(), panel.value.clone()))
                .relative()
                .role(Role::TabPanel)
                .when(focus, |p| {
                    p.track_focus(&panel_focus).when(panel_ring, |p| {
                        p.child(
                            div()
                                .absolute()
                                .top(px(-6.0))
                                .left(px(-6.0))
                                .right(px(-6.0))
                                .bottom(px(-6.0))
                                .border_2()
                                .border_color(ring_color),
                        )
                    })
                })
                .children(panel.children)
        };
        let panels = match (shown, slide) {
            (Some(shown), Some((last, p))) => {
                let e = cubic_bezier(0.33, 1.0, 0.68, 1.0)(p);
                window.request_animation_frame();
                let index = |v: &SharedString| values.iter().position(|x| x == v);
                let sign = if index(&current) > index(&last) {
                    1.0
                } else {
                    -1.0
                };
                // Out of flow, as the web lays the last panel over the new one.
                let outgoing = take(&mut panels, &last).map(|last| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .child(panel(last, false).layer_opacity(1.0 - e))
                        .into_any_element()
                });
                Some(
                    PanelSlide {
                        incoming: panel(shown, true).layer_opacity(e).into_any_element(),
                        outgoing,
                        sign,
                        e,
                    }
                    .into_any_element(),
                )
            }
            (Some(shown), None) => Some(panel(shown, true).into_any_element()),
            (None, _) => None,
        };

        let mut root = div().id(self.id).relative().flex().flex_col().gap_4();
        root.style().refine(&self.style);
        root.child(list).children(panels)
    }
}

/// The panels mid-change: the new one in flow sliding in, the last over it sliding out, each
/// moved and clipped to the panels' box as the web's clip-path keeps them.
struct PanelSlide {
    incoming: AnyElement,
    outgoing: Option<AnyElement>,
    sign: f32,
    e: f32,
}

impl Element for PanelSlide {
    type RequestLayoutState = (LayoutId, Option<LayoutId>);
    type PrepaintState = [Option<ContentMask<Pixels>>; 2];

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
    ) -> (LayoutId, Self::RequestLayoutState) {
        let incoming = self.incoming.request_layout(window, cx);
        let outgoing = self.outgoing.as_mut().map(|o| o.request_layout(window, cx));
        let style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Style::default()
        };
        let children = [Some(incoming), outgoing].into_iter().flatten();
        let id = window.request_layout(style, children, cx);
        (id, (incoming, outgoing))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let width = bounds.size.width;
        let d = (width * 0.25).min(px(208.0));
        let to = window.layout_bounds(layout.0).size.height;
        let from = layout.1.map_or(to, |o| window.layout_bounds(o).size.height);
        let (sign, e) = (self.sign, self.e);
        let visible = |height: Pixels| ContentMask {
            bounds: Bounds::new(bounds.origin, size(width, height)),
        };
        let incoming_mask = visible(to - (to - from).max(px(0.0)) * (1.0 - e));
        window.with_content_mask(Some(incoming_mask.clone()), |window| {
            window.with_element_offset(point(d * (sign * (1.0 - e)), px(0.0)), |window| {
                self.incoming.prepaint(window, cx)
            })
        });
        let outgoing_mask = self.outgoing.as_mut().map(|outgoing| {
            let mask = visible(from - (from - to).max(px(0.0)) * e);
            window.with_content_mask(Some(mask.clone()), |window| {
                window.with_element_offset(point(d * (-sign * e), px(0.0)), |window| {
                    outgoing.prepaint(window, cx)
                })
            });
            mask
        });
        [Some(incoming_mask), outgoing_mask]
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        masks: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(masks[0].clone(), |window| self.incoming.paint(window, cx));
        if let Some(outgoing) = self.outgoing.as_mut() {
            window.with_content_mask(masks[1].clone(), |window| outgoing.paint(window, cx));
        }
    }
}
