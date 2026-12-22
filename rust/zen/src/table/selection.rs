//! Picking rows, and acting on them all.

use std::{cell::RefCell, collections::HashSet, hash::Hash, rc::Rc};

use gpui::{
    AnyElement, App, Corners, CursorStyle, Edges, ElementId, FontWeight, IntoElement, Live,
    RenderOnce, Role, SharedString, StyleRefinement, Window, anchored, deferred, div, point,
    prelude::*, px,
};

use super::TableCell;
use crate::{
    ActiveLocale, ActiveTheme, Checkbox, GlassExt, Icon, IconName, Motion, MotionExt, TextSize,
    ZenTextExt, css_shadow,
    interaction::control_focus,
    macros::styled_parent,
    pointer::edge_light_layer,
    styles::{ring, top_light},
};

/// Which rows are selected, by key: give it the keys in the order shown. Shift-click selects (or
/// clears) every row between the last one clicked and this one. Keys no longer shown drop out.
pub fn use_selection<K: Clone + Eq + Hash + 'static>(
    id: impl Into<ElementId>,
    keys: impl IntoIterator<Item = K>,
    window: &mut Window,
    cx: &mut App,
) -> Selection<K> {
    let id = id.into();
    let picked = window
        .use_keyed_state((id.clone(), "selection"), cx, |_, _| {
            Rc::new(RefCell::new(Picked {
                chosen: HashSet::new(),
                anchor: None,
            }))
        })
        .read(cx)
        .clone();
    let keys: Rc<[K]> = keys.into_iter().collect();
    let shown: HashSet<&K> = keys.iter().collect();
    picked.borrow_mut().chosen.retain(|key| shown.contains(key));
    Selection { id, keys, picked }
}

struct Picked<K> {
    chosen: HashSet<K>,
    anchor: Option<K>,
}

/// See [`use_selection`].
#[derive(Clone)]
pub struct Selection<K> {
    id: ElementId,
    keys: Rc<[K]>,
    picked: Rc<RefCell<Picked<K>>>,
}

impl<K: Clone + Eq + Hash + 'static> Selection<K> {
    pub fn is_selected(&self, key: &K) -> bool {
        self.picked.borrow().chosen.contains(key)
    }

    /// The selected keys, in the order shown.
    pub fn selected(&self) -> Vec<K> {
        let picked = self.picked.borrow();
        let keys = self.keys.iter().filter(|key| picked.chosen.contains(key));
        keys.cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.picked.borrow().chosen.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&self, window: &mut Window) {
        self.picked.borrow_mut().chosen.clear();
        window.refresh();
    }

    fn set(&self, keys: &[K], on: bool, window: &mut Window) {
        let mut picked = self.picked.borrow_mut();
        for key in keys {
            if on {
                picked.chosen.insert(key.clone());
            } else {
                picked.chosen.remove(key);
            }
        }
        window.refresh();
    }

    fn pick(&self, at: usize, on: bool, range: bool, window: &mut Window) {
        let key = &self.keys[at];
        let anchor = self.picked.borrow().anchor.clone().filter(|_| range);
        let from = anchor.and_then(|anchor| self.keys.iter().position(|k| *k == anchor));
        let from = from.unwrap_or(at);
        self.set(&self.keys[from.min(at)..=from.max(at)], on, window);
        self.picked.borrow_mut().anchor = Some(key.clone());
    }

    /// The checkbox cell of `key`'s row; `label` names it ("Select Rent").
    pub fn cell(&self, key: &K, label: impl Into<SharedString>) -> TableCell {
        let selection = self.clone();
        let at = self.keys.iter().position(|k| k == key);
        let id = (self.id.clone(), format!("select-{}", at.unwrap_or(0)));
        checkbox_cell(
            Checkbox::new(id)
                .label(label)
                .checked(self.is_selected(key))
                .on_change(move |on, window, _| {
                    if let Some(at) = at {
                        let range = window.modifiers().shift;
                        selection.pick(at, on, range, window)
                    }
                }),
        )
    }

    /// The header's checkbox, for every row at once: a dash when only some are.
    pub fn head(&self, cx: &App) -> TableCell {
        let count = self.len();
        let all = count > 0 && count == self.keys.len();
        let some = count > 0 && !all;
        let selection = self.clone();
        checkbox_cell(
            Checkbox::new((self.id.clone(), "select-all"))
                .label(cx.locale().messages.select_all())
                .checked(all)
                .indeterminate(some)
                .on_change(move |on, window, _| {
                    selection.set(&selection.keys, on && !some, window);
                }),
        )
    }
}

