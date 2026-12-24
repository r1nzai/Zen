use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, Entity, FocusHandle, FontWeight,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce, Role, ScrollHandle,
    SharedString, Stateful, StyleRefinement, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Align, GlowEdgeExt, Icon, IconName, PopupTrigger, Side, child_id,
    interaction::{control_focus, kept},
    options::scroller,
    popover::OnToggle,
    popup::{Anchored, Kind, OnOpen, Panel, Placement, Popup, PopupMotion, menu_look},
    styles::{MapElement, ring, transition},
    typeahead::Typeahead,
};

type OnSelect = Rc<dyn Fn(&mut Window, &mut App)>;
type OnChecked = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnValue = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Something in a menu: an item, a submenu, a separator, or any element of yours.
pub struct MenuEntry(Entry);

enum Entry {
    Item(MenuItem),
    Checkbox(MenuCheckboxItem),
    Radios(MenuRadioGroup),
    Sub(MenuSub),
    Separator,
    Element(AnyElement),
}

impl MenuEntry {
    /// A hairline between groups of items.
    pub fn separator() -> Self {
        Self(Entry::Separator)
    }

    /// Content that isn't a choice, e.g. who is signed in.
    pub fn element(element: impl IntoElement) -> Self {
        Self(Entry::Element(element.into_any_element()))
    }

    /// Content at the top of a menu: in a row, padded as the items are.
    pub fn header(children: impl IntoIterator<Item = AnyElement>) -> Self {
        Self::element(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .px(px(12.0))
                .py(px(10.0))
                .children(children),
        )
    }
}

macro_rules! entries {
    ($($item:ident => $entry:ident),*) => {
        $(impl From<$item> for MenuEntry {
            fn from(item: $item) -> Self {
                Self(Entry::$entry(item))
            }
        })*
    };
}
entries!(MenuItem => Item, MenuCheckboxItem => Checkbox, MenuRadioGroup => Radios, MenuSub => Sub);

/// One choice in a Menu: closes the menu, then runs `on_select`. Its children come after its
/// label (a Kbd, a badge).
pub struct MenuItem {
    label: SharedString,
    icon: Option<AnyElement>,
    negative: bool,
    disabled: bool,
    on_select: Option<OnSelect>,
    children: Vec<AnyElement>,
    content: Option<AnyElement>,
    style: StyleRefinement,
    element: Vec<MapElement>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            negative: false,
            disabled: false,
            on_select: None,
            children: Vec::new(),
            content: None,
            style: StyleRefinement::default(),
            element: Vec::new(),
        }
    }

    /// Adds to the row it draws what's the app's own, after Zen's look and handlers: what the
    /// pointer over it does, what tests find it by. Each call adds to the ones before.
    pub fn element(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.element.push(Box::new(f));
        self
    }

    /// Shown in place of the label, which still names it and is what typing matches.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Shown before the label, muted; size it yourself.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// For a destructive choice: red.
    pub fn negative(mut self) -> Self {
        self.negative = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs after the menu closes.
    pub fn on_select(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl gpui::Styled for MenuItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for MenuItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

/// A choice that's on or off, e.g. a column to show: choosing it flips it and leaves the menu
/// open, so several can be set at once. A tick shows while it's on.
pub struct MenuCheckboxItem {
    label: SharedString,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    on_change: Option<OnChecked>,
}

impl MenuCheckboxItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            checked: None,
            default_checked: false,
            disabled: false,
            on_change: None,
        }
    }

    /// On or off, when you keep it.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// One choice out of several, e.g. how to sort; a dot marks the chosen one. Choosing one leaves
/// the menu open.
#[derive(Default)]
pub struct MenuRadioGroup {
    label: Option<SharedString>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_change: Option<OnValue>,
    items: Vec<(SharedString, SharedString)>,
}

impl MenuRadioGroup {
    pub fn new() -> Self {
        Self::default()
    }

    /// A choice: its value and its label.
    pub fn item(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push((value.into(), label.into()));
        self
    }

