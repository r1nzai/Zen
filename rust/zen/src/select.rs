use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, Entity, FontWeight, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, Role, ScrollHandle, SharedString,
    Stateful, StyleRefinement, UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};

use crate::{
    ActiveLocale, ActiveTheme, child_id,
    field_trigger::{FieldProps, field_props},
    interaction::{OnChoose, kept},
    options::{LIST_HEIGHT, field_chevron, option_row, scroller},
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, PopupWidth, popup_look},
    scroll::{Gutters, bars},
    styles::placeholder,
    typeahead::Typeahead,
};

/// One choice in a Select. Its label shows in the field once chosen and is matched when typing to
/// jump; its children, if any, are what its row in the list shows.
pub struct SelectItem {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    checked: Option<bool>,
    children: Vec<AnyElement>,
    element: Vec<MapElement>,
}

type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;
type OnValue = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type MakeItem = Rc<dyn Fn(usize) -> SelectItem>;

impl SelectItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            checked: None,
            children: Vec::new(),
            element: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Ticked or not whatever the value is: for a switch among the options, e.g. one of a view's
    /// settings after its layouts. Choosing it is its owner's to flip.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Adds to the row it draws what's the app's own, after Zen's look and handlers: a tooltip,
    /// what tests find it by. Each call adds to the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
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
                    let (value, disabled) = (item.value.clone(), item.disabled);
                    let lit = active.as_ref() == Some(&value);
                    let chosen = self.value.as_ref() == Some(&value);
                    let row = item_row(child_id(&id, n), item, chosen, lit, &t);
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

/// An option's row: its tick (its own `checked`, or chosen), its content, and the app's own.
fn item_row(
    id: ElementId,
    item: SelectItem,
    chosen: bool,
    lit: bool,
    t: &crate::Tokens,
) -> Stateful<Div> {
    let content = if item.children.is_empty() {
        item.label.clone().into_any_element()
    } else {
        div().children(item.children).into_any_element()
    };
    let row =
        option_row(id, item.checked.unwrap_or(chosen), lit, t, content).aria_label(item.label);
    item.element.into_iter().fold(row, |row, f| f(row))
}

/// A Select's field by itself, for an owner that opens its list itself (`SelectPanel`), e.g. in a
/// window of its own: Zen's look, its focus and what a screen reader is told. What opens the list,
/// and its keys, are its owner's, given with `element`.
#[derive(IntoElement)]
pub struct SelectButton {
    id: ElementId,
    value: SharedString,
    content: Option<AnyElement>,
    open: bool,
    focusable: bool,
    focus: Option<gpui::FocusHandle>,
    field: FieldProps,
    style: StyleRefinement,
    element: Vec<MapElement>,
}

impl SelectButton {
    /// `value` is the chosen option's label, what it shows and is read as.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            content: None,
            open: false,
            focusable: true,
            focus: None,
            field: FieldProps::default(),
            style: StyleRefinement::default(),
            element: Vec::new(),
        }
    }

    /// Shown in place of the value, which still names it: e.g. the value in its own font.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Its list is open: it looks it, and its chevron turns.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Whether it's a Tab stop.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Takes the focus with its owner's handle, for an owner that moves the focus to it.
    pub fn track_focus(mut self, focus: &gpui::FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Adds to the field it draws what's the app's own, after Zen's look: what opens its list,
    /// its keys. Each call adds to the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }
}

field_props!(SelectButton);

impl RenderOnce for SelectButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let mut field = self.field.trigger(&self.id, window, cx);
        if let Some(focus) = self.focus {
            field.visible = focus.is_focused(window) && window.last_input_was_keyboard();
            field.focus = focus.tab_stop(true);
        }
        let open = self.open;
        let muted = t.muted_foreground.color(1.0);
        let shell = field.shell(
            self.id.clone(),
            open,
            Some(self.value.clone()),
            &self.style,
            |f| f.when(open, |f| f.bg(t.tint.color(0.035))),
            cx,
        );
        let shell = if self.focusable {
            shell
        } else {
            shell.tab_stop(false)
        };
        let shown = div().min_w_0().truncate().child(
            self.content
                .unwrap_or_else(|| self.value.into_any_element()),
        );
        let chevron = field_chevron(&self.id, open, muted, window, cx);
        let shell = shell.child(shown).child(chevron);
        self.element.into_iter().fold(shell, |shell, f| f(shell))
    }
}

/// A Select's list drawn in place, with no field: for an owner that opens it itself, e.g. in a
/// window of its own, and keeps its keys (`SelectButton` is the field to go with it). Its owner
/// says which option the keys are on (`highlighted`); choosing one runs `on_change`, and closing
/// it is its owner's. Styled as any element: `max_h` is how much shows before it scrolls.
#[derive(IntoElement)]
pub struct SelectPanel {
    id: ElementId,
    value: Option<SharedString>,
    highlighted: Option<SharedString>,
    entries: Vec<Entry>,
    uniform: Option<(usize, MakeItem)>,
    on_change: Option<OnValue>,
    label: Option<SharedString>,
    scroll: Option<ScrollHandle>,
    uniform_scroll: Option<UniformListScrollHandle>,
    style: StyleRefinement,
}

