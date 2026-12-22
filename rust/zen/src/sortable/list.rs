//! Things in a column, to put in order.

use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FlexDirection, GlobalElementId,
    InspectorElementId, IntoElement, LayerEffects, LayoutId, Pixels, Refineable, RenderOnce, Role,
    SharedString, Style, StyleRefinement, Styled, Window, div, hsla, point, prelude::*, px,
};

use super::{Look, Sortable, lifted_ring};
use crate::{
    ActiveTheme, css_shadow,
    styles::{spread, transition},
};

/// The things of a [`use_sortable`](super::use_sortable) or a
/// [`use_sortable_tree`](super::use_sortable_tree), one under another in their order.
#[derive(IntoElement)]
pub struct SortableList {
    sortable: Sortable,
    items: Vec<(SharedString, AnyElement)>,
    style: StyleRefinement,
}

impl SortableList {
    pub fn new(sortable: &Sortable) -> Self {
        Self {
            sortable: sortable.clone(),
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn item(mut self, id: impl Into<SharedString>, item: impl IntoElement) -> Self {
        self.items.push((id.into(), item.into_any_element()));
        self
    }
}

impl Styled for SortableList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SortableList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let sorting = self.sortable.is_dragging();
        let items = self.items.into_iter().map(|(id, item)| {
            let look = self.sortable.look(&id);
            let raised = look.dragged || look.lifted;
            let shadows = if look.dragged {
                let black = hsla(0.0, 0.0, 0.0, 0.6);
                vec![
                    spread(t.tint.color(0.08), 1.0),
                    css_shadow(black, 0.0, 12.0, 32.0, -12.0, false),
                ]
            } else if look.lifted {
                vec![spread(lifted_ring(&t), 2.0)]
            } else {
                Vec::new()
            };
            let background = if look.above() || look.lifted {
                t.card.color(1.0)
            } else if look.lit {
                t.primary.color(0.07)
            } else {
                t.card.color(0.0)
            };
            let shell = div()
                .id(id.clone())
                .role(Role::ListItem)
                .relative()
                .w_full()
                .when(raised, |shell| shell.rounded(px(t.radius + 2.0)))
                .bg(background)
                .shadow(shadows)
                .when(look.dragged, |shell| shell.layer_scale(1.02))
                .child(item);
            // While one is dragged the rest only glide.
            let shell = if sorting && !look.dragged {
                shell
            } else {
                transition(shell, 200)
            };
            Item {
                id,
                look,
                element: shell.into_any_element(),
                node: None,
            }
        });
        Column {
            id: self.sortable.0.borrow().id.clone(),
            items: items.collect(),
            sortable: self.sortable.clone(),
            style: self.style,
        }
    }
}

struct Item {
    id: SharedString,
    look: Look,
    element: AnyElement,
    node: Option<LayoutId>,
}

struct Column {
    id: ElementId,
    items: Vec<Item>,
    sortable: Sortable,
    style: StyleRefinement,
}

impl Element for Column {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::List)
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let nodes: Vec<_> = self
            .items
            .iter_mut()
            .map(|item| {
                let node = item.element.request_layout(window, cx);
                item.node = Some(node);
                node
            })
            .collect();
        let mut style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Style::default()
        };
        style.refine(&self.style);
        (window.request_layout(style, nodes, cx), ())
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
        let places: Vec<_> = self
            .items
            .iter()
            .filter_map(|item| Some((item.id.clone(), window.layout_bounds(item.node?))))
            .collect();
        let view = bounds.intersect(&window.content_mask().bounds);
        self.sortable
            .follow(places, bounds.origin, view, None, window, cx);
        for item in &mut self.items {
            item.element.prepaint(window, cx);
        }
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
        self.sortable.listen(window);
        for above in [false, true] {
            let raised = |item: &&mut Item| (item.look.above() || item.look.lifted) == above;
            for item in self.items.iter_mut().filter(raised) {
                let by = self.sortable.offset(&item.id, window, cx);
                let mut paint = |window: &mut Window| item.element.paint(window, cx);
                if by == px(0.0) {
                    paint(window);
                } else {
                    let effects = LayerEffects {
                        translate: point(px(0.0), by),
                        ..LayerEffects::default()
                    };
                    window.paint_effects(effects, paint);
                }
            }
        }
        self.sortable.paint_line(window, cx);
    }
}
