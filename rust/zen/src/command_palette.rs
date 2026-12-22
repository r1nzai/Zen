use std::rc::Rc;

use gpui::{
    AnyElement, App, Corners, CursorStyle, Div, ElementId, Entity, IntoElement, KeyDownEvent,
    Pixels, RenderOnce, Role, ScrollHandle, SharedString, Size, Stateful, StyleRefinement, Styled,
    Subscription, Window, div, point, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, InputGroupInput, TextSize, ZenTextExt, child_id, css_shadow,
    dialog::{modal_light, modal_look},
    fold::fold,
    options::scroller,
    popup::{Modal, ModalPlace, OnOpen},
};

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type OnSelect = Rc<dyn Fn(&mut Window, &mut App)>;

/// Something a command palette finds, and does.
#[derive(Clone)]
pub struct CommandItem {
    id: SharedString,
    label: SharedString,
    group: SharedString,
    keywords: Vec<SharedString>,
    icon: Option<Draw>,
    hint: Option<Draw>,
    on_select: OnSelect,
}

impl CommandItem {
    pub fn new(
        label: impl Into<SharedString>,
        on_select: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let label = label.into();
        Self {
            id: label.clone(),
            label,
            group: SharedString::default(),
            keywords: Vec::new(),
            icon: None,
            hint: None,
            on_select: Rc::new(on_select),
        }
    }

    /// Unique among the items; the label by default.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Items with the same group are listed together, under it.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = group.into();
        self
    }

    /// More words it's found by.
    pub fn keywords<S: Into<SharedString>>(mut self, words: impl IntoIterator<Item = S>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    pub fn icon(self, icon: impl Into<Icon>) -> Self {
        let icon = icon.into().size(px(16.0));
        self.icon_with(move |_, _| icon.clone().into_any_element())
    }

    /// What's before its label: a 16px picture, say.
    pub fn icon_with(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.icon = Some(Rc::new(draw));
        self
    }

    /// Shown at its end: a shortcut, or where it goes.
    pub fn hint(self, hint: impl Into<SharedString>) -> Self {
        let hint = hint.into();
        self.hint_with(move |_, _| hint.clone().into_any_element())
    }

    pub fn hint_with(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.hint = Some(Rc::new(draw));
        self
    }
}

/// The items matching `query`: each of its words is in the label, keywords or group, whatever the
/// case and accents. Labels starting with it come first.
fn search(items: &[CommandItem], query: &str, locale: &str) -> Vec<usize> {
    let q = fold(query.trim(), locale);
    let words: Vec<_> = q.split_whitespace().collect();
    if words.is_empty() {
        return (0..items.len()).collect();
    }
    let found = items.iter().enumerate().filter(|(_, item)| {
        let mut text = item.label.to_string();
        for more in item.keywords.iter().chain([&item.group]) {
            text = text + " " + more;
        }
        let text = fold(&text, locale);
        words.iter().all(|word| text.contains(word))
    });
    let mut found: Vec<_> = found.map(|(i, _)| i).collect();
    found.sort_by_key(|i| !fold(&items[*i].label, locale).starts_with(&q));
    found
}

struct State {
    was_open: bool,
    query: SharedString,
    active: usize,
    scroll: ScrollHandle,
    shortcut: Option<(SharedString, Subscription)>,
    ask: Option<OnOpen>,
}

/// Search everything and act on it (pages, commands, records): a field over a list that narrows as
/// it's typed in. The arrow keys move, Enter runs the item and closes. `open` is yours, as a
/// Dialog's; `shortcut` opens it from anywhere in the window. Put it anywhere: it takes no room.
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    open: bool,
    on_open_change: Option<OnOpen>,
    items: Vec<CommandItem>,
    placeholder: Option<SharedString>,
    empty: Option<SharedString>,
    label: Option<SharedString>,
    shortcut: Option<SharedString>,
    style: StyleRefinement,
}

