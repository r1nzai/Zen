//! What pressing, dragging and typing do to a canvas.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    App, DispatchPhase, FocusHandle, KeyDownEvent, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Window,
};

use super::{
    CanvasItemRect, OnItems, OnItemsEnd, OnSelected,
    geometry::{Guide, Handle, Rect, Snap, Surface, around, moved, resized},
};
use crate::ActiveLocale;

/// How far (screen px) a press moves before it's a drag, so a click with a shaky hand moves
/// nothing.
const SLOP: f32 = 3.0;

/// A canvas as last drawn.
pub(super) struct Board {
    /// How much larger than its design it's shown.
    pub k: f32,
    pub surface: Surface,
    pub snap: f32,
    pub grid: Option<f32>,
    pub rects: Rc<[CanvasItemRect]>,
    pub selected: Rc<[SharedString]>,
    pub labels: HashMap<SharedString, SharedString>,
    pub on_items: Option<OnItems>,
    pub on_items_end: Option<OnItemsEnd>,
    pub on_selected: Option<OnSelected>,
    pub held: Rc<RefCell<Held>>,
}

/// What's going on with a canvas, kept from frame to frame.
#[derive(Default)]
pub(super) struct Held {
    press: Option<Press>,
    /// The canvas's corner in the window.
    pub origin: Point<Pixels>,
    /// The item with the focus, as last seen.
    focused: Option<SharedString>,
    /// Something in an item took the press being heard.
    pub taken: bool,
    pub guides: Vec<Guide>,
    pub readout: Option<(Rect, SharedString)>,
    pub said: SharedString,
}

impl Held {
    pub fn dragging(&self) -> bool {
        matches!(&self.press, Some(press) if press.started && matches!(press.on, On::Items(_)))
    }

    pub fn marquee(&self) -> Option<Rect> {
        match &self.press {
            Some(press) if press.started => match &press.on {
                On::Surface(sweep) => Some(sweep.area),
                On::Items(_) => None,
            },
            _ => None,
        }
    }
}

struct Press {
    /// In the window.
    from: Point<Pixels>,
    started: bool,
    on: On,
}

enum On {
    Items(Grab),
    Surface(Sweep),
}

/// Items being moved, or one being resized by a handle.
#[derive(Clone)]
struct Grab {
    handle: Option<Handle>,
    starts: Vec<CanvasItemRect>,
    before: Rc<[CanvasItemRect]>,
    /// The name of what's moved.
    who: SharedString,
    next: Vec<CanvasItemRect>,
    end: Rect,
}

/// A box being drawn on empty space.
#[derive(Clone)]
struct Sweep {
    from: (f32, f32),
    area: Rect,
    /// Already selected, and kept so.
    base: Vec<SharedString>,
    last: Vec<SharedString>,
}

fn additive(held: &Modifiers) -> bool {
    held.shift || held.control || held.platform
}

impl Board {
    pub fn find(&self, id: &str) -> Option<&CanvasItemRect> {
        self.rects.iter().find(|rect| rect.id == id)
    }

    fn select(&self, ids: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if ids[..] != self.selected[..]
            && let Some(handler) = &self.on_selected
        {
            handler(&ids, window, cx);
        }
    }

    fn change(&self, next: &[CanvasItemRect], window: &mut Window, cx: &mut App) {
        if let Some(handler) = &self.on_items {
            handler(next, window, cx);
        }
    }

    fn end(
        &self,
        next: &[CanvasItemRect],
        before: &[CanvasItemRect],
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(handler) = &self.on_items_end {
            handler(next, before, window, cx);
        }
    }

    fn say(&self, words: impl Into<SharedString>) {
        self.held.borrow_mut().said = words.into();
    }

    fn tell(&self, who: &str, before: Rect, after: Rect, cx: &App) {
        let m = &cx.locale().messages;
        if (after.w, after.h) != (before.w, before.h) {
            self.say(m.resized(who, after.w as i64, after.h as i64));
        } else if (after.x, after.y) != (before.x, before.y) {
            self.say(m.moved(who, after.x as i64, after.y as i64));
        }
    }

    fn name(&self, starts: &[CanvasItemRect], id: &str) -> SharedString {
        match starts {
            [only] if only.id == id => self.labels.get(id).cloned().unwrap_or_default(),
            _ => format!("{} items", starts.len()).into(),
        }
    }

    fn snap(&self, moving: &[CanvasItemRect]) -> Snap {
        let still = |rect: &&CanvasItemRect| moving.iter().all(|m| m.id != rect.id);
        Snap {
            others: self
                .rects
                .iter()
                .filter(still)
                .map(CanvasItemRect::rect)
                .collect(),
            reach: self.snap / self.k,
            grid: self.grid,
        }
    }