    /// The chosen item's value, when you keep it.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Its name for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// A menu inside a menu, opening beside its item: on hover, or with Enter, Space or →; ← or
/// Escape closes it.
pub struct MenuSub {
    label: SharedString,
    icon: Option<AnyElement>,
    disabled: bool,
    entries: Vec<MenuEntry>,
    on_open_change: Option<OnOpen>,
    style: StyleRefinement,
}

impl MenuSub {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
            entries: Vec::new(),
            on_open_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Shown before the label, muted; size it yourself.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn item(mut self, entry: impl Into<MenuEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    pub fn separator(self) -> Self {
        self.item(MenuEntry::separator())
    }

    /// Every open and close of the submenu.
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

impl gpui::Styled for MenuSub {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A list of actions that opens from a button: clicks outside and Escape close it, and focus
/// returns to the button. Arrow keys, Home, End and typing move between items. Styled as any
/// element, it's the panel that is (`w_56()`). For a menu on a right click, use ContextMenu; for
/// a row of them, Menubar.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    trigger: Option<Box<dyn FnOnce(bool, OnToggle) -> AnyElement>>,
    open: Option<bool>,
    default_open: bool,
    align: Align,
    offset: f32,
    list: List,
}

type Build = Box<dyn FnOnce(&mut Window, &mut App) -> Vec<MenuEntry>>;

/// What's in a menu, and how its panel looks and says it's open.
#[derive(Default)]
struct List {
    entries: Vec<MenuEntry>,
    build: Option<Build>,
    label: Option<SharedString>,
    on_open_change: Option<OnOpen>,
    style: StyleRefinement,
}

macro_rules! menu_list {
    ($menu:ident) => {
        impl $menu {
            /// Adds a MenuItem, MenuCheckboxItem, MenuRadioGroup, MenuSub or MenuEntry.
            pub fn item(mut self, entry: impl Into<MenuEntry>) -> Self {
                self.list.entries.push(entry.into());
                self
            }

            pub fn items(
                mut self,
                entries: impl IntoIterator<Item = impl Into<MenuEntry>>,
            ) -> Self {
                self.list
                    .entries
                    .extend(entries.into_iter().map(Into::into));
                self
            }

            /// Items made only while it's open, after any given before: for a menu on every row of
            /// a long list.
            pub fn items_with<I: IntoIterator<Item = MenuEntry>>(
                mut self,
                build: impl FnOnce(&mut Window, &mut App) -> I + 'static,
            ) -> Self {
                self.list.build = Some(Box::new(move |window, cx| {
                    build(window, cx).into_iter().collect()
                }));
                self
            }

            /// A hairline between groups of items.
            pub fn separator(self) -> Self {
                self.item(MenuEntry::separator())
            }

            /// Every open and close: the trigger, choosing an item, clicks outside, Escape.
            pub fn on_open_change(
                mut self,
                f: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.list.on_open_change = Some(Rc::new(f));
                self
            }

            /// Its name for assistive technology.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.list.label = Some(label.into());
                self
            }
        }

        impl gpui::Styled for $menu {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.list.style
            }
        }
    };
}
menu_list!(Menu);
menu_list!(ContextMenu);
menu_list!(MenuPanel);

impl Menu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            open: None,
            default_open: false,
            align: Align::End,
            offset: 6.0,
            list: List::default(),
        }
    }

    /// The button that opens it (↓ or ↑ opens it at its first or last item).
    pub fn trigger(mut self, trigger: impl PopupTrigger) -> Self {
        self.trigger = Some(Box::new(move |open, toggle| {
            trigger
                .opens(open, move |event, window, cx| toggle(event, window, cx))
                .into_any_element()
        }));
        self
    }

    /// Open or closed, when you keep it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Which edge of the button it lines up with (its end by default), or centred on it.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap from the button, in pixels.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }
}

/// A menu of actions for what it's around, e.g. a row or a card: right-click it, or press the
/// menu key or Shift+F10 with the focus in it. It opens where the pointer is.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    child: Box<dyn FnOnce(bool) -> AnyElement>,
    list: List,
}

impl ContextMenu {
    /// `child` is given whether the menu is open, to show what the menu is for.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        child: impl FnOnce(bool) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            child: Box::new(move |open| child(open).into_any_element()),
            list: List::default(),
        }
    }
}

/// A menu's focus handles, by item, and what's been typed at it.
#[derive(Default)]
struct Items {
    handles: Vec<FocusHandle>,
    typed: Typeahead,
    scroll: ScrollHandle,
    /// The end to focus once its items are there.
    edge: Option<Edge>,
    /// The item its owner has the highlight on, for a panel in a window that doesn't take the
    /// keyboard (see `MenuPanel::highlighted`).
    lit: Option<usize>,
    /// The lit item last scrolled into view.
    shown_lit: Option<usize>,
    /// Its owner lights its items and keeps the keys: they never take the focus.
    owned: bool,
}

