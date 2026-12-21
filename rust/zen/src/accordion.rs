//! Stacked sections that open one at a time or together: Zen's Accordion and AccordionItem.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Icon, IconName, ZenTextExt, animated_value,
    disclosure::fold,
    ease,
    interaction::{kept, step},
    styles::{ring, transition},
};

type OnChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Sections under their headings, one open at a time or, `multiple`, any number. Up, Down, Home
/// and End move between the headings.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    multiple: bool,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    items: Vec<AccordionItem>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

/// One section: its value, its heading and its content (children).
pub struct AccordionItem {
    value: SharedString,
    trigger: AnyElement,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl AccordionItem {
    pub fn new(value: impl Into<SharedString>, trigger: impl IntoElement) -> Self {
        Self {
            value: value.into(),
            trigger: trigger.into_any_element(),
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for AccordionItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        Self {
            id: id.into(),
            multiple: false,
            value: None,
            default_value: Vec::new(),
            items: items.into_iter().collect(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Any number open at once, instead of one.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// The open sections when you keep them.
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_value(
        mut self,
        value: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_value = value.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Accordion {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let default = self.default_value;
        let (shown, store) = kept(&self.id, "open", self.value, || default, window, cx);
        let enabled: Rc<[bool]> = self.items.iter().map(|i| !i.disabled).collect();
        let handles: Rc<[_]> = self
            .items
            .iter()
            .map(|item| {
                window
                    .use_keyed_state((self.id.clone(), item.value.clone()), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let keyboard = window.last_input_was_keyboard();
        let multiple = self.multiple;
        let on_change = self.on_change;
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));

        let items: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                let open = shown.contains(&item.value);
                let id = crate::child_id(&self.id, i);
                let to = if open { 1.0 } else { 0.0 };
                let turn_id = (id.clone(), "turn");
                let turn = animated_value(turn_id, to, to, 300, ease::out_soft(), window, cx);
                let focus = handles[i].clone();
                let focus_ring = focus.is_focused(window) && keyboard;
                let trigger = transition(
                    div()
                        .id(id.clone())
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded(px(t.radius - 2.0))
                        .py(px(14.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::MEDIUM)
                        // The heading's, a length measured at its 16px, which the web's trigger inherits.
                        .letter_spacing(-0.4 / 14.0)
                        .text_color(if open { foreground } else { muted })
                        .shadow(focus_ring.then(|| ring(&t)).into_iter().collect()),
                    200,
                )
                .role(Role::Button)
                .aria_expanded(open)
                .child(item.trigger)
                .child(
                    Icon::new(IconName::ChevronDownMicro)
                        .size(px(16.0))
                        .turn(180.0 * turn),
                );
                let trigger = if item.disabled {
                    trigger
                        .cursor(CursorStyle::OperationNotAllowed)
                        .layer_opacity(0.5)
                } else {
                    let value = item.value;
                    let (shown, store, on_change) =
                        (shown.clone(), store.clone(), on_change.clone());
                    let (handles, enabled) = (handles.clone(), enabled.clone());
                    trigger
                        .track_focus(&focus)
                        .cursor(CursorStyle::PointingHand)
                        .hover(move |s| s.text_color(foreground))
                        .on_click(move |_, window, cx| {
                            let mut next = if multiple { shown.clone() } else { Vec::new() };
                            if open {
                                next.retain(|v| *v != value);
                            } else {
                                next.push(value.clone());
                            }
                            store.update(cx, |s, _| *s = next.clone());
                            if let Some(handler) = &on_change {
                                handler(&next, window, cx);
                            }
                            window.refresh();
                        })
                        .on_key_down(move |event, window, cx| {
                            let to = match event.keystroke.key.as_str() {
                                "down" => step(i, 1, &enabled),
                                "up" => step(i, -1, &enabled),
                                "home" => enabled.iter().position(|&e| e),
                                "end" => enabled.iter().rposition(|&e| e),
                                _ => return,
                            };
                            cx.stop_propagation();
                            if let Some(to) = to {
                                handles[to].focus(window, cx);
                            }
                        })
                };
                let body = div()
                    .pb_4()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(muted)
                    .children(item.children);
                let content = fold(&id, open, body, window, cx);
                div()
                    .when(i > 0, |d| d.border_t_1().border_color(t.tint.color(0.07)))
                    .child(trigger)
                    .children(content)
            })
            .collect();
        let mut root = div().flex().flex_col();
        root.style().refine(&self.style);
        root.children(items)
    }
}
