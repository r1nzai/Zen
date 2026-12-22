//! Things in a row that slide over when one goes, which fades out where it was: FilterBar's
//! useSlide.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayerEffects, LayoutId, Painted, Pixels, Point, Size, Window, point, px, size,
};

use crate::ease;

const MOVE_MS: f32 = 260.0;
const LEAVE_MS: f32 = 120.0;
const REAPPEAR_MS: f32 = 200.0;

#[derive(Default)]
struct Board {
    origin: Point<Pixels>,
    seen: HashMap<ElementId, Seen>,
    moving: HashMap<ElementId, Moving>,
    leaving: Vec<(Seen, Instant)>,
}

#[derive(Clone)]
struct Seen {
    /// From the row's own corner.
    at: Point<Pixels>,
    size: Size<Pixels>,
    painted: Option<Painted>,
}

struct Moving {
    from: Pixels,
    /// To another line: it reappears there, rather than sliding through the others.
    across: bool,
    start: Instant,
}

/// Wraps a row's children, known by their ids, to be put in it in their order.
#[derive(Clone)]
pub(crate) struct Moves(Rc<RefCell<Board>>);

impl Moves {
    pub fn new(
        id: &ElementId,
        items: Vec<(ElementId, AnyElement)>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let board = window
            .use_keyed_state((id.clone(), "moves"), cx, |_, _| {
                Moves(Rc::new(RefCell::new(Board::default())))
            })
            .read(cx)
            .clone();
        let now = cx.background_executor().now();
        // The last one takes the row with it.
        let still = cx.reduce_motion() || items.is_empty();
        let mut left = false;
        {
            let mut board = board.0.borrow_mut();
            let gone: Vec<_> = board
                .seen
                .keys()
                .filter(|id| !items.iter().any(|(item, _)| item == *id))
                .cloned()
                .collect();
            for id in gone {
                board.moving.remove(&id);
                if let Some(seen) = board.seen.remove(&id)
                    && !still
                {
                    left = true;
                    board.leaving.push((seen, now));
                }
            }
        }
        let start = now + Duration::from_millis(if left { LEAVE_MS as u64 } else { 0 });
        let mut parts = vec![
            Part {
                board: board.clone(),
                kind: Kind::Start,
            }
            .into_any_element(),
        ];
        parts.extend(items.into_iter().map(|(id, child)| {
            Part {
                board: board.clone(),
                kind: Kind::Item {
                    id,
                    child,
                    start: (!still).then_some(start),
                },
            }
            .into_any_element()
        }));
        parts
    }
}

struct Part {
    board: Moves,
    kind: Kind,
}

enum Kind {
    /// The row's corner, and what's leaving it.
    Start,
    Item {
        id: ElementId,
        child: AnyElement,
        start: Option<Instant>,
    },
}

impl Element for Part {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = match &mut self.kind {
            Kind::Start => {
                let style = gpui::Style {
                    position: gpui::Position::Absolute,
                    inset: gpui::Edges::all(px(0.0).into()),
                    ..Default::default()
                };
                window.request_layout(style, [], cx)
            }
            Kind::Item { child, .. } => child.request_layout(window, cx),
        };
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        match &mut self.kind {
            Kind::Start => self.board.0.borrow_mut().origin = bounds.origin,
            Kind::Item { id, child, start } => {
                {
                    let mut board = self.board.0.borrow_mut();
                    let at = bounds.origin - board.origin;
                    let was = board.seen.get(id).map(|seen| seen.at);
                    if let (Some(was), Some(start)) = (was, *start)
                        && (was.x - at.x).abs() + (was.y - at.y).abs() > px(0.5)
                    {
                        let moving = Moving {
                            from: was.x - at.x,
                            across: (was.y - at.y).abs() > px(0.5),
                            start,
                        };
                        board.moving.insert(id.clone(), moving);
                    }
                    let seen = Seen {
                        at,
                        size: bounds.size,
                        painted: None,
                    };
                    board.seen.insert(id.clone(), seen);
                }
                child.prepaint(window, cx);
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let now = cx.background_executor().now();
        let since = |start: Instant| now.saturating_duration_since(start).as_secs_f32() * 1000.0;
        match &mut self.kind {
            Kind::Start => {
                let mut leaving = std::mem::take(&mut self.board.0.borrow_mut().leaving);
                leaving.retain_mut(|(seen, start)| {
                    let t = since(*start) / LEAVE_MS;
                    let Some(painted) = seen.painted.take().filter(|_| t < 1.0) else {
                        return false;
                    };
                    let t = ease::css_in()(t);
                    let effects = LayerEffects {
                        opacity: 1.0 - t,
                        scale: size(1.0 - 0.1 * t, 1.0 - 0.1 * t),
                        origin: Bounds::new(bounds.origin + seen.at, seen.size).center(),
                        ..LayerEffects::default()
                    };
                    window.paint_effects(effects, |window| {
                        seen.painted = window.paint_again(&painted);
                    });
                    window.request_animation_frame();
                    true
                });
                self.board.0.borrow_mut().leaving = leaving;
            }
            Kind::Item { id, child, .. } => {
                let effects = {
                    let mut board = self.board.0.borrow_mut();
                    let effects = board.moving.get(id).and_then(|m| m.at(now));
                    if effects.is_none() {
                        board.moving.remove(id);
                    }
                    effects
                };
                let mut painted = None;
                let mut paint = |window: &mut Window| {
                    painted = Some(window.record_painted(|window| child.paint(window, cx)));
                };
                match effects {
                    Some(effects) => {
                        window.request_animation_frame();
                        window.paint_effects(effects, paint);
                    }
                    None => paint(window),
                }
                if let Some(seen) = self.board.0.borrow_mut().seen.get_mut(id) {
                    seen.painted = painted;
                }
            }
        }
    }
}

impl Moving {
    fn at(&self, now: Instant) -> Option<LayerEffects> {
        let ms = |delay: f32| {
            let start = self.start + Duration::from_secs_f32(delay / 1000.0);
            now.saturating_duration_since(start).as_secs_f32() * 1000.0
        };
        let ease = ease::out_soft();
        if self.across {
            let t = ms(MOVE_MS * 0.6) / REAPPEAR_MS;
            return (t < 1.0).then(|| LayerEffects {
                opacity: ease(t),
                translate: point(px(0.0), px(3.0 * (1.0 - ease(t)))),
                ..LayerEffects::default()
            });
        }
        let t = ms(0.0) / MOVE_MS;
        (t < 1.0).then(|| LayerEffects {
            translate: point(self.from * (1.0 - ease(t)), px(0.0)),
            ..LayerEffects::default()
        })
    }
}
