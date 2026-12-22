//! Things placed anywhere on a surface, moved and resized by hand: Zen's Canvas.

mod drag;
mod geometry;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, CursorStyle, Div, ElementId, FocusHandle, Hsla,
    IntoElement, Live, MouseButton, Pixels, RenderOnce, Role, SharedString, StyleRefinement,
    Styled, Window, canvas, container_query, div, fill, point, prelude::*, px, size, zoomed,
};

use crate::{
    ActiveLocale, ActiveTheme, Tokens, css_shadow, interaction::control_focus,
    macros::styled_parent,
};
use drag::{Board, Held};
use geometry::{Guide, Handle, Rect, Surface};

type OnItems = Rc<dyn Fn(&[CanvasItemRect], &mut Window, &mut App)>;
type OnItemsEnd = Rc<dyn Fn(&[CanvasItemRect], &[CanvasItemRect], &mut Window, &mut App)>;
type OnSelected = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Where an item is on a [`Canvas`], in the canvas's units (px at scale 1).
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasItemRect {
    pub id: SharedString,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Not moved or resized, and presses go through it to the surface (Tab still reaches it): a
    /// background, say.
    pub locked: bool,
}

impl CanvasItemRect {
    pub fn new(id: impl Into<SharedString>, x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            w,
            h,
            locked: false,
        }
    }

    pub fn locked(mut self) -> Self {
        self.locked = true;
        self
    }

    fn rect(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        }
    }

    fn at(&self, Rect { x, y, w, h }: Rect) -> Self {
        Self {
            x,
            y,
            w,
            h,
            ..self.clone()
        }
    }
}

#[derive(Clone, Copy)]
enum Scale {
    By(f32),
    Fit,
}

/// A surface of a set size where things sit anywhere: the cards of a stream overlay, a slide, a
/// dashboard. Drag one to move it, and the handles of the selected one to resize it (Shift keeps
/// its shape); Escape while dragging puts it back. Shift- or Ctrl-click, or drag a box on empty
/// space, to select several and move them together. From the keyboard, Tab reaches each one, the
/// arrows move the selection (Shift by 10), Alt and the arrows resize, Ctrl+A selects all and
/// Escape deselects; each change is announced.
///
/// They stay on the surface; with [`snap`](Self::snap) they line up with its edges and middle and
/// with each other, and with [`grid`](Self::grid) they keep to a grid.
/// [`scale`](Self::scale) shows it all larger or smaller, and [`fit`](Self::fit) fills the width
/// it's given.
#[derive(IntoElement)]
pub struct Canvas {
    id: ElementId,
    label: SharedString,
    width: f32,
    height: f32,
    scale: Scale,
    rects: Vec<CanvasItemRect>,
    selected: Vec<SharedString>,
    min: f32,
    snap: f32,
    grid: Option<f32>,
    on_items: Option<OnItems>,
    on_items_end: Option<OnItemsEnd>,
    on_selected: Option<OnSelected>,
    items: Vec<CanvasItem>,
    style: StyleRefinement,
}

