//! What a field tells the control inside it, however deep (React's FieldContext).

use std::cell::RefCell;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, SharedString, Window,
};

/// What a [`Field`](crate::Field) or [`InputGroup`](crate::InputGroup) tells its control.
#[derive(Clone)]
pub struct FieldControl {
    /// The control's focus handle: clicking the label or the group focuses it.
    pub focus: FocusHandle,
    /// The field's label, for a control with none of its own.
    pub label: Option<SharedString>,
    /// Its hint or error.
    pub description: Option<SharedString>,
    pub invalid: bool,
    pub disabled: bool,
}

thread_local! {
    static AROUND: RefCell<Vec<Option<FieldControl>>> = const { RefCell::new(Vec::new()) };
}

impl FieldControl {
    /// The field around what's being rendered, for a control of your own.
    pub fn around() -> Option<FieldControl> {
        AROUND.with_borrow(|fields| fields.last().cloned().flatten())
    }

    /// Runs `f` with no field around: a popup's own controls aren't the field's.
    pub(crate) fn outside<R>(f: impl FnOnce() -> R) -> R {
        AROUND.with_borrow_mut(|fields| fields.push(None));
        let result = f();
        AROUND.with_borrow_mut(|fields| fields.pop());
        result
    }

    /// `child`, whose controls see this field.
    pub(crate) fn scope(self, child: impl IntoElement) -> FieldScope {
        FieldScope {
            field: self,
            child: child.into_any_element(),
        }
    }
}

pub(crate) struct FieldScope {
    field: FieldControl,
    child: AnyElement,
}

impl FieldScope {
    fn within<R>(&mut self, f: impl FnOnce(&mut AnyElement) -> R) -> R {
        AROUND.with_borrow_mut(|fields| fields.push(Some(self.field.clone())));
        let result = f(&mut self.child);
        AROUND.with_borrow_mut(|fields| fields.pop());
        result
    }
}

impl Element for FieldScope {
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
        (self.within(|child| child.request_layout(window, cx)), ())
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
        self.within(|child| child.prepaint(window, cx));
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
        self.within(|child| child.paint(window, cx));
    }
}