impl Items {
    fn of(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Items> {
        window.use_keyed_state((id.clone(), "items"), cx, |_, _| Items::default())
    }
}

/// An item as the keys see it.
#[derive(Clone)]
struct Choice {
    label: SharedString,
    enabled: bool,
    /// Which of the menu's rows it's in.
    row: usize,
}

fn choices(entries: &[MenuEntry]) -> Rc<[Choice]> {
    entries
        .iter()
        .enumerate()
        .flat_map(|(row, entry)| {
            let choice = |label: &SharedString, disabled: bool| Choice {
                label: label.clone(),
                enabled: !disabled,
                row,
            };
            match &entry.0 {
                Entry::Item(i) => vec![choice(&i.label, i.disabled)],
                Entry::Checkbox(i) => vec![choice(&i.label, i.disabled)],
                Entry::Radios(g) => g.items.iter().map(|(_, l)| choice(l, false)).collect(),
                Entry::Sub(s) => vec![choice(&s.label, s.disabled)],
                Entry::Separator | Entry::Element(_) => Vec::new(),
            }
        })
        .collect()
}

/// Which end of a menu the focus goes to as it opens.
#[derive(Clone, Copy, PartialEq)]
enum Edge {
    First,
    Last,
}

/// What a menu's parts share.
#[derive(Clone)]
struct MenuContext {
    /// The menu the choice closes, and this one, in it or it.
    root: Entity<Popup>,
    popup: Entity<Popup>,
    items: Entity<Items>,
    /// None until its panel is made.
    choices: Rc<[Choice]>,
    /// In a menubar: goes to the menu before or after this one.
    across: Option<Rc<dyn Fn(isize, &mut Window, &mut App)>>,
}

impl MenuContext {
    fn focus(&self, i: usize, window: &mut Window, cx: &mut App) {
        let items = self.items.read(cx);
        items.scroll.scroll_to_item(self.choices[i].row);
        items.handles[i].clone().focus(window, cx);
    }

    fn focus_edge(&self, edge: Edge, window: &mut Window, cx: &mut App) {
        let mut enabled = (0..self.choices.len()).filter(|i| self.choices[*i].enabled);
        let i = match edge {
            Edge::First => enabled.next(),
            Edge::Last => enabled.next_back(),
        };
        if let Some(i) = i {
            self.focus(i, window, cx);
        }
    }

    fn open_at_edge(
        &self,
        trigger: Option<&FocusHandle>,
        edge: Edge,
        window: &mut Window,
        cx: &mut App,
    ) {
        match trigger {
            Some(trigger) => Popup::open_from(&self.popup, trigger, window, cx),
            None => Popup::set_open(&self.popup, true, window, cx),
        }
        self.items.update(cx, |items, _| items.edge = Some(edge));
        window.refresh();
    }

    /// The item that has the focus; None when it's the menu itself.
    fn current(&self, window: &Window, cx: &App) -> Option<usize> {
        let handles = &self.items.read(cx).handles;
        (0..self.choices.len()).find(|i| handles[*i].is_focused(window))
    }

    /// Whether the focus is in this menu, not in one inside it.
    fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.popup.read(cx).panel.is_focused(window) || self.current(window, cx).is_some()
    }

    fn typed(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        if !self.has_focus(window, cx) {
            return false;
        }
        let enabled: Vec<usize> = (0..self.choices.len())
            .filter(|i| self.choices[*i].enabled)
            .collect();
        let labels: Vec<&SharedString> = enabled.iter().map(|i| &self.choices[*i].label).collect();
        let current = self.current(window, cx);
        let current = enabled.iter().position(|i| Some(*i) == current);
        let locale = cx.locale().locale;
        let to = self.items.update(cx, |items, _| {
            items.typed.key(event, &labels, current, &locale)
        });
        let Some(to) = to else {
            return false;
        };
        if let Some(to) = to {
            self.focus(enabled[to], window, cx);
        }
        true
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        if !self.has_focus(window, cx) {
            return false;
        }
        let enabled: Vec<usize> = (0..self.choices.len())
            .filter(|i| self.choices[*i].enabled)
            .collect();
        let current = self.current(window, cx);
        let at = enabled.iter().position(|i| Some(*i) == current);
        let n = enabled.len();
        // Nothing focused yet (just opened): Down starts at the top, Up at the bottom.
        let to = match event.keystroke.key.as_str() {
            "down" => at.map_or(0, |i| i + 1),
            "up" => at.map_or(n.wrapping_sub(1), |i| (i + n - 1) % n),
            "home" => 0,
            "end" => n.wrapping_sub(1),
            "left" | "right" => {
                let Some(across) = &self.across else {
                    return false;
                };
                let by = if event.keystroke.key == "right" {
                    1
                } else {
                    -1
                };
                across(by, window, cx);
                return true;
            }
            _ => return false,
        };
        if n > 0 {
            self.focus(enabled[to % n], window, cx);
        }
        true
    }

