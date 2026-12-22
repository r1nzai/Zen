//! What Calendar, MonthPicker and DatePicker share.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FontWeight, IntoElement, Role,
    SharedString, Stateful, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Icon, IconName, ZenTextExt, child_id,
    interaction::control_focus,
    intl::{Month, NameStyle, format_month, month_names},
    popup::Popup,
    styles::{ring, transition},
};

/// A picker's previous or next arrow.
pub(crate) fn picker_nav(
    id: impl Into<ElementId>,
    icon: IconName,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let id = id.into();
    let t = cx.theme().tokens;
    let (focus, visible) = control_focus(&id, window, cx);
    let (lit, foreground) = (t.tint.color(0.07), t.foreground.color(1.0));
    transition(div().id(id), 150)
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .size(px(32.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(t.radius - 2.0))
        .text_color(t.muted_foreground.color(1.0))
        .hover(move |s| s.bg(lit).text_color(foreground))
        .shadow(visible.then(|| ring(&t)).into_iter().collect())
        .child(Icon::new(icon).size(px(16.0)))
        .on_click(on_click)
        .into_any_element()
}

/// The arrows of a picker, and between them what they move through.
pub(crate) fn picker_header(
    previous: impl IntoElement,
    title: impl IntoElement,
    next: impl IntoElement,
) -> Div {
    div()
        .mb(px(8.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(previous)
        .child(title)
        .child(next)
}

/// The months of a year, three to a row.
#[allow(clippy::too_many_arguments)]
pub(crate) fn month_grid(
    id: &ElementId,
    year: i32,
    chosen: Option<Month>,
    locale: &str,
    in_range: impl Fn(Month) -> bool,
    on_pick: impl Fn(Month, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let t = cx.theme().tokens;
    let on_pick = Rc::new(on_pick);
    let months: Vec<_> = month_names(locale)
        .into_iter()
        .zip(1..)
        .map(|(name, month)| {
            let month = Month { year, month };
            let on = Some(month) == chosen;
            let id: ElementId =
                (id.clone(), SharedString::from(format!("m{}", month.month))).into();
            let (focus, visible) = control_focus(&id, window, cx);
            let hover = if on {
                t.primary.color(1.0)
            } else {
                t.tint.color(0.07)
            };
            let cell = transition(div().id(id), 150)
                .role(Role::Button)
                .aria_label(format_month(month, locale, NameStyle::Long))
                .aria_toggled(Toggled::from(on))
                .flex()
                .justify_center()
                .rounded(px(t.radius))
                .py(px(8.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .when(on, |c| {
                    c.bg(t.primary.color(1.0))
                        .text_color(t.primary_foreground.color(1.0))
                })
                .shadow(visible.then(|| ring(&t)).into_iter().collect())
                .child(name);
            if !in_range(month) {
                return cell
                    .layer_opacity(0.35)
                    .cursor(CursorStyle::OperationNotAllowed);
            }
            let on_pick = on_pick.clone();
            cell.track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| s.bg(hover))
                .on_click(move |_, window, cx| on_pick(month, window, cx))
        })
        .collect();
    div()
        .grid()
        .grid_cols(3)
        .gap(px(4.0))
        .children(months)
        .into_any_element()
}

/// The button under a picker that empties its field.
pub(crate) fn picker_clear(
    id: impl Into<ElementId>,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let id = id.into();
    let t = cx.theme().tokens;
    let (focus, visible) = control_focus(&id, window, cx);
    let foreground = t.foreground.color(1.0);
    div()
        .id(id)
        .role(Role::Button)
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .mt(px(8.0))
        .w_full()
        .flex()
        .justify_center()
        .rounded(px(t.radius))
        .border_t_1()
        .border_color(t.tint.color(0.06))
        .px(px(8.0))
        .pt(px(10.0))
        .pb(px(6.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(t.muted_foreground.color(1.0))
        .hover(move |s| s.text_color(foreground))
        .shadow(visible.then(|| ring(&t)).into_iter().collect())
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// A picker field's own press and keys: a click opens and closes its popup, ↓ opens it.
pub(crate) fn opens(field: Stateful<Div>, popup: &gpui::Entity<Popup>) -> Stateful<Div> {
    let (toggle, down) = (popup.clone(), popup.clone());
    field
        .on_click(move |_, window, cx| Popup::toggle(&toggle, window, cx))
        .on_key_down(move |event, window, cx| {
            if event.keystroke.key == "down"
                && !event.keystroke.modifiers.modified()
                && !down.read(cx).is_open()
            {
                Popup::set_open(&down, true, window, cx);
                cx.stop_propagation();
                window.prevent_default();
            }
        })
}

/// The year between a picker's arrows.
pub(crate) fn picker_year(id: &ElementId, year: i32) -> impl IntoElement + use<> {
    div()
        .id(child_id(id, 0))
        .role(Role::Label)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular_nums()
        .child(year.to_string())
}
