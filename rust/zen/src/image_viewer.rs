use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, ImageSource,
    InspectorElementId, IntoElement, LayerEffects, LayerTilt, LayoutId, Pixels, Radians,
    RenderOnce, Role, SharedString, Size, Stateful, StyleRefinement, Styled, Window, div, img,
    prelude::*, px, size,
};

use crate::{
    ActiveLocale, ActiveTheme, Button, ButtonSize, ButtonVariant, Spinner, animated_value, ease,
    popup::{Modal, ModalPlace, OnOpen, Popup},
};

/// A picture shown large over the page, as a music app opens album art: centred at its own size,
/// at most 640px and inside the window, over the page dimmed and gone grey, with Close under it. A
/// click anywhere, Close or Escape asks to close it: `open` is yours, from `on_open_change`. Under
/// the pointer the picture leans away from it, as if pressed there. While it loads a muted square
/// holds its place, a spinner in it; if it can't be had, the `fallback` is shown, or the square
/// stays.
#[derive(IntoElement)]
pub struct ImageViewer {
    id: ElementId,
    open: bool,
    on_open_change: Option<OnOpen>,
    src: ImageSource,
    fallback: Option<ImageSource>,
    alt: SharedString,
    style: StyleRefinement,
}

impl ImageViewer {
    /// `src` is the picture at full size, not the thumbnail that opened it; `alt` says what it
    /// shows, and names the viewer.
    pub fn new(
        id: impl Into<ElementId>,
        open: bool,
        src: impl Into<ImageSource>,
        alt: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            open,
            on_open_change: None,
            src: src.into(),
            fallback: None,
            alt: alt.into(),
            style: StyleRefinement::default(),
        }
    }

    /// Asked to close: set `open` from it.
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    /// Shown if `src` can't be had: a smaller copy already at hand, say.
    pub fn fallback(mut self, src: impl Into<ImageSource>) -> Self {
        self.fallback = Some(src.into());
        self
    }
}

impl Styled for ImageViewer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How far the picture leans at its edges under the pointer, in degrees.
const TILT: f32 = 6.0;
const MOST: f32 = 640.0;
const HOLDS: f32 = 320.0;

/// A picture's size shown whole within `most`, never larger than its own.
fn fitted(own: Size<f32>, most: Size<f32>) -> Size<f32> {
    let k = (most.width / own.width)
        .min(most.height / own.height)
        .min(1.0);
    size(own.width * k, own.height * k)
}

impl RenderOnce for ImageViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, open, ask) = (self.id.clone(), self.open, self.on_open_change.clone());
        Modal::new(
            &id,
            open,
            ModalPlace::Viewer,
            true,
            ask,
            window,
            cx,
            move |view, window, cx| self.panel(view, window, cx),
        )
    }
}

