//! Panels with lines between them to drag: Zen's Resizable.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    Along, AnyElement, App, Axis, CursorStyle, DispatchPhase, ElementId, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, Orientation, Pixels, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, canvas, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, animated_value, css_shadow, ease, interaction::control_focus,
    macros::styled_parent, styles::transition,
};

/// How far an arrow key moves a line, in percent.
const STEP: f32 = 5.0;
/// How far either side of a line it can be held.
const GRIP: f32 = 8.0;

type OnLayout = Rc<dyn Fn(&[f32], &mut Window, &mut App)>;

/// Panels side by side, or stacked, with a line between each two to drag, or to focus and move
/// with the arrow keys; Home and End take the panel before it to its smallest and largest. Sizes
/// are percentages of the group. Groups nest.
#[derive(IntoElement)]
pub struct ResizablePanelGroup {
    id: ElementId,
    axis: Axis,
    panels: Vec<ResizablePanel>,
    on_layout: Option<OnLayout>,
    style: StyleRefinement,
}

impl ResizablePanelGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Horizontal,
            panels: Vec::new(),
            on_layout: None,
            style: StyleRefinement::default(),
        }
    }

    /// Stacks the panels.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    pub fn panel(mut self, panel: ResizablePanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// Called with every panel's size, in percent and in order, after each change: to keep for
    /// next time as the panels' [`ResizablePanel::default_size`].
    pub fn on_layout(mut self, handler: impl Fn(&[f32], &mut Window, &mut App) + 'static) -> Self {
        self.on_layout = Some(Rc::new(handler));
        self
    }
}

impl Styled for ResizablePanelGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One panel of a [`ResizablePanelGroup`]. Those without a size share what's left.
pub struct ResizablePanel {
    id: SharedString,
    default_size: Option<f32>,
    min: f32,
    max: f32,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ResizablePanel {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            default_size: None,
            min: 0.0,
            max: 100.0,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Its size to start with, in percent of the group.
    pub fn default_size(mut self, percent: f32) -> Self {
        self.default_size = Some(percent);
        self
    }

    pub fn min_size(mut self, percent: f32) -> Self {
        self.min = percent;
        self
    }

    pub fn max_size(mut self, percent: f32) -> Self {
        self.max = percent;
        self
    }

    /// The accessible name of the line after it, "Resize" unless given.
    pub fn handle_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

styled_parent!(ResizablePanel);

#[derive(Default)]
struct Sizes {
    by_id: HashMap<SharedString, f32>,
    /// The line being dragged: where it was taken hold of, and the size before it then.
    dragging: Option<(usize, Pixels, f32)>,
}

impl Sizes {
    /// Every panel's size: those that have none yet share what's left, and together they fill the
    /// group.
    fn settle(&mut self, panels: &[ResizablePanel]) -> Vec<f32> {
        let known = |panel: &ResizablePanel| {
            let own = self.by_id.get(&panel.id).copied();
            own.or(panel.default_size)
        };
        let taken: f32 = panels.iter().filter_map(known).sum();
        let unsized_count = panels.iter().filter(|p| known(p).is_none()).count();
        let share = (100.0 - taken).max(0.0) / unsized_count.max(1) as f32;
        let sizes: Vec<_> = panels.iter().map(|p| known(p).unwrap_or(share)).collect();
        let total: f32 = sizes.iter().sum();
        let whole = if total > 0.0 { total } else { 1.0 };
        let sizes: Vec<_> = sizes.iter().map(|size| size * 100.0 / whole).collect();
        self.by_id = panels
            .iter()
            .map(|p| p.id.clone())
            .zip(sizes.iter().copied())
            .collect();
        sizes
    }
}

/// What moving a line needs to know of the panels.
struct Group {
    ids: Vec<SharedString>,
    limits: Vec<(f32, f32)>,
    sizes: Rc<RefCell<Sizes>>,
    on_layout: Option<OnLayout>,
}

impl Group {
    /// Moves the line after panel `at` so that the panel is `size`, as near as its limits and
    /// the next one's allow.
    fn resize(&self, at: usize, size: f32, window: &mut Window, cx: &mut App) {
        let (before, after) = (&self.ids[at], &self.ids[at + 1]);
        let ((a_min, a_max), (b_min, b_max)) = (self.limits[at], self.limits[at + 1]);
        let all: Vec<f32> = {
            let mut sizes = self.sizes.borrow_mut();
            let was = sizes.by_id[before];
            let pair = was + sizes.by_id[after];
            let (least, most) = (a_min.max(pair - b_max), a_max.min(pair - b_min));
            let first = size.min(most).max(least);
            if first == was {
                return;
            }
            sizes.by_id.insert(before.clone(), first);
            sizes.by_id.insert(after.clone(), pair - first);
            self.ids.iter().map(|id| sizes.by_id[id]).collect()
        };
        if let Some(handler) = &self.on_layout {
            handler(&all, window, cx);
        }
        window.refresh();
    }
}

impl RenderOnce for ResizablePanelGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let axis = self.axis;
        let sizes = window
            .use_keyed_state((self.id.clone(), "sizes"), cx, |_, _| {
                Rc::new(RefCell::new(Sizes::default()))
            })
            .read(cx)
            .clone();
        let shares = sizes.borrow_mut().settle(&self.panels);
        let group = Rc::new(Group {
            ids: self.panels.iter().map(|panel| panel.id.clone()).collect(),
            limits: self.panels.iter().map(|p| (p.min, p.max)).collect(),
            sizes: sizes.clone(),
            on_layout: self.on_layout,
        });
        let labels: Vec<_> = self
            .panels
            .iter()
            .map(|panel| panel.label.clone())
            .collect();
        let row = || {
            div()
                .flex()
                .when(axis == Axis::Vertical, |row| row.flex_col())
        };
        let place = |share: f32| {
            div()
                .flex_grow(share)
                .flex_basis(px(0.0))
                .min_w_0()
                .min_h_0()
        };
        let gap = || div().flex_none().map(|gap| along(gap, axis, px(1.0)));

        let last = self.panels.len().saturating_sub(1);
        let mut panels = row().size_full();
        // The lines are over every panel, with room to hold them by either side.
        let mut lines = row().absolute().inset_0();
        for (i, (panel, share)) in self.panels.into_iter().zip(shares).enumerate() {
            let mut shown = place(share).overflow_hidden();
            shown.style().refine(&panel.style);
            panels = panels.child(shown.children(panel.children));
            lines = lines.child(place(share));
            if i == last {
                break;
            }
            panels = panels.child(gap());
            lines = lines.child(gap().relative().child(handle(
                &self.id,
                axis,
                (i, group.clone()),
                share,
                labels[i].clone(),
                window,
                cx,
            )));
        }

        let gaps = px(last as f32);
        let drag = {
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let length = bounds.size.along(axis) - gaps;
                    if sizes.borrow().dragging.is_some() {
                        window.set_window_cursor_style(cursor(axis));
                    }
                    let held = sizes.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        let dragging = held.borrow().dragging;
                        let Some((at, from, size)) = dragging else {
                            return;
                        };
                        if event.pressed_button != Some(MouseButton::Left) {
                            // Let go where it wasn't heard.
                            held.borrow_mut().dragging = None;
                            window.refresh();
                        } else if phase == DispatchPhase::Capture && length > px(0.0) {
                            let by = (event.position.along(axis) - from) / length * 100.0;
                            group.resize(at, size + by, window, cx);
                        }
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
                        if phase == DispatchPhase::Capture
                            && sizes.borrow_mut().dragging.take().is_some()
                        {
                            window.refresh();
                        }
                    });
                },
            )
            .absolute()
            .inset_0()
        };
        let mut root = div().size_full();
        root.style().refine(&self.style);
        root.relative().child(panels).child(drag).child(lines)
    }
}

