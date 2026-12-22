//! A row of buttons that stay pressed: Zen's ToggleGroup.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, GlowEdgeExt, Orientation, Toolbar, css_shadow,
    interaction::{kept, step},
    styles::{ring, transition},
};

type OnChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Buttons in a track that stay pressed: one at a time (pressing it again lets go) or, `multiple`,
/// any number. The arrow keys, Home and End move between them; Tab enters the group once.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    multiple: bool,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    items: Vec<ToggleGroupItem>,
    on_change: Option<OnChange>,
    label: Option<SharedString>,
}

/// One button: its value and what it shows.
pub struct ToggleGroupItem {
    value: SharedString,
    disabled: bool,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl ToggleGroupItem {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            label: None,
            children: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its accessible name, for one that shows only an icon.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl ParentElement for ToggleGroupItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl ToggleGroup {
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = ToggleGroupItem>) -> Self {
        Self {
            id: id.into(),
            multiple: false,
            value: None,
            default_value: Vec::new(),
            items: items.into_iter().collect(),
            on_change: None,
            label: None,
        }
    }

    /// Names the group for screen readers: "Text style".
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Any number pressed at once, instead of one.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// The pressed values when you keep them.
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

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let default = self.default_value;
        let (pressed, store) = kept(&self.id, "pressed", self.value, || default, window, cx);
        let enabled: Rc<[bool]> = self.items.iter().map(|i| !i.disabled).collect();
        let handles: Rc<[_]> = self
            .items
            .iter()
            .map(|item| {
                window
                    .use_keyed_state((self.id.clone(), item.value.clone()), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        // Tab comes back to the one last focused, else the first pressed, else the first.
        let last = window.use_keyed_state((self.id.clone(), "last"), cx, |_, _| None::<usize>);
        if let Some(i) = handles.iter().position(|h| h.is_focused(window)) {
            last.update(cx, |l, _| *l = Some(i));
        }
        let stop = last
            .read(cx)
            .filter(|&i| i < enabled.len() && enabled[i])
            .or_else(|| {
                self.items
                    .iter()
                    .position(|i| !i.disabled && pressed.contains(&i.value))
            })
            .or_else(|| enabled.iter().position(|&e| e));
        let keyboard = window.last_input_was_keyboard();
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));
        let multiple = self.multiple;
        let toolbar = Toolbar::around();
        let in_toolbar = toolbar.is_some();
        let on_change = self.on_change;

        let items = self.items.into_iter().enumerate().map(|(i, item)| {
            let on = pressed.contains(&item.value);
            // A toolbar around it moves through its items as through its other controls.
            let focus = handles[i].clone().tab_stop(in_toolbar || stop == Some(i));
            let mut shadows: Vec<_> = (focus.is_focused(window) && keyboard)
                .then(|| ring(&t))
                .into_iter()
                .collect();
            if on {
                shadows.push(css_shadow(t.primary.color(0.4), 0.0, 0.0, 0.0, 1.0, true));
            }
            let button = transition(
                div()
                    .id(crate::child_id(&self.id, i))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .h_8()
                    .px_3()
                    .rounded(px(t.radius))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .whitespace_nowrap()
                    .text_color(if on { foreground } else { muted })
                    .when(on, |b| b.bg(t.primary.color(0.15)))
                    .shadow(shadows),
                300,
            )
            .role(Role::Button)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .when_some(item.label, |b, label| b.aria_label(label))
            .children(item.children);
            if item.disabled {
                return button
                    .cursor(CursorStyle::OperationNotAllowed)
                    .layer_opacity(0.5);
            }
            let value = item.value;
            let (pressed, store, on_change) = (pressed.clone(), store.clone(), on_change.clone());
            let (handles, enabled) = (handles.clone(), enabled.clone());
            button
                .track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| s.text_color(foreground))
                .active(|s| s.layer_scale(0.97))
                .on_click(move |_, window, cx| {
                    let next: Vec<SharedString> = match (multiple, on) {
                        (true, true) => pressed.iter().filter(|v| **v != value).cloned().collect(),
                        (true, false) => pressed.iter().cloned().chain([value.clone()]).collect(),
                        (false, true) => Vec::new(),
                        (false, false) => vec![value.clone()],
                    };
                    store.update(cx, |s, _| *s = next.clone());
                    if let Some(handler) = &on_change {
                        handler(&next, window, cx);
                    }
                    window.refresh();
                })
                .on_key_down(move |event, window, cx| {
                    if in_toolbar {
                        return;
                    }
                    let to = match event.keystroke.key.as_str() {
                        "right" => step(i, 1, &enabled),
                        "left" => step(i, -1, &enabled),
                        "home" => enabled.iter().position(|&e| e),
                        "end" => enabled.iter().rposition(|&e| e),
                        _ => return,
                    };
                    cx.stop_propagation();
                    if let Some(to) = to {
                        handles[to].focus(window, cx);
                    }
                })
        });

        let track = div()
            .id((self.id.clone(), "track"))
            .role(Role::Group)
            .when_some(self.label, |track, label| track.aria_label(label))
            .relative()
            .flex()
            .flex_wrap()
            .gap_1()
            .when(toolbar == Some(Orientation::Vertical), |track| {
                track.flex_col()
            })
            .children(items);
        // Its own track, unless a toolbar already is one.
        if toolbar.is_some() {
            return track.into_any_element();
        }
        track
            .p_1()
            .rounded(px(t.radius + 2.0))
            .border_1()
            .border_color(t.tint.color(0.1))
            .bg(t.tint.color(0.03))
            .glow_edge(window)
            .into_any_element()
    }
}
