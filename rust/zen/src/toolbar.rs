//! A row of controls for one thing, e.g. a table's or an editor's.

use std::cell::RefCell;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, FocusHandle, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, RenderOnce, Role, RovingStep, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{ActiveTheme, GlowEdgeExt, Orientation, Separator, macros::styled_parent};

thread_local! {
    static AROUND: RefCell<Vec<Orientation>> = const { RefCell::new(Vec::new()) };
}

/// Buttons, ToggleGroups, Selects, a search field. Tab enters it once; ←→ (↑↓ when `vertical`)
/// move between its controls, Home and End jump to the ends. Divide it with ToolbarSeparator.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    orientation: Orientation,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: Orientation::Horizontal,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn vertical(mut self) -> Self {
        self.orientation = Orientation::Vertical;
        self
    }

    /// Its name for assistive technology, e.g. "Formatting".
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Which way the toolbar around what's being rendered runs: it moves the focus through its
    /// controls, a group's in it too.
    pub fn around() -> Option<Orientation> {
        AROUND.with_borrow(|around| around.last().copied())
    }
}

styled_parent!(Toolbar);

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let vertical = self.orientation == Orientation::Vertical;
        let last = window.use_keyed_state((self.id.clone(), "last"), cx, |_, _| None);
        let mut bar = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .p(px(4.0))
            .rounded(px(t.radius + 2.0))
            .border_1()
            .border_color(t.tint.color(0.1))
            .bg(t.tint.color(0.03))
            .when(vertical, |b| b.flex_col());
        bar.style().refine(&self.style);
        let bar = bar
            .id(self.id)
            .role(Role::Toolbar)
            .when_some(self.label, |b, label| b.aria_label(label))
            // A text field's own arrows, Home and End don't get here.
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let step = match (event.keystroke.key.as_str(), vertical) {
                    ("right", false) | ("down", true) => RovingStep::Next,
                    ("left", false) | ("up", true) => RovingStep::Previous,
                    ("home", _) => RovingStep::First,
                    ("end", _) => RovingStep::Last,
                    _ => return,
                };
                if window.rove(step, cx) {
                    cx.stop_propagation();
                }
            })
            .children(self.children)
            .glow_edge(window);
        div().flex().child(Roving {
            orientation: self.orientation,
            last,
            bar: bar.into_any_element(),
        })
    }
}

struct Roving {
    orientation: Orientation,
    last: Entity<Option<FocusHandle>>,
    bar: AnyElement,
}

impl Roving {
    fn within<R>(&mut self, f: impl FnOnce(&mut AnyElement) -> R) -> R {
        AROUND.with_borrow_mut(|around| around.push(self.orientation));
        let result = f(&mut self.bar);
        AROUND.with_borrow_mut(|around| around.pop());
        result
    }
}

impl Element for Roving {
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
        (self.within(|bar| bar.request_layout(window, cx)), ())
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
        self.within(|bar| bar.prepaint(window, cx));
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
        let last = self.last.read(cx).clone();
        let ((), stop) = window.with_roving_group(last.as_ref(), |window| {
            self.within(|bar| bar.paint(window, cx))
        });
        self.last.update(cx, |last, _| *last = stop);
    }
}

/// A hairline between groups of a Toolbar's controls, across its direction.
#[derive(IntoElement, Default)]
pub struct ToolbarSeparator {
    style: StyleRefinement,
}

impl ToolbarSeparator {
    pub fn new() -> Self {
        Self::default()
    }
}

impl gpui::Styled for ToolbarSeparator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToolbarSeparator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut line = if Toolbar::around() == Some(Orientation::Vertical) {
            Separator::new()
                .w_auto()
                .self_stretch()
                .mx(px(6.0))
                .my(px(2.0))
        } else {
            Separator::vertical().mx(px(2.0)).my(px(6.0))
        };
        line.style().refine(&self.style);
        line
    }
}
