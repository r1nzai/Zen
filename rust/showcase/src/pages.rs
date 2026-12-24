//! A page of each kind of component, to use: what a parity scene can't show open.

use std::sync::Arc;

use gpui::{
    AnyElement, App, Div, ElementId, Entity, Image, ImageFormat, IntoElement, RenderOnce,
    SharedString, Task, Window, div, prelude::*, px,
};
use zen::{
    intl::{Date, DateRange, RateTable},
    *,
};

use crate::{fixtures, live, parts};

/// A page: its name, what's on it, and how it's drawn.
pub type Page = (
    &'static str,
    &'static str,
    fn(&mut Window, &mut App) -> AnyElement,
);

macro_rules! scene {
    ($name:literal, $about:literal, $scene:literal) => {
        ($name, $about, |_, cx| scene(&[$scene], cx))
    };
    ($name:literal, $about:literal, $($scene:literal),+) => {
        ($name, $about, |_, cx| scene(&[$($scene),+], cx))
    };
}

pub const GROUPS: &[(&str, &[Page])] = &[
    (
        "Actions",
        &[
            scene!("Buttons", "Button, ButtonGroup, ThemeToggle", "buttons"),
            (
                "Theme",
                "ThemeSettings, ThemeToggle, theme_wave, Themed: a panel with a theme of its own",
                |window, cx| {
                    demos([
                        ("The whole app's", live::theme_settings(cx)),
                        ("A panel's own", themed(window, cx)),
                    ])
                },
            ),
            (
                "Scrolling",
                "ScrollArea: rounded, faded at its edges, with room kept for the scrollbar",
                |window, cx| live::scrolling(window, cx),
            ),
            (
                "Icons",
                "Icon: Zen's own, and an app's by path",
                live::icons,
            ),
            scene!("Toggles", "Toggle, ToggleGroup, Segmented, Chip", "groups"),
            ("Menus", "Menu, ContextMenu, Menubar, NavigationMenu", menus),
        ],
    ),
    (
        "Overlays",
        &[
            ("Popups", "Popover, Tooltip, HoverCard", |_, _| popups()),
            (
                "Dialogs",
                "Dialog, its sheets, ConfirmDialog, ImageViewer",
                |_, _| Dialogs.into_any_element(),
            ),
            ("Command palette", "CommandPalette (Ctrl K)", |_, _| {
                Palette.into_any_element()
            }),
            ("Toasts", "Toast, Toaster", |_, _| toasts()),
        ],
    ),
    (
        "Forms",
        &[
            scene!(
                "Text fields",
                "Input, Textarea, InputGroup, Field, FormMessage",
                "fields"
            ),
            scene!(
                "Entries",
                "NumberField, CodeInput, TagInput, TimeField, Keypad",
                "entries"
            ),
            ("Money", "MoneyInput", |_, _| money()),
            ("Choices from a list", "Select, Combobox", |_, _| selects()),
            (
                "Dates",
                "DatePicker, DateRangePicker, MonthPicker, Calendar",
                |_, _| dates(),
            ),
            (
                "Colour and icon",
                "ColorPicker, ColorPanel, IconPicker",
                |_, _| colors(),
            ),
            scene!("Repeats", "RepeatPicker", "repeat-picker"),
            scene!(
                "Checks and radios",
                "Checkbox, RadioGroup, RadioCards",
                "choices"
            ),
            scene!("Sliders", "Slider, RangeSlider, SeekBar", "sliders"),
        ],
    ),
    (
        "Navigation",
        &[
            scene!("Tabs", "Tabs, Pills", "tabs"),
            scene!("Tab bar and header", "TabBar, Header", "tabbar", "header"),
            scene!(
                "Steps and pages",
                "Stepper, Timeline, Breadcrumbs, Pagination",
                "steps"
            ),
            scene!(
                "Folds",
                "Accordion, Disclosure, Collapse, LoadMore",
                "folds"
            ),
        ],
    ),
    (
        "Display",
        &[
            scene!("Cards", "Card, Stat, StatRow, Inset", "cards"),
            scene!("Labels", "Badge, Kbd, Trend, StatusPill", "labels"),
            scene!("Notices", "Alert, StatusPill", "notices"),
            scene!(
                "Headings",
                "PageHeader, EmptyState, Separator",
                "heading",
                "empty"
            ),
            scene!("People", "Avatar, Marquee, Skeleton, Spinner", "people"),
            scene!(
                "Measures",
                "Meter, ProgressRing, Sparkline, AnimatedNumber",
                "measures"
            ),
        ],
    ),
    (
        "Tables and lists",
        &[
            (
                "Transactions",
                "Table, sorting, selecting, SelectionBar, TableSwipeAction",
                live::entries,
            ),
            scene!(
                "Tables",
                "TableContainer, sticky headings and columns",
                "table",
                "table-scrolled"
            ),
            ("Ordering", "Sortable lists and table rows", live::ordering),
            scene!("Tree", "Tree rows that fold", "tree"),
            (
                "Filters and files",
                "FilterBar, EditableCell, FileDrop",
                live::filters,
            ),
        ],
    ),
    (
        "Charts",
        &[
            scene!("Charts", "Chart: areas, lines and bars", "chart"),
            scene!("Donut and allocation", "DonutChart, AllocationBar", "donut"),
            scene!("Heatmap", "CalendarHeatmap", "calendar-heatmap"),
        ],
    ),
    (
        "Surfaces",
        &[
            (
                "Canvas",
                "Drag, resize, snap, Shift-click, draw a box, arrow keys",
                live::canvas,
            ),
            scene!(
                "Carousel",
                "Carousel: swipe it, or use its arrows",
                "carousel"
            ),
            scene!("Panels", "Resizable", "resizable"),
            ("Page transition", "PageTransition", live::page_transition),
            scene!("Code", "CodeBlock", "code"),
            scene!("Toolbar", "Toolbar, TableOfContents", "toolbar"),
            scene!("Player", "PlayerBar", "player"),
        ],
    ),
    (
        "Parts by themselves",
        &[
            (
                "Small and red buttons",
                "Button at Xs, negative outlines, Segmented that fills its width",
                parts::buttons,
            ),
            (
                "Menu and dialog panels",
                "MenuPanel, SelectButton, SelectPanel, DialogPanel, PopupPanel, TooltipCard",
                parts::panels,
            ),
            (
                "Cards and fields",
                "ToastCard, ProgressBar, FieldFrame",
                parts::cards,
            ),
            (
                "Page tabs and long lists",
                "PageTab, ColumnHead, ItemHighlight, Scrollbars",
                parts::lists,
            ),
        ],
    ),
    (
        "Looks",
        &[
            scene!(
                "Glass and glow",
                "The effects under it all",
                "glass",
                "effects"
            ),
            scene!("Type", "Text sizes and gradients", "text"),
            scene!("Colours", "Tokens, edges and shadows", "colors", "shadows"),
        ],
    ),
];