    /// The menu's panel, its items in it.
    fn panel(
        mut self,
        id: ElementId,
        entries: Vec<MenuEntry>,
        label: Option<SharedString>,
        style: &StyleRefinement,
        window: &mut Window,
        cx: &mut App,
    ) -> Panel {
        self.choices = choices(&entries);
        let count = self.choices.len();
        let edge = self.items.update(cx, |items, cx| {
            while items.handles.len() < count {
                items.handles.push(cx.focus_handle());
            }
            items.edge.take()
        });
        if let Some(edge) = edge.filter(|_| self.popup.read(cx).is_open()) {
            self.focus_edge(edge, window, cx);
        }
        // An item its owner lit, as focus does, is scrolled into view once.
        let lit = self.items.update(cx, |items, _| {
            let lit = items.lit;
            (lit != std::mem::replace(&mut items.shown_lit, lit))
                .then_some(lit)
                .flatten()
        });
        if let Some(choice) = lit.and_then(|lit| self.choices.get(lit)) {
            self.items.read(cx).scroll.scroll_to_item(choice.row);
        }
        let (typing, keys) = (self.clone(), self.clone());
        let mut shell = menu_look(div().id((id.clone(), "menu")), cx.theme())
            .role(Role::Menu)
            .when_some(label, |m, label| m.aria_label(label))
            .flex()
            .flex_col()
            .min_w(px(176.0))
            .p(px(6.0))
            // Before the item: a space while typing is part of the search, not a press of it.
            .capture_key_down(move |event, window, cx| {
                if typing.typed(event, window, cx) {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            })
            .on_key_down(move |event, window, cx| {
                if keys.key(event, window, cx) {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            });
        shell.style().refine(style);
        // As tall as it's let be, it scrolls, padding and all.
        let most = shell.style().max_size.height.take();
        let mut children = Vec::new();
        let mut at = 0;
        for (n, entry) in entries.into_iter().enumerate() {
            let entry_id = child_id(&id, n);
            match entry.0 {
                Entry::Item(item) => {
                    children.push(self.item(entry_id, at, item, window, cx));
                    at += 1;
                }
                Entry::Checkbox(item) => {
                    let default = item.default_checked;
                    let (checked, store) =
                        kept(&entry_id, "checked", item.checked, || default, window, cx);
                    let on_change = item.on_change;
                    let row = self
                        .row(entry_id, at, item.disabled, window, cx)
                        .role(Role::MenuItemCheckBox)
                        .aria_toggled(Toggled::from(checked))
                        .child(mark(checked.then(|| {
                            Icon::new(IconName::CheckMicro)
                                .size(px(14.0))
                                .into_any_element()
                        })))
                        .child(item.label)
                        .when(!item.disabled, |row| {
                            row.on_click(move |_, window, cx| {
                                store.update(cx, |c, _| *c = !checked);
                                if let Some(f) = &on_change {
                                    f(!checked, window, cx);
                                }
                                window.refresh();
                            })
                        });
                    children.push(row.into_any_element());
                    at += 1;
                }
                Entry::Radios(group) => {
                    let default = group.default_value;
                    let value = group.value.map(Some);
                    let (value, store) = kept(&entry_id, "value", value, || default, window, cx);
                    let rows = group.items.into_iter().enumerate().map(|(i, (v, label))| {
                        let checked = value.as_ref() == Some(&v);
                        let (store, on_change) = (store.clone(), group.on_change.clone());
                        self.row(child_id(&entry_id, i), at + i, false, window, cx)
                            .role(Role::MenuItemRadio)
                            .aria_toggled(Toggled::from(checked))
                            .child(mark(checked.then(|| {
                                div()
                                    .size(px(6.0))
                                    .rounded_full()
                                    .bg(cx.theme().tokens.foreground.color(1.0))
                                    .into_any_element()
                            })))
                            .child(label)
                            .on_click(move |_, window, cx| {
                                store.update(cx, |value, _| *value = Some(v.clone()));
                                if let Some(f) = &on_change {
                                    f(&v, window, cx);
                                }
                                window.refresh();
                            })
                    });
                    let rows: Vec<_> = rows.collect();
                    at += rows.len();
                    children.push(
                        div()
                            .id(entry_id)
                            .role(Role::Group)
                            .when_some(group.label, |g, label| g.aria_label(label))
                            .flex()
                            .flex_col()
                            .children(rows)
                            .into_any_element(),
                    );
                }
                Entry::Sub(sub) => {
                    children.push(self.sub(entry_id, at, sub, window, cx));
                    at += 1;
                }
                Entry::Separator => children.push(
                    div()
                        .id(entry_id)
                        // A screen reader tells the groups apart by the line, as the eye does.
                        .role(Role::Splitter)
                        .h(px(1.0))
                        .mx(px(8.0))
                        .my(px(4.0))
                        .flex_none()
                        .bg(cx.theme().tokens.tint.color(0.07))
                        .into_any_element(),
                ),
                Entry::Element(element) => children.push(element),
            }
        }
        if let Some(most) = most {
            let scroll = self.items.read(cx).scroll.clone();
            let padding = std::mem::take(&mut shell.style().padding);
            let list = scroller(
                &id,
                &scroll,
                most,
                |mut view| {
                    view.style().padding = padding;
                    view.children(children)
                },
                window,
                cx,
            );
            children = vec![list];
        }
        Panel {
            shell,
            children,
            rows: false,
        }
    }

    /// The `at`th item's row, as every kind of item has it.
    fn row(
        &self,
        id: ElementId,
        at: usize,
        disabled: bool,
        window: &Window,
        cx: &App,
    ) -> Stateful<Div> {
        let t = cx.theme().tokens;
        let focus = &self.items.read(cx).handles[at];
        let owned = self.items.read(cx).owned;
        let lit = t.tint.color(0.07);
        div()
            .id(id)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.0))
            .rounded(px(t.radius))
            .px(px(12.0))
            .py(px(8.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .hover(move |s| s.bg(lit))
            .when(
                focus.is_focused(window) || self.items.read(cx).lit == Some(at),
                |r| r.bg(lit),
            )
            .map(|r| {
                if disabled {
                    r.layer_opacity(0.5)
                        .cursor(CursorStyle::OperationNotAllowed)
                } else if owned {
                    r.cursor(CursorStyle::PointingHand)
                } else {
                    r.track_focus(focus).cursor(CursorStyle::PointingHand)
                }
            })
    }

    fn item(
        &self,
        id: ElementId,
        at: usize,
        item: MenuItem,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let t = cx.theme().tokens;
        let (root, on_select) = (self.root.clone(), item.on_select);
        let mut row = self.row(id, at, item.disabled, window, cx);
        row.style().refine(&item.style);
        row.role(Role::MenuItem)
            .aria_label(item.label.clone())
            .when(item.negative, |r| r.text_color(t.destructive.color(1.0)))
            .children(item.icon.map(|icon| {
                div()
                    .flex()
                    .flex_none()
                    .when(!item.negative, |i| {
                        i.text_color(t.muted_foreground.color(1.0))
                    })
                    .child(icon)
            }))
            .child(
                item.content
                    .unwrap_or_else(|| item.label.into_any_element()),
            )
            .children(item.children)
            .when(!item.disabled, |r| {
                r.on_click(move |_, window, cx| {
                    Popup::set_open(&root, false, window, cx);
                    if let Some(f) = &on_select {
                        f(window, cx);
                    }
                })
            })
            .map(|r| item.element.into_iter().fold(r, |r, f| f(r)))
            .into_any_element()
    }

    fn sub(
        &self,
        id: ElementId,
        at: usize,
        sub: MenuSub,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        /// Long enough to cross another item on the way into a submenu.
        const PASSING_MS: u32 = 250;

        let popup = Popup::of(&id, Kind::Auto, sub.on_open_change, window, cx);
        let context = MenuContext {
            root: self.root.clone(),
            popup: popup.clone(),
            items: Items::of(&id, window, cx),
            choices: Rc::default(),
            across: None,
        };
        let t = cx.theme().tokens;
        let muted = t.muted_foreground.color(1.0);
        let open = popup.read(cx).is_open();
        let trigger = self.items.read(cx).handles[at].clone();
        let parent = self.popup.clone();
        let show = {
            let (context, trigger) = (context.clone(), trigger.clone());
            Rc::new(
                move |edge: Option<Edge>, window: &mut Window, cx: &mut App| {
                    Popup::stay(&context.popup, cx);
                    match edge {
                        Some(edge) => context.open_at_edge(Some(&trigger), edge, window, cx),
                        None => Popup::open_from(&context.popup, &trigger, window, cx),
                    }
                },
            )
        };
        // Leaving for somewhere else in the menu it's in, not off the menu, nor into the submenu.
        let hide_soon = {
            let (popup, parent) = (popup.clone(), parent.clone());
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if parent.read(cx).under_pointer(window) && !popup.read(cx).under_pointer(window) {
                    Popup::after(&popup, false, PASSING_MS, window, cx);
                }
            })
        };
        let row = self
            .row(id.clone(), at, sub.disabled, window, cx)
            .role(Role::MenuItem)
            .aria_expanded(open)
            .when(open, |r| r.bg(t.tint.color(0.07)))
            .children(
                sub.icon
                    .map(|icon| div().flex().flex_none().text_color(muted).child(icon)),
            )
            .child(sub.label.clone())
            .child(
                div()
                    .ml_auto()
                    .flex_none()
                    .text_color(muted)
                    .child(Icon::new(IconName::ChevronRightMicro).size(px(16.0))),
            )
            .when(!sub.disabled, |r| {
                let (click, key) = (show.clone(), show.clone());
                r.on_click(move |event, window, cx| {
                    // From the keyboard, its first item takes the focus.
                    let keyboard = matches!(event, ClickEvent::Keyboard(_));
                    click(keyboard.then_some(Edge::First), window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "right" && !event.keystroke.modifiers.modified() {
                        key(Some(Edge::First), window, cx);
                        cx.stop_propagation();
                        window.prevent_default();
                    }
                })
            });
        // Around the row: what takes clicks counts as left while it's pressed.
        let row = div()
            .id((id.clone(), "hover"))
            .flex()
            .flex_col()
            .flex_none()
            .when(!sub.disabled, |r| {
                let leave = hide_soon.clone();
                r.on_hover(move |on, window, cx| {
                    if *on {
                        show(None, window, cx);
                    } else {
                        leave(window, cx);
                    }
                })
            })
            .child(row);
        let (entries, style, label) = (sub.entries, sub.style, sub.label);
        let place = Placement {
            side: Side::Beside,
            align: Align::Start,
            offset: 8.0,
            level: 6.0,
            edge: 0.0,
            ..Placement::default()
        };
        Anchored::new(
            id.clone(),
            popup.clone(),
            place,
            PopupMotion::Grow,
            row,
            move |window, cx| {
                let mut panel = context.panel(id, entries, Some(label), &style, window, cx);
                let back = popup.clone();
                panel.shell = panel
                    .shell
                    .on_hover(move |on, window, cx| {
                        if *on {
                            Popup::stay(&popup, cx);
                        } else {
                            hide_soon(window, cx);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "left" && !event.keystroke.modifiers.modified() {
                            Popup::set_open(&back, false, window, cx);
                            cx.stop_propagation();
                            window.prevent_default();
                        }
                    });
                panel
            },
        )
        .into_any_element()
    }
}

/// Where a tick or a dot goes, before a label.
fn mark(mark: Option<AnyElement>) -> Div {
    div()
        .size(px(16.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .children(mark)
}

impl List {
    fn context(&mut self, id: &ElementId, window: &mut Window, cx: &mut App) -> MenuContext {
        let popup = Popup::of(id, Kind::Auto, self.on_open_change.take(), window, cx);
        Popup::takes_focus(&popup, cx);
        MenuContext {
            root: popup.clone(),
            popup,
            items: Items::of(id, window, cx),
            choices: Rc::default(),
            across: None,
        }
    }

    fn anchored(
        self,
        id: ElementId,
        context: MenuContext,
        place: Placement,
        trigger: AnyElement,
    ) -> Anchored {
        let List {
            mut entries,
            build,
            label,
            style,
            ..
        } = self;
        Anchored::new(
            id.clone(),
            context.popup.clone(),
            place,
            PopupMotion::Grow,
            trigger,
            move |window, cx| {
                entries.extend(build.map(|build| build(window, cx)).into_iter().flatten());
                context.panel(id, entries, label, &style, window, cx)
            },
        )
    }
}

impl RenderOnce for Menu {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = self.list.context(&self.id, window, cx);
        let popup = context.popup.clone();
        Popup::follow(&popup, &self.id, self.open, self.default_open, window, cx);
        let open = popup.read(cx).is_open();
        let trigger = self.trigger.map(|trigger| {
            trigger(
                open,
                Rc::new(move |_, window, cx| Popup::toggle(&popup, window, cx)),
            )
        });
        let place = Placement {
            align: self.align,
            offset: self.offset,
            ..Placement::default()
        };
        let keys = context.clone();
        self.list
            .anchored(
                self.id,
                context,
                place,
                trigger.unwrap_or_else(|| div().into_any_element()),
            )
            .on_trigger_key(move |event, window, cx| {
                let edge = match event.keystroke.key.as_str() {
                    "down" => Edge::First,
                    "up" => Edge::Last,
                    _ => return false,
                };
                keys.open_at_edge(None, edge, window, cx);
                true
            })
    }
}

impl RenderOnce for ContextMenu {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = self.list.context(&self.id, window, cx);
        let child = (self.child)(context.popup.read(cx).is_open());
        let place = Placement {
            offset: 2.0,
            ..Placement::default()
        };
        self.list.anchored(self.id, context, place, child).context()
    }
}

/// A menu's panel drawn in place, with no trigger: for a menu in a window of its own, which its
/// owner opens, sizes to the panel and closes. It looks and works as a Menu's: arrow keys, Home,
/// End and typing move between items; choosing one, or Escape, runs `on_close`. A submenu opens
/// inside the window, so give it room or leave submenus out.
#[derive(IntoElement)]
pub struct MenuPanel {
    id: ElementId,
    on_close: Option<OnClose>,
    highlighted: Option<Option<usize>>,
    scroll: Option<ScrollHandle>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    list: List,
}

type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

impl MenuPanel {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_close: None,
            highlighted: None,
            scroll: None,
            header: None,
            footer: None,
            list: List::default(),
        }
    }