impl ImageViewer {
    fn panel(self, view: Size<Pixels>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let t = cx.theme().tokens;
        let id = self.id;
        let room = size(f32::from(view.width) - 32.0, f32::from(view.height) - 112.0);
        let mut loading = false;
        let mut found = None;
        for src in [Some(self.src), self.fallback].into_iter().flatten() {
            match src.load(window, cx) {
                Some(Ok(image)) => {
                    found = Some((src, image));
                    break;
                }
                Some(Err(_)) => {}
                None => {
                    loading = true;
                    break;
                }
            }
        }
        let radius = px(t.radius + 2.0);
        let picture = match found {
            Some((src, image)) => {
                let own = image.size(0).map(|side| side.0 as f32);
                let most = size(room.width.min(MOST), room.height.min(MOST));
                let shown = fitted(own, most).map(px);
                let lean = window.use_keyed_state((id.clone(), "lean"), cx, |_, _| (0.0, 0.0));
                let (x, y) = *lean.read(cx);
                let mut ease = |axis: &'static str, to: f32| {
                    let id = (id.clone(), axis);
                    animated_value(id, 0.0, to, 200, ease::out_soft(), window, cx)
                };
                let (x, y) = (ease("x", x), ease("y", y));
                let area = window
                    .use_keyed_state((id.clone(), "area"), cx, |_, _| Bounds::<Pixels>::default());
                let (known, leave) = (area.clone(), lean.clone());
                let picture = div()
                    .id((id.clone(), "picture"))
                    .role(Role::Image)
                    .aria_label(self.alt.clone())
                    .size_full()
                    .rounded(radius)
                    .shadow(vec![t.glass_shadow.to_gpui()])
                    .child(img(src).size_full().rounded(radius))
                    .on_mouse_move(move |event, window, cx| {
                        if cx.reduce_motion() {
                            return;
                        }
                        // From -1 to 1 across it: the side under the pointer goes away.
                        let area = *known.read(cx);
                        let from = event.position - area.origin;
                        let x = from.x / area.size.width * 2.0 - 1.0;
                        let y = from.y / area.size.height * 2.0 - 1.0;
                        lean.update(cx, |lean, _| *lean = (-y * TILT, x * TILT));
                        window.refresh();
                    })
                    .on_hover(move |over, window, cx| {
                        if !over {
                            leave.update(cx, |lean, _| *lean = (0.0, 0.0));
                            window.refresh();
                        }
                    });
                div()
                    .flex_none()
                    .w(shown.width)
                    .h(shown.height)
                    .child(Leaning {
                        child: picture.into_any_element(),
                        x,
                        y,
                        area,
                    })
                    .into_any_element()
            }
            None => div()
                .id((id.clone(), "holds"))
                .role(Role::Image)
                .aria_label(self.alt.clone())
                .aria_busy(loading)
                .size(px(HOLDS.min(room.width).min(room.height)))
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .bg(t.tint.color(0.06))
                .text_color(t.muted_foreground.color(1.0))
                .when(loading, |d| d.child(Spinner::new().size(px(24.0))))
                .into_any_element(),
        };
        let modal = Modal::around(cx);
        let close = {
            let modal = modal.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(modal) = &modal {
                    Popup::set_open(modal, false, window, cx);
                }
            }
        };
        let pressed = close.clone();
        let mut panel = div()
            .id((id.clone(), "panel"))
            .role(Role::Dialog)
            .aria_modal(true)
            .aria_label(self.alt)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0));
        panel.style().refine(&self.style);
        panel
            .on_click(move |_, window, cx| close(window, cx))
            .child(picture)
            .child(
                Button::new((id, "close"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .color(t.foreground.color(1.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .on_click(move |event, window, cx| {
                        // A click is the whole panel's.
                        if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                            pressed(window, cx);
                        }
                    })
                    .child(cx.locale().messages.close()),
            )
    }
}

/// An element leaning about its middle, laid out as if it didn't.
struct Leaning {
    child: AnyElement,
    x: f32,
    y: f32,
    area: gpui::Entity<Bounds<Pixels>>,
}

impl Element for Leaning {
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
        (self.child.request_layout(window, cx), ())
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
        self.area.update(cx, |area, _| *area = bounds);
        self.child.prepaint(window, cx);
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
        if self.x == 0.0 && self.y == 0.0 {
            return self.child.paint(window, cx);
        }
        let effects = LayerEffects {
            tilt: Some(LayerTilt {
                x: Radians(self.x.to_radians()),
                y: Radians(self.y.to_radians()),
                perspective: px(1000.0),
            }),
            origin: bounds.center(),
            ..LayerEffects::default()
        };
        window.paint_effects(effects, |window| self.child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_whole_and_no_larger_than_its_own() {
        let most = size(640.0, 400.0);
        assert_eq!(fitted(size(300.0, 200.0), most), size(300.0, 200.0));
        assert_eq!(fitted(size(1280.0, 640.0), most), size(640.0, 320.0));
        assert_eq!(fitted(size(500.0, 800.0), most), size(250.0, 400.0));
    }
}
