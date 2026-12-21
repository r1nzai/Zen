//! CSS's `filter: drop-shadow()`: a shadow of what an element draws, not of its box.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayerEffects, LayerShadowStyle, LayoutId, Pixels, Window, point, px,
};

/// `child`, laid out as itself, drawn with a shadow of its own shape in `color`, moved by `x`
/// and `y`: CSS's `drop-shadow()` filter, whose `blur` is the deviation itself, not twice it as a
/// box shadow's.
pub fn drop_shadow(child: impl IntoElement, color: Hsla, x: f32, y: f32, blur: f32) -> DropShadow {
    DropShadow {
        child: child.into_any_element(),
        shadow: LayerShadowStyle {
            color,
            blur: px(blur * 2.0),
            offset: point(px(x), px(y)),
        },
    }
}

pub struct DropShadow {
    child: AnyElement,
    shadow: LayerShadowStyle,
}

impl Element for DropShadow {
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
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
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
        let effects = LayerEffects {
            shadow: Some(self.shadow.clone()),
            ..LayerEffects::default()
        };
        window.paint_effects(effects, |window| self.child.paint(window, cx));
    }
}
