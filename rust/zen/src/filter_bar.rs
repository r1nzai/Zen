//! The filters in effect, as chips.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, IntoElement, RenderOnce, Role,
    SharedString, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, MotionExt, TextSize, ZenTextExt, css_shadow, ease,
    interaction::control_focus,
    motion::{Motion, Pose},
    moves::Moves,
    styles::ring,
};

type OnRemove = Rc<dyn Fn(&mut Window, &mut App)>;

/// The filters in effect, each a chip removed with its ×, and "Clear all" once there are two or
/// more. Shows nothing when no filter is set.
#[derive(IntoElement)]
pub struct FilterBar {
    id: ElementId,
    chips: Vec<FilterChip>,
    on_clear: Option<OnRemove>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

/// One filter in a FilterBar: what it is (e.g. "Amount: $50–$500"), and its × to remove it.
pub struct FilterChip {
    id: ElementId,
    label: SharedString,
    content: Option<AnyElement>,
    remove_label: Option<SharedString>,
    on_remove: OnRemove,
}

impl FilterChip {
    /// `id` is the filter's, the same as long as it's set.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_remove: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            content: None,
            remove_label: None,
            on_remove: Rc::new(on_remove),
        }
    }

    /// What it shows, if not its label as text.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// The × button's name, e.g. "Remove amount filter"; "Remove" and the label otherwise.
    pub fn remove_label(mut self, label: impl Into<SharedString>) -> Self {
        self.remove_label = Some(label.into());
        self
    }
}

impl FilterBar {
    pub fn new(id: impl Into<ElementId>, chips: impl IntoIterator<Item = FilterChip>) -> Self {
        Self {
            id: id.into(),
            chips: chips.into_iter().collect(),
            on_clear: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Removes every filter; shown as "Clear all" once there are two or more.
    pub fn on_clear(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(f));
        self
    }

    /// Its name for assistive technology; "Active filters" otherwise.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl gpui::Styled for FilterBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Before the focused × or Clear all goes: the focus moves to `to`, else to what follows.
fn hand_off(button: &FocusHandle, to: Option<&FocusHandle>, window: &mut Window, cx: &mut App) {
    if !button.is_focused(window) {
        return;
    }
    match to {
        Some(to) => to.focus(window, cx),
        None => window.focus_next(cx),
    }
}

impl RenderOnce for FilterBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));
        let id = self.id.clone();
        let count = self.chips.len();
        let focus: Vec<_> = self
            .chips
            .iter()
            .map(|chip| {
                let button = ElementId::from((id.clone(), chip.id.to_string()));
                (button.clone(), control_focus(&button, window, cx))
            })
            .collect();
        let handles: Vec<_> = focus
            .iter()
            .map(|(_, (handle, _))| handle.clone())
            .collect();
        let mut items: Vec<(ElementId, AnyElement)> = self
            .chips
            .into_iter()
            .zip(focus)
            .enumerate()
            .map(|(i, (chip, (button, (handle, visible))))| {
                let neighbour = handles
                    .get(i + 1)
                    .or(i.checked_sub(1).and_then(|i| handles.get(i)))
                    .cloned();
                let own = handle.clone();
                let on_remove = chip.on_remove;
                let hover = t.tint.color(0.1);
                let remove = div()
                    .id(button.clone())
                    .role(Role::Button)
                    .aria_label(
                        chip.remove_label
                            .unwrap_or_else(|| m.remove(&chip.label).into()),
                    )
                    .track_focus(&handle)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(20.0))
                    .rounded_full()
                    .text_color(muted)
                    .shadow(visible.then(|| ring(&t)).into_iter().collect())
                    .cursor(CursorStyle::PointingHand)
                    .hover(move |s| s.text_color(foreground).bg(hover))
                    .child(Icon::new(IconName::XMarkMicro).size(px(12.0)))
                    .on_click(move |_, window, cx| {
                        hand_off(&own, neighbour.as_ref(), window, cx);
                        on_remove(window, cx);
                        window.refresh();
                    });
                let shown = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.0))
                    .rounded_full()
                    .py(px(4.0))
                    .pl(px(12.0))
                    .pr(px(4.0))
                    .text(TextSize::Xs)
                    .whitespace_nowrap()
                    .text_color(foreground)
                    .bg(t.primary.color(0.12))
                    .shadow(vec![css_shadow(
                        t.primary.color(0.25),
                        0.0,
                        0.0,
                        0.0,
                        1.0,
                        true,
                    )])
                    .child(
                        chip.content
                            .unwrap_or_else(|| chip.label.clone().into_any_element()),
                    )
                    .child(remove)
                    .motion((button, "in"), Motion::chip_in());
                (chip.id, shown.into_any_element())
            })
            .collect();
        if let Some(on_clear) = self.on_clear.filter(|_| count > 1) {
            let button = ElementId::from((id.clone(), "clear"));
            let (handle, visible) = control_focus(&button, window, cx);
            let own = handle.clone();
            let clear = div()
                .id(button.clone())
                .role(Role::Button)
                .track_focus(&handle)
                .ml(px(4.0))
                .px(px(6.0))
                .py(px(4.0))
                .rounded(px(t.radius - 2.0))
                .text(TextSize::Xs)
                .whitespace_nowrap()
                .text_color(muted)
                .shadow(visible.then(|| ring(&t)).into_iter().collect())
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| s.text_color(foreground))
                .child(m.clear_all())
                .on_click(move |_, window, cx| {
                    hand_off(&own, None, window, cx);
                    on_clear(window, cx);
                    window.refresh();
                })
                .motion(
                    (button.clone(), "in"),
                    Motion {
                        from: Pose {
                            opacity: 0.0,
                            ..Pose::REST
                        },
                        to: Pose::REST,
                        duration_ms: 200,
                        delay_ms: 0,
                        easing: Rc::new(ease::css_out()),
                    },
                );
            items.push((button, clear.into_any_element()));
        }
        let children = Moves::new(&id, items, window, cx);

        let mut bar = div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0));
        bar.style().refine(&self.style);
        bar.id(id)
            .when(count == 0, |bar| bar.hidden())
            .when(count > 0, |bar| {
                bar.role(Role::Group)
                    .aria_label(self.label.unwrap_or_else(|| m.active_filters()))
            })
            .children(children)
    }
}