/// The scenes the web is compared with, live.
fn scene(names: &[&'static str], cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .flex()
        .flex_col()
        .gap(px(24.0))
        .children(names.iter().map(|name| {
            div()
                .id(*name)
                .relative()
                .w(px(fixtures::WIDTH))
                .h(px(fixtures::HEIGHT))
                .p(px(16.0))
                .children(fixtures::fixture(name, &theme))
        }))
        .into_any_element()
}

/// Demos one under another, each named.
pub fn demos<const N: usize>(demos: [(&'static str, AnyElement); N]) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(28.0))
        .children(demos.map(|(name, demo)| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.0))
                .child(Muted(name.into()))
                .child(demo)
        }))
        .into_any_element()
}

#[derive(IntoElement)]
struct Muted(SharedString);

impl RenderOnce for Muted {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text(TextSize::Xs)
            .text_color(cx.theme().tokens.muted_foreground.color(1.0))
            .child(self.0)
    }
}

pub fn row() -> Div {
    div().flex().flex_wrap().items_center().gap(px(12.0))
}

fn field(width: f32, control: impl IntoElement) -> AnyElement {
    div().w(px(width)).child(control).into_any_element()
}

fn outline(id: &'static str, label: &'static str) -> Button {
    Button::new(id).variant(ButtonVariant::Outline).child(label)
}

fn date(text: &str) -> Date {
    Date::parse(text).expect("a date")
}

fn view_menu(menu: Menu) -> Menu {
    menu.item(MenuItem::new("Settings").icon(Icon::new(IconName::Settings).size(px(16.0))))
        .item(MenuItem::new("Archive").disabled(true))
        .item(MenuCheckboxItem::new("Category").default_checked(true))
        .item(MenuCheckboxItem::new("Notes"))
        .separator()
        .item(
            MenuRadioGroup::new()
                .default_value("date")
                .item("date", "Newest first")
                .item("amount", "Largest first"),
        )
        .item(
            MenuSub::new("Export")
                .item(MenuItem::new("CSV"))
                .item(MenuItem::new("PDF")),
        )
        .item(MenuItem::new("Delete").negative())
}

