//! CSS's `overflow: hidden` on a rounded box: GPUI clips to the square one.

use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayerEffects, LayoutId, Pixels, Window, black, fill,
};

/// `child`, laid out as itself, with nothing drawn past its rounded corners: a cover at the top of
/// a card, say. Glass in it doesn't blur what's behind the clip, only what's in it.
pub fn rounded_clip(child: impl IntoElement, radii: impl Into<Corners<Pixels>>) -> RoundedClip {
    RoundedClip {
        child: child.into_any_element(),
        radii: radii.into(),
    }
}

pub struct RoundedClip {
    child: AnyElement,
    radii: Corners<Pixels>,
}

impl Element for RoundedClip {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let radii = self.radii.clamp_radii_for_quad_size(bounds.size);
        window.paint_masked_effects(
            LayerEffects::default(),
            |window| self.child.paint(window, cx),
            |window| window.paint_quad(fill(bounds, black()).corner_radii(radii)),
        );
    }
}