fn checkbox_cell(checkbox: Checkbox) -> TableCell {
    TableCell::new()
        .column_width(px(40.0))
        .pr_0()
        .child(div().flex().child(checkbox))
}

type OnClear = Rc<dyn Fn(&mut Window, &mut App)>;
type CountLabel = Rc<dyn Fn(usize) -> String>;

/// What to do with the selected rows: how many there are, your actions, and a × to clear the
/// selection. Floats at the bottom of the window while any are selected.
#[derive(IntoElement)]
pub struct SelectionBar {
    count: usize,
    on_clear: OnClear,
    label: Option<CountLabel>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SelectionBar {
    pub fn new(count: usize, on_clear: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            count,
            on_clear: Rc::new(on_clear),
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The count as text, in place of "3 selected".
    pub fn label(mut self, label: impl Fn(usize) -> String + 'static) -> Self {
        self.label = Some(Rc::new(label));
        self
    }
}

styled_parent!(SelectionBar);

impl RenderOnce for SelectionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.count == 0 {
            return div().absolute().into_any_element();
        }
        let theme = *cx.theme();
        let t = &theme.tokens;
        let m = cx.locale().messages;
        let label = match &self.label {
            Some(label) => label(self.count),
            None => m.selected_count(self.count as i64),
        };
        let clear = ElementId::from("zen-selection-clear");
        let (focus, focus_visible) = control_focus(&clear, window, cx);
        let (foreground, tint) = (t.foreground.color(1.0), t.tint.color(0.1));
        let on_clear = self.on_clear;
        let view = window.viewport_size();
        let radius = px(t.radius + 6.0);
        let shadow = css_shadow(
            gpui::hsla(0.0, 0.0, 0.0, 0.6),
            0.0,
            12.0,
            40.0,
            -12.0,
            false,
        );
        let mut bar = div()
            .id("zen-selection")
            .role(Role::Toolbar)
            .aria_label(m.selection())
            .occlude()
            .glass(&theme)
            .glass_blur()
            .shadow(vec![top_light(0.06), shadow])
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded(radius)
            .py(px(8.0))
            .pl(px(16.0))
            .pr(px(8.0))
            .text_color(foreground)
            .child(
                div()
                    .id("count")
                    .role(Role::Label)
                    .aria_live(Live::Polite)
                    .text(TextSize::Sm)
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .tabular_nums()
                    .child(label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .children(self.children),
            )
            .child(
                div()
                    .id(clear)
                    .role(Role::Button)
                    .aria_label(m.clear_selection())
                    .track_focus(&focus)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(32.0))
                    .rounded(px(t.radius))
                    .text_color(t.muted_foreground.color(1.0))
                    .cursor(CursorStyle::PointingHand)
                    .hover(move |s| s.text_color(foreground).bg(tint))
                    .when(focus_visible, |button| button.shadow(vec![ring(t)]))
                    .on_click(move |_, window, cx| on_clear(window, cx))
                    .child(Icon::new(IconName::XMarkMicro)),
            );
        bar.style().refine(&self.style);
        // Across the foot of the window, wherever it's put.
        let place = div()
            .w(view.width)
            .h(view.height)
            .flex()
            .flex_col()
            .justify_end()
            .items_center()
            .px(px(16.0))
            .pb(px(24.0))
            .child(
                bar.child(
                    edge_light_layer(Corners::all(radius), Edges::all(px(1.0)))
                        .absolute()
                        .inset_0(),
                )
                .motion("zen-selection-in", Motion::bar_in()),
            );
        deferred(anchored().position(point(px(0.0), px(0.0))).child(place)).into_any_element()
    }
}