fn menus(window: &mut Window, cx: &mut App) -> AnyElement {
    let link = |id: &'static str, label: &'static str, about: &'static str| {
        NavigationMenuLink::new(id).description(about).child(label)
    };
    let navigation = NavigationMenu::new("navigation")
        .aria_label("Site")
        .item(NavigationMenuItem::link("Overview", |_, _, _| {}).active(true))
        .item(NavigationMenuItem::panel("Plan", move |_, _| {
            div()
                .w(px(398.0))
                .grid()
                .grid_cols(2)
                .gap(px(4.0))
                .child(link(
                    "budgets",
                    "Budgets",
                    "Limits for each category, month by month.",
                ))
                .child(link("goals", "Goals", "Savings with a target and a date."))
                .child(link("bills", "Bills", "What's due, and when it repeats."))
                .child(link("planner", "Planner", "The year ahead, item by item."))
        }))
        .item(NavigationMenuItem::panel("Reports", |_, _| {
            let row =
                |id: &'static str, label: &'static str| NavigationMenuLink::new(id).child(label);
            div()
                .w(px(222.0))
                .flex()
                .flex_col()
                .child(row("spending", "Spending"))
                .child(row("income", "Income"))
                .child(row("net-worth", "Net worth"))
        }))
        .item(NavigationMenuItem::link("Help", |_, _, _| {}));
    demos([
        (
            "Menu",
            view_menu(Menu::new("menu").trigger(outline("view", "View")))
                .align(Align::Start)
                .w(px(224.0))
                .into_any_element(),
        ),
        (
            "ContextMenu: right click",
            ContextMenu::new("context", |_| {
                Inset::new().p(px(28.0)).child("Right click in here")
            })
            .item(MenuItem::new("Copy"))
            .item(MenuItem::new("Paste"))
            .into_any_element(),
        ),
        (
            "Menubar",
            Menubar::new("bar")
                .menu("File", |m| {
                    m.item(MenuItem::new("New")).item(MenuItem::new("Open…"))
                })
                .menu("View", view_menu)
                .into_any_element(),
        ),
        ("NavigationMenu", navigation.into_any_element()),
        (
            "NavigationMenu: the page you're on",
            live::accounts_menu(window, cx),
        ),
    ])
}

fn popups() -> AnyElement {
    demos([
        (
            "Popover",
            Popover::new("filters")
                .align(Align::Start)
                .trigger(outline("open", "Filters"))
                .w(px(220.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(Checkbox::new("paid").child("Paid").default_checked(true))
                .child(Checkbox::new("due").child("Due"))
                .into_any_element(),
        ),
        (
            "Tooltip",
            row()
                .child(
                    Tooltip::new("below")
                        .trigger(outline("t1", "Hover me"))
                        .child("Below its trigger"),
                )
                .child(
                    Tooltip::new("beside")
                        .side(Side::Beside)
                        .trigger(outline("t2", "Or me"))
                        .child("Beside it"),
                )
                .into_any_element(),
        ),
        (
            "Tooltip, along a row",
            row()
                .gap(px(4.0))
                .children(
                    [
                        ("Search", IconName::Search),
                        ("Refresh", IconName::ArrowPath),
                        ("Add to favourites", IconName::Heart),
                        ("Flag", IconName::Flag),
                        ("Remind me next week", IconName::Calendar),
                        ("Lock", IconName::Lock),
                    ]
                    .map(|(name, icon)| {
                        let button = Button::new(name)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .label(name)
                            .child(Icon::new(icon));
                        Tooltip::new((ElementId::from(name), "tip"))
                            .trigger(button)
                            .child(name)
                    }),
                )
                .into_any_element(),
        ),
        (
            "HoverCard",
            HoverCard::new("person")
                .trigger(outline("h", "@ada"))
                .w(px(240.0))
                .p(px(16.0))
                .child(
                    row()
                        .child(Avatar::new("Ada Lovelace"))
                        .child("Ada Lovelace"),
                )
                .into_any_element(),
        ),
    ])
}

/// Which overlay of a page is open.
fn opened(window: &mut Window, cx: &mut App) -> Entity<Option<&'static str>> {
    window.use_keyed_state("opened", cx, |_, _| None)
}

#[derive(IntoElement)]
struct Dialogs;

impl RenderOnce for Dialogs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = opened(window, cx);
        let open = *state.read(cx);
        let button = |id: &'static str, label: &'static str| {
            let state = state.clone();
            outline(id, label).on_click(move |_, window, cx| {
                state.update(cx, |s, _| *s = Some(id));
                window.refresh();
            })
        };
        let change = |id: &'static str| {
            let state = state.clone();
            move |open: bool, window: &mut Window, cx: &mut App| {
                state.update(cx, |s, _| *s = open.then_some(id));
                window.refresh();
            }
        };
        let sheet = |id: &'static str, side| {
            Dialog::new(
                gpui::ElementId::from((gpui::ElementId::from(id), "sheet")),
                open == Some(id),
                "Filters",
            )
            .side(side)
            .on_open_change(change(id))
            .child("What to show")
        };
        let picture = include_bytes!("../../../docs/public/og.png").to_vec();
        let picture = window.use_keyed_state("picture", cx, |_, _| {
            Arc::new(Image::from_bytes(ImageFormat::PNG, picture))
        });
        let picture = picture.read(cx).clone();
        div()
            .child(demos([
                ("Dialog", button("edit", "Edit goal").into_any_element()),
                (
                    "Sheets",
                    row()
                        .child(button("left", "Left"))
                        .child(button("right", "Right"))
                        .child(button("bottom", "Bottom"))
                        .into_any_element(),
                ),
                (
                    "ConfirmDialog",
                    button("delete", "Delete goal").into_any_element(),
                ),
                (
                    "ImageViewer: lean it with the pointer",
                    button("picture", "Look at the picture").into_any_element(),
                ),
            ]))
            .child(
                Dialog::new("dialog", open == Some("edit"), "Edit goal")
                    .description("Its name, and how much to put by.")
                    .on_open_change(change("edit"))
                    .child(Input::new("name").default_value("Bike"))
                    .child(
                        DialogFooter::new()
                            .child(DialogClose::new(outline("no", "Cancel")))
                            .child(DialogClose::new(Button::new("yes").child("Save"))),
                    ),
            )
            .child(sheet("left", SheetSide::Left))
            .child(sheet("right", SheetSide::Right))
            .child(sheet("bottom", SheetSide::Bottom))
            .child(
                ConfirmDialog::new(
                    "confirm",
                    open == Some("delete"),
                    "Delete this goal?",
                    "Delete",
                )
                .description("Its entries stay. This can't be undone.")
                .tone(ButtonTone::Negative)
                .on_open_change(change("delete")),
            )
            .child(
                ImageViewer::new("viewer", open == Some("picture"), picture, "Zen")
                    .on_open_change(change("picture")),
            )
    }
}

