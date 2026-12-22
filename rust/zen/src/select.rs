use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Entity, FontWeight, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, Role, ScrollHandle, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, child_id,
    field_trigger::{FieldProps, field_props},
    interaction::{OnChoose, kept},
    options::{LIST_HEIGHT, field_chevron, option_row, scroller},
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, PopupWidth, popup_look},
    styles::placeholder,
    typeahead::Typeahead,
};

/// One choice in a Select. Its label shows in the field once chosen and is matched when typing to
/// jump; its children, if any, are what its row in the list shows.
pub struct SelectItem {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl SelectItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for SelectItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

enum Entry {
    Item(SelectItem),
    Label(SharedString),
    Separator,
}

/// Pick one value from a short list: a field that opens a list below it. Focus stays on the
/// field: arrows, Home/End and typing move through the list, Enter, Space or Tab choose, Escape
/// closes. For long or searchable lists, use Combobox.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    default_open: bool,
    on_change: Option<OnChoose>,
    placeholder: Option<SharedString>,
    field: FieldProps,
    entries: Vec<Entry>,
    style: StyleRefinement,
}

impl Select {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            default_open: false,
            on_change: None,
            placeholder: None,
            field: FieldProps::default(),
            entries: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The chosen value, when you keep it; None for none.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// The first value, when it keeps its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Shown while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn item(mut self, item: SelectItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SelectItem>) -> Self {
        self.entries.extend(items.into_iter().map(Entry::Item));
        self
    }

    /// Items under a label.
    pub fn group(
        mut self,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = SelectItem>,
    ) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self.items(items)
    }

    /// A hairline between items or groups.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
}

field_props!(Select);

/// An option as the keys see it, and which of the list's rows it is.
struct Choice {
    value: SharedString,
    label: SharedString,
    enabled: bool,
    row: usize,
}

/// Where the keyboard is in the list, kept from frame to frame.
#[derive(Default)]
struct At {
    active: Option<SharedString>,
    typed: Typeahead,
    scroll: ScrollHandle,
}

#[derive(Clone)]
struct SelectContext {
    popup: Entity<Popup>,
    at: Entity<At>,
    choices: Rc<[Choice]>,
    value: Option<SharedString>,
    choose: OnChoose,
}

impl SelectContext {
    fn go(&self, to: Option<&Choice>, window: &mut Window, cx: &mut App) {
        let Some(to) = to else {
            return;
        };
        self.at.update(cx, |at, _| {
            at.active = Some(to.value.clone());
            at.scroll.scroll_to_item(to.row);
        });
        window.refresh();
    }

    fn enabled(&self) -> Vec<&Choice> {
        self.choices.iter().filter(|c| c.enabled).collect()
    }

    fn chosen(&self) -> Option<&Choice> {
        self.choices
            .iter()
            .find(|c| Some(&c.value) == self.value.as_ref())
    }

    /// Opens at the chosen option, or the first that can be chosen.
    fn open(&self, window: &mut Window, cx: &mut App) {
        self.start(window, cx);
        Popup::set_open(&self.popup, true, window, cx);
    }

    fn start(&self, window: &mut Window, cx: &mut App) {
        self.at.update(cx, |at, _| at.active = None);
        let first = || self.choices.iter().find(|c| c.enabled);
        self.go(self.chosen().or_else(first), window, cx);
    }

    fn pick(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        if self.choices.iter().any(|c| c.value == *value && !c.enabled) {
            return;
        }
        (self.choose)(value, window, cx);
        Popup::set_open(&self.popup, false, window, cx);
    }

    fn pick_active(&self, window: &mut Window, cx: &mut App) {
        match self.at.read(cx).active.clone() {
            Some(active) => self.pick(&active, window, cx),
            None => Popup::set_open(&self.popup, false, window, cx),
        }
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let open = self.popup.read(cx).is_open();
        let enabled = self.enabled();
        let n = enabled.len();
        let labels: Vec<_> = enabled.iter().map(|c| &c.label).collect();
        let active = self.at.read(cx).active.clone();
        let on = if open { &active } else { &self.value };
        let current = enabled.iter().position(|c| Some(&c.value) == on.as_ref());
        let locale = cx.locale().locale;
        let typed = self
            .at
            .update(cx, |at, _| at.typed.key(event, &labels, current, &locale));
        if let Some(to) = typed {
            if !open {
                self.open(window, cx);
            }
            self.go(to.map(|to| enabled[to]), window, cx);
            return true;
        }
        let keys = event.keystroke.modifiers;
        if keys.control || keys.platform {
            return false;
        }
        let key = event.keystroke.key.as_str();
        if !open {
            let to = match key {
                "down" | "up" | "enter" | "space" => None,
                "home" => enabled.first(),
                "end" => enabled.last(),
                _ => return false,
            };
            self.open(window, cx);
            self.go(to.copied(), window, cx);
            return true;
        }
        let to = match key {
            "down" if keys.alt => return true,
            "up" if keys.alt => {
                self.pick_active(window, cx);
                return true;
            }
            // The chosen one may be disabled: on from where it is.
            "down" | "up" => {
                let at = self
                    .choices
                    .iter()
                    .position(|c| Some(&c.value) == active.as_ref());
                let past = |c: &&&Choice| match (at, key) {
                    (None, _) => true,
                    (Some(at), "down") => c.row > self.choices[at].row,
                    (Some(at), _) => c.row < self.choices[at].row,
                };
                if key == "down" {
                    enabled.iter().find(past).or(enabled.first())
                } else {
                    enabled.iter().rev().find(past).or(enabled.last())
                }
            }
            "home" => enabled.first(),
            "end" => enabled.get(n.wrapping_sub(1)),
            "enter" | "space" => {
                self.pick_active(window, cx);
                return true;
            }
            "tab" => {
                // The focus then moves on.
                self.pick_active(window, cx);
                return false;
            }
            _ => return false,
        };
        self.go(to.copied(), window, cx);
        true
    }