impl CommandPalette {
    pub fn new(
        id: impl Into<ElementId>,
        open: bool,
        items: impl IntoIterator<Item = CommandItem>,
    ) -> Self {
        Self {
            id: id.into(),
            open,
            on_open_change: None,
            items: items.into_iter().collect(),
            placeholder: None,
            empty: None,
            label: None,
            shortcut: None,
            style: StyleRefinement::default(),
        }
    }

    /// Asked to open (its shortcut) or close: set `open` from it.
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Shown when nothing matches.
    pub fn empty(mut self, empty: impl Into<SharedString>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    /// Names the palette and its list, for screen readers.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Opens with this key and Cmd on macOS, or Ctrl, anywhere in the window: `"k"`, usually.
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.shortcut = Some(key.into());
        self
    }
}

impl Styled for CommandPalette {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const PAD: f32 = 8.0;
const ROW: f32 = 40.0;
const GROUP_GAP: f32 = 8.0;
const FIELD: f32 = 56.0;

/// A group's label: 8px over it, 4px under.
fn group_label_height() -> f32 {
    TextSize::Xs2.line_height() + 12.0
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "palette"), cx, |_, _| State {
            was_open: false,
            query: SharedString::default(),
            active: 0,
            scroll: ScrollHandle::new(),
            shortcut: None,
            ask: None,
        });
        let (open, shortcut) = (self.open, self.shortcut.clone());
        let ask = self.on_open_change.clone();
        let listens = state.read(cx).shortcut.as_ref().map(|s| s.0.clone());
        if listens != shortcut {
            let (weak, here) = (state.downgrade(), window.window_handle());
            let listener = shortcut.map(|key| {
                let pressed = key.clone();
                let subscription = cx.intercept_keystrokes(move |event, window, cx| {
                    let keys = event.keystroke.modifiers;
                    let opens = window.window_handle() == here
                        && event.keystroke.key.to_lowercase() == *pressed
                        && (keys.platform || keys.control)
                        && !keys.alt
                        && !keys.shift;
                    if opens
                        && let Some(state) = weak.upgrade()
                        && let Some(ask) = state.read(cx).ask.clone()
                    {
                        ask(true, window, cx);
                        cx.stop_propagation();
                    }
                });
                (key, subscription)
            });
            state.update(cx, |s, _| s.shortcut = listener);
        }
        state.update(cx, |s, _| {
            s.ask = ask.clone();
            // Each time it opens, it starts afresh.
            if open && !s.was_open {
                s.query = SharedString::default();
                s.active = 0;
                s.scroll.set_offset(point(px(0.0), px(0.0)));
            }
            s.was_open = open;
        });
        let id = self.id.clone();
        Modal::new(
            &id,
            open,
            ModalPlace::Top(0.12),
            true,
            ask,
            window,
            cx,
            move |view, window, cx| self.panel(state, view, window, cx),
        )
    }
}

/// The items shown, and where each is in the list.
struct Shown {
    items: Rc<[CommandItem]>,
    /// The group each is under, and where its row starts from the list's top.
    rows: Vec<(usize, f32)>,
    groups: Vec<(SharedString, Vec<usize>)>,
    height: f32,
    total: f32,
}

impl Shown {
    fn of(items: Vec<CommandItem>, found: Vec<usize>, most: f32) -> Self {
        let mut groups: Vec<(SharedString, Vec<usize>)> = Vec::new();
        for (n, i) in found.iter().enumerate() {
            let group = &items[*i].group;
            match groups.iter_mut().find(|(name, _)| name == group) {
                Some((_, rows)) => rows.push(n),
                None => groups.push((group.clone(), vec![n])),
            }
        }
        let mut rows: Vec<_> = found.into_iter().map(|i| (i, 0.0)).collect();
        let mut y = PAD;
        for (g, (name, inside)) in groups.iter().enumerate() {
            if g > 0 {
                y += GROUP_GAP;
            }
            if !name.is_empty() {
                y += group_label_height();
            }
            for n in inside {
                rows[*n].1 = y;
                y += ROW;
            }
        }
        let total = y + PAD;
        Self {
            items: items.into(),
            rows,
            groups,
            height: total.min(most),
            total,
        }
    }

