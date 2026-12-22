use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Entity, FocusHandle, IntoElement,
    KeyDownEvent, RenderOnce, Role, ScrollHandle, SharedString, StyleRefinement, Window, div,
    point, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Collapse,
    Icon, IconName, InputGroupAddon, InputGroupInput, animated_value, ease,
    field_trigger::{FieldProps, field_props},
    fold::fold,
    interaction::{OnChoose, kept},
    options::{LIST_HEIGHT, field_chevron, option_row, scroller},
    popup::{Anchored, Kind, OnOpen, Panel, Placement, Popup, PopupMotion, PopupWidth, popup_look},
    styles::placeholder,
};

/// Something to choose in a [`Combobox`]: a key of its own, and its text, shown and searched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxItem {
    pub key: SharedString,
    pub text: SharedString,
}

impl ComboboxItem {
    pub fn new(key: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            text: text.into(),
        }
    }
}

macro_rules! item_from {
    ($($text:ty),*) => {
        $(impl From<$text> for ComboboxItem {
            /// Its text is its key.
            fn from(text: $text) -> Self {
                let text = SharedString::from(text);
                Self { key: text.clone(), text }
            }
        })*
    };
}
item_from!(&'static str, String, SharedString);

type OnKeys = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type Filter = Rc<dyn Fn(&ComboboxItem, &str) -> bool>;
type RenderItem = Rc<dyn Fn(&ComboboxItem, &mut Window, &mut App) -> AnyElement>;

/// Pick one or several items from a list you can search: a field that opens a panel with a search
/// box and the matching items, drawn only while in view, so thousands stay fast. Keyboard: Enter,
/// Space or ↓ on the field opens it, typing searches, ↑↓ move, Enter chooses, Escape closes.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    items: Rc<[ComboboxItem]>,
    selected_items: Vec<ComboboxItem>,
    multiple: bool,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    default_open: bool,
    on_change: Option<OnChoose>,
    on_values_change: Option<OnKeys>,
    on_query_change: Option<OnChoose>,
    filter: Option<Filter>,
    placeholder: Option<SharedString>,
    search_placeholder: Option<SharedString>,
    field: FieldProps,
    item_height: f32,
    render_item: Option<RenderItem>,
    empty: Option<SharedString>,
    on_create: Option<OnChoose>,
    create_label: Option<Rc<dyn Fn(&str) -> SharedString>>,
    display: Option<AnyElement>,
    style: StyleRefinement,
}

impl Combobox {
    /// Keep long lists in an `Rc<[ComboboxItem]>`, to pass them again without copying.
    pub fn new(id: impl Into<ElementId>, items: impl Into<Rc<[ComboboxItem]>>) -> Self {
        Self {
            id: id.into(),
            items: items.into(),
            selected_items: Vec::new(),
            multiple: false,
            value: None,
            default_value: Vec::new(),
            default_open: false,
            on_change: None,
            on_values_change: None,
            on_query_change: None,
            filter: None,
            placeholder: None,
            search_placeholder: None,
            field: FieldProps::default(),
            item_height: 35.0,
            render_item: None,
            empty: None,
            on_create: None,
            create_label: None,
            display: None,
            style: StyleRefinement::default(),
        }
    }

    /// The chosen item's key, when you keep it; None for none.
    pub fn value(mut self, key: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(key.map(Into::into).into_iter().collect());
        self
    }

    /// The first choice, when it keeps its own.
    pub fn default_value(mut self, key: impl Into<SharedString>) -> Self {
        self.default_value = vec![key.into()];
        self
    }