    /// Done with: an item chosen, or Escape.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// Its owner moves the highlight, counting its items from 0 (separators aside): for a menu
    /// whose keys stay with its owner, in a window that doesn't take the keyboard or under a text
    /// box that keeps it. It leaves the focus where it is, and its items never take it.
    pub fn highlighted(mut self, item: Option<usize>) -> Self {
        self.highlighted = Some(item);
        self
    }

    /// Where its list is scrolled (with a most height), for its owner to read or move.
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// Shown above its items, and kept in view while they scroll: a note, a row of buttons.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Shown below its items, and kept in view while they scroll.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl RenderOnce for MenuPanel {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_close = self.on_close.unwrap_or_else(|| Rc::new(|_, _| {}));
        let closed = on_close.clone();
        let owner = self.list.on_open_change.take();
        self.list.on_open_change = Some(Rc::new(move |open, window, cx| {
            if let Some(f) = &owner {
                f(open, window, cx);
            }
            if !open {
                closed(window, cx);
            }
        }));
        let context = self.list.context(&self.id, window, cx);
        let (lit, scroll) = (self.highlighted, self.scroll.take());
        if lit.is_some() {
            Popup::leaves_focus(&context.popup, cx);
        }
        context.items.update(cx, |items, _| {
            items.lit = lit.flatten();
            items.owned = lit.is_some();
            if let Some(scroll) = scroll {
                items.scroll = scroll;
            }
        });
        let popup = context.popup.clone();
        // Always open: its window is its open.
        Popup::follow(&popup, &self.id, Some(true), true, window, cx);
        let List {
            mut entries,
            build,
            label,
            style: owner_style,
            ..
        } = self.list;
        entries.extend(build.map(|build| build(window, cx)).into_iter().flatten());
        let id = self.id;
        // It fills its window, unless its owner sizes it, e.g. to fit its window to it; with a
        // most height it's as tall as its items, up to that.
        let mut style = div().size_full().style().clone();
        if owner_style.max_size.height.is_some() {
            style.size.height = None;
        }
        style.refine(&owner_style);
        let most = style.max_size.height;
        let Panel {
            mut shell,
            mut children,
            ..
        } = Popup::within(&popup, || {
            context.panel(id, entries, label, &style, window, cx)
        });
        let (header, footer) = (self.header, self.footer);
        if let Some(most) = most.filter(|_| header.is_some() || footer.is_some()) {
            // All of it is no taller than it's let be: the items give way, in a list that scrolls,
            // and what's above and below them stays, padded as the items are.
            shell.style().max_size.height = Some(most);
            let rest = div()
                .flex()
                .flex_col()
                .min_h_0()
                .flex_shrink(1.0)
                .children(children);
            let edge = |part: AnyElement| div().flex_none().px(px(6.0)).child(part);
            children = header
                .map(|h| edge(h).pt(px(6.0)).into_any_element())
                .into_iter()
                .chain([rest.into_any_element()])
                .chain(footer.map(|f| edge(f).pb(px(6.0)).into_any_element()))
                .collect();
        } else {
            children = header.into_iter().chain(children).chain(footer).collect();
        }
        let panel = popup.read(cx).panel.clone();
        shell
            // Its owner keeping the keys, a press in it doesn't take them either.
            .when(lit.is_none(), |shell| shell.track_focus(&panel))
            .children(children)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    on_close(window, cx);
                }
            })
    }
}