    /// Moves to row `n`, scrolling as little as shows it whole.
    fn go(&self, state: &Entity<State>, n: usize, window: &mut Window, cx: &mut App) {
        let Some((_, top)) = self.rows.get(n) else {
            return;
        };
        state.update(cx, |s, _| {
            s.active = n;
            let from = -f32::from(s.scroll.offset().y);
            let to = from.min(*top).max(top + ROW - self.height);
            s.scroll.set_offset(point(px(0.0), px(-to)));
        });
        window.refresh();
    }

    fn key(
        &self,
        event: &KeyDownEvent,
        state: &Entity<State>,
        ask: &Option<OnOpen>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let n = self.rows.len();
        let active = state.read(cx).active.min(n.saturating_sub(1));
        let control = event.keystroke.modifiers.control;
        let to = match event.keystroke.key.as_str() {
            "enter" => {
                self.run(active, ask, window, cx);
                return true;
            }
            _ if n == 0 => return false,
            "down" => (active + 1) % n,
            "up" => (active + n - 1) % n,
            "home" if control => 0,
            "end" if control => n - 1,
            _ => return false,
        };
        self.go(state, to, window, cx);
        true
    }

    fn run(&self, n: usize, ask: &Option<OnOpen>, window: &mut Window, cx: &mut App) {
        let Some((item, _)) = self.rows.get(n) else {
            return;
        };
        if let Some(ask) = ask {
            ask(false, window, cx);
        }
        (self.items[*item].on_select)(window, cx);
    }
}