impl SelectPanel {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            highlighted: None,
            entries: Vec::new(),
            uniform: None,
            on_change: None,
            label: None,
            scroll: None,
            uniform_scroll: None,
            style: StyleRefinement::default(),
        }
    }

    /// The chosen option, ticked.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = value.map(Into::into);
        self
    }

    /// The option the owner's keys are on, lit.
    pub fn highlighted(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.highlighted = value.map(Into::into);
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

    /// A heading over the options after it.
    pub fn group(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// `count` options, each made by `item` only while it's in view: for a long list, e.g. every
    /// font. Every row is as tall as the first, and the list is as tall as `max_h` lets it be
    /// (288 px when it isn't set). It takes the place of the items given one by one.
    pub fn uniform(mut self, count: usize, item: impl Fn(usize) -> SelectItem + 'static) -> Self {
        self.uniform = Some((count, Rc::new(item)));
        self
    }

    /// An option chosen, by the pointer: the owner sets the value and closes the list.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Its name for assistive technology: the field's.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Where its list is scrolled, for its owner to read or move.
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// Where a `uniform` list is scrolled, for its owner to read or move (to the chosen option
    /// as it opens, say).
    pub fn track_uniform_scroll(mut self, scroll: &UniformListScrollHandle) -> Self {
        self.uniform_scroll = Some(scroll.clone());
        self
    }
}

impl gpui::Styled for SelectPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How tall each row of a `uniform` list is taken to be, to size the list: an option row's.
const UNIFORM_ROW: f32 = 36.0;

impl RenderOnce for SelectPanel {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let lit_bg = t.muted.color(1.0);
        let row = {
            let (value, lit, on_change) = (
                self.value.clone(),
                self.highlighted.clone(),
                self.on_change.clone(),
            );
            Rc::new(move |id: ElementId, item: SelectItem, t: &crate::Tokens| {
                let (choice, disabled) = (item.value.clone(), item.disabled);
                let chosen = value.as_ref() == Some(&choice);
                let lit = lit.as_ref() == Some(&choice);
                let row = item_row(id, item, chosen, lit, t);
                if disabled {
                    return row
                        .layer_opacity(0.5)
                        .cursor(CursorStyle::OperationNotAllowed)
                        .into_any_element();
                }
                let on_change = on_change.clone();
                row.hover(move |s| s.bg(lit_bg))
                    .on_click(move |_, window, cx| {
                        if let Some(f) = &on_change {
                            f(&choice, window, cx);
                        }
                    })
                    .into_any_element()
            })
        };
        let most = self.style.max_size.height.take();
        let id = self.id.clone();
        let list = if let Some((count, item)) = self.uniform.take() {
            let scroll = self.uniform_scroll.take().unwrap_or_default();
            let rem = window.rem_size();
            let most = match most {
                Some(gpui::Length::Definite(most)) => most.to_pixels(px(LIST_HEIGHT).into(), rem),
                _ => px(LIST_HEIGHT),
            };
            let height = (px(UNIFORM_ROW) * count as f32).min(most);
            let (row, list_id) = (row.clone(), id.clone());
            let base = scroll.0.borrow().base_handle.clone();
            div()
                .id((id.clone(), "rows"))
                .relative()
                .role(Role::ListBox)
                .when_some(self.label.clone(), |l, label| l.aria_label(label))
                .child(
                    uniform_list((id.clone(), "list"), count, move |range, _, cx| {
                        let t = cx.theme().tokens;
                        // A row of a uniform list is only as wide as its content by itself.
                        range
                            .map(|n| {
                                div()
                                    .w_full()
                                    .child(row(child_id(&list_id, n), item(n), &t))
                            })
                            .collect::<Vec<_>>()
                    })
                    .track_scroll(&scroll)
                    .h(height),
                )
                .child(bars(
                    id.clone(),
                    base,
                    true,
                    false,
                    Gutters::of(&id, window, cx),
                    0.0,
                    window,
                    cx,
                ))
                .into_any_element()
        } else {
            let rows: Vec<_> = std::mem::take(&mut self.entries)
                .into_iter()
                .enumerate()
                .map(|(n, entry)| match entry {
                    Entry::Item(item) => row(child_id(&id, n), item, &t),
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
            let scroll = self.scroll.take().unwrap_or_default();
            let label = self.label.clone();
            scroller(
                &id,
                &scroll,
                most.unwrap_or(px(LIST_HEIGHT).into()),
                |view| {
                    view.role(Role::ListBox)
                        .when_some(label, |l, label| l.aria_label(label))
                        .children(rows)
                },
                window,
                cx,
            )
        };
        let mut shell = popup_look(div().id((self.id, "panel")), cx.theme());
        shell.style().refine(&self.style);
        shell.child(
            div()
                .py(px(4.0))
                // The focus stays where its owner has it while the pointer picks.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .child(list),
        )
    }
}
