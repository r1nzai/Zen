use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, TextSize, ZenTextExt,
    editor::OnText,
    interaction::{control_focus, kept},
    styles::{ring, transition},
};

const KEYS: [&str; 12] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "0", "back",
];

/// A number pad for typing an amount on a touch screen. The value is the text typed ("12.5"), so
/// a trailing point or zero stays until you convert it: no leading zeros, one point, at most
/// `decimals` digits after it.
#[derive(IntoElement)]
pub struct Keypad {
    id: ElementId,
    value: Option<SharedString>,
    default_value: SharedString,
    on_change: Option<OnText>,
    decimals: usize,
    max_length: usize,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Keypad {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: SharedString::default(),
            on_change: None,
            decimals: 2,
            max_length: 12,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// What's been typed, e.g. "12.5", when you keep it.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// What's typed at first, when the keypad keeps its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Digits allowed after the point (default 2; 0 hides the point).
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = max_length;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl gpui::Styled for Keypad {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `value` after `key` is pressed, or None when it does nothing.
fn pressed(value: &str, key: &str, decimals: usize, max_length: usize) -> Option<String> {
    let point = value.find('.');
    match key {
        "back" => {
            let mut chars = value.chars();
            chars.next_back()?;
            Some(chars.as_str().into())
        }
        "." if decimals == 0 || point.is_some() => None,
        "." => Some(format!("{}.", if value.is_empty() { "0" } else { value })),
        _ if point.is_some_and(|at| value.len() - at > decimals) => None,
        _ if value.len() >= max_length => None,
        _ if value == "0" => Some(key.into()),
        _ => Some(format!("{value}{key}")),
    }
}

impl RenderOnce for Keypad {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let (decimals, max_length) = (self.decimals, self.max_length);
        let mut pad = div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label.unwrap_or_else(|| m.keypad()))
            .grid()
            .grid_cols(3)
            .gap(px(8.0));
        pad.style().refine(&self.style);
        pad.children(KEYS.map(|key| {
            if key == "." && decimals == 0 {
                return div().h(px(56.0)).into_any_element();
            }
            let id = ElementId::from((self.id.clone(), key));
            let (focus, focus_visible) = control_focus(&id, window, cx);
            let (value, store, on_change) = (value.clone(), store.clone(), self.on_change.clone());
            transition(div().id(id), 150)
                .role(Role::Button)
                .aria_label(if key == "back" {
                    m.delete()
                } else {
                    key.into()
                })
                .track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .flex()
                .items_center()
                .justify_center()
                .h(px(56.0))
                .rounded(px(t.radius + 2.0))
                .bg(t.tint.color(0.05))
                .hover(|s| s.bg(t.tint.color(0.09)))
                .active(|s| s.layer_scale(0.95))
                .shadow(focus_visible.then(|| ring(&t)).into_iter().collect())
                .text(TextSize::Xl)
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .map(|b| match key {
                    "back" => b.child(Icon::new(IconName::ArrowLeft).size(px(20.0))),
                    _ => b.child(key),
                })
                .on_click(move |_, window, cx| {
                    let Some(next) = pressed(&value, key, decimals, max_length) else {
                        return;
                    };
                    let next = SharedString::from(next);
                    store.update(cx, |v, _| *v = next.clone());
                    if let Some(f) = &on_change {
                        f(&next, window, cx);
                    }
                    window.refresh();
                })
                .into_any_element()
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::pressed;

    #[test]
    fn keys_keep_the_text_an_amount() {
        let press = |value: &str, key| pressed(value, key, 2, 6);
        assert_eq!(press("", ".").as_deref(), Some("0."));
        assert_eq!(press("0", "5").as_deref(), Some("5"));
        assert_eq!(press("1.25", "5"), None);
        assert_eq!(press("1.2", "."), None);
        assert_eq!(press("123456", "7"), None);
        assert_eq!(press("1.", "back").as_deref(), Some("1"));
        assert_eq!(press("", "back"), None);
        assert_eq!(pressed("5", ".", 0, 6), None);
    }
}