impl CommandPalette {
    fn panel(
        self,
        state: Entity<State>,
        view: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let t = cx.theme().tokens;
        let locale = cx.locale().clone();
        let m = locale.messages;
        let id = self.id;
        let label = self.label.unwrap_or_else(|| m.commands());
        let (query, active, scroll) = {
            let s = state.read(cx);
            (s.query.clone(), s.active, s.scroll.clone())
        };
        let found = search(&self.items, &query, &locale.locale);
        let most = f32::from(view.height * 0.6).min(384.0);
        let shown = Rc::new(Shown::of(self.items, found, most));
        let active = active.min(shown.rows.len().saturating_sub(1));
        let ask = self.on_open_change;

        let mut field = InputGroupInput::new((id.clone(), "search"))
            .placeholder(self.placeholder.unwrap_or_else(|| m.search()))
            .aria_label(label.clone())
            .value(query)
            .on_change({
                let state = state.clone();
                move |text, window, cx| {
                    state.update(cx, |s, _| {
                        s.query = text.clone();
                        s.active = 0;
                        s.scroll.set_offset(point(px(0.0), px(0.0)));
                    });
                    window.refresh();
                }
            })
            .h(px(FIELD))
            .flex_none()
            .px(px(20.0))
            .text(TextSize::Base)
            .border_b_1()
            .border_color(t.tint.color(0.07));
        field.text.role = Some(Role::EditableComboBox);
        field.text.on_key = Some(Rc::new({
            let (shown, state, ask) = (shown.clone(), state.clone(), ask.clone());
            move |event, window, cx| shown.key(event, &state, &ask, window, cx)
        }));

        let muted = t.muted_foreground.color(1.0);
        let mut groups = Vec::new();
        for (g, (name, rows)) in shown.groups.iter().enumerate() {
            let rows: Vec<_> = rows
                .iter()
                .map(|&n| {
                    let item = &shown.items[shown.rows[n].0];
                    let lit = n == active;
                    let icon = item.icon.as_ref().map(|draw| draw(window, cx));
                    let hint = item.hint.as_ref().map(|draw| draw(window, cx));
                    let (over, state) = (shown.clone(), state.clone());
                    let (click, ask) = (shown.clone(), ask.clone());
                    div()
                        .id(((id.clone(), "option").into(), item.id.clone()))
                        .role(Role::ListBoxOption)
                        .aria_label(item.label.clone())
                        .aria_selected(lit)
                        .when(lit, |row| row.aria_active_descendant())
                        .aria_position_in_set(n + 1)
                        .aria_size_of_set(shown.rows.len())
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(12.0))
                        .h(px(ROW))
                        .px(px(12.0))
                        .rounded(px(t.radius))
                        .text(TextSize::Sm)
                        .text_color(muted)
                        .cursor(CursorStyle::PointingHand)
                        .when(lit, |row| {
                            let ring = t.primary.color(0.25);
                            row.bg(t.primary.color(0.15))
                                .text_color(t.foreground.color(1.0))
                                .shadow(vec![css_shadow(ring, 0.0, 0.0, 0.0, 1.0, true)])
                        })
                        .on_mouse_move(move |_, window, cx| {
                            if state.read(cx).active != n {
                                over.go(&state, n, window, cx);
                            }
                        })
                        .on_click(move |_, window, cx| click.run(n, &ask, window, cx))
                        .children(icon)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(item.label.clone()),
                        )
                        .children(hint.map(|hint| {
                            div()
                                .flex_none()
                                .text(TextSize::Xs)
                                .text_color(muted)
                                .child(hint)
                        }))
                })
                .collect();
            let group = div()
                .id(child_id(&id, g))
                .role(Role::Group)
                .when(!name.is_empty(), |group| group.aria_label(name.clone()))
                .flex()
                .flex_none()
                .flex_col()
                .when(g > 0, |group| group.mt(px(GROUP_GAP)))
                .when(!name.is_empty(), |group| {
                    group.child(
                        div()
                            .px(px(12.0))
                            .pt(px(8.0))
                            .pb(px(4.0))
                            .text(TextSize::Xs2)
                            .tracking_widest()
                            .text_color(muted)
                            .child(SharedString::from(name.to_uppercase())),
                    )
                })
                .children(rows);
            groups.push(group);
        }
        let nothing = shown.rows.is_empty().then(|| {
            div()
                .px(px(12.0))
                .py(px(32.0))
                .text_center()
                .text(TextSize::Sm)
                .text_color(muted)
                .child(self.empty.unwrap_or_else(|| m.no_results()))
        });
        debug_assert!(shown.total >= shown.height);
        let list = scroller(
            &id,
            &scroll,
            px(most).into(),
            |view| {
                view.role(Role::ListBox)
                    .aria_label(label.clone())
                    .p(px(PAD))
                    .children(groups)
                    .children(nothing)
            },
            window,
            cx,
        );
        let radius = px(t.radius + 2.0);
        let mut shell = modal_look(div().id((id, "panel")), cx.theme())
            .role(Role::Dialog)
            .aria_modal(true)
            .aria_label(label)
            .relative()
            .flex()
            .flex_col()
            .w(px(576.0))
            .max_w(view.width - px(32.0))
            .rounded(radius);
        shell.style().refine(&self.style);
        shell
            .child(field)
            .child(list)
            .child(modal_light(Corners::all(radius)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str) -> CommandItem {
        CommandItem::new(label.to_string(), |_, _| {})
    }

    #[test]
    fn finds_every_word_whatever_its_case_and_accents() {
        let items = [
            item("New café").group("Create"),
            item("Open settings").keywords(["preferences"]),
            item("Settings"),
        ];
        assert_eq!(search(&items, " ", "en"), [0, 1, 2]);
        assert_eq!(search(&items, "CAFE cre", "en"), [0]);
        assert_eq!(search(&items, "pref", "en"), [1]);
        // Those starting with it first.
        assert_eq!(search(&items, "settings", "en"), [2, 1]);
        assert!(search(&items, "settings x", "en").is_empty());
    }

    #[test]
    fn rows_are_where_their_groups_put_them() {
        let items = vec![item("a").group("G"), item("b"), item("c").group("G")];
        let shown = Shown::of(items, vec![0, 1, 2], 100.0);
        let label = group_label_height();
        let tops: Vec<_> = shown.rows.iter().map(|r| r.1).collect();
        assert_eq!(tops, [8.0 + label, 96.0 + label, 48.0 + label]);
        assert_eq!((shown.height, shown.total), (100.0, 144.0 + label));
    }
}
