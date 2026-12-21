use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, FocusHandle, IntoElement, MouseButton, RenderOnce, Role,
    ScrollHandle, SharedString, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, FieldSize, Icon, IconName, TextSize, ZenTextExt, css_shadow,
    input::TextProps,
    interaction::kept,
    scroll::{BAR, Gutters, bars},
    styles::{field_box, ring},
};

type OnTags = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A field of short values (tags, emails, labels): typing one and pressing Enter or a comma adds
/// it, pasting a list adds each, Backspace in the empty field takes the last one back. Each is
/// removed with its ×. Values are trimmed and kept once; what `validate` refuses stays in the
/// field, to be put right. Past about three rows the tags scroll, under a typing line that stays
/// in view (`max_h` sets the field's height).
#[derive(IntoElement)]
pub struct TagInput {
    id: ElementId,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    on_change: Option<OnTags>,
    validate: Option<Rc<dyn Fn(&str) -> bool>>,
    placeholder: SharedString,
    label: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    style: StyleRefinement,
}

impl TagInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: Vec::new(),
            on_change: None,
            validate: None,
            placeholder: SharedString::default(),
            label: None,
            invalid: false,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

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
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Whether an entry may be added (e.g. looks like an email).
    pub fn validate(mut self, validate: impl Fn(&str) -> bool + 'static) -> Self {
        self.validate = Some(Rc::new(validate));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Its name for assistive technology; a Field's label otherwise.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl gpui::Styled for TagInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `value` with each of the comma- or line-separated entries it may take, and those refused, to
/// be put right.
fn added(
    value: &[SharedString],
    entries: &str,
    validate: impl Fn(&str) -> bool,
) -> (Vec<SharedString>, String) {
    let mut next = value.to_vec();
    let mut refused: Vec<&str> = Vec::new();
    for entry in entries.split([',', '\n']).map(str::trim) {
        if entry.is_empty() || next.iter().any(|t| t == entry) || refused.contains(&entry) {
            continue;
        }
        if validate(entry) {
            next.push(entry.to_string().into());
        } else {
            refused.push(entry);
        }
    }
    (next, refused.join(", "))
}

impl RenderOnce for TagInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let typed = window.use_keyed_state((self.id.clone(), "typed"), cx, |_, _| {
            SharedString::default()
        });
        let scroll = window
            .use_keyed_state((self.id.clone(), "tags"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let seen = window.use_keyed_state((self.id.clone(), "count"), cx, |_, _| value.len());

        let set: OnTags = {
            let on_change = self.on_change;
            Rc::new(move |next, window, cx| {
                store.update(cx, |v, _| *v = next.to_vec());
                if let Some(f) = &on_change {
                    f(next, window, cx);
                }
                window.refresh();
            })
        };
        // Adds the entries it may, and gives back the rest.
        let add = {
            let (value, set, validate) = (value.clone(), set.clone(), self.validate);
            Rc::new(move |entries: &str, window: &mut Window, cx: &mut App| {
                let may = |entry: &str| validate.as_ref().is_none_or(|f| f(entry));
                let (next, refused) = added(&value, entries, may);
                if next.len() != value.len() {
                    set(&next, window, cx);
                }
                SharedString::from(refused)
            })
        };
        let commit = {
            let (typed, add) = (typed.clone(), add.clone());
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let text = typed.read(cx).clone();
                let left = add(&text, window, cx);
                typed.update(cx, |t, _| *t = left);
                window.refresh();
            })
        };

        let mut text = TextProps {
            label: self.label,
            invalid: self.invalid,
            ..TextProps::default()
        };
        text.options.value = Some(typed.read(cx).clone());
        text.options.placeholder = self.placeholder;
        text.options.disabled = self.disabled;
        text.options.on_change = Some({
            let typed = typed.clone();
            Rc::new(move |text, window, cx| {
                typed.update(cx, |t, _| *t = text.clone());
                window.refresh();
            })
        });
        text.options.on_focus = Some({
            let (typed, commit) = (typed.clone(), commit.clone());
            Rc::new(move |focused, window, cx| {
                if !focused && !typed.read(cx).trim().is_empty() {
                    commit(window, cx);
                }
            })
        });
        text.options.on_paste = Some(Rc::new(move |pasted, window, cx| {
            pasted
                .contains([',', '\n'])
                .then(|| add(pasted, window, cx).to_string())
        }));
        text.on_key = Some({
            let (value, set) = (value.clone(), set.clone());
            Rc::new(move |event, window, cx| {
                let keys = event.keystroke.modifiers;
                if keys.control || keys.alt || keys.platform {
                    return false;
                }
                let blank = typed.read(cx).trim().is_empty();
                match event.keystroke.key.as_str() {
                    "enter" | "," if !blank => commit(window, cx),
                    "backspace" if typed.read(cx).is_empty() => {
                        let Some((last, rest)) = value.split_last() else {
                            return false;
                        };
                        typed.update(cx, |t, _| *t = last.clone());
                        set(rest, window, cx);
                    }
                    _ => return false,
                }
                true
            })
        });
        let control = text.resolve(&self.id, window, cx);
        let look = control.look;
        let input = control.editor.read(cx).focus.clone();

        // While typing them in, the newest tags show.
        let grew = value.len() > *seen.read(cx);
        if value.len() != *seen.read(cx) {
            seen.update(cx, |n, _| *n = value.len());
        }
        if grew && look.focused {
            scroll.scroll_to_bottom();
        }

        let handles: Rc<[FocusHandle]> = value
            .iter()
            .map(|tag| {
                window
                    .use_keyed_state((self.id.clone(), tag.clone()), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let keyboard = window.last_input_was_keyboard();
        let gutters = Gutters::of(&self.id, window, cx);
        let gutter = if gutters.0.read(cx).x { BAR } else { 0.0 };
        let tags = value.iter().enumerate().map(|(i, tag)| {
            let (all, set, handles, input) =
                (value.clone(), set.clone(), handles.clone(), input.clone());
            let focus = handles[i].clone();
            let ringed = keyboard && focus.is_focused(window);
            let muted = t.muted_foreground.color(1.0);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.0))
                .rounded(px(t.radius - 2.0))
                .bg(t.primary.color(0.12))
                .shadow(vec![css_shadow(
                    t.primary.color(0.25),
                    0.0,
                    0.0,
                    0.0,
                    1.0,
                    true,
                )])
                .py(px(2.0))
                .pl(px(8.0))
                .pr(px(4.0))
                .text(TextSize::Xs)
                .child(tag.clone())
                .child(
                    div()
                        .id((crate::child_id(&self.id, i), "remove"))
                        .role(Role::Button)
                        .aria_label(m.remove(tag))
                        .size(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(t.radius - 4.0))
                        .text_color(muted)
                        .shadow(ringed.then(|| ring(&t)).into_iter().collect())
                        .child(Icon::new(IconName::XMarkMicro).size(px(12.0)))
                        .when(!look.disabled, |x| {
                            x.track_focus(&focus)
                                .cursor(CursorStyle::PointingHand)
                                .hover(|s| {
                                    s.text_color(t.foreground.color(1.0)).bg(t.tint.color(0.1))
                                })
                                .on_click(move |_, window, cx| {
                                    // The focus goes to the next ×, or the one before, or the field.
                                    let next = (window.last_input_was_keyboard()
                                        && handles[i].is_focused(window))
                                    .then(|| {
                                        handles.get(i + 1).or(i.checked_sub(1).map(|p| &handles[p]))
                                    })
                                    .flatten()
                                    .unwrap_or(&input);
                                    next.focus(window, cx);
                                    let mut rest = all.clone();
                                    rest.remove(i);
                                    set(&rest, window, cx);
                                })
                        }),
                )
        });
        let tags: Vec<_> = tags.collect();

        let focus_input = input.clone();
        let mut shell = field_box((self.id.clone(), "field"), &t, FieldSize::Default, look)
            .flex_col()
            .items_start()
            .h_auto()
            .min_h(px(40.0))
            .max_h(px(144.0))
            .w_full()
            .gap(px(6.0))
            .py(px(6.0))
            .cursor(if look.disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::IBeam
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !window.default_prevented() {
                    window.prevent_default();
                    if !look.disabled {
                        focus_input.focus(window, cx);
                    }
                }
            });
        shell.style().refine(&self.style);
        shell
            .when(!tags.is_empty(), |shell| {
                shell.child(
                    div()
                        .relative()
                        .w_full()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .id((self.id.clone(), "list"))
                                .flex()
                                .flex_wrap()
                                .min_h_0()
                                .gap(px(6.0))
                                .pr(px(gutter))
                                .overflow_y_scroll()
                                .track_scroll(&scroll)
                                .children(tags),
                        )
                        .child(bars(
                            self.id.clone(),
                            scroll,
                            true,
                            false,
                            gutters,
                            0.0,
                            window,
                            cx,
                        )),
                )
            })
            .child(
                control
                    .attach(div().id(self.id), cx)
                    .flex()
                    .flex_none()
                    .items_center()
                    .w_full()
                    .h(px(28.0))
                    .line_height(px(20.0))
                    .child(div().flex_1().min_w_0().child(control.text())),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::added;

    #[test]
    fn entries_are_trimmed_kept_once_and_refused_ones_given_back() {
        let have = ["food".into()];
        let (next, refused) = added(&have, " rent , food,\nx, x,", |e| e.len() > 1);
        assert_eq!(next, ["food", "rent"]);
        assert_eq!(refused, "x");
    }
}