fn along<E: Styled>(element: E, axis: Axis, length: Pixels) -> E {
    match axis {
        Axis::Horizontal => element.w(length),
        Axis::Vertical => element.h(length),
    }
}

fn cursor(axis: Axis) -> CursorStyle {
    match axis {
        Axis::Horizontal => CursorStyle::ResizeColumn,
        Axis::Vertical => CursorStyle::ResizeRow,
    }
}

fn handle(
    group: &ElementId,
    axis: Axis,
    (at, line): (usize, Rc<Group>),
    size: f32,
    label: Option<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = cx.theme().tokens;
    let id = ElementId::from((group.clone(), format!("line-{}", at)));
    let (focus, focus_visible) = control_focus(&id, window, cx);
    let held = line.sizes.borrow().dragging.is_some_and(|d| d.0 == at);
    let lit = held || focus_visible;
    let width = if lit { 2.0 } else { 1.0 };
    let width_id = (id.clone(), "width");
    let width = animated_value(width_id, width, width, 200, ease::standard(), window, cx);
    let (least, most) = line.limits[at];
    let name = id.clone().to_string();
    let hovered = t.primary.color(0.6);
    let shown = transition(div().id((id.clone(), "shown")), 200)
        .absolute()
        .map(|shown| match axis {
            Axis::Horizontal => shown.top_0().bottom_0().left(px(GRIP + 0.5 - width / 2.0)),
            Axis::Vertical => shown.left_0().right_0().top(px(GRIP + 0.5 - width / 2.0)),
        })
        .map(|shown| along(shown, axis, px(width)))
        .bg(if lit {
            t.primary.color(1.0)
        } else {
            t.tint.color(0.09)
        })
        .when(lit, |shown| {
            let glow = t.glow.color(0.8 * t.glow_k());
            shown.shadow(vec![css_shadow(glow, 0.0, 0.0, 12.0, 0.0, false)])
        })
        .when(!lit, |shown| {
            shown.group_hover(name.clone(), move |s| s.bg(hovered))
        });
    let (keys, sizes, held) = (line.clone(), line.sizes.clone(), focus.clone());
    div()
        .id(id)
        .group(name)
        .role(Role::Splitter)
        .aria_label(label.unwrap_or_else(|| cx.locale().messages.resize()))
        .aria_orientation(match axis {
            Axis::Horizontal => Orientation::Vertical,
            Axis::Vertical => Orientation::Horizontal,
        })
        .aria_numeric_value(size.round().into())
        .aria_min_numeric_value(least.into())
        .aria_max_numeric_value(most.into())
        .track_focus(&focus)
        .absolute()
        .map(|grip| match axis {
            Axis::Horizontal => grip.top_0().bottom_0().left(px(-GRIP)).right(px(-GRIP)),
            Axis::Vertical => grip.left_0().right_0().top(px(-GRIP)).bottom(px(-GRIP)),
        })
        .cursor(cursor(axis))
        .occlude()
        .drag_by_touch()
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            cx.stop_propagation();
            held.focus(window, cx);
            sizes.borrow_mut().dragging = Some((at, event.position.along(axis), size));
            window.refresh();
        })
        .on_key_down(move |event, window, cx| {
            let to = match (event.keystroke.key.as_str(), axis) {
                ("left", Axis::Horizontal) | ("up", Axis::Vertical) => size - STEP,
                ("right", Axis::Horizontal) | ("down", Axis::Vertical) => size + STEP,
                ("home", _) => least,
                ("end", _) => most,
                _ => return,
            };
            cx.stop_propagation();
            keys.resize(at, to, window, cx);
        })
        .child(shown)
}
