//! Page numbers with previous and next: Zen's Pagination.

use std::{collections::BTreeSet, rc::Rc};

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FontWeight, IntoElement, RenderOnce, Role,
    SharedString, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, ZenTextExt, css_shadow, ease,
    interaction::control_focus,
    intl::{NumberOptions, format_number},
    styles::ring,
};

type OnPage = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The first, last and nearby pages, gaps between; pages count from 1. Nothing for one page.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    page: usize,
    count: usize,
    siblings: usize,
    on_change: Option<OnPage>,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>, page: usize, count: usize) -> Self {
        Self {
            id: id.into(),
            page,
            count,
            siblings: 1,
            on_change: None,
        }
    }

    /// How many pages show on each side of the current one.
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// The pages shown, None for a gap: a gap of a single page shows that page instead.
pub fn page_range(page: usize, count: usize, siblings: usize) -> Vec<Option<usize>> {
    let near = page.saturating_sub(siblings).max(1)..=(page + siblings).min(count);
    let shown: BTreeSet<usize> = near.chain([1, count]).collect();
    let mut out = Vec::new();
    let mut last = None;
    for p in shown {
        match last.map(|last| p - last) {
            Some(2) => out.push(Some(p - 1)),
            Some(gap) if gap > 2 => out.push(None),
            _ => {}
        }
        out.push(Some(p));
        last = Some(p);
    }
    out
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.count < 2 {
            return div().into_any_element();
        }
        let t = cx.theme().tokens;
        let locale = cx.locale();
        let m = locale.messages.clone();
        let (page, count) = (self.page, self.count);
        let (id, on_change) = (self.id.clone(), self.on_change.clone());
        // `key` keeps an item's focus and hover while the numbers round it change.
        let item = |key: SharedString,
                    to: usize,
                    label: SharedString,
                    content: AnyElement,
                    current: bool,
                    window: &mut Window,
                    cx: &mut App| {
            let id = ElementId::from((id.clone(), key));
            let (focus, focus_visible) = control_focus(&id, window, cx);
            let foreground = t.foreground.color(1.0);
            let mut shadows: Vec<_> = focus_visible.then(|| ring(&t)).into_iter().collect();
            if current {
                shadows.push(css_shadow(t.primary.color(0.3), 0.0, 0.0, 0.0, 1.0, true));
                let glow = t.glow.color(0.6 * t.glow_k());
                shadows.push(css_shadow(glow, 0.0, 0.0, 18.0, -6.0, false));
            }
            let hover = if current {
                t.primary.color(0.2)
            } else {
                t.tint.color(0.06)
            };
            let button = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .h_10()
                .min_w_9()
                .px_2()
                .rounded(px(t.radius))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(if current {
                    foreground
                } else {
                    t.muted_foreground.color(1.0)
                })
                .when(current, |b| b.bg(t.primary.color(0.15)))
                .shadow(shadows)
                .transition(std::time::Duration::from_millis(200), ease::out())
                .role(Role::Button)
                .aria_label(label)
                .child(content);
            if to < 1 || to > count {
                return button.layer_opacity(0.5).into_any_element();
            }
            let on_change = on_change.clone();
            button
                .track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| s.bg(hover).text_color(foreground))
                .active(|s| s.layer_scale(0.97))
                .on_click(move |_, window, cx| {
                    if let Some(handler) = on_change.as_ref().filter(|_| !current) {
                        handler(to, window, cx);
                    }
                })
                .into_any_element()
        };
        let chevron = |name| Icon::new(name).size(px(16.0)).into_any_element();

        let mut items = vec![item(
            "previous".into(),
            page.saturating_sub(1),
            m.previous_page(),
            chevron(IconName::ChevronLeft),
            false,
            window,
            cx,
        )];
        for p in page_range(page, count, self.siblings) {
            items.push(match p {
                Some(p) => {
                    let digits = format_number(p as f64, &locale.locale, &NumberOptions::default());
                    item(
                        p.to_string().into(),
                        p,
                        m.page(p as i64).into(),
                        digits.into_any_element(),
                        p == page,
                        window,
                        cx,
                    )
                }
                None => div()
                    .flex()
                    .justify_center()
                    .w_6()
                    .text_color(t.muted_foreground.color(1.0))
                    .child("…")
                    .into_any_element(),
            });
        }
        items.push(item(
            "next".into(),
            page + 1,
            m.next_page(),
            chevron(IconName::ChevronRight),
            false,
            window,
            cx,
        ));
        div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(m.pages())
            .flex()
            .items_center()
            .gap_1()
            .children(items)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::page_range;

    #[test]
    fn a_gap_of_one_page_shows_the_page() {
        let gap = None;
        assert_eq!(page_range(1, 1, 1), [Some(1)]);
        assert_eq!(page_range(1, 9, 1), [Some(1), Some(2), gap, Some(9)]);
        assert_eq!(
            page_range(4, 9, 1),
            [Some(1), Some(2), Some(3), Some(4), Some(5), gap, Some(9)]
        );
        assert_eq!(
            page_range(5, 9, 1),
            [Some(1), gap, Some(4), Some(5), Some(6), gap, Some(9)]
        );
    }
}