#[derive(IntoElement)]
struct Palette;

impl RenderOnce for Palette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = opened(window, cx);
        let open = state.read(cx).is_some();
        let press = state.clone();
        let go = |label: &'static str, icon| {
            CommandItem::new(label, move |window, cx| {
                Toast::new(label).show(window, cx);
            })
            .icon(icon)
        };
        let items = [
            go("Calendar", IconName::Calendar)
                .group("Pages")
                .hint("G then C"),
            go("Reports", IconName::ChartBar).group("Pages"),
            go("Settings", IconName::Settings).group("Pages"),
            go("Go back", IconName::ArrowLeft)
                .group("Actions")
                .hint("Alt ←"),
        ];
        row()
            .child(outline("open", "Open it").on_click(move |_, window, cx| {
                press.update(cx, |s, _| *s = Some("palette"));
                window.refresh();
            }))
            .child(Kbd::new("Ctrl K"))
            .child(
                CommandPalette::new("palette", open, items)
                    .shortcut("k")
                    .on_open_change(move |open, window, cx| {
                        state.update(cx, |s, _| *s = open.then_some("palette"));
                        window.refresh();
                    }),
            )
    }
}

fn toasts() -> AnyElement {
    let show = |id: &'static str, toast: fn() -> Toast| {
        outline(id, id).on_click(move |_, window, cx| {
            toast().show(window, cx);
        })
    };
    row()
        .child(show("Kept", || Toast::new("Kept")))
        .child(show("Good news", || {
            Toast::new("Goal reached").tone(Tone::Positive)
        }))
        .child(show("Bad news", || {
            Toast::new("Couldn't save the entry")
                .description("The bank's server didn't answer.")
                .tone(Tone::Negative)
                .action("Try again", |_, _| {})
        }))
        .into_any_element()
}

fn money() -> AnyElement {
    let table = || RateTable {
        base: "EUR".into(),
        date: date("2026-09-29"),
        rates: vec![
            ("INR".into(), 98.4),
            ("USD".into(), 1.17),
            ("GBP".into(), 0.87),
        ],
    };
    let convert =
        Conversion::new(["USD", "GBP"], move |_, _| Task::ready(Some(table()))).source("ECB");
    demos([
        (
            "Rupees, grouped as India does",
            field(
                320.0,
                MoneyInput::new("inr", "INR")
                    .locale("en-IN")
                    .default_value(15_200_000),
            ),
        ),
        (
            "Typed in another currency",
            field(
                320.0,
                MoneyInput::new("convert", "INR")
                    .locale("en-IN")
                    .default_value(3_274_000)
                    .convert(convert),
            ),
        ),
    ])
}

