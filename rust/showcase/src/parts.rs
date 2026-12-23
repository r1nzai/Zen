//! Parts of components by themselves, for an app that places, opens and keys them itself.

use gpui::{
    AnyElement, App, ScrollHandle, SharedString, Window, div, prelude::*, px, uniform_list,
};
use zen::*;

use crate::{
    live::{kept, set},
    pages::{demos, row},
};

pub fn buttons(window: &mut Window, cx: &mut App) -> AnyElement {
    let order = kept("part-order", || SharedString::from("name"), window, cx);
    let (now, chosen) = (order.read(cx).clone(), order.clone());
    let outline = |id: &'static str, label: &'static str| {
        Button::new(id)
            .variant(ButtonVariant::Outline)
            .label(label)
            .child(label)
    };
    demos([
        (
            "ButtonSize::Xs, for a row of text",
            row()
                .child("Copying 12 files")
                .child(
                    Button::new("xs-pause")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Xs)
                        .label("Pause")
                        .child("Pause"),
                )
                .child(outline("xs-cancel", "Cancel").size(ButtonSize::Xs))
                .into_any_element(),
        ),
        (
            "An outline button, negative",
            row()
                .child(outline("keep", "Keep"))
                .child(outline("delete", "Delete account").tone(ButtonTone::Negative))
                .into_any_element(),
        ),
        (
            "Segmented with fill",
            div()
                .w(px(360.0))
                .child(
                    Segmented::new(
                        "part-order",
                        [("name", "Name"), ("date", "Date"), ("size", "Size")]
                            .map(|(value, label)| SegmentedItem::new(value).child(label)),
                    )
                    .fill(true)
                    .value(Some(now))
                    .on_change(move |value: &SharedString, _, cx| {
                        let value = value.clone();
                        set(&chosen, cx, |order| *order = value)
                    }),
                )
                .into_any_element(),
        ),
    ])
}

const SORTS: [&str; 4] = [
    "Newest first",
    "Oldest first",
    "Largest first",
    "Smallest first",
];

pub fn panels(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = kept("part-select-open", || false, window, cx);
    let sort = kept("part-select", || SharedString::from(SORTS[0]), window, cx);
    let (is_open, chosen) = (*open.read(cx), sort.read(cx).clone());
    let (toggle, close) = (open.clone(), open.clone());
    let select = div()
        .w(px(240.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            SelectButton::new("part-select", chosen.clone())
                .aria_label("Sort")
                .open(is_open)
                .element(move |field| {
                    field.on_click(move |_, _, cx| set(&toggle, cx, |open| *open = !*open))
                }),
        )
        .when(is_open, |d| {
            d.child(
                SelectPanel::new("part-options")
                    .aria_label("Sort")
                    .value(Some(chosen))
                    .items(SORTS.map(|s| SelectItem::new(s, s)))
                    .on_change(move |value, _, cx| {
                        let value = value.clone();
                        set(&sort, cx, |sort| *sort = value);
                        set(&close, cx, |open| *open = false);
                    }),
            )
        });
    let muted = cx.theme().tokens.muted_foreground.color(1.0);
    let note = |text: &'static str| {
        div()
            .px_3()
            .py_1()
            .text(TextSize::Xs)
            .text_color(muted)
            .child(text)
    };
    demos([
        (
            "MenuPanel, with a header and a footer",
            div()
                .w(px(240.0))
                .child(
                    MenuPanel::new("part-menu")
                        .highlighted(Some(1))
                        .h_auto()
                        .header(note("3 items"))
                        .item(MenuItem::new("Open"))
                        .item(MenuItem::new("Rename"))
                        .separator()
                        .item(MenuItem::new("Delete").negative())
                        .footer(note("Shift for more")),
                )
                .into_any_element(),
        ),
        (
            "SelectButton and SelectPanel: click the field",
            select.into_any_element(),
        ),
        (
            "DialogPanel",
            div()
                .w(px(448.0))
                .h(px(162.0))
                .child(
                    DialogPanel::new("part-dialog", "Rename the budget")
                        .description("Everyone it's shared with sees the new name.")
                        .child(
                            DialogFooter::new()
                                .child(Button::new("part-rename").label("Rename").child("Rename")),
                        ),
                )
                .into_any_element(),
        ),
        (
            "PopupPanel and TooltipCard",
            row()
                .child(
                    PopupPanel::into_div("part-popup", cx)
                        .p_4()
                        .child("Anything of yours"),
                )
                .child(
                    TooltipCard::new("part-tooltip")
                        .px_3()
                        .py(px(6.0))
                        .text_size(px(12.0))
                        .child("Ctrl K"),
                )
                .into_any_element(),
        ),
    ])
}