    /// Called with the key of the item chosen.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Several can be chosen: the field shows them as chips, and the list stays open. Use
    /// `values`, `default_values` and `on_values_change` with it.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// The chosen keys, when you keep them, in the order they were chosen.
    pub fn values(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_values(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_value = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Called with all the chosen keys when one is added or taken away.
    pub fn on_values_change(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_values_change = Some(Rc::new(f));
        self
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Chosen items that aren't in the list (e.g. just created), so the field can still show them.
    pub fn selected_items(mut self, items: impl IntoIterator<Item = ComboboxItem>) -> Self {
        self.selected_items = items.into_iter().collect();
        self
    }

    /// Whether an item matches the search (by default, its text contains it, whatever the case
    /// and accents, by the locale's rules).
    pub fn filter(mut self, filter: impl Fn(&ComboboxItem, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    /// What's typed in the search, as it changes ("" as the panel closes): for items searched
    /// elsewhere, e.g. on a server. Give `filter(|_, _| true)` to show them as they come, and say
    /// it's searching with `empty`.
    pub fn on_query_change(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_change = Some(Rc::new(f));
        self
    }

    /// Shown while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }

    /// Height of every row, in pixels (35 by default).
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = height;
        self
    }

    /// Draws an item your own way, after its tick.
    pub fn render_item<E: IntoElement>(
        mut self,
        f: impl Fn(&ComboboxItem, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_item = Some(Rc::new(move |item, window, cx| {
            f(item, window, cx).into_any_element()
        }));
        self
    }

    /// What the list says when it has nothing: no match, or no items yet.
    pub fn empty(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = Some(message.into());
        self
    }

    /// Offered when the search matches nothing: adds what was typed (Enter works too).
    pub fn on_create(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_create = Some(Rc::new(f));
        self
    }

    /// The row that adds what was typed, "Add …" by default.
    pub fn create_label(mut self, f: impl Fn(&str) -> SharedString + 'static) -> Self {
        self.create_label = Some(Rc::new(f));
        self
    }

    /// Your own display of the value, in place of its text or chips.
    pub fn display(mut self, display: impl IntoElement) -> Self {
        self.display = Some(display.into_any_element());
        self
    }
}

field_props!(Combobox);

/// The search, kept from frame to frame.
struct Search {
    query: SharedString,
    /// The item the keyboard (or pointer) is on.
    active: Option<SharedString>,
    scroll: ScrollHandle,
    input: FocusHandle,
}

const PAD: f32 = 4.0;

#[derive(Clone)]
struct Listing {
    search: Entity<Search>,
    items: Rc<[ComboboxItem]>,
    /// Which of the items match the search.
    matches: Rc<[usize]>,
    chosen: Rc<[SharedString]>,
    toggle: OnChoose,
    set_query: OnChoose,
    on_create: Option<OnChoose>,
    row: f32,
}

impl Listing {
    fn go(&self, by: isize, window: &mut Window, cx: &mut App) {
        let n = self.matches.len();
        if n == 0 {
            return;
        }
        let active = self.search.read(cx).active.clone();
        let at = active.and_then(|key| self.matches.iter().position(|m| self.items[*m].key == key));
        let to = match at {
            Some(at) => (at as isize + by).rem_euclid(n as isize) as usize,
            None if by > 0 => 0,
            None => n - 1,
        };
        self.search.update(cx, |search, _| {
            search.active = Some(self.items[self.matches[to]].key.clone());
            // As little as shows it whole, and the list's own padding at either end.
            let height = (n as f32 * self.row + 2.0 * PAD).min(LIST_HEIGHT);
            let top = to as f32 * self.row;
            let from = -f32::from(search.scroll.offset().y);
            let past = top + self.row + 2.0 * PAD - height;
            let scroll = from.min(top).max(past);
            search.scroll.set_offset(point(px(0.0), px(-scroll)));
        });
        window.refresh();
    }

    fn create(&self, window: &mut Window, cx: &mut App) {
        let query = self.search.read(cx).query.clone();
        if let Some(create) = &self.on_create
            && !query.is_empty()
        {
            create(&query, window, cx);
            (self.set_query)(&SharedString::default(), window, cx);
        }
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        match event.keystroke.key.as_str() {
            "down" => self.go(1, window, cx),
            "up" => self.go(-1, window, cx),
            "enter" => match self.search.read(cx).active.clone() {
                Some(active) => (self.toggle)(&active, window, cx),
                None if self.matches.is_empty() => self.create(window, cx),
                None => {}
            },
            _ => return false,
        }
        true
    }
}

/// How the panel's parts look and read.
struct Look {
    label: Option<SharedString>,
    search_placeholder: SharedString,
    render_item: Option<RenderItem>,
    empty: SharedString,
    create_label: Option<Rc<dyn Fn(&str) -> SharedString>>,
}

impl Listing {
    fn panel(self, id: ElementId, look: Look, window: &mut Window, cx: &mut App) -> Panel {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let search = self.search.read(cx);
        let (query, active, scroll, input) = (
            search.query.clone(),
            search.active.clone(),
            search.scroll.clone(),
            search.input.clone(),
        );
        let (typing, keys) = (self.set_query.clone(), self.clone());
        let mut field = InputGroupInput::new((id.clone(), "search"))
            .track_focus(&input)
            .placeholder(look.search_placeholder)
            .aria_label(m.search_options())
            .value(query.clone())
            .on_change(move |text, window, cx| typing(text, window, cx));
        field.text.on_key = Some(Rc::new(move |event, window, cx| {
            keys.key(event, window, cx)
        }));

        let n = self.matches.len();
        let total = n as f32 * self.row;
        // A few more than show, so a scroll brings in rows already there.
        const PAST: usize = 5;
        let from = (-f32::from(scroll.offset().y) - PAD).max(0.0);
        let first = ((from / self.row) as usize).saturating_sub(PAST).min(n);
        let last = (((from + LIST_HEIGHT) / self.row).ceil() as usize + PAST).min(n);
        let rows: Vec<_> = (first..last)
            .map(|i| {
                let item = &self.items[self.matches[i]];
                let content = match &look.render_item {
                    Some(render) => render(item, window, cx),
                    None => item.text.clone().into_any_element(),
                };
                let lit = active.as_ref() == Some(&item.key);
                let row = option_row(
                    ((id.clone(), "option").into(), item.key.clone()),
                    self.chosen.contains(&item.key),
                    lit,
                    &t,
                    content,
                );
                let (search, over) = (self.search.clone(), item.key.clone());
                let (toggle, key) = (self.toggle.clone(), item.key.clone());
                row.aria_label(item.text.clone())
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(n)
                    .absolute()
                    .left_0()
                    .w_full()
                    .top(px(i as f32 * self.row))
                    .h(px(self.row))
                    .on_mouse_move(move |_, window, cx| {
                        if search.read(cx).active.as_ref() != Some(&over) {
                            search.update(cx, |s, _| s.active = Some(over.clone()));
                            window.refresh();
                        }
                    })
                    .on_click(move |_, window, cx| toggle(&key, window, cx))
            })
            .collect();
        let line = |row: gpui::Div| {
            row.px(px(12.0))
                .py(px(8.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
        };
        let nothing = (n == 0).then(|| {
            if query.is_empty() || self.on_create.is_none() {
                return line(div())
                    .text_color(t.muted_foreground.color(1.0))
                    .cursor(CursorStyle::OperationNotAllowed)
                    .child(look.empty)
                    .into_any_element();
            }
            let text = match look.create_label {
                Some(label) => label(&query),
                None => m.add(&query).into(),
            };
            let (list, lit) = (self.clone(), t.muted.color(1.0));
            line(div())
                .id((id.clone(), "create"))
                .role(Role::ListBoxOption)
                .aria_label(text.clone())
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| s.bg(lit))
                .on_click(move |_, window, cx| list.create(window, cx))
                .child(text)
                .into_any_element()
        });
        let list = scroller(
            &id,
            &scroll,
            px(LIST_HEIGHT).into(),
            |view| {
                view.role(Role::ListBox)
                    .when_some(look.label, |l, label| l.aria_label(label))
                    .py(px(PAD))
                    .child(div().relative().flex_none().h(px(total)).children(rows))
                    .children(nothing)
            },
            window,
            cx,
        );
        Panel {
            shell: popup_look(div().id((id, "panel")), cx.theme())
                .flex()
                .flex_col(),
            children: vec![
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(40.0))
                    .gap(px(8.0))
                    .px(px(12.0))
                    .border_b_1()
                    .border_color(t.tint.color(0.1))
                    .child(InputGroupAddon::new().child(Icon::new(IconName::Search).size(px(16.0))))
                    .child(field)
                    .into_any_element(),
                list,
            ],
            rows: false,
        }
    }
}

/// A chosen item in the field, with a × that takes it away.
#[derive(IntoElement)]
struct Chip {
    id: ElementId,
    item: ComboboxItem,
    disabled: bool,
    remove: OnChoose,
}

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered = window.use_keyed_state((self.id.clone(), "hovered"), cx, |_, _| false);
        let to = if *hovered.read(cx) { 90.0 } else { 0.0 };
        let turn = (self.id.clone(), "turn");
        let turn = animated_value(turn, to, to, 300, ease::standard(), window, cx);
        let label = cx.locale().messages.remove(&self.item.text);
        let radius = cx.theme().tokens.radius;
        let (remove, key) = (self.remove, self.item.key);
        Badge::new()
            .variant(BadgeVariant::Secondary)
            .h(px(24.0))
            .gap(px(8.0))
            .pr(px(4.0))
            .child(self.item.text)
            .child(
                div()
                    .id((self.id.clone(), "x"))
                    .relative()
                    // Capitals sit above their line box's centre: this centres the × on them.
                    .top(px(-1.0))
                    .on_hover(move |on, window, cx| {
                        hovered.update(cx, |h, _| *h = *on);
                        window.refresh();
                    })
                    .child(
                        Button::new((self.id, "remove"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .size_4()
                            .rounded(px(radius - 4.0))
                            .label(label)
                            .disabled(self.disabled)
                            .child(Icon::new(IconName::XMark).size(px(12.0)).turn(turn))
                            .on_click(move |_, window, cx| {
                                // Removing a chip doesn't open the list.
                                cx.stop_propagation();
                                remove(&key, window, cx);
                            }),
                    ),
            )
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = cx.locale();
        let field = self.field.trigger(&self.id, window, cx);
        let (focus, disabled) = (field.focus.clone(), field.disabled);
        let default = self.default_value;
        let (chosen, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let search = window.use_keyed_state((self.id.clone(), "search"), cx, |_, cx| Search {
            query: SharedString::default(),
            active: None,
            scroll: ScrollHandle::new(),
            input: cx.focus_handle(),
        });
        let set_query: OnChoose = {
            let (search, on_change) = (search.clone(), self.on_query_change);
            Rc::new(move |query, window, cx| {
                if search.read(cx).query == *query {
                    return;
                }
                search.update(cx, |search, _| {
                    search.query = query.clone();
                    search.active = None;
                    // New results show from the top.
                    search.scroll.set_offset(point(px(0.0), px(0.0)));
                });
                if let Some(f) = &on_change {
                    f(query, window, cx);
                }
                window.refresh();
            })
        };
        let on_open: OnOpen = {
            let (search, set_query) = (search.clone(), set_query.clone());
            Rc::new(move |open, window, cx| {
                if open {
                    let input = search.read(cx).input.clone();
                    input.focus(window, cx);
                } else {
                    // Each opening starts fresh: the whole list, nothing highlighted.
                    set_query(&SharedString::default(), window, cx);
                    search.update(cx, |search, _| {
                        search.active = None;
                        search.scroll.set_offset(point(px(0.0), px(0.0)));
                    });
                }
            })
        };
        let popup = Popup::of(&self.id, Kind::Auto, Some(on_open.clone()), window, cx);
        let was = popup.read(cx).is_open();
        Popup::follow(&popup, &self.id, None, self.default_open, window, cx);
        let open = popup.read(cx).is_open();
        if open && !was {
            on_open(true, window, cx);
        }

        let toggle: OnChoose = {
            let (chosen, popup, multiple) = (chosen.clone(), popup.clone(), self.multiple);
            let (one, many) = (self.on_change, self.on_values_change);
            Rc::new(move |key, window, cx| {
                let next = if !multiple {
                    vec![key.clone()]
                } else if chosen.contains(key) {
                    chosen.iter().filter(|k| *k != key).cloned().collect()
                } else {
                    let mut next = chosen.clone();
                    next.push(key.clone());
                    next
                };
                store.update(cx, |v, _| *v = next.clone());
                if multiple {
                    if let Some(f) = &many {
                        f(&next, window, cx);
                    }
                } else {
                    if let Some(f) = &one {
                        f(key, window, cx);
                    }
                    Popup::set_open(&popup, false, window, cx);
                }
                window.refresh();
            })
        };

        let query = search.read(cx).query.clone();
        let folded = fold(&query, &locale.locale);
        let matches: Rc<[usize]> = (0..self.items.len())
            .filter(|i| {
                let item = &self.items[*i];
                query.is_empty()
                    || match &self.filter {
                        Some(filter) => filter(item, &query),
                        None => fold(&item.text, &locale.locale).contains(&folded),
                    }
            })
            .collect();
        // Those chosen with text to show: one without (an empty "nothing chosen" item) shows the
        // placeholder.
        let shown: Vec<ComboboxItem> = chosen
            .iter()
            .filter_map(|key| {
                self.items
                    .iter()
                    .chain(&self.selected_items)
                    .find(|item| item.key == *key && !item.text.is_empty())
                    .cloned()
            })
            .collect();
        let says: Vec<_> = shown.iter().map(|item| item.text.to_string()).collect();
        let value = if let Some(display) = self.display {
            display
        } else if shown.is_empty() {
            let text = self
                .placeholder
                .unwrap_or_else(|| locale.messages.select_placeholder());
            div()
                .truncate()
                .text_color(placeholder(&t))
                .child(text)
                .into_any_element()
        } else if !self.multiple {
            div()
                .truncate()
                .child(shown[0].text.clone())
                .into_any_element()
        } else {
            let (id, field, toggle) = (self.id.clone(), focus.clone(), toggle.clone());
            // The × goes with its chip: the focus goes to the field.
            let remove: OnChoose = Rc::new(move |key, window, cx| {
                field.focus(window, cx);
                toggle(key, window, cx);
            });
            Collapse::new((self.id.clone(), "chips"), shown.len(), move |i, _, _| {
                let item = shown[i].clone();
                Chip {
                    id: ((id.clone(), "chip").into(), item.key.clone()).into(),
                    item,
                    disabled,
                    remove: remove.clone(),
                }
            })
            .badge_height(px(24.0))
            .w_full()
            .gap(px(4.0))
            .into_any_element()
        };

        let muted = t.muted_foreground.color(1.0);
        let trigger = field.shell(
            self.id.clone(),
            open,
            (!says.is_empty()).then(|| says.join(", ").into()),
            &self.style,
            |f| f.w(px(224.0)).flex_none(),
            cx,
        );
        let trigger = trigger
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(4.0))
                    .overflow_hidden()
                    .when(disabled, |v| v.text_color(muted))
                    .child(value),
            )
            .child(field_chevron(&self.id, open, muted, window, cx))
            .when(!disabled, |f| {
                let popup = popup.clone();
                f.on_click(move |event, window, cx| {
                    if !matches!(event, ClickEvent::Keyboard(_)) {
                        Popup::toggle(&popup, window, cx);
                    }
                })
            });

        let listing = Listing {
            search,
            items: self.items,
            matches,
            chosen: chosen.into(),
            toggle,
            set_query,
            on_create: self.on_create,
            row: self.item_height,
        };
        let look = Look {
            label: field.label,
            search_placeholder: self
                .search_placeholder
                .unwrap_or_else(|| locale.messages.search()),
            render_item: self.render_item,
            empty: self.empty.unwrap_or_else(|| locale.messages.no_results()),
            create_label: self.create_label,
        };
        let place = Placement {
            offset: 5.0,
            width: PopupWidth::Match,
            ..Placement::default()
        };
        let (id, opens) = (self.id.clone(), popup.clone());
        let anchored = Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            trigger,
            move |window, cx| listing.panel(id, look, window, cx),
        );
        if disabled {
            return anchored;
        }
        anchored.on_trigger_key(move |event, window, cx| {
            let key = event.keystroke.key.as_str();
            // A chip's × has its own Enter and Space.
            let opened = focus.is_focused(window)
                && !event.keystroke.modifiers.modified()
                && ["enter", "space", "down"].contains(&key);
            if opened {
                Popup::set_open(&opens, true, window, cx);
            }
            opened
        })
    }
}