    /// `starts` moved together, and the box around them.
    fn moved(
        &self,
        starts: &[CanvasItemRect],
        by: (f32, f32),
        snap: &Snap,
    ) -> (Vec<CanvasItemRect>, Rect, Vec<Guide>) {
        let all = around(starts.iter().map(CanvasItemRect::rect));
        let (to, guides) = moved(all, by, self.surface, snap);
        let (dx, dy) = (to.x - all.x, to.y - all.y);
        let shifted = starts.iter().map(|start| CanvasItemRect {
            x: start.x + dx,
            y: start.y + dy,
            ..start.clone()
        });
        (shifted.collect(), to, guides)
    }

    /// Every item, those `changed` where they are now.
    fn with(&self, changed: &[CanvasItemRect]) -> Vec<CanvasItemRect> {
        let place = |rect: &CanvasItemRect| {
            let now = changed.iter().find(|c| c.id == rect.id);
            now.map_or_else(|| rect.clone(), |now| rect.at(now.rect()))
        };
        self.rects.iter().map(place).collect()
    }

    fn unlocked<'a>(
        &'a self,
        ids: impl IntoIterator<Item = &'a SharedString>,
    ) -> Vec<CanvasItemRect> {
        let rects = ids.into_iter().filter_map(|id| self.find(id));
        rects.filter(|rect| !rect.locked).cloned().collect()
    }

    /// An item, or a handle of it, pressed.
    pub fn grab(
        &self,
        id: &SharedString,
        handle: Option<Handle>,
        focus: &FocusHandle,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(item) = self.find(id) else {
            return;
        };
        let selected = self.selected.contains(id);
        let ids: Vec<SharedString> = if handle.is_some() {
            vec![id.clone()]
        } else if additive(&event.modifiers) {
            let kept = self.selected.iter().filter(|s| *s != id).cloned();
            kept.chain((!selected).then(|| id.clone())).collect()
        } else if selected {
            self.selected.to_vec()
        } else {
            vec![id.clone()]
        };
        // Focused too, so the arrows work next; it has been seen to, so it isn't selected again.
        self.held.borrow_mut().focused = Some(id.clone());
        focus.focus(window, cx);
        let starts = match handle {
            Some(_) => vec![item.clone()],
            None => self.unlocked(&ids),
        };
        if ids.contains(id) && !starts.is_empty() {
            self.held.borrow_mut().press = Some(Press {
                from: event.position * self.k,
                started: false,
                on: On::Items(Grab {
                    handle,
                    who: self.name(&starts, id),
                    end: around(starts.iter().map(CanvasItemRect::rect)),
                    starts,
                    before: self.rects.clone(),
                    next: self.rects.to_vec(),
                }),
            });
        }
        self.select(ids, window, cx);
        window.refresh();
    }

    /// Empty space, or something locked, pressed: a box that selects what it touches, or, let go
    /// without dragging, nothing selected.
    pub fn sweep(&self, event: &MouseDownEvent, window: &mut Window) {
        let mut held = self.held.borrow_mut();
        if std::mem::take(&mut held.taken) {
            return;
        }
        let from = self.at(event.position, held.origin);
        held.press = Some(Press {
            from: event.position,
            started: false,
            on: On::Surface(Sweep {
                from,
                area: Rect::default(),
                base: match additive(&event.modifiers) {
                    true => self.selected.to_vec(),
                    false => Vec::new(),
                },
                last: self.selected.to_vec(),
            }),
        });
        window.refresh();
    }

    /// Where `position`, in the window, is on the surface.
    fn at(&self, position: Point<Pixels>, origin: Point<Pixels>) -> (f32, f32) {
        let at = (position - origin).map(|v| f32::from(v) / self.k);
        (
            at.x.max(0.0).min(self.surface.width),
            at.y.max(0.0).min(self.surface.height),
        )
    }

    /// Follows a press from here on. Call it while painting.
    pub fn listen(self: Rc<Self>, window: &mut Window) {
        let board = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            if event.pressed_button == Some(MouseButton::Left) {
                board.drag(event, window, cx);
            } else {
                // Taken by the system, or let go where it wasn't heard.
                board.finish(false, window, cx);
            }
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                self.finish(true, window, cx);
            }
        });
    }

    /// Escape, heard before what's in the canvas or around it: it puts back what's being dragged.
    pub fn escape(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let grabbed =
            matches!(&self.held.borrow().press, Some(press) if matches!(press.on, On::Items(_)));
        if event.keystroke.key == "escape" && grabbed {
            cx.stop_propagation();
            self.finish(false, window, cx);
        }
    }

    fn drag(&self, event: &MouseMoveEvent, window: &mut Window, cx: &mut App) {
        let mut held = self.held.borrow_mut();
        let origin = held.origin;
        let Some(press) = &mut held.press else {
            return;
        };
        let by = event.position - press.from;
        if !press.started && by.magnitude() < f64::from(SLOP) {
            return;
        }
        press.started = true;
        window.refresh();
        match &mut press.on {
            On::Items(grab) => {
                let by = by.map(|v| f32::from(v) / self.k);
                let by = (by.x, by.y);
                let snap = self.snap(&grab.starts);
                let (changed, all, guides) = match grab.handle {
                    Some(handle) => {
                        let start = &grab.starts[0];
                        let keep = event.modifiers.shift;
                        let (to, guides) =
                            resized(start.rect(), handle, by, self.surface, keep, &snap);
                        (vec![start.at(to)], to, guides)
                    }
                    None => self.moved(&grab.starts, by, &snap),
                };
                let next = self.with(&changed);
                let readout = match grab.handle {
                    Some(_) => format!("{} × {}", all.w, all.h),
                    None => format!("{}, {}", all.x, all.y),
                };
                (grab.end, grab.next) = (all, next.clone());
                held.guides = guides;
                held.readout = Some((all, readout.into()));
                drop(held);
                self.change(&next, window, cx);
            }
            On::Surface(sweep) => {
                let to = self.at(event.position, origin);
                let from = sweep.from;
                sweep.area = Rect {
                    x: from.0.min(to.0),
                    y: from.1.min(to.1),
                    w: (to.0 - from.0).abs(),
                    h: (to.1 - from.1).abs(),
                };
                let mut ids = sweep.base.clone();
                for rect in self.rects.iter().filter(|rect| !rect.locked) {
                    if rect.rect().intersects(sweep.area) && !ids.contains(&rect.id) {
                        ids.push(rect.id.clone());
                    }
                }
                if ids != sweep.last {
                    sweep.last = ids.clone();
                    drop(held);
                    self.select(ids, window, cx);
                }
            }
        }
    }

    /// The press let go, or, not `made`, called off.
    fn finish(&self, made: bool, window: &mut Window, cx: &mut App) {
        let press = {
            let mut held = self.held.borrow_mut();
            held.guides.clear();
            held.readout = None;
            held.press.take()
        };
        let Some(press) = press else {
            return;
        };
        window.refresh();
        match press.on {
            On::Items(_) if !press.started => {}
            On::Items(grab) if made => {
                self.end(&grab.next, &grab.before, window, cx);
                let start = around(grab.starts.iter().map(CanvasItemRect::rect));
                self.tell(&grab.who, start, grab.end, cx);
            }
            On::Items(grab) => {
                self.change(&grab.before, window, cx);
                self.say(cx.locale().messages.put_back(&grab.who, None));
            }
            On::Surface(_) if !made => {}
            On::Surface(sweep) if press.started => {
                self.say(cx.locale().messages.selected(sweep.last.len() as i64));
            }
            On::Surface(sweep) if sweep.base.is_empty() => self.select(Vec::new(), window, cx),
            On::Surface(_) => {}
        }
    }

    /// A key pressed on the item `id`.
    pub fn key(&self, id: &SharedString, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let Some(item) = self.find(id) else {
            return;
        };
        let held = event.keystroke.modifiers;
        let way = match event.keystroke.key.as_str() {
            "escape" if !self.selected.is_empty() => {
                cx.stop_propagation();
                return self.select(Vec::new(), window, cx);
            }
            "a" if held.control || held.platform => {
                cx.stop_propagation();
                let all = self.unlocked(self.rects.iter().map(|rect| &rect.id));
                self.say(cx.locale().messages.selected(all.len() as i64));
                window.refresh();
                return self.select(all.into_iter().map(|r| r.id).collect(), window, cx);
            }
            "left" => (-1.0, 0.0),
            "right" => (1.0, 0.0),
            "up" => (0.0, -1.0),
            "down" => (0.0, 1.0),
            _ => return,
        };
        cx.stop_propagation();
        let step = if held.shift { 10.0 } else { 1.0 };
        let by = (way.0 * step, way.1 * step);
        let group = match self.selected.contains(id) {
            true => self.unlocked(self.selected.iter()),
            false => self.unlocked([id]),
        };
        let starts: Vec<_> = match held.alt {
            true => group.into_iter().filter(|rect| rect.id == *id).collect(),
            false => group,
        };
        if starts.is_empty() {
            return;
        }
        let changed = if held.alt {
            let start = item.rect();
            let (to, _) = resized(
                start,
                Handle::CORNER,
                by,
                self.surface,
                false,
                &Snap::default(),
            );
            vec![item.at(to)]
        } else {
            self.moved(&starts, by, &Snap::default()).0
        };
        if changed == starts {
            return;
        }
        let next = self.with(&changed);
        let all = |rects: &[CanvasItemRect]| around(rects.iter().map(CanvasItemRect::rect));
        self.tell(&self.name(&starts, id), all(&starts), all(&changed), cx);
        self.change(&next, window, cx);
        self.end(&next, &self.rects, window, cx);
        window.refresh();
    }

    /// Selects the item that has just been reached from the keyboard.
    pub fn follow_focus(
        self: &Rc<Self>,
        focused: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut held = self.held.borrow_mut();
        if held.focused == focused {
            return;
        }
        held.focused = focused.clone();
        if let Some(id) = focused
            && !self.selected.contains(&id)
        {
            let board = self.clone();
            window.defer(cx, move |window, cx| board.select(vec![id], window, cx));
        }
    }
}