pub fn cards(window: &mut Window, cx: &mut App) -> AnyElement {
    let paused = kept("part-paused", || false, window, cx);
    let (is_paused, flip) = (*paused.read(cx), paused.clone());
    let toast = |id: &'static str, tone: Tone, says: &'static str| {
        ToastCard::new(id).tone(tone).w(px(260.0)).p_4().child(says)
    };
    demos([
        (
            "ToastCard, in each tone",
            row()
                .gap(px(24.0))
                .child(toast("part-toast", Tone::Default, "Saved a draft"))
                .child(toast("part-good", Tone::Positive, "Budget shared"))
                .child(toast("part-bad", Tone::Negative, "Couldn't reach the bank"))
                .into_any_element(),
        ),
        (
            "ProgressBar",
            row()
                .child(
                    div().w(px(320.0)).child(
                        ProgressBar::new("part-progress", 0.62)
                            .paused(is_paused)
                            .w_full(),
                    ),
                )
                .child(
                    Button::new("part-pause")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .child(if is_paused { "Resume" } else { "Pause" })
                        .on_click(move |_, _, cx| set(&flip, cx, |paused| *paused = !*paused)),
                )
                .into_any_element(),
        ),
        (
            "FieldFrame: at rest, focused, invalid",
            row()
                .child(
                    FieldFrame::new("part-field")
                        .w(px(180.0))
                        .child("Your editor"),
                )
                .child(
                    FieldFrame::new("part-focused")
                        .focused(true)
                        .w(px(180.0))
                        .child("Your editor"),
                )
                .child(
                    FieldFrame::new("part-invalid")
                        .invalid(true)
                        .w(px(180.0))
                        .child("Your editor"),
                )
                .into_any_element(),
        ),
    ])
}

const PAGES: [&str; 3] = ["Overview", "Budgets", "Reports"];
const ROWS: usize = 5_000;

pub fn lists(window: &mut Window, cx: &mut App) -> AnyElement {
    let page = kept("part-page", || 0, window, cx);
    let at = *page.read(cx);
    let tabs = PAGES.iter().enumerate().map(|(i, name)| {
        let page = page.clone();
        PageTab::new(*name)
            .active(i == at)
            .h(px(32.0))
            .w(px(140.0))
            .on_click(move |_, _, cx| set(&page, cx, |page| *page = i))
            .child(*name)
    });

    let up = kept("part-up", || true, window, cx);
    let (ascending, flip) = (*up.read(cx), up.clone());
    let head = div()
        .flex()
        .pl(px(12.0))
        .pr(px(12.0) + Scrollbars::room())
        .py(px(8.0))
        .child(
            ColumnHead::new("part-name", "Payment")
                .sorted(Some(ascending))
                .primary(true)
                .sortable(true)
                .into_owned_div(cx)
                .flex_1()
                .on_click(move |_, _, cx| set(&flip, cx, |up| *up = !*up)),
        )
        .child(
            ColumnHead::new("part-amount", "Amount")
                .numeric(true)
                .into_owned_div(cx)
                .w(px(100.0)),
        );

    let picked = kept("part-picked", || 2, window, cx);
    let scroll = kept(
        "part-scroll",
        gpui::UniformListScrollHandle::new,
        window,
        cx,
    );
    let scroll = scroll.read(cx).clone();
    let bar: ScrollHandle = scroll.0.borrow().base_handle.clone();
    let chosen = *picked.read(cx);
    let rows = uniform_list("part-rows", ROWS, move |range, _, cx| {
        range
            .map(|i| {
                let n = if ascending { i + 1 } else { ROWS - i };
                let picked = picked.clone();
                let group = SharedString::from(format!("part-row-{n}"));
                let highlight = ItemHighlight::new()
                    .selected(n == chosen)
                    .cursor(n == chosen)
                    .focused(true)
                    .group(group.clone());
                div()
                    .id(("part-row", n))
                    .group(group)
                    .relative()
                    .w_full()
                    .h(px(36.0))
                    .child(highlight.layer(cx).top(px(1.0)).bottom(px(1.0)))
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .flex()
                            .items_center()
                            .px(px(12.0))
                            .child(div().flex_1().child(format!("Payment {n}")))
                            .child(format!("${}.00", n * 7 % 400)),
                    )
                    .on_click(move |_, _, cx| set(&picked, cx, |picked| *picked = n))
            })
            .collect::<Vec<_>>()
    })
    .track_scroll(&scroll)
    .size_full();
    demos([
        (
            "PageTab",
            div().flex().gap(px(4.0)).children(tabs).into_any_element(),
        ),
        (
            "ColumnHead, ItemHighlight and Scrollbars, over a list of 5,000",
            div()
                .w(px(520.0))
                .child(head)
                .child(
                    div()
                        .relative()
                        .h(px(300.0))
                        .child(div().size_full().pr(Scrollbars::room()).child(rows))
                        .child(Scrollbars::new("part-bars", &bar)),
                )
                .into_any_element(),
        ),
    ])
}