    fn panel(
        self,
        id: ElementId,
        entries: Vec<Entry>,
        label: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> Panel {
        let t = cx.theme().tokens;
        let (active, scroll) = {
            let at = self.at.read(cx);
            (at.active.clone(), at.scroll.clone())
        };
        let rows: Vec<_> = entries
            .into_iter()
            .enumerate()
            .map(|(n, entry)| match entry {
                Entry::Item(item) => {
                    let (value, disabled) = (item.value, item.disabled);
                    let lit = active.as_ref() == Some(&value);
                    let chosen = self.value.as_ref() == Some(&value);
                    let content = if item.children.is_empty() {
                        item.label.clone().into_any_element()
                    } else {
                        div().children(item.children).into_any_element()
                    };
                    let row = option_row(child_id(&id, n), chosen, lit, &t, content)
                        .aria_label(item.label);
                    if disabled {
                        return row
                            .layer_opacity(0.5)
                            .cursor(CursorStyle::OperationNotAllowed)
                            .into_any_element();
                    }
                    let (at, context, over) = (self.at.clone(), self.clone(), value.clone());
                    row.on_mouse_move(move |_, window, cx| {
                        if at.read(cx).active.as_ref() != Some(&over) {
                            at.update(cx, |at, _| at.active = Some(over.clone()));
                            window.refresh();
                        }
                    })
                    .on_click(move |_, window, cx| context.pick(&value, window, cx))
                    .into_any_element()
                }
                Entry::Label(label) => div()
                    .flex_none()
                    .px(px(12.0))
                    .pt(px(8.0))
                    .pb(px(4.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.muted_foreground.color(1.0))
                    .child(label)
                    .into_any_element(),
                Entry::Separator => div()
                    .flex_none()
                    .h(px(1.0))
                    .mx(px(8.0))
                    .my(px(4.0))
                    .bg(t.tint.color(0.07))
                    .into_any_element(),
            })
            .collect();
        let list = scroller(
            &id,
            &scroll,
            px(LIST_HEIGHT).into(),
            |view| {
                view.role(Role::ListBox)
                    .when_some(label, |l, label| l.aria_label(label))
                    .children(rows)
            },
            window,
            cx,
        );
        Panel {
            shell: popup_look(div().id((id, "panel")), cx.theme()),
            children: vec![
                div()
                    .py(px(4.0))
                    // Focus stays on the field while the pointer picks.
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .child(list)
                    .into_any_element(),
            ],
            rows: false,
        }
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let field = self.field.trigger(&self.id, window, cx);
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let choices: Rc<[Choice]> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(row, entry)| match entry {
                Entry::Item(item) => Some(Choice {
                    value: item.value.clone(),
                    label: item.label.clone(),
                    enabled: !item.disabled,
                    row,
                }),
                _ => None,
            })
            .collect();
        let popup = Popup::of(&self.id, Kind::Auto, None, window, cx);
        let on_change = self.on_change;
        let context = SelectContext {
            popup: popup.clone(),
            at: window.use_keyed_state((self.id.clone(), "at"), cx, |_, _| At::default()),
            choices,
            value,
            choose: Rc::new(move |value, window, cx| {
                store.update(cx, |v, _| *v = Some(value.clone()));
                if let Some(f) = &on_change {
                    f(value, window, cx);
                }
                window.refresh();
            }),
        };
        let was = popup.read(cx).is_open();
        Popup::follow(&popup, &self.id, None, self.default_open, window, cx);
        let open = popup.read(cx).is_open();
        if open && !was {
            context.start(window, cx);
        }

        let chosen = context.chosen().map(|c| c.label.clone());
        let shown = div()
            .min_w_0()
            .truncate()
            .when(chosen.is_none(), |l| l.text_color(placeholder(&t)))
            .child(chosen.clone().unwrap_or_else(|| {
                self.placeholder
                    .unwrap_or_else(|| cx.locale().messages.select_placeholder())
            }));
        let muted = t.muted_foreground.color(1.0);
        let trigger = field.shell(
            self.id.clone(),
            open,
            chosen,
            &self.style,
            // Open, it glows without the focus fill.
            |f| f.when(open, |f| f.bg(t.tint.color(0.035))),
            cx,
        );
        let trigger = trigger
            .child(shown)
            .child(field_chevron(&self.id, open, muted, window, cx))
            .when(!field.disabled, |f| {
                let context = context.clone();
                f.on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    if context.popup.read(cx).is_open() {
                        Popup::set_open(&context.popup, false, window, cx);
                    } else {
                        context.open(window, cx);
                    }
                })
            });
        let place = Placement {
            offset: 4.0,
            width: PopupWidth::AtLeast,
            ..Placement::default()
        };
        let (id, entries, keys) = (self.id.clone(), self.entries, context.clone());
        let label = field.label.clone();
        let anchored = Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            trigger,
            move |window, cx| context.panel(id, entries, label, window, cx),
        );
        if field.disabled {
            return anchored;
        }
        anchored.on_trigger_key(move |event, window, cx| keys.key(event, window, cx))
    }
}