/// A row of menus, as at the top of an app (File, Edit, View). One Tab stop: ←→ move between the
/// menus, ↓ or Enter opens one; while one is open, ←→ open the one beside it and pointing at
/// another switches to it.
#[derive(IntoElement)]
pub struct Menubar {
    id: ElementId,
    label: Option<SharedString>,
    menus: Vec<(SharedString, Menu)>,
    style: StyleRefinement,
}

impl Menubar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            menus: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Its name for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A menu under `label`: give it its items.
    pub fn menu(mut self, label: impl Into<SharedString>, menu: impl FnOnce(Menu) -> Menu) -> Self {
        let id = child_id(&self.id, self.menus.len());
        self.menus
            .push((label.into(), menu(Menu::new(id).align(Align::Start))));
        self
    }
}

impl gpui::Styled for Menubar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Menubar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let stop = window.use_keyed_state((self.id.clone(), "stop"), cx, |_, _| 0);
        let menus: Vec<_> = self
            .menus
            .into_iter()
            .map(|(label, mut menu)| {
                let context = menu.list.context(&menu.id, window, cx);
                let (focus, visible) = control_focus(&menu.id, window, cx);
                (label, menu, context, focus, visible)
            })
            .collect();
        let bar: Rc<[(MenuContext, FocusHandle)]> = menus
            .iter()
            .map(|(_, _, context, focus, _)| (context.clone(), focus.clone()))
            .collect();
        if let Some(focused) = bar.iter().position(|(_, f)| f.is_focused(window)) {
            stop.update(cx, |stop, _| *stop = focused);
        }
        let stop = (*stop.read(cx)).min(bar.len().saturating_sub(1));
        let any_open = bar.iter().any(|(m, _)| m.popup.read(cx).is_open());

        let labels: Vec<_> = menus
            .into_iter()
            .enumerate()
            .map(|(i, (label, menu, mut context, focus, visible))| {
                let n = bar.len();
                let beside = move |by: isize| (i as isize + by).rem_euclid(n as isize) as usize;
                let popup = context.popup.clone();
                let open = popup.read(cx).is_open();
                context.across = Some({
                    let bar = bar.clone();
                    Rc::new(move |by, window, cx| {
                        let (menu, trigger) = &bar[beside(by)];
                        menu.open_at_edge(Some(trigger), Edge::First, window, cx);
                    })
                });
                let (toggle, point) = (popup.clone(), popup.clone());
                let (hovered, own) = (focus.clone(), focus.clone());
                let (lit, foreground) = (t.tint.color(0.07), t.foreground.color(1.0));
                let trigger = transition(div().id((menu.id.clone(), "label")), 150)
                    .role(Role::MenuItem)
                    .aria_expanded(open)
                    .track_focus(&focus.clone().tab_stop(i == stop))
                    .cursor(CursorStyle::PointingHand)
                    .flex()
                    .items_center()
                    .h(px(32.0))
                    .px(px(12.0))
                    .rounded(px(t.radius))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(if open {
                        foreground
                    } else {
                        t.muted_foreground.color(1.0)
                    })
                    .when(open, |l| l.bg(lit))
                    .when(visible, |l| l.shadow(vec![ring(&t)]))
                    .hover(move |s| s.text_color(foreground))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| {
                        if toggle.read(cx).is_open() {
                            Popup::set_open(&toggle, false, window, cx);
                        } else {
                            Popup::open_from(&toggle, &own, window, cx);
                        }
                    })
                    .on_hover(move |on, window, cx| {
                        // With one open, pointing at another switches to it.
                        if *on && any_open && !open {
                            Popup::open_from(&point, &hovered, window, cx);
                        }
                    })
                    .child(label.clone());
                let place = Placement {
                    align: menu.align,
                    offset: menu.offset,
                    ..Placement::default()
                };
                let (keys, bar) = (context.clone(), bar.clone());
                let mut list = menu.list;
                list.label.get_or_insert(label);
                list.anchored(menu.id, context, place, trigger.into_any_element())
                    .on_trigger_key(move |event, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return false;
                        }
                        let to = match event.keystroke.key.as_str() {
                            "down" | "up" => {
                                let edge = if event.keystroke.key == "down" {
                                    Edge::First
                                } else {
                                    Edge::Last
                                };
                                keys.open_at_edge(Some(&bar[i].1), edge, window, cx);
                                return true;
                            }
                            "left" => beside(-1),
                            "right" => beside(1),
                            "home" => 0,
                            "end" => n - 1,
                            _ => return false,
                        };
                        bar[to].1.focus(window, cx);
                        true
                    })
            })
            .collect();
        let mut row = div()
            .id(self.id)
            .role(Role::MenuBar)
            .when_some(self.label, |b, label| b.aria_label(label))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .rounded(px(t.radius + 2.0))
            .border_1()
            .border_color(t.tint.color(0.1))
            .bg(t.tint.color(0.03))
            .p(px(4.0));
        row.style().refine(&self.style);
        row.children(labels).glow_edge(window)
    }
}