fn selects() -> AnyElement {
    let tags = ["Food", "Rent", "Travel", "Gifts", "Fun", "Health", "Books"];
    let months = [
        "January", "February", "March", "April", "May", "June", "July", "August",
    ];
    demos([
        (
            "Select",
            field(
                224.0,
                Select::new("select")
                    .default_value("rent")
                    .group(
                        "Home",
                        [
                            SelectItem::new("rent", "Rent"),
                            SelectItem::new("power", "Power").disabled(true),
                        ],
                    )
                    .separator()
                    .group("Out", [SelectItem::new("food", "Food")]),
            ),
        ),
        (
            "Combobox",
            field(
                224.0,
                Combobox::new("one", months.map(ComboboxItem::from)).default_value("March"),
            ),
        ),
        (
            "Combobox of several",
            field(
                360.0,
                Combobox::new("many", tags.map(ComboboxItem::from))
                    .multiple()
                    .default_values(["Food", "Rent"]),
            ),
        ),
    ])
}

fn dates() -> AnyElement {
    demos([
        ("DatePicker", field(224.0, DatePicker::new("date"))),
        (
            "DateRangePicker",
            field(280.0, DateRangePicker::new("range").months(2)),
        ),
        (
            "MonthPicker",
            field(224.0, MonthPicker::new("month").clearable()),
        ),
        (
            "Calendar",
            Calendar::range("calendar")
                .default_value(DateRange::new(date("2026-12-07"), date("2026-12-18")))
                .into_any_element(),
        ),
    ])
}

fn colors() -> AnyElement {
    let swatches = || {
        [
            ("Accent", "#7c5cff"),
            ("Teal", "#2bb3a3"),
            ("Rose", "#ef5a7a"),
            ("White", "#ffffff"),
        ]
        .map(|(label, value)| ColorSwatch::new(label, value))
    };
    let icons = [
        ("Groceries", "🛒"),
        ("Dining", "🍽️"),
        ("Transport", "🚆"),
        ("Home", "🏠"),
        ("Bills", "💡"),
        ("Gifts", "🎁"),
        ("Health", "💊"),
        ("Fun", "🎬"),
        ("Travel", "✈️"),
        ("Books", "📚"),
        ("Pets", "🐾"),
        ("Work", "💼"),
    ]
    .map(|(label, emoji)| IconOption::emoji(label, label, emoji));
    demos([
        (
            "ColorPicker",
            field(
                224.0,
                ColorPicker::new("color")
                    .default_value("#7c5cff")
                    .swatches(swatches()),
            ),
        ),
        (
            "IconPicker",
            IconPicker::new("icon", "Category icon", icons)
                .default_value(IconChoice::new("Groceries", "teal"))
                .into_any_element(),
        ),
        (
            "ColorPanel, with opacity",
            ColorPanel::new("panel")
                .default_value("#2bb3a380")
                .alpha()
                .swatches(swatches())
                .into_any_element(),
        ),
    ])
}

fn themed(window: &mut Window, cx: &mut App) -> AnyElement {
    let dark = window.use_keyed_state("panel-dark", cx, |_, _| true);
    let target = window
        .use_keyed_state("panel", cx, |_, _| ThemeTarget::new())
        .read(cx)
        .clone();
    let shown = *dark.read(cx);
    let theme = if shown { Theme::dark() } else { Theme::light() };
    let radius = px(theme.tokens.radius + 6.0);
    Themed::new(theme, {
        let target = target.clone();
        move |_, cx| {
            let t = cx.theme().tokens;
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(16.0))
                .w(px(420.0))
                .p(px(24.0))
                .rounded(radius)
                .border_1()
                .border_color(t.tint.color(0.1))
                .bg(t.background.color(1.0))
                .child(
                    div()
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child("This panel only")
                        .child(
                            ThemeToggle::new("panel-theme")
                                .dark(shown)
                                .target(&target)
                                .on_change(move |to, _, cx| {
                                    dark.update(cx, |dark, cx| {
                                        *dark = to;
                                        cx.notify();
                                    })
                                }),
                        ),
                )
                .child(Input::new("panel-name").w_full().placeholder("Name"))
                .child(
                    Select::new("panel-size")
                        .items(["Small", "Medium", "Large"].map(|size| SelectItem::new(size, size)))
                        .w_full(),
                )
                .child(Button::new("panel-save").child("Save"))
        }
    })
    .target(&target)
    .rounded(radius)
    .into_any_element()
}