impl Canvas {
    /// `width` by `height`, in your design's units. `rects` is where each item is; give a
    /// [`CanvasItem`] for each with [`item`](Self::item).
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        (width, height): (f32, f32),
        rects: impl IntoIterator<Item = CanvasItemRect>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            width,
            height,
            scale: Scale::By(1.0),
            rects: rects.into_iter().collect(),
            selected: Vec::new(),
            min: 8.0,
            snap: 0.0,
            grid: None,
            on_items: None,
            on_items_end: None,
            on_selected: None,
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How large to show it: 2 shows a 400×120 design 800×240. Places stay in its own units.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = Scale::By(scale);
        self
    }

    /// As large as fills the width it's given.
    pub fn fit(mut self) -> Self {
        self.scale = Scale::Fit;
        self
    }

    /// Hears where the items are with every step of a move or resize; draw them there from then
    /// on.
    pub fn on_items_change(
        mut self,
        handler: impl Fn(&[CanvasItemRect], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_items = Some(Rc::new(handler));
        self
    }

    /// Hears where they are once a change is made (a drag let go, a key pressed), and where they
    /// were before it: for undo, or saving.
    pub fn on_items_change_end(
        mut self,
        handler: impl Fn(&[CanvasItemRect], &[CanvasItemRect], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_items_end = Some(Rc::new(handler));
        self
    }

    /// The ids of the ones selected.
    pub fn selected<I: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = I>) -> Self {
        self.selected = ids.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_selected_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected = Some(Rc::new(handler));
        self
    }

    /// The least width and height an item can be resized to, 8 unless given.
    pub fn min_size(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// Lines items up with the surface and each other.
    pub fn snap(self, snap: bool) -> Self {
        self.snap_within(px(if snap { 6.0 } else { 0.0 }))
    }

    /// Lines items up, with this near counting, on screen ([`snap`](Self::snap) is 6px).
    pub fn snap_within(mut self, reach: Pixels) -> Self {
        self.snap = reach.into();
        self
    }

    /// Keeps places and sizes to multiples of this when no line is in reach.
    pub fn grid(mut self, grid: impl Into<Option<f32>>) -> Self {
        self.grid = grid.into();
        self
    }

    /// Later ones sit over earlier ones.
    pub fn item(mut self, item: CanvasItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CanvasItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Styled for Canvas {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One thing on a [`Canvas`], placed where the canvas's rects say for its `id`. `label` names it
/// ("Title") in what's announced. What's in it is yours: fields and buttons in it work as usual,
/// and pressing them doesn't drag it (nor does pressing anything that calls
/// [`Window::prevent_default`]).
pub struct CanvasItem {
    id: SharedString,
    label: SharedString,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

styled_parent!(CanvasItem);

impl CanvasItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl RenderOnce for Canvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let held = window
            .use_keyed_state((self.id.clone(), "held"), cx, |_, _| {
                Rc::new(RefCell::new(Held::default()))
            })
            .read(cx)
            .clone();
        let said = held.borrow().said.clone();
        let mut root = div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label)
            .relative()
            .flex_none()
            .overflow_hidden()
            .rounded(px(t.radius))
            .bg(t.tint.color(0.03))
            .shadow(vec![css_shadow(
                t.tint.color(0.08),
                0.0,
                0.0,
                0.0,
                1.0,
                true,
            )]);
        root.style().refine(&self.style);
        let (width, height) = (self.width, self.height);
        root = match self.scale {
            Scale::By(k) => root.w(px(width * k)).h(px(height * k)),
            Scale::Fit => root.w_full().aspect_ratio(width / height),
        };
        let labels = self.items.iter();
        let labels = labels.map(|item| (item.id.clone(), item.label.clone()));
        let labels: HashMap<_, _> = labels.collect();
        let (scale, items) = (self.scale, self.items);
        let board = Board {
            k: 1.0,
            surface: Surface {
                width,
                height,
                min: self.min,
            },
            snap: self.snap,
            grid: self.grid,
            rects: self.rects.into(),
            selected: self.selected.into(),
            labels,
            on_items: self.on_items,
            on_items_end: self.on_items_end,
            on_selected: self.on_selected,
            held,
        };
        root.child(
            container_query(move |size, window, cx| {
                let k = match scale {
                    Scale::By(k) => k,
                    Scale::Fit => f32::from(size.width) / width,
                };
                let board = Rc::new(Board { k, ..board });
                board.shown(items, window, cx)
            })
            .absolute()
            .inset_0(),
        )
        // What has just been done, for a screen reader.
        .when(!said.is_empty(), |root| {
            root.child(
                div()
                    .id("said")
                    .role(Role::Label)
                    .aria_live(Live::Assertive)
                    .aria_label(said)
                    .absolute()
                    .size_0(),
            )
        })
    }
}

impl Board {
    fn shown(self: Rc<Self>, items: Vec<CanvasItem>, window: &mut Window, cx: &mut App) -> Div {
        let t = cx.theme().tokens;
        let mut focused = None;
        let mut handles = None;
        let lone = match &*self.selected {
            [id] => self.find(id).filter(|rect| !rect.locked).cloned(),
            _ => None,
        };
        let mut layer = div().relative().size_full();
        for item in items {
            let Some(rect) = self.find(&item.id).cloned() else {
                continue;
            };
            let id = ElementId::from(item.id.clone());
            let (focus, focus_visible) = control_focus(&id, window, cx);
            if focus.is_focused(window) {
                focused = Some(item.id.clone());
            }
            if lone.as_ref().is_some_and(|lone| lone.id == rect.id) {
                handles = Some(self.handles(&rect, &item.style, focus.clone(), &t, window));
            }
            layer = layer.child(self.item(item, rect, focus, focus_visible, &t, window, cx));
        }
        self.follow_focus(focused, window, cx);
        // Over every item, and outside each one's own clip.
        let layer = layer.children(handles);
        let (sweeps, listens, escapes) = (self.clone(), self.clone(), self.clone());
        div()
            .size_full()
            .on_mouse_down(MouseButton::Left, move |event, window, _| {
                sweeps.sweep(event, window)
            })
            .capture_key_down(move |event, window, cx| escapes.escape(event, window, cx))
            .child(zoomed(self.k, layer).absolute().inset_0())
            .child(
                canvas(
                    move |bounds, _, _| {
                        listens.held.borrow_mut().origin = bounds.origin;
                        listens
                    },
                    |_, listens, window, _| listens.listen(window),
                )
                .absolute()
                .inset_0(),
            )
            .child(self.overlay(&t))
    }

    #[allow(clippy::too_many_arguments)]
    fn item(
        self: &Rc<Self>,
        item: CanvasItem,
        rect: CanvasItemRect,
        focus: FocusHandle,
        focus_visible: bool,
        t: &Tokens,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let on = self.selected.contains(&rect.id);
        let group = SharedString::from(format!("canvas-item-{}", item.id));
        // Its outline, a unit of the screen off it.
        let outline = |width: f32, color: Hsla| {
            let radius = item.style.corner_radii.top_left;
            let radius = radius.map_or(px(0.0), |r| r.to_pixels(window.rem_size()));
            let out = px((1.0 + width) / self.k);
            div()
                .absolute()
                .top(-out)
                .left(-out)
                .right(-out)
                .bottom(-out)
                .border(px(width / self.k))
                .border_color(color)
                .when(radius > px(0.0), |outline| outline.rounded(radius + out))
        };
        let outline = if focus_visible {
            outline(2.0, t.ring.color(0.7))
        } else if on {
            outline(2.0, t.primary.color(0.8))
        } else {
            outline(1.0, gpui::transparent_black()).group_hover(group.clone(), {
                let color = t.tint.color(0.35);
                move |outline| outline.border_color(color)
            })
        };
        let mut content = div().size_full();
        content.style().refine(&item.style);
        let locked = rect.locked;
        let (presses, keys) = (self.clone(), self.clone());
        let (pressed, own) = (rect.id.clone(), rect.id.clone());
        let held = focus.clone();
        div()
            .id(item.id)
            .group(group)
            .role(Role::Group)
            .aria_role_description(if locked {
                "locked item"
            } else {
                "movable item"
            })
            .aria_label(item.label)
            .when(!locked, |shown| {
                let help = cx.locale().messages.canvas_help();
                shown
                    .aria_description(help)
                    .cursor(CursorStyle::Move)
                    .drag_by_touch()
            })
            .track_focus(&focus)
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.w))
            .h(px(rect.h))
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                if locked {
                    // Left to the surface under it.
                    window.prevent_default();
                } else if window.default_prevented() {
                    presses.held.borrow_mut().taken = true;
                } else {
                    cx.stop_propagation();
                    presses.grab(&pressed, None, &held, event, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                if focus.is_focused(window) {
                    keys.key(&own, event, window, cx);
                }
            })
            .child(content.children(item.children))
            .child(outline)
    }

    /// The handles of the one selected, on its padding box as they would be inside it.
    fn handles(
        self: &Rc<Self>,
        rect: &CanvasItemRect,
        style: &StyleRefinement,
        focus: FocusHandle,
        t: &Tokens,
        window: &Window,
    ) -> Div {
        let k = self.k;
        let edge = |width: Option<AbsoluteLength>| {
            width.map_or(0.0, |w| f32::from(w.to_pixels(window.rem_size())))
        };
        let widths = &style.border_widths;
        let (left, top) = (edge(widths.left), edge(widths.top));
        let (w, h) = (
            rect.w - left - edge(widths.right),
            rect.h - top - edge(widths.bottom),
        );
        // A bigger target than the dot shows.
        let (dot, more) = (10.0 / k, 6.0 / k);
        let handles = Handle::ALL.into_iter().enumerate().map(|(i, handle)| {
            let along = |way: i8, length: f32| (f32::from(way) + 1.0) / 2.0 * length;
            let board = self.clone();
            let (id, focus) = (rect.id.clone(), focus.clone());
            div()
                .id(("handle", i))
                .absolute()
                .left(px(along(handle.x, w) - dot / 2.0 - more))
                .top(px(along(handle.y, h) - dot / 2.0 - more))
                .p(px(more))
                .occlude()
                .drag_by_touch()
                .cursor(match (handle.x, handle.y) {
                    (0, _) => CursorStyle::ResizeUpDown,
                    (_, 0) => CursorStyle::ResizeLeftRight,
                    (x, y) if x == y => CursorStyle::ResizeUpLeftDownRight,
                    _ => CursorStyle::ResizeUpRightDownLeft,
                })
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    cx.stop_propagation();
                    board.grab(&id, Some(handle), &focus, event, window, cx);
                })
                .child(
                    div()
                        .size(px(dot))
                        .rounded_full()
                        .border(px(2.0 / k))
                        .border_color(t.primary.color(1.0))
                        .bg(t.foreground.color(1.0))
                        .shadow(vec![css_shadow(
                            t.glow.color(0.6),
                            0.0,
                            0.0,
                            8.0,
                            0.0,
                            false,
                        )]),
                )
        });
        div()
            .absolute()
            .left(px(rect.x + left))
            .top(px(rect.y + top))
            .w(px(w))
            .h(px(h))
            .children(handles)
    }

    /// What's shown while dragging, in the screen's units: the grid's dots, the lines snapped to,
    /// the selecting box, and what the item's place or size has come to.
    fn overlay(&self, t: &Tokens) -> Div {
        let k = self.k;
        let held = self.held.borrow();
        let dots = held.dragging().then_some(self.grid).flatten();
        let dots = dots.map(|grid| grid * k).filter(|dots| *dots >= 6.0);
        let dot = t.tint.color(0.22);
        let glow = |alpha, y, blur, spread| {
            vec![css_shadow(t.glow.color(alpha), 0.0, y, blur, spread, false)]
        };
        let primary = t.primary.color(1.0);
        let guides = held.guides.iter().map(|guide| {
            let line = div()
                .absolute()
                .bg(primary)
                .shadow(glow(0.8, 0.0, 6.0, 0.0));
            match guide {
                Guide::X(at) => line.left(px(at * k)).top_0().bottom_0().w(px(1.0)),
                Guide::Y(at) => line.top(px(at * k)).left_0().right_0().h(px(1.0)),
            }
        });
        let marquee = held.marquee().map(|area| {
            div()
                .absolute()
                .left(px(area.x * k))
                .top(px(area.y * k))
                .w(px(area.w * k))
                .h(px(area.h * k))
                .rounded(px(t.radius - 4.0))
                .border_1()
                .border_color(t.primary.color(0.6))
                .bg(t.primary.color(0.1))
        });
        let readout = held.readout.clone().map(|(area, text)| {
            // Under the box, or over it near the bottom; kept inside the surface.
            let (width, height) = (self.surface.width * k, self.surface.height * k);
            let x = ((area.x + area.w / 2.0) * k).max(28.0).min(width - 28.0);
            let under = area.bottom() * k;
            let y = if under + 26.0 > height {
                (area.y * k - 26.0).max(4.0)
            } else {
                under + 6.0
            };
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .flex_none()
                        .px_1p5()
                        .py_0p5()
                        .rounded(px(t.radius - 2.0))
                        .bg(primary)
                        .text_color(t.primary_foreground.color(1.0))
                        .text_size(px(11.0))
                        .line_height(px(16.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .whitespace_nowrap()
                        .shadow(glow(0.7, 4.0, 14.0, -4.0))
                        .child(text),
                )
        });
        div()
            .absolute()
            .inset_0()
            .children(dots.map(|every| {
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_dots(bounds, every, dot, window),
                )
                .absolute()
                .inset_0()
            }))
            .children(guides)
            .children(marquee)
            .children(readout)
    }
}

fn paint_dots(bounds: Bounds<Pixels>, every: f32, color: Hsla, window: &mut Window) {
    let count = |length: Pixels| (f32::from(length) / every).ceil() as usize + 1;
    window.paint_layer(|window| {
        for row in 0..count(bounds.size.height) {
            for column in 0..count(bounds.size.width) {
                let at = point(
                    px(column as f32 * every - 1.0),
                    px(row as f32 * every - 1.0),
                );
                let dot = Bounds::new(bounds.origin + at, size(px(2.0), px(2.0)));
                window.paint_quad(fill(dot, color));
            }
        }
    });
}
