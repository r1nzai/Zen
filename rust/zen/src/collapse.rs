use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClickEvent, ContentMask, CursorStyle, DefiniteLength,
    Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Role,
    SharedString, Size, Style, StyleRefinement, Window, div, point, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Badge, BadgeVariant, Popover, PopupTrigger, ScrollArea,
    interaction::control_focus, styles::ring,
};

type Item = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// A row showing as many items as fit on one line, and the rest behind a "+N" button that opens
/// them in a popover. It measures the items as drawn (any content, font or style), and fits again
/// whenever the row resizes. Its width is the room it's given, not its items': size the row with
/// its style (`w_full()`, `gap_1()`).
pub struct Collapse {
    id: ElementId,
    count: usize,
    item: Item,
    more_label: SharedString,
    badge: BadgeVariant,
    badge_height: Option<Pixels>,
    style: StyleRefinement,
}

impl Collapse {
    /// `item` draws the nth of `count`, in the row or in the popover when it doesn't fit.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        item: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            item: Rc::new(move |i, window, cx| item(i, window, cx).into_any_element()),
            more_label: SharedString::default(),
            badge: BadgeVariant::Secondary,
            badge_height: None,
            style: StyleRefinement::default(),
        }
    }

    /// Text after the count on the "+N" button, e.g. "tags".
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    pub fn badge_variant(mut self, variant: BadgeVariant) -> Self {
        self.badge = variant;
        self
    }

    /// The "+N" badge's height, to match its items'.
    pub fn badge_height(mut self, height: impl Into<Pixels>) -> Self {
        self.badge_height = Some(height.into());
        self
    }

    fn label(&self, n: usize) -> String {
        if self.more_label.is_empty() {
            n.to_string()
        } else {
            format!("{n} {}", self.more_label)
        }
    }

    fn badge(&self, n: usize) -> Badge {
        Badge::new()
            .variant(self.badge)
            .when_some(self.badge_height, |b, height| b.h(height))
            .child(format!("+{}", self.label(n)))
    }

    /// The "+N" button, and the items from `shown` on in its popover.
    fn more(&self, shown: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let (hidden, count) = (self.count - shown, self.count);
        let t = cx.theme().tokens;
        let id: ElementId = (self.id.clone(), "more").into();
        let (focus, visible) = control_focus(&id, window, cx);
        let button = div()
            .id((id.clone(), "button"))
            .role(Role::Button)
            .aria_label(cx.locale().messages.show_more(&self.label(hidden)))
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .flex()
            .flex_none()
            .rounded(px(t.radius - 2.0))
            .when(visible, |b| b.shadow(vec![ring(&t)]))
            .child(self.badge(hidden));
        let (item, list) = (self.item.clone(), (id.clone(), "list"));
        Popover::new(id)
            .trigger(Inside(button))
            .aria_label(self.label(hidden))
            .child(Hidden {
                id: list.into(),
                items: shown..count,
                item,
            })
            .into_any_element()
    }
}

impl gpui::Styled for Collapse {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The popover's items, drawn only while it shows.
#[derive(IntoElement)]
struct Hidden {
    id: ElementId,
    items: std::ops::Range<usize>,
    item: Item,
}

impl gpui::RenderOnce for Hidden {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items: Vec<_> = self
            .items
            .map(|i| div().flex().child((self.item)(i, window, cx)))
            .collect();
        ScrollArea::new(self.id).max_h(px(240.0)).child(
            div()
                .p(px(8.0))
                .grid()
                .grid_cols(2)
                .gap(px(12.0))
                .children(items),
        )
    }
}

/// Its own control: a click doesn't also reach what the row sits in, such as a Combobox's field.
#[derive(IntoElement)]
struct Inside(gpui::Stateful<gpui::Div>);

impl gpui::RenderOnce for Inside {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

impl PopupTrigger for Inside {
    fn opens(
        self,
        open: bool,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self(
            self.0
                .aria_expanded(open)
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    toggle(event, window, cx);
                }),
        )
    }
}

/// How many of the items fit in `room`, leaving space for `more` when not all do.
fn fits(widths: &[Pixels], more: Pixels, gap: Pixels, room: Pixels) -> usize {
    let all: Pixels = widths.iter().copied().fold(px(0.0), |sum, w| sum + w)
        + gap * widths.len().saturating_sub(1) as f32;
    // Widths add up in floats.
    if all <= room + px(0.01) {
        return widths.len();
    }
    let mut used = more;
    widths
        .iter()
        .take_while(|w| {
            used += **w + gap;
            used <= room + px(0.01)
        })
        .count()
}

pub struct Measured {
    items: Vec<(AnyElement, Size<Pixels>)>,
    gap: DefiniteLength,
}

const FREE: Size<AvailableSpace> = Size {
    width: AvailableSpace::MaxContent,
    height: AvailableSpace::MaxContent,
};

impl Element for Collapse {
    type RequestLayoutState = Measured;
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        Some((self.id.clone(), "row").into())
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
    ) -> (LayoutId, Measured) {
        let items: Vec<_> = (0..self.count)
            .map(|i| {
                let mut item = (self.item)(i, window, cx);
                let size = item.layout_as_root(FREE, window, cx);
                (item, size)
            })
            .collect();
        let tallest = items.iter().fold(px(0.0), |h, (_, s)| h.max(s.height));
        let mut style = Style::default();
        style.min_size.width = px(0.0).into();
        style.size.height = tallest.into();
        style.refine(&self.style);
        let gap = style.gap.width;
        (
            window.request_layout(style, [], cx),
            Measured { items, gap },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut Measured,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let gap = measured
            .gap
            .to_pixels(bounds.size.width.into(), window.rem_size());
        let mut widest = self.badge(self.count).into_any_element();
        let more = widest.layout_as_root(FREE, window, cx).width;
        let widths: Vec<_> = measured.items.iter().map(|(_, s)| s.width).collect();
        let shown = fits(&widths, more, gap, bounds.size.width);
        let mut row: Vec<_> = measured.items.drain(..).take(shown).collect();
        if shown < self.count {
            let mut more = self.more(shown, window, cx);
            let size = more.layout_as_root(FREE, window, cx);
            row.push((more, size));
        }
        let mut x = bounds.left();
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            row.into_iter()
                .map(|(mut element, size)| {
                    let y = bounds.top() + (bounds.size.height - size.height) / 2.0;
                    element.prepaint_at(point(x, y), window, cx);
                    x += size.width + gap;
                    element
                })
                .collect()
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Measured,
        row: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for element in row {
                element.paint(window, cx);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::fits;

    #[test]
    fn as_many_fit_as_leave_room_for_the_rest() {
        let widths = [px(80.0), px(80.0), px(80.0)];
        let fits = |room| fits(&widths, px(30.0), px(4.0), px(room));
        assert_eq!(fits(248.0), 3);
        assert_eq!(fits(247.0), 2);
        assert_eq!(fits(198.0), 2);
        assert_eq!(fits(197.0), 1);
        assert_eq!(fits(100.0), 0);
    }
}
