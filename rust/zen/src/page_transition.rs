//! One page giving way to another.

use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayerEffects, LayoutId, Painted, Pixels, SharedString, StyleRefinement, Window, div, point,
    prelude::*, px,
};

use crate::{ease, macros::styled_parent};

const LEAVE_MS: f32 = 160.0;
const ENTER_MS: f32 = 340.0;
const ENTER_DELAY_MS: f32 = 60.0;

/// The page's content, which changes between pages: when `page` changes, the old one fades out
/// as the new one rises in, while everything outside (header, nav) stays still.
#[derive(IntoElement)]
pub struct PageTransition {
    id: ElementId,
    page: SharedString,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl PageTransition {
    /// `page` is which page it shows, e.g. its path.
    pub fn new(id: impl Into<ElementId>, page: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            page: page.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

styled_parent!(PageTransition);

impl RenderOnce for PageTransition {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut page = div();
        page.style().refine(&self.style);
        Pages {
            id: self.id,
            page: self.page,
            content: page.children(self.children).into_any_element(),
        }
    }
}

struct Pages {
    id: ElementId,
    page: SharedString,
    content: AnyElement,
}

#[derive(Default)]
struct State {
    page: SharedString,
    shown: Option<Painted>,
    leaving: Option<Painted>,
    since: Option<Instant>,
}

impl Element for Pages {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        // Its own id, so that nothing in one page is taken for a part of the other.
        let page = ElementId::from(self.page.clone());
        let id = window.with_id(page, |window| self.content.request_layout(window, cx));
        (id, ())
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
        let page = ElementId::from(self.page.clone());
        window.with_id(page, |window| self.content.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(id) = id else { return };
        let now = cx.background_executor().now();
        let mut state = window.with_element_state(id, |state: Option<State>, _| {
            let state = state.unwrap_or_else(|| State {
                page: self.page.clone(),
                ..State::default()
            });
            (state, State::default())
        });
        if state.page != self.page {
            state.page = self.page.clone();
            state.leaving = state.shown.take();
            state.since = (!cx.reduce_motion()).then_some(now);
        }
        let ms = state.since.map_or(f32::MAX, |since| {
            now.saturating_duration_since(since).as_secs_f32() * 1000.0
        });
        if ms >= ENTER_DELAY_MS + ENTER_MS {
            state.since = None;
        } else {
            window.request_animation_frame();
        }
        state.leaving = state.leaving.filter(|_| ms < LEAVE_MS).and_then(|old| {
            let t = ease::css_in()(ms / LEAVE_MS);
            let effects = LayerEffects {
                opacity: 1.0 - t,
                translate: point(px(0.0), px(-6.0 * t)),
                ..LayerEffects::default()
            };
            let mut again = None;
            window.paint_effects(effects, |window| again = window.paint_again(&old));
            again
        });
        let page = ElementId::from(self.page.clone());
        let mut shown = None;
        let paint = |window: &mut Window| {
            shown = Some(window.record_painted(|window| {
                window.with_id(page, |window| self.content.paint(window, cx))
            }))
        };
        if state.since.is_some() {
            let t = ease::out_soft()(((ms - ENTER_DELAY_MS) / ENTER_MS).max(0.0));
            let effects = LayerEffects {
                opacity: t,
                translate: point(px(0.0), px(12.0 * (1.0 - t))),
                ..LayerEffects::default()
            };
            window.paint_effects(effects, paint);
        } else {
            paint(window);
        }
        state.shown = shown;
        window.with_element_state(id, |_: Option<State>, _| ((), state));
    }
}
