//! The scenes in docs/app/parity/fixtures.tsx, drawn by Zen for GPUI.

use std::sync::Arc;

use gpui::{
    AnyElement, App, Background, BackgroundClip, ColorSpace, Div, FontWeight, GradientPosition,
    Image, ImageFormat, IntoElement, ParentElement, RadialExtent, RadialShape, RenderOnce, Styled,
    Task, Window, div, dot_grid, hsla, linear_color_stop, linear_gradient, linear_gradient_stops,
    px, radial_gradient, relative,
};
use zen::intl::{Date, DateRange, ForeignAmount, Month, NumberOptions, NumberStyle, RateTable};
use zen::{
    Accordion, AccordionItem, Alert, Align, AllocationBar, AnimatedMoney, AnimatedNumber, Avatar,
    Backdrop, Badge, BadgeVariant, Breadcrumb, Breadcrumbs, Button, ButtonGroup, ButtonSize,
    ButtonTone, ButtonVariant, Calendar, CalendarHeatmap, Canvas, CanvasItem, CanvasItemRect, Card,
    CardDescription, CardHeader, CardTitle, CarouselContent, CarouselControls, CarouselDots,
    CarouselItem, CarouselNext, CarouselPrevious, Chart, ChartPalette, ChartPart, ChartReference,
    ChartSeries, Checkbox, Chip, CodeBlock, CodeInput, CodeToken, ColorPanel, ColorPicker,
    ColorSwatch, Combobox, ComboboxItem, CommandItem, CommandPalette, ConfirmDialog, Contents,
    ContentsItem, Conversion, DatePicker, Dialog, DialogClose, DialogFooter, Disclosure,
    DonutChart, EditableCell, EmptyState, Field, FieldSize, FileDrop, FilterBar, FilterChip,
    GlassExt, Good, Header, Icon, IconChoice, IconName, IconOption, IconPicker, ImageViewer, Input,
    InputGroup, InputGroupAddon, InputGroupInput, Inset, Kbd, Keypad, LoadMore, Marquee, Menu,
    MenuCheckboxItem, MenuItem, MenuRadioGroup, MenuSub, Menubar, Meter, MoneyInput, MonthDay,
    MonthPicker, Motion, NavigationMenu, NavigationMenuItem, NavigationMenuLink, NumberField,
    Oklch, Orientation, PageHeader, Pagination, Pill, Pills, PlayerBar, Popover, ProgressRing,
    Radio, RadioCard, RadioCards, RadioGroup, RangeSlider, Repeat, RepeatPicker, RepeatUnit,
    ResizablePanel, ResizablePanelGroup, ScrollArea, SeekBar, SeekTimes, Segmented, SegmentedItem,
    Select, SelectItem, Separator, SheetSide, SideNav, SideNavGroup, SideNavLink, Slider,
    SliderSize, SortDirection, SortableList, Sparkline, SparklineTone, Stat, StatRow, StatusPill,
    StatusPillAction, Step, Stepper, Tab, TabBar, TabBarItem, TabPanel, Table, TableCell,
    TableContainer, TableHead, TableOfContents, TableRow, TableSwipeAction, Tabs, TabsVariant,
    TagInput, TextSize, Textarea, ThemeToggle, TimeField, TimeOfDay, Timeline, TimelineItem, Toast,
    Toaster, Toggle, ToggleGroup, ToggleGroupItem, Tokens, Tone, Toolbar, ToolbarSeparator,
    TreeOptions, Trend, ZenTextExt, css_shadow, use_carousel, use_sortable, use_tree,
};

pub const WIDTH: f32 = 480.0;
pub const HEIGHT: f32 = 360.0;

fn color_tokens(t: &Tokens) -> [Oklch; 18] {
    [
        t.background,
        t.foreground,
        t.card,
        t.popover,
        t.primary,
        t.primary_foreground,
        t.secondary,
        t.muted,
        t.muted_foreground,
        t.accent,
        t.destructive,
        t.destructive_foreground,
        t.border,
        t.input,
        t.ring,
        t.glow,
        t.glow_2,
        t.tint,
    ]
}

fn row() -> Div {
    div().flex().gap(px(16.0)).items_start()
}

fn line() -> Div {
    div().flex().gap(px(12.0)).items_center()
}

fn buttons() -> AnyElement {
    use ButtonVariant::*;
    let icon = |id: &'static str, size: ButtonSize, variant: ButtonVariant, name: IconName| {
        Button::new(id)
            .size(size)
            .variant(variant)
            .child(Icon::new(name))
    };
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            line()
                .child(Button::new("save").child("Save"))
                .child(
                    Button::new("secondary")
                        .variant(Secondary)
                        .child("Secondary"),
                )
                .child(Button::new("outline").variant(Outline).child("Outline"))
                .child(Button::new("ghost").variant(Ghost).child("Ghost")),
        )
        .child(
            line()
                .child(Button::new("sm").size(ButtonSize::Sm).child("Small"))
                .child(Button::new("lg").size(ButtonSize::Lg).child("Large"))
                .child(Button::new("link").variant(Link).child("Link"))
                .child(
                    Button::new("muted")
                        .variant(Link)
                        .tone(ButtonTone::Muted)
                        .child("Muted"),
                ),
        )
        .child(
            line()
                .child(
                    Button::new("delete")
                        .tone(ButtonTone::Negative)
                        .child("Delete"),
                )
                .child(
                    Button::new("remove")
                        .variant(Ghost)
                        .tone(ButtonTone::Negative)
                        .child("Remove"),
                )
                .child(Button::new("disabled").disabled(true).child("Disabled")),
        )
        .child(
            line()
                .child(icon("search", ButtonSize::Icon, Default, IconName::Search))
                .child(icon(
                    "back-icon",
                    ButtonSize::IconSm,
                    Outline,
                    IconName::ChevronLeft,
                ))
                .child(icon(
                    "settings",
                    ButtonSize::IconLg,
                    Secondary,
                    IconName::Settings,
                ))
                .child(icon("close", ButtonSize::IconXs, Ghost, IconName::XMark))
                .child(
                    Button::new("back")
                        .variant(Outline)
                        .child(Icon::new(IconName::ArrowLeft))
                        .child("Back"),
                ),
        )
        .into_any_element()
}

fn colors(t: &Tokens) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .w(px(6.0 * 48.0 + 5.0 * 8.0))
        .children(color_tokens(t).map(|c| div().size(px(48.0)).bg(c.color(1.0))))
        .into_any_element()
}

fn radii(t: &Tokens) -> [f32; 5] {
    [
        t.radius - 4.0,
        t.radius - 2.0,
        t.radius,
        t.radius + 2.0,
        9999.0,
    ]
}

fn borders(t: &Tokens) -> AnyElement {
    let boxed = |r: f32| div().w(px(72.0)).h(px(56.0)).rounded(px(r));
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(row().children(radii(t).map(|r| {
            boxed(r)
                .border_1()
                .border_color(t.tint.color(0.1))
                .bg(t.tint.color(0.03))
        })))
        .child(row().children(radii(t).map(|r| {
            boxed(r)
                .border_2()
                .border_color(t.ring.color(0.5))
                .bg(t.primary.color(0.15))
        })))
        .into_any_element()
}

fn shadows(t: &Tokens) -> AnyElement {
    let boxed = || {
        div()
            .w(px(120.0))
            .h(px(88.0))
            .rounded(px(t.radius))
            .bg(t.card.color(1.0))
    };
    row()
        .gap(px(32.0))
        .pt(px(24.0))
        .child(boxed().shadow(vec![t.glass_shadow.to_gpui()]))
        .child(boxed().shadow(vec![t.popup_shadow.to_gpui()]))
        .child(boxed().shadow(vec![
            css_shadow(hsla(0.0, 0.0, 1.0, 0.06), 0.0, 1.0, 0.0, 0.0, true),
            css_shadow(t.glow.color(0.55), 0.0, 0.0, 0.0, 1.0, false),
            css_shadow(t.glow.color(0.7), 0.0, 0.0, 22.0, -6.0, false),
        ]))
        .into_any_element()
}

fn gradients(t: &Tokens) -> AnyElement {
    let boxed = || div().w(px(200.0)).h(px(120.0)).rounded(px(t.radius));
    row()
        .child(boxed().bg(linear_gradient(
            180.0,
            linear_color_stop(t.card.color(0.82), 0.0),
            linear_color_stop(t.card.color(0.7), 1.0),
        )))
        .child(
            boxed().relative().bg(t.primary.color(1.0)).child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(t.radius))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(hsla(0.0, 0.0, 1.0, 0.16), 0.0),
                        linear_color_stop(hsla(0.0, 0.0, 1.0, 0.0), 1.0),
                    )),
            ),
        )
        .into_any_element()
}

fn radial(t: &Tokens) -> AnyElement {
    let cell = |i: usize| {
        div()
            .absolute()
            .left(px((i % 3) as f32 * 148.0))
            .top(px((i / 3) as f32 * 116.0))
            .w(px(140.0))
            .h(px(100.0))
            .rounded(px(t.radius))
    };
    let stop = linear_color_stop;
    let clear = hsla(0.0, 0.0, 0.0, 0.0);
    let at = GradientPosition::fraction;
    let backgrounds: [Background; 9] = [
        radial_gradient(
            RadialShape::Circle(px(120.0)),
            GradientPosition::offset(px(30.0), px(20.0)),
            &[
                stop(t.glow.color(0.7), 0.0),
                stop(t.glow_2.color(0.2), 0.4),
                stop(clear, 0.65),
            ],
        ),
        radial_gradient(
            RadialShape::Circle(px(60.0)),
            at(0.5, 0.5),
            &[
                stop(t.glow.color(0.9), 0.0),
                stop(t.glow_2.color(0.3), 0.45),
                stop(clear, 0.7),
            ],
        ),
        radial_gradient(
            RadialShape::EllipseTo(RadialExtent::FarthestCorner),
            at(0.5, 0.2),
            &[stop(clear, 0.4), stop(t.background.color(0.85), 1.0)],
        ),
        radial_gradient(
            RadialShape::CircleTo(RadialExtent::FarthestCorner),
            at(0.3, 0.25),
            &[
                stop(t.glow.color(0.9), 0.0),
                stop(t.primary.color(0.55), 1.0),
            ],
        ),
        radial_gradient(
            RadialShape::Circle(px(80.0)),
            at(1.0, 1.0).plus(px(-20.0), px(10.0)),
            &[stop(t.glow_2.color(0.7), 0.0), stop(clear, 1.0)],
        ),
        radial_gradient(
            RadialShape::CircleTo(RadialExtent::ClosestSide),
            at(0.3, 0.5),
            &[stop(t.glow.color(1.0), 0.0), stop(clear, 1.0)],
        ),
        radial_gradient(
            RadialShape::Ellipse(px(60.0), px(30.0)),
            at(0.5, 0.5),
            &[stop(t.destructive.color(1.0), 0.0), stop(clear, 1.0)],
        ),
        linear_gradient_stops(
            90.0,
            &[
                stop(t.muted.color(1.0), 0.3),
                stop(t.primary.color(1.0), 0.3),
                stop(t.primary.color(1.0), 0.7),
                stop(t.muted.color(1.0), 0.7),
            ],
        ),
        linear_gradient_stops(
            135.0,
            &[
                stop(t.primary.color(1.0), 0.0),
                stop(t.glow_2.color(0.3), 1.0),
            ],
        ),
    ];
    div()
        .relative()
        .size_full()
        .children(backgrounds.into_iter().enumerate().map(|(i, background)| {
            let background = background.color_space(ColorSpace::Oklab);
            if i == 2 {
                // A vignette over a fill: two layers.
                cell(i).bg(t.primary.color(1.0)).child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(t.radius))
                        .bg(background),
                )
            } else {
                cell(i).bg(background)
            }
        }))
        .into_any_element()
}

fn effects(t: &Tokens) -> AnyElement {
    let cell = |i: usize| {
        div()
            .absolute()
            .left(px((i % 3) as f32 * 148.0))
            .top(px((i / 3) as f32 * 116.0))
            .w(px(140.0))
            .h(px(100.0))
            .rounded(px(t.radius))
    };
    let stop = linear_color_stop;
    let clear = hsla(0.0, 0.0, 0.0, 0.0);
    let strength = t.glow_strength;
    let edge = |i: usize, x: f32, y: f32| {
        cell(i)
            .bg(t.card.color(1.0))
            .border_1()
            .border_color(t.tint.color(0.07))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(clear)
                    .background_clip(BackgroundClip::BorderArea)
                    .bg(radial_gradient(
                        RadialShape::Circle(px(360.0)),
                        GradientPosition::offset(px(x), px(y)),
                        &[
                            stop(t.glow.color(0.7 * strength), 0.0),
                            stop(t.glow_2.color(0.2 * strength), 0.4),
                            stop(clear, 0.65),
                        ],
                    )
                    .color_space(ColorSpace::Oklab)),
            )
    };
    let text = |left: f32| {
        div()
            .absolute()
            .left(px(left))
            .top(px(262.0))
            .w(px(140.0))
            .h(px(40.0))
            .text_size(px(28.0))
            .font_weight(FontWeight::SEMIBOLD)
            .line_height(px(40.0))
    };
    let circle = |left: f32, top: f32, color: Oklch| {
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .size(px(60.0))
            .rounded(px(9999.0))
            .bg(color.color(1.0))
    };
    div()
        .relative()
        .size_full()
        .child(edge(0, 30.0, 20.0))
        .child(edge(1, 70.0, 50.0))
        .child(edge(2, 140.0, 100.0))
        .child(cell(3).bg(dot_grid(
            t.foreground.color(0.5),
            px(12.0),
            px(1.0),
            px(1.0),
        )))
        .child(
            cell(4)
                .bg(radial_gradient(
                    RadialShape::Circle(px(120.0)),
                    GradientPosition::offset(px(70.0), px(50.0)),
                    &[
                        stop(t.glow.color(0.9), 0.0),
                        stop(t.glow_2.color(0.3), 0.45),
                        stop(clear, 0.7),
                    ],
                )
                .color_space(ColorSpace::Oklab))
                .mask_image(dot_grid(gpui::black(), px(12.0), px(1.0), px(1.0))),
        )
        .child(
            cell(5)
                .bg(t.primary.color(1.0))
                .mask_image(linear_gradient_stops(
                    90.0,
                    &[
                        stop(clear, 0.0),
                        stop(gpui::black(), 32.0 / 140.0),
                        stop(gpui::black(), 1.0 - 16.0 / 140.0),
                        stop(clear, 1.0),
                    ],
                )),
        )
        .child(
            text(0.0)
                .text_color(t.foreground.color(1.0))
                .text_shadow(
                    t.glow.color(0.55 * strength),
                    px(18.0),
                    gpui::point(px(0.0), px(0.0)),
                )
                .child("Glow"),
        )
        .child(
            text(148.0)
                .background_clip(BackgroundClip::Text)
                .bg(linear_gradient_stops(
                    100.0,
                    &[
                        stop(Oklch::new(0.98, 0.0, 0.0).color(1.0), 0.0),
                        stop(t.primary.color(1.0), 0.85),
                    ],
                )
                .color_space(ColorSpace::Oklab))
                .text_color(gpui::white())
                .child("Aurora"),
        )
        .child(
            cell(8)
                .layer_opacity(0.5)
                .layer_translate(px(10.0), px(4.0))
                .layer_scale(0.9)
                .child(circle(20.0, 20.0, t.primary))
                .child(circle(55.0, 30.0, t.glow_2)),
        )
        .into_any_element()
}

fn motion(t: &Tokens) -> AnyElement {
    let motions = [
        (60.0, Motion::rise(0)),
        (150.0, Motion::rise(0)),
        (200.0, Motion::rise(2)),
        (100.0, Motion::reveal()),
        (80.0, Motion::bar_in()),
        (60.0, Motion::dialog_open()),
        (120.0, Motion::pop()),
        (260.0, Motion::pop()),
        (900.0, Motion::ring_burst()),
    ];
    div()
        .relative()
        .size_full()
        .children(motions.into_iter().enumerate().map(|(i, (at, motion))| {
            motion.at(at).apply(
                div()
                    .absolute()
                    .left(px((i % 3) as f32 * 148.0 + 20.0))
                    .top(px((i / 3) as f32 * 116.0 + 20.0))
                    .w(px(100.0))
                    .h(px(60.0))
                    .rounded(px(t.radius))
                    .bg(t.primary.color(0.6))
                    .border_1()
                    .border_color(t.tint.color(0.3)),
            )
        }))
        .into_any_element()
}

fn text(t: &Tokens) -> AnyElement {
    let line = |size: f32| div().text_size(px(size)).line_height(relative(1.4));
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .text_color(t.foreground.color(1.0))
        .children(
            [12.0, 14.0, 16.0, 20.0, 24.0].map(|s| line(s).child(format!("Glass tokens {s}"))),
        )
        .children([400u16, 500, 600, 700].map(|w| {
            line(16.0)
                .font_weight(FontWeight(w as f32))
                .child(format!("Weight {w} Hamburgefonts"))
        }))
        .child(
            div()
                .text_size(px(32.0))
                .font_weight(FontWeight::SEMIBOLD)
                .letter_spacing(-0.025)
                .line_height(relative(1.2))
                .child("Tight heading"),
        )
        .child(
            line(14.0)
                .text_color(t.muted_foreground.color(1.0))
                .child("Muted text in the muted colour"),
        )
        .into_any_element()
}

fn behind(t: &Tokens) -> [AnyElement; 5] {
    let blob = |left: f32, top: f32, size: f32, color: gpui::Hsla| {
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .size(px(size))
            .rounded(px(9999.0))
            .bg(color)
            .into_any_element()
    };
    [
        blob(20.0, 30.0, 120.0, t.primary.color(1.0)),
        blob(170.0, 120.0, 90.0, t.glow_2.color(1.0)),
        blob(300.0, 20.0, 110.0, t.destructive.color(1.0)),
        div()
            .absolute()
            .left(px(40.0))
            .top(px(190.0))
            .w(px(400.0))
            .h(px(24.0))
            .bg(t.foreground.color(0.8))
            .into_any_element(),
        div()
            .absolute()
            .left(px(60.0))
            .top(px(250.0))
            .text_size(px(28.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.foreground.color(1.0))
            .child("Behind the glass")
            .into_any_element(),
    ]
}

fn glass(theme: &zen::Theme) -> AnyElement {
    let t = &theme.tokens;
    let card = |left: f32| {
        div()
            .absolute()
            .left(px(left))
            .top(px(60.0))
            .w(px(200.0))
            .h(px(240.0))
            .rounded(px(t.radius + 2.0))
            .glass(theme)
    };
    div()
        .absolute()
        .inset_0()
        .children(behind(t))
        .child(card(16.0))
        .child(card(248.0).glass_blur())
        .into_any_element()
}

pub fn fixture(name: &str, theme: &zen::Theme) -> Option<AnyElement> {
    let t = &theme.tokens;
    Some(match name {
        "colors" => colors(t),
        "borders" => borders(t),
        "shadows" => shadows(t),
        "gradients" => gradients(t),
        "text" => text(t),
        "glass" => glass(theme),
        "radial" => radial(t),
        "effects" => effects(t),
        "motion" => motion(t),
        "dots" => div()
            .relative()
            .size_full()
            .child(Backdrop::dots())
            .into_any_element(),
        "buttons" => buttons(),
        "labels" => labels(),
        "cards" => cards(),
        "notices" => notices(),
        "empty" => empty(),
        "heading" => heading(),
        "people" => people(),
        "measures" => measures(),
        "choices" => choices(),
        "groups" => groups(),
        "tabs" => tabs(),
        "tabbar" => tab_bar(),
        "steps" => steps(),
        "folds" => folds(),
        "sliders" => sliders(t),
        "fields" => fields(),
        "entries" => entries(),
        "popups" => popups(),
        "menus" => menus(),
        "canvas" => canvas(),
        "donut" => donut(),
        "chart" => chart(),
        "calendar-heatmap" => calendar_heatmap(),
        "carousel" => carousel(),
        "table-swipe" => table_swipe(),
        "resizable" => resizable(),
        "tree" => tree(),
        "table-scrolled" => table_scrolled(),
        "table" => table(),
        "player" => player(),
        "toolbar" => toolbar(),
        "filters" => filters(),
        "code" => code(),
        "repeat-picker" => repeat_picker(),
        "icon-picker" => icon_picker(),
        "color-picker" => color_picker(),
        "image-viewer" => image_viewer(),
        "navigation-menu" => navigation_menu(),
        "toasts" => toasts(),
        "confirm-dialog" => confirm_dialog(),
        "command-palette" => command_palette(),
        "sheet" => sheet(),
        "dialog" => dialog(),
        "money" => money(),
        "month-picker" => month_picker(),
        "date-picker" => date_picker(),
        "calendar" => calendar(),
        "selects" => selects(),
        "combobox" => combobox(),
        "header" => header(),
        "contours" => div()
            .relative()
            .size_full()
            .child(Backdrop::contours("topo.svg"))
            .into_any_element(),
        _ => return None,
    })
}

fn labels() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            line()
                .child(Badge::new().child("New"))
                .child(Badge::new().variant(BadgeVariant::Secondary).child("Draft"))
                .child(Badge::new().variant(BadgeVariant::Outline).child("Beta"))
                .child(Badge::new().tone(Tone::Positive).child("Paid"))
                .child(Badge::new().tone(Tone::Negative).child("Overdue")),
        )
        .child(
            line()
                .gap(px(4.0))
                .child(Kbd::new("Ctrl"))
                .child(Kbd::new("Shift"))
                .child(Kbd::new("K")),
        )
        .child(Separator::new())
        .child(
            line()
                .gap(px(8.0))
                .child(Chip::new("all").pressed(true).child("All"))
                .child(Chip::new("income").child("Income"))
                .child(Chip::new("spending").child("Spending"))
                .child(Chip::new("archived").disabled(true).child("Archived")),
        )
        .child(
            line()
                .gap(px(8.0))
                .child(StatusPill::new("syncing").child("Syncing"))
                .child(StatusPill::new("saved").tone(Tone::Positive).child("Saved"))
                .child(
                    StatusPill::new("failed")
                        .tone(Tone::Negative)
                        .child("Failed")
                        .child(StatusPillAction::new("retry").child("Retry")),
                )
                .child(
                    StatusPill::new("old")
                        .tone(Tone::Positive)
                        .quiet(true)
                        .child("Saved 2h ago"),
                ),
        )
        .child(
            line()
                .h(px(24.0))
                .text_size(px(14.0))
                .child("Left")
                .child(Separator::vertical())
                .child("Right"),
        )
        .into_any_element()
}

fn cards() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            Card::new()
                .child(
                    CardHeader::new()
                        .child(CardTitle::new().child("Monthly budget"))
                        .child(CardDescription::new().child("December")),
                )
                .child(div().text(TextSize::Sm).child("Spending is on track.")),
        )
        .child(
            StatRow::new()
                .child(Stat::new("Income", "4,200").hint("+12% on November"))
                .child(Stat::new("Saved", "1,150").tone(Tone::Positive))
                .child(Stat::new("Over", "-320").tone(Tone::Negative)),
        )
        .into_any_element()
}

fn notices() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(Alert::new().child("Changes sync when you're back online."))
        .child(
            Alert::new()
                .tone(Tone::Positive)
                .title("Payment sent")
                .child("Arrives in one or two days."),
        )
        .child(Alert::new().tone(Tone::Negative).child("Card declined."))
        .child(
            Alert::new()
                .tone(Tone::Negative)
                .plain(true)
                .child("Amount is required."),
        )
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(Inset::new().text_size(px(14.0)).child("Tile"))
                .child(
                    Inset::new()
                        .tone(Tone::Positive)
                        .text_size(px(14.0))
                        .child("Positive"),
                )
                .child(
                    Inset::new()
                        .bordered(true)
                        .tone(Tone::Negative)
                        .text_size(px(14.0))
                        .child("Panel"),
                ),
        )
        .into_any_element()
}

fn empty() -> AnyElement {
    EmptyState::new("No reports yet")
        .icon(Icon::new(IconName::ChartBar))
        .description("Reports appear here once a month has closed.")
        .child(Button::new("create").child("Create one"))
        .into_any_element()
}

fn heading() -> AnyElement {
    PageHeader::new("Good evening")
        .eyebrow("Overview")
        .lead("Everything you planned this month, and how it went.")
        .into_any_element()
}

fn people() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            line()
                .child(Avatar::new("Ada"))
                .child(Avatar::new("zoë").size(px(48.0)).text(TextSize::Lg))
                .child(Breadcrumbs::new([
                    Breadcrumb::new("home", "Home"),
                    Breadcrumb::new("reports", "Reports"),
                    Breadcrumb::new("december", "December").current(true),
                ])),
        )
        .child(
            line()
                .child(Trend::new(0.124).child("vs last month"))
                .child(Trend::new(0.05).good(Good::Down))
                .child(Trend::new(0.0)),
        )
        .child(Timeline::new([
            TimelineItem::new("Budget set").time("Dec 1"),
            TimelineItem::new("Rent paid")
                .time("Dec 3")
                .icon(Icon::new(IconName::Calendar).size(px(14.0)))
                .child("On time, as every month."),
            TimelineItem::new("Saving now").time("Today").active(true),
        ]))
        .into_any_element()
}

fn measures() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            Meter::new("food", 40.0)
                .label("Food")
                .detail("400 / 1,000")
                .hint("600 left"),
        )
        .child(
            Meter::new("fun", 90.0)
                .label("Fun")
                .detail("90 / 100")
                .marks([25.0, 50.0, 75.0]),
        )
        .child(
            Meter::new("travel", 120.0)
                .label("Travel")
                .detail("120 / 100")
                .hint("20 over"),
        )
        .child(
            line()
                .gap(px(16.0))
                .child(
                    ProgressRing::new("goal", 0.62, "Goal").child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("62%"),
                    ),
                )
                .child(Sparkline::new(
                    "up",
                    [3.0, 5.0, 4.0, 8.0, 6.0, f64::NAN, 7.0, 9.0, 12.0],
                ))
                .child(
                    Sparkline::new("down", [9.0, 7.0, 8.0, 4.0, 3.0])
                        .tone(SparklineTone::Negative)
                        .area(false),
                )
                .child(
                    AnimatedNumber::new("total", 1234.0)
                        .from_zero(false)
                        .text(TextSize::Xl)
                        .font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .child(div().w(px(160.0)).text_size(px(14.0)).child(Marquee::new(
            "song",
            "A song with a title far too long to fit",
        )))
        .into_any_element()
}

fn choices() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            line()
                .gap(px(16.0))
                .child(Toggle::new("off").label("Off"))
                .child(Toggle::new("on").label("On").default_checked(true))
                .child(Toggle::new("disabled").label("Disabled").disabled(true))
                .child(Checkbox::new("unchecked").label("Unchecked"))
                .child(
                    Checkbox::new("checked")
                        .label("Checked")
                        .default_checked(true),
                )
                .child(Checkbox::new("some").label("Some").indeterminate(true))
                .child(Checkbox::new("invalid").label("Invalid").invalid(true))
                .child(
                    Checkbox::new("off-box")
                        .label("Disabled")
                        .disabled(true)
                        .default_checked(true),
                ),
        )
        .child(
            Checkbox::new("summary")
                .default_checked(true)
                .description("Weekly, on Mondays.")
                .child("Email me a summary"),
        )
        .child(
            line()
                .items_start()
                .gap(px(32.0))
                .child(
                    RadioGroup::new(
                        "plan",
                        [
                            Radio::new("free").child("Free"),
                            Radio::new("pro")
                                .description("Everything, monthly.")
                                .child("Pro"),
                            Radio::new("team").disabled(true).child("Team"),
                        ],
                    )
                    .label("Plan")
                    .default_value("pro"),
                )
                .child(
                    RadioGroup::new(
                        "size",
                        [
                            Radio::new("s").child("S"),
                            Radio::new("m").child("M"),
                            Radio::new("l").child("L"),
                        ],
                    )
                    .label("Size")
                    .orientation(Orientation::Horizontal),
                ),
        )
        .into_any_element()
}

fn groups() -> AnyElement {
    let outline = |id: &'static str, size: ButtonSize| {
        Button::new(id)
            .variant(ButtonVariant::Outline)
            .size(size)
            .child(id)
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(16.0))
        .child(ButtonGroup::new([
            outline("Previous", ButtonSize::Default),
            outline("Today", ButtonSize::Default),
            outline("Next", ButtonSize::Default),
        ]))
        .child(
            ToggleGroup::new(
                "style",
                [
                    ToggleGroupItem::new("bold").child("Bold"),
                    ToggleGroupItem::new("italic").child("Italic"),
                    ToggleGroupItem::new("underline").child("Underline"),
                    ToggleGroupItem::new("strike")
                        .disabled(true)
                        .child("Strike"),
                ],
            )
            .multiple(true)
            .default_value(["bold", "underline"]),
        )
        .child(
            Segmented::new(
                "view",
                [
                    SegmentedItem::new("day").child("Day"),
                    SegmentedItem::new("week").child("Week"),
                    SegmentedItem::new("month").child("Month"),
                    SegmentedItem::new("year").disabled(true).child("Year"),
                ],
            )
            .label("View")
            .default_value("week"),
        )
        .child(
            ButtonGroup::new([
                outline("Newest", ButtonSize::Sm),
                outline("Oldest", ButtonSize::Sm),
            ])
            .orientation(Orientation::Vertical),
        )
        .into_any_element()
}

fn tabs() -> AnyElement {
    div()
        .relative()
        .h_full()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(16.0))
        .child(
            Tabs::new(
                "spend",
                [
                    Tab::new("summary").child("Summary"),
                    Tab::new("budgets").child("Budgets"),
                    Tab::new("notes").disabled(true).child("Notes"),
                ],
            )
            .default_value("summary")
            .panels([
                TabPanel::new("summary").child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .child("Spent this month, $210 less than last."),
                ),
                TabPanel::new("budgets").child("Budgets"),
            ])
            .w_full(),
        )
        .child(
            Tabs::new(
                "range",
                [
                    Tab::new("month").child("Month"),
                    Tab::new("year").child("Year"),
                ],
            )
            .variant(TabsVariant::Pills)
            .default_value("year"),
        )
        .child(Pills::new(
            "nav",
            [
                Pill::new("month").child("Month"),
                Pill::new("planner").active(true).child("Planner"),
                Pill::new("goals").child("Goals"),
            ],
        ))
        .into_any_element()
}

fn tab_bar() -> AnyElement {
    div()
        .relative()
        .h_full()
        .child(
            div()
                .absolute()
                .top(px(-16.0))
                .left(px(-16.0))
                .right(px(-16.0))
                .bottom(px(-16.0))
                .child(
                    TabBar::new([
                        TabBarItem::new("month")
                            .icon(IconName::ChartBar)
                            .active(true)
                            .child("Month"),
                        TabBarItem::new("planner")
                            .icon(IconName::Calendar)
                            .child("Planner"),
                        TabBarItem::new("settings")
                            .icon(IconName::Settings)
                            .child("Settings"),
                    ])
                    .hide_from(None),
                ),
        )
        .into_any_element()
}

fn steps() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            RadioCards::new(
                "plan",
                [
                    RadioCard::new("free").child("Free"),
                    RadioCard::new("pro").child("Pro"),
                    RadioCard::new("team").disabled(true).child("Team"),
                ],
            )
            .label("Plan")
            .default_value("pro")
            .grid()
            .grid_cols(3)
            .gap(px(8.0)),
        )
        .child(Pagination::new("pages", 5, 12))
        .child(Pagination::new("few", 1, 4))
        .child(Stepper::new(
            "steps",
            1,
            [
                Step::new().child("Account"),
                Step::new().child("Plan"),
                Step::new().child("Payment"),
            ],
        ))
        .into_any_element()
}

fn folds() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            line()
                .items_start()
                .gap(px(32.0))
                .child(
                    Disclosure::new("advanced", "Advanced")
                        .default_open(true)
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .child("Hidden until asked for."),
                )
                .child(Disclosure::new("closed", "Closed").child("Nothing yet."))
                .child(ThemeToggle::new("theme")),
        )
        .child(
            Accordion::new(
                "questions",
                [
                    AccordionItem::new("fees", "Are there fees?").child("None, on any plan."),
                    AccordionItem::new("cancel", "Can I cancel?").child("Any time."),
                ],
            )
            .default_value(["fees"]),
        )
        .child(LoadMore::new("more", true, |_, _| {}).auto(false))
        .child(
            LoadMore::new("again", true, |_, _| {})
                .auto(false)
                .failed(true),
        )
        .into_any_element()
}

fn sliders(t: &Tokens) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(Slider::new("volume").default_value(40.0))
        .child(
            Slider::new("small")
                .default_value(70.0)
                .size(SliderSize::Sm),
        )
        .child(Slider::new("off").default_value(25.0).disabled(true))
        .child(
            Slider::new("hue")
                .default_value(50.0)
                .track_background(linear_gradient(
                    90.0,
                    linear_color_stop(t.primary.color(1.0), 0.0),
                    linear_color_stop(t.destructive.color(1.0), 1.0),
                ))
                .thumb_color(t.destructive.color(1.0)),
        )
        .child(RangeSlider::new("price", "Price").default_value(20.0, 60.0))
        .child(
            RangeSlider::new("small-price", "Small price")
                .default_value(10.0, 90.0)
                .size(SliderSize::Sm),
        )
        .child(SeekBar::new("beside", 65.0, 187.0, |_, _, _| {}).buffered(120.0))
        .child(SeekBar::new("below", 30.0, 187.0, |_, _, _| {}).times(SeekTimes::Below))
        .into_any_element()
}

fn fields() -> AnyElement {
    let row = |a: AnyElement, b: AnyElement| {
        div()
            .flex()
            .items_start()
            .gap(px(16.0))
            .child(div().flex_1().min_w_0().child(a))
            .child(div().flex_1().min_w_0().child(b))
    };
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(row(
            Input::new("a")
                .default_value("Groceries")
                .into_any_element(),
            Input::new("b").placeholder("Search").into_any_element(),
        ))
        .child(row(
            Input::new("c")
                .size(FieldSize::Sm)
                .default_value("Small")
                .into_any_element(),
            Input::new("d")
                .size(FieldSize::Lg)
                .default_value("Large")
                .disabled(true)
                .into_any_element(),
        ))
        .child(row(
            Field::new("e", "Amount")
                .hint("Each month")
                .child(
                    InputGroup::new("group")
                        .child(InputGroupAddon::new().child("USD"))
                        .child(InputGroupInput::new("amount").default_value("1,250")),
                )
                .into_any_element(),
            Field::new("f", "Email")
                .error(Some("That isn't an address"))
                .child(Input::new("email").default_value("ana@"))
                .into_any_element(),
        ))
        .child(row(
            Textarea::new("g")
                .default_value("Rent goes out on the first, food every week.")
                .h(px(96.0))
                .into_any_element(),
            Input::new("h")
                .password()
                .default_value("secret")
                .into_any_element(),
        ))
        .into_any_element()
}

fn entries() -> AnyElement {
    let column = || {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16.0))
    };
    div()
        .flex()
        .items_start()
        .gap(px(16.0))
        .child(
            column()
                .child(NumberField::new("seats").default_value(12.0).min(0.0))
                .child(
                    NumberField::new("rate")
                        .default_value(0.125)
                        .max(0.125)
                        .format(NumberOptions {
                            style: NumberStyle::Percent,
                            maximum_fraction_digits: Some(1),
                            ..NumberOptions::default()
                        }),
                )
                .child(CodeInput::new("code").length(4).default_value("407"))
                .child(
                    TagInput::new("tags")
                        .default_value(["food", "rent", "savings", "holidays", "gifts"])
                        .placeholder("Add a tag"),
                )
                .child(
                    div()
                        .text_size(px(24.0))
                        .line_height(px(32.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(AnimatedMoney::new("money", 1250000, "USD").from_zero(false)),
                ),
        )
        .child(
            column()
                .child(
                    TimeField::new("starts")
                        .default_value(TimeOfDay::new(15, 5).unwrap())
                        .locale("en-US"),
                )
                .child(TimeField::new("ends").size(FieldSize::Sm).locale("en-GB"))
                .child(Keypad::new("keypad").w_full()),
        )
        .into_any_element()
}

fn popups() -> AnyElement {
    let text = |s: &'static str| div().text_size(px(14.0)).line_height(px(20.0)).child(s);
    div()
        .relative()
        .h_full()
        .child(
            div().absolute().left(px(0.0)).top(px(0.0)).child(
                Popover::new("filters")
                    .default_open(true)
                    .align(Align::Start)
                    .trigger(
                        Button::new("open")
                            .variant(ButtonVariant::Outline)
                            .child("Filters"),
                    )
                    .w(px(220.0))
                    .p(px(16.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child("Show"),
                    )
                    .child(
                        div()
                            .mt(px(8.0))
                            .child(Checkbox::new("paid").child("Paid").default_checked(true)),
                    )
                    .child(div().mt(px(8.0)).child(Checkbox::new("due").child("Due"))),
            ),
        )
        // Glass blurs what's behind it.
        .child(
            div()
                .absolute()
                .left(px(120.0))
                .top(px(56.0))
                .size(px(40.0))
                .bg(gpui::rgb(0x22c55e)),
        )
        .child(
            div()
                .absolute()
                .left(px(260.0))
                .top(px(8.0))
                .child(text("Beside the popover")),
        )
        .into_any_element()
}

fn menus() -> AnyElement {
    div()
        .relative()
        .h_full()
        .child(
            div().absolute().left(px(0.0)).top(px(0.0)).child(
                Menubar::new("bar")
                    .menu("File", |m| m.item(MenuItem::new("New")))
                    .menu("Edit", |m| m.item(MenuItem::new("Undo")))
                    .menu("View", |m| m.item(MenuItem::new("Week"))),
            ),
        )
        .child(
            div().absolute().left(px(200.0)).top(px(0.0)).child(
                Menu::new("menu")
                    .default_open(true)
                    .align(Align::Start)
                    .trigger(
                        Button::new("open")
                            .variant(ButtonVariant::Outline)
                            .child("View"),
                    )
                    .w(px(224.0))
                    .item(
                        MenuItem::new("Settings")
                            .icon(Icon::new(IconName::Settings).size(px(16.0))),
                    )
                    .item(MenuItem::new("Archive").disabled(true))
                    .item(MenuCheckboxItem::new("Category").default_checked(true))
                    .item(MenuCheckboxItem::new("Notes"))
                    .separator()
                    .item(
                        MenuRadioGroup::new()
                            .default_value("date")
                            .item("date", "Newest first"),
                    )
                    .item(MenuSub::new("Export").item(MenuItem::new("CSV")))
                    .item(MenuItem::new("Delete").negative()),
            ),
        )
        .into_any_element()
}

fn selects() -> AnyElement {
    let box_at = |x: f32, y: f32| div().absolute().left(px(x)).top(px(y));
    div()
        .relative()
        .h_full()
        .child(
            box_at(0.0, 0.0).w(px(200.0)).child(
                Select::new("closed")
                    .default_value("rent")
                    .item(SelectItem::new("rent", "Rent")),
            ),
        )
        .child(
            box_at(232.0, 0.0).w(px(200.0)).child(
                Select::new("empty")
                    .size(FieldSize::Sm)
                    .item(SelectItem::new("rent", "Rent")),
            ),
        )
        .child(
            box_at(0.0, 56.0).child(
                Combobox::new("chips", TAGS.map(ComboboxItem::from))
                    .multiple()
                    .default_values(["Food", "Rent", "Travel", "Gifts"]),
            ),
        )
        .child(
            box_at(0.0, 112.0).w(px(224.0)).child(
                Select::new("open")
                    .default_value("rent")
                    .default_open(true)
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
        )
        .into_any_element()
}

const TAGS: [&str; 5] = ["Food", "Rent", "Travel", "Gifts", "Fun"];

fn combobox() -> AnyElement {
    div()
        .child(
            Combobox::new("open", TAGS.map(ComboboxItem::from))
                .default_value("Rent")
                .default_open(true),
        )
        .into_any_element()
}

fn header() -> AnyElement {
    div()
        .relative()
        .h_full()
        .m(px(-16.0))
        .child(
            Header::new()
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Zen"))
                .child(
                    Button::new("sign-in")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .child("Sign in"),
                ),
        )
        .child(
            div()
                .p(px(16.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child("Content under the bar."),
        )
        .into_any_element()
}

fn calendar() -> AnyElement {
    div()
        .child(
            Calendar::range("c")
                .default_value(DateRange::new(
                    Date::parse("2026-09-28").unwrap(),
                    Date::parse("2026-10-14").unwrap(),
                ))
                .default_month(Month::new(2026, 10).unwrap()),
        )
        .into_any_element()
}

fn date_picker() -> AnyElement {
    div()
        .relative()
        .h_full()
        .child(
            div()
                .absolute()
                .right_0()
                .top_0()
                .w(px(160.0))
                .child(DatePicker::new("empty")),
        )
        .child(
            div()
                .absolute()
                .right_0()
                .top(px(56.0))
                .w(px(160.0))
                .child(MonthPicker::new("month").default_value(Month::new(2026, 9).unwrap())),
        )
        .child(
            div().absolute().left_0().top(px(-8.0)).w(px(224.0)).child(
                DatePicker::new("open")
                    .size(FieldSize::Sm)
                    .default_value(Date::parse("2026-10-14").unwrap())
                    .default_open(true),
            ),
        )
        .into_any_element()
}

fn month_picker() -> AnyElement {
    div()
        .w(px(224.0))
        .child(
            MonthPicker::new("open")
                .default_value(Month::new(2026, 9).unwrap())
                .max(Month::new(2026, 11).unwrap())
                .clearable()
                .default_open(true),
        )
        .into_any_element()
}

fn money() -> AnyElement {
    let table = || RateTable {
        base: "EUR".into(),
        date: Date::parse("2026-09-29").unwrap(),
        rates: vec![
            ("INR".into(), 98.4),
            ("USD".into(), 1.17),
            ("GBP".into(), 0.87),
        ],
    };
    let convert = move || {
        Conversion::new(["USD", "GBP"], move |_, _| Task::ready(Some(table()))).source("ECB")
    };
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w(px(320.0))
        .child(
            MoneyInput::new("plain", "INR")
                .locale("en-IN")
                .default_value(15_200_000),
        )
        .child(
            MoneyInput::new("compact", "USD")
                .locale("en-US")
                .default_value(1_640_050)
                .compact()
                .w(px(144.0)),
        )
        .child(
            MoneyInput::new("switch", "INR")
                .locale("en-IN")
                .default_value(3_274_000)
                .convert(convert()),
        )
        .child(
            MoneyInput::new("foreign", "INR")
                .locale("en-IN")
                .convert(convert().initial(ForeignAmount {
                    currency: "USD".into(),
                    amount: 1_250,
                    rate: 84.1,
                    date: Date::parse("2026-09-29").unwrap(),
                })),
        )
        .into_any_element()
}

fn dialog() -> AnyElement {
    div()
        .child(Card::new().w(px(300.0)).p(px(20.0)).child("Behind it"))
        .child(
            Dialog::new("d", true, "Edit goal")
                .description("Its name, and how much to put by.")
                .child(Input::new("name").default_value("Bike"))
                .child(
                    DialogFooter::new()
                        .child(DialogClose::new(
                            Button::new("no")
                                .variant(ButtonVariant::Outline)
                                .child("Cancel"),
                        ))
                        .child(Button::new("yes").child("Save")),
                ),
        )
        .into_any_element()
}

fn sheet() -> AnyElement {
    div()
        .child(Card::new().w(px(300.0)).p(px(20.0)).child("Behind it"))
        .child(
            Dialog::new("d", true, "Filters")
                .side(SheetSide::Bottom)
                .child("What to show"),
        )
        .into_any_element()
}

fn command_palette() -> AnyElement {
    let go = |label: &'static str, icon| CommandItem::new(label, |_, _| {}).icon(icon);
    CommandPalette::new(
        "c",
        true,
        [
            go("Calendar", IconName::Calendar)
                .group("Pages")
                .hint("G then C"),
            go("Reports", IconName::ChartBar).group("Pages"),
            go("Settings", IconName::Settings).group("Pages"),
            go("Go back", IconName::ArrowLeft)
                .group("Actions")
                .hint("Alt ←"),
        ],
    )
    .into_any_element()
}

fn confirm_dialog() -> AnyElement {
    ConfirmDialog::new("c", true, "Delete this goal?", "Delete")
        .description("Its entries stay. This can't be undone.")
        .tone(ButtonTone::Negative)
        .into_any_element()
}

fn toasts() -> AnyElement {
    #[derive(IntoElement)]
    struct Toasts;
    impl RenderOnce for Toasts {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let shown = window.use_keyed_state("shown", cx, |_, _| false);
            if !shown.read(cx) {
                shown.update(cx, |shown, _| *shown = true);
                for toast in [
                    Toast::new("Kept"),
                    Toast::new("Goal reached").tone(Tone::Positive),
                    Toast::new("Couldn't save the entry")
                        .description("The bank's server didn't answer.")
                        .tone(Tone::Negative)
                        .action("Try again", |_, _| {}),
                ] {
                    toast.timeout(0).show(window, cx);
                }
            }
            div()
                .child(Card::new().w(px(300.0)).p(px(20.0)).child("Behind them"))
                .child(Toaster::new())
        }
    }
    Toasts.into_any_element()
}

fn navigation_menu() -> AnyElement {
    let row = |id: &'static str, label: &'static str, about: &'static str| {
        NavigationMenuLink::new(id).description(about).child(label)
    };
    NavigationMenu::new("n")
        .default_open(1)
        .item(NavigationMenuItem::link("Overview", |_, _, _| {}).active(true))
        .item(NavigationMenuItem::panel("Plan", move |_, _| {
            div()
                .w(px(334.0))
                .grid()
                .grid_cols(2)
                .gap(px(4.0))
                .child(row("a", "Budgets", "Limits for each category.").active(true))
                .child(row("b", "Goals", "Savings with a target and a date."))
                .child(row("c", "Bills", "What's due, and when it repeats."))
                .child(NavigationMenuLink::new("d").child("Planner"))
        }))
        .item(NavigationMenuItem::panel("Reports", |_, _| {
            div()
                .w(px(222.0))
                .flex()
                .flex_col()
                .child(NavigationMenuLink::new("e").child("Spending"))
                .child(NavigationMenuLink::new("f").child("Income"))
                .child(NavigationMenuLink::new("g").child("Net worth"))
        }))
        .item(NavigationMenuItem::link("Help", |_, _, _| {}))
        .into_any_element()
}

fn image_viewer() -> AnyElement {
    let picture = include_bytes!("../../../docs/public/og.png").to_vec();
    let picture = Arc::new(Image::from_bytes(ImageFormat::PNG, picture));
    div()
        .flex()
        .items_start()
        .child(Button::new("b").child("Behind it"))
        .child(ImageViewer::new("v", true, picture, "Zen"))
        .into_any_element()
}

fn color_picker() -> AnyElement {
    let swatches = || {
        [
            ("Accent", "#7C5CFF"),
            ("Teal", "#2bb3a3"),
            ("Rose", "#ef5a7a"),
            ("White", "#ffffff"),
            ("Glass", "#ffffff40"),
        ]
        .map(|(label, value)| ColorSwatch::new(label, value))
    };
    div()
        .relative()
        .h_full()
        .child(
            div().absolute().left_0().top_0().w(px(160.0)).child(
                ColorPanel::new("inline")
                    .w(px(160.0))
                    .default_value("#2bb3a380")
                    .alpha()
                    .swatches(swatches()),
            ),
        )
        .child(
            div()
                .absolute()
                .left(px(166.0))
                .top(px(-12.0))
                .w(px(224.0))
                .child(
                    ColorPicker::new("open")
                        .size(FieldSize::Sm)
                        .default_value("#7c5cff")
                        .swatches(swatches())
                        .default_open(true),
                ),
        )
        .into_any_element()
}

fn icon_picker() -> AnyElement {
    let icons = || {
        [
            ("groceries", "🛒"),
            ("dining", "🍽️"),
            ("transport", "🚆"),
            ("home", "🏠"),
            ("bills", "💡"),
            ("gifts", "🎁"),
            ("health", "💊"),
            ("fun", "🎬"),
            ("travel", "✈️"),
            ("books", "📚"),
            ("pets", "🐾"),
        ]
        .map(|(value, emoji)| IconOption::emoji(value, value, emoji))
        .into_iter()
        .chain([IconOption::icon("settings", "Settings", IconName::Settings)])
    };
    div()
        .flex()
        .justify_center()
        .gap(px(12.0))
        .relative()
        .child(
            div()
                .absolute()
                .left_0()
                .top(px(256.0))
                .w(px(160.0))
                .child(ColorPicker::new("empty").size(FieldSize::Sm)),
        )
        .child(IconPicker::new("none", "Icon", icons()))
        .child(
            IconPicker::new("open", "Icon", icons())
                .default_value(IconChoice::new("settings", "teal"))
                .default_open(true),
        )
        .child(
            IconPicker::new("cart", "Icon", icons())
                .default_value(IconChoice::new("groceries", "orange")),
        )
        .into_any_element()
}

fn repeat_picker() -> AnyElement {
    let start = || Date::parse("2026-03-04").unwrap();
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            RepeatPicker::new("month")
                .locale("en-US")
                .start(start())
                .default_value(Repeat::default().day(MonthDay::Day(5))),
        )
        .child(
            RepeatPicker::new("week")
                .locale("en-GB")
                .start(start())
                .default_value(Repeat::every(2, RepeatUnit::Week).weekdays([1, 4])),
        )
        .into_any_element()
}

fn code() -> AnyElement {
    let code = "const total = add(2, 3);\n// Prints it\nconsole.log(\"Total\", total);";
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(CodeBlock::new("plain", code))
        .child(CodeBlock::new("coloured", code).highlight(|code, _| {
            let mut from = 0;
            [
                ("const", CodeToken::Keyword),
                ("add", CodeToken::Entity),
                ("2", CodeToken::Class),
                ("// Prints it", CodeToken::Comment),
                ("log", CodeToken::Property),
                ("\"Total\"", CodeToken::String),
            ]
            .into_iter()
            .map(|(part, token)| {
                let at = from + code[from..].find(part).unwrap();
                from = at + part.len();
                (at..from, token)
            })
            .collect()
        }))
        .child(
            CodeBlock::new(
                "long",
                "npm install a-package-with-a-rather-long-name another-package-as-long-as-it",
            )
            .w(px(300.0)),
        )
        .into_any_element()
}

fn filters() -> AnyElement {
    let chip = |label: &'static str| FilterChip::new(label, label, |_, _| {});
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            FilterBar::new(
                "several",
                [
                    chip("Amount: $50–$500"),
                    chip("Food"),
                    chip("This month"),
                    chip("Card ending 4242"),
                    chip("Paid"),
                ],
            )
            .on_clear(|_, _| {}),
        )
        .child(FilterBar::new("one", [chip("Food")]).on_clear(|_, _| {}))
        .child(
            FileDrop::new("drop", |_, _, _| {})
                .child(Icon::new(IconName::Search).size(px(24.0)))
                .child("Drop a CSV here, or click to choose one"),
        )
        .child(
            div()
                .flex()
                .gap(px(16.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child(div().w(px(120.0)).child(EditableCell::new(
                    "rent",
                    "$1,850.00",
                    |_, _, _| div(),
                )))
                .child(
                    div().w(px(120.0)).child(
                        EditableCell::new("fixed", "$42.00", |_, _, _| div()).read_only(true),
                    ),
                ),
        )
        .into_any_element()
}

fn toolbar() -> AnyElement {
    let icon = |id: &'static str, icon| {
        Button::new(id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .child(Icon::new(icon).size(px(16.0)))
    };
    let scroll = gpui::ScrollHandle::new();
    let contents = Contents::new(&scroll);
    let section = |id: &'static str, label: &'static str| {
        div()
            .relative()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .child(contents.section(id))
            .child(label)
    };
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(16.0))
                .child(
                    Toolbar::new("text")
                        .child(icon("search", IconName::Search))
                        .child(ToolbarSeparator::new())
                        .child(
                            ToggleGroup::new(
                                "style",
                                [
                                    ToggleGroupItem::new("bold").child("Bold"),
                                    ToggleGroupItem::new("italic").child("Italic"),
                                ],
                            )
                            .default_value(["bold"]),
                        )
                        .child(ToolbarSeparator::new())
                        .child(icon("settings", IconName::Settings)),
                )
                .child(
                    Toolbar::new("side")
                        .vertical()
                        .child(icon("back", IconName::ArrowLeft))
                        .child(ToolbarSeparator::new())
                        .child(icon("close", IconName::XMark)),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(24.0))
                .child(
                    SideNav::new("docs")
                        .w(px(180.0))
                        .child(
                            SideNavGroup::new()
                                .title("Guide")
                                .child(
                                    SideNavLink::new("start")
                                        .active(true)
                                        .child("Getting started"),
                                )
                                .child(SideNavLink::new("theme").child("Theming")),
                        )
                        .child(
                            SideNavGroup::new()
                                .title("More")
                                .child(SideNavLink::new("faq").child("Questions")),
                        ),
                )
                .child(TableOfContents::new(
                    "contents",
                    &contents,
                    [
                        ContentsItem::new("install", "Install"),
                        ContentsItem::new("npm", "From npm").nested(),
                        ContentsItem::new("use", "Use it"),
                    ],
                ))
                .child(
                    ScrollArea::new("page")
                        .track_scroll(&scroll)
                        .h(px(180.0))
                        .child(section("install", "Install"))
                        .child(section("npm", "From npm"))
                        .child(section("use", "Use it")),
                ),
        )
        .into_any_element()
}

fn player() -> AnyElement {
    div()
        .relative()
        .h(px(300.0))
        .child(
            PlayerBar::new("playing")
                .on_tab_bar(true)
                .child(
                    div()
                        .flex_none()
                        .size(px(40.0))
                        .rounded(px(8.0))
                        .bg(gpui::rgb(0x6b5bd2)),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .child("Night Drive")
                        .child("The Lanterns"),
                )
                .child(
                    Button::new("play")
                        .size(ButtonSize::Icon)
                        .child(Icon::new(IconName::Play).size(px(20.0))),
                )
                .child(SeekBar::new("seek", 62.0, 187.0, |_, _, _| {}).flex_1()),
        )
        .child(TabBar::new([
            TabBarItem::new("home")
                .icon(IconName::ChartBar)
                .active(true)
                .child("Home"),
            TabBarItem::new("library")
                .icon(IconName::Calendar)
                .child("Library"),
        ]))
        .into_any_element()
}

fn table() -> AnyElement {
    let cell = |text: &'static str| TableCell::new().child(text);
    let entries = Table::new("entries")
        .header(
            TableRow::new("head")
                .cell(
                    TableCell::new()
                        .column_width(px(40.0))
                        .pr_0()
                        .child(div().flex().child(Checkbox::new("all").indeterminate(true))),
                )
                .cell(
                    TableHead::new("Entry")
                        .sort_direction(Some(SortDirection::Asc))
                        .on_sort(|_, _| {}),
                )
                .cell(TableHead::new("Category"))
                .cell(TableHead::new("Amount").numeric().on_sort(|_, _| {})),
        )
        .rows(
            [
                ("Paycheck", "Salary", "+$8,450", true),
                ("Rent", "Housing", "−$1,850", true),
                ("Weekly shop", "Groceries", "−$164", false),
            ]
            .map(|(name, category, amount, monthly)| {
                TableRow::new(name)
                    .selected(name == "Rent")
                    .cell(
                        TableCell::new().column_width(px(40.0)).pr_0().child(
                            div()
                                .flex()
                                .child(Checkbox::new(name).checked(name == "Rent")),
                        ),
                    )
                    .cell(
                        TableCell::new().font_weight(FontWeight::MEDIUM).child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .child(name)
                                .children(monthly.then(|| {
                                    Badge::new().variant(BadgeVariant::Outline).child("Monthly")
                                })),
                        ),
                    )
                    .cell(
                        cell(category)
                            .text_color(zen::Theme::dark().tokens.muted_foreground.color(1.0)),
                    )
                    .cell(cell(amount).numeric())
            }),
        )
        .footer(
            TableRow::new("foot")
                .cell(cell(""))
                .cell(cell("Total").col_span(2))
                .cell(cell("$6,436").numeric()),
        );
    let wrapping = Table::new("wrapping").rows([TableRow::new("a")
        .cell(cell(
            "A cell with a good deal to say for itself, which takes more than one line",
        ))
        .cell(cell("Another with rather less to say, but still too much"))
        .cell(cell("Short"))]);
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(16.0))
        .child(TableContainer::new("a", entries))
        .child(TableContainer::new("b", wrapping))
        .into_any_element()
}

fn table_scrolled() -> AnyElement {
    let months = ["January", "February", "March", "April", "May", "June"];
    let names = [
        "Rent",
        "Electricity",
        "Internet",
        "Groceries",
        "Eating out",
        "Coffee",
        "Takeaway",
        "Transport",
        "Insurance",
        "Gifts",
    ];
    let cells = |name: &'static str, plus: usize| {
        TableRow::new(name)
            .selected(name == "Groceries")
            .cell(TableCell::new().sticky().child(name))
            .cells((0..6).map(move |i| {
                TableCell::new()
                    .numeric()
                    .child(format!("${}.00", 1000 + plus * 37 + i * 111))
            }))
    };
    let table = Table::new("t")
        .header(
            TableRow::new("head")
                .cell(TableHead::new("Item").sticky())
                .cells(months.map(|m| TableHead::new(m).numeric())),
        )
        .rows(names.iter().enumerate().map(|(i, name)| cells(name, i)))
        .footer(cells("Balance", 20));
    let scroll = gpui::ScrollHandle::new();
    scroll.set_offset(gpui::point(px(-70.0), px(-55.0)));
    div()
        .size_full()
        .p(px(16.0))
        .child(
            TableContainer::new("a", table)
                .track_scroll(&scroll)
                .max_h(px(280.0)),
        )
        .into_any_element()
}

struct PlanItem(&'static str, &'static str, Vec<PlanItem>);

#[derive(IntoElement)]
struct PlannerTree;

impl RenderOnce for PlannerTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let leaf = |name, amount| PlanItem(name, amount, Vec::new());
        let utilities = vec![leaf("Electricity", "$92"), leaf("Internet", "$60")];
        let home = vec![
            leaf("Rent", "$1,800"),
            PlanItem("Utilities", "$152", utilities),
        ];
        let items = [PlanItem("Home", "$1,952", home), leaf("Savings", "$400")];
        let tree = use_tree(
            "plan",
            &items,
            |i| i.0.into(),
            |i| &i.2,
            TreeOptions::default(),
            window,
            cx,
        );
        let mut table = Table::new("t").header(
            TableRow::new("head")
                .cell(TableHead::new("Item"))
                .cell(TableHead::new("October").numeric()),
        );
        for row in &tree.rows {
            let label = tree.label(row, row.item.0, window, cx);
            table = table.row(
                tree.row(row)
                    .cell(label)
                    .cell(tree.cell(row).numeric().child(row.item.1)),
            );
        }
        div()
            .size_full()
            .p(px(16.0))
            .child(TableContainer::new("c", table))
    }
}

fn tree() -> AnyElement {
    PlannerTree.into_any_element()
}

#[derive(IntoElement)]
struct Panels;

impl RenderOnce for Panels {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = zen::ActiveTheme::theme(cx).tokens;
        let middle = |text: &'static str| {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text(TextSize::Sm)
                .child(text)
        };
        let inner = ResizablePanelGroup::new("inner")
            .vertical()
            .panel(
                ResizablePanel::new("list")
                    .default_size(65.0)
                    .child(middle("Transactions")),
            )
            .panel(ResizablePanel::new("details").child(middle("Details")));
        let panels = ResizablePanelGroup::new("outer")
            .panel(
                ResizablePanel::new("accounts")
                    .default_size(30.0)
                    .min_size(20.0)
                    .max_size(50.0)
                    .child(div().p(px(16.0)).text(TextSize::Sm).child("Accounts")),
            )
            .panel(ResizablePanel::new("main").child(inner))
            .h(px(160.0))
            .flex_none()
            .rounded(px(t.radius + 2.0))
            .border_1()
            .border_color(t.tint.color(0.1));
        let names = ["Rent", "Groceries", "Transport"];
        let sorting = use_sortable("list", names, |_, _, _| {}, window, cx);
        let list = names
            .into_iter()
            .fold(SortableList::new(&sorting), |list, name| {
                list.item(
                    name,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .rounded(px(t.radius + 2.0))
                        .border_1()
                        .border_color(t.tint.color(0.07))
                        .p(px(4.0))
                        .text(TextSize::Sm)
                        .child(sorting.handle(name, name))
                        .child(name),
                )
            });
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(16.0))
            .child(panels)
            .child(list.gap(px(4.0)))
    }
}

fn resizable() -> AnyElement {
    Panels.into_any_element()
}

/// A table with a row aside, as the keyboard brings its actions out.
#[derive(IntoElement)]
struct Swiped;

impl RenderOnce for Swiped {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let once = window.use_keyed_state("focused", cx, |_, _| false);
        if !once.read(cx) {
            once.update(cx, |once, _| *once = true);
            window.defer(cx, |window, cx| window.focus_next(cx));
        }
        let row = |name: &'static str, amount: &'static str| {
            TableRow::new(name)
                .cell(TableCell::new().child(name))
                .cell(TableCell::new().numeric().child(amount))
        };
        let table = Table::new("swiped")
            .header(
                TableRow::new("head")
                    .cell(TableHead::new("Entry"))
                    .cell(TableHead::new("Amount").numeric()),
            )
            .row(row("Train pass", "−$92"))
            .row(
                row("Weekly shop", "−$165")
                    .swipe_action(TableSwipeAction::new("Edit"))
                    .swipe_action(TableSwipeAction::new("Delete").negative()),
            )
            .row(row("Dinner with Sam", "−$78"));
        TableContainer::new("swiped-panel", table)
    }
}

fn table_swipe() -> AnyElement {
    Swiped.into_any_element()
}

/// Slides one at a time, and several scrolled to their end.
#[derive(IntoElement)]
struct Slides;

impl RenderOnce for Slides {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let one = use_carousel("one", window, cx);
        let several = use_carousel("several", window, cx);
        let once = window.use_keyed_state("scrolled", cx, |_, _| false);
        if !once.read(cx) && several.stops() > 1 {
            once.update(cx, |once, _| *once = true);
            several.scroll_to(several.stops() - 1, window, cx);
        }
        let controls = |carousel| {
            CarouselControls::new()
                .child(CarouselPrevious::new(carousel))
                .child(CarouselDots::new(carousel))
                .child(CarouselNext::new(carousel))
        };
        let tint = zen::ActiveTheme::theme(cx).tokens.tint;
        let goals = ["Emergency fund", "New laptop"]
            .map(|name| CarouselItem::new().child(Card::new().child(name)));
        let categories = ["Groceries", "Rent", "Transport", "Eating out", "Health"].map(|name| {
            CarouselItem::new().w(px(132.0)).child(
                div()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .h(px(112.0))
                    .rounded(px(12.0))
                    .bg(tint.color(0.05))
                    .p_4()
                    .text(TextSize::Sm)
                    .child(name),
            )
        });
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .w(px(384.0))
                    .child(CarouselContent::new(&one).items(goals))
                    .child(controls(&one)),
            )
            .child(
                div()
                    .child(
                        CarouselContent::new(&several)
                            .gap(px(12.0))
                            .items(categories),
                    )
                    .child(controls(&several)),
            )
    }
}

fn carousel() -> AnyElement {
    Slides.into_any_element()
}

fn calendar_heatmap() -> AnyElement {
    let day = |d: u32| zen::intl::Date::new(2026, 9, d).unwrap();
    let month = zen::intl::Month::new(2026, 9).unwrap();
    let spent = [
        (1, 1850.0),
        (3, 38.0),
        (5, 25.0),
        (6, 78.0),
        (12, 164.0),
        (13, 991.0),
        (20, 612.0),
        (26, 64.0),
    ]
    .map(|(d, v)| (day(d), v));
    div()
        .flex()
        .gap(px(16.0))
        .child(
            CalendarHeatmap::new("days", month, spent)
                .locale("en-US")
                .selected(Some(day(12)))
                .on_selected_change(|_, _, _| {})
                .w(px(260.0)),
        )
        .child(
            CalendarHeatmap::new("quiet", month, spent)
                .locale("en-IN")
                .w(px(172.0)),
        )
        .into_any_element()
}

fn chart() -> AnyElement {
    let balance = [4.2, 5.1, 3.8, 4.6, 6.2, 7.1, 6.4, 7.9, 8.8, 7.6].map(|v| v * 1000.0);
    let split = |past: bool| {
        let values = balance.into_iter().enumerate();
        values.map(move |(i, v)| (if past { i <= 5 } else { i >= 5 }).then_some(v))
    };
    let months = [
        "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan",
    ];
    let t = zen::Theme::dark().tokens;
    let income = [920.0, 920.0, 980.0, 980.0, 980.0, 1120.0, 1120.0, 1120.0];
    let spending = [610.0, 740.0, 580.0, 1030.0, 660.0, 710.0, 690.0, 800.0];
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            Chart::new("balance", "Balance over time", months)
                .series(ChartSeries::area("Balance", split(true)).color(t.glow.color(1.0)))
                .series(
                    ChartSeries::area("Projected", split(false))
                        .color(t.glow_2.color(1.0))
                        .dashed(),
                )
                .reference(ChartReference::row(5).label("Today"))
                .height(px(140.0)),
        )
        .child(
            Chart::new(
                "cashflow",
                "Income and spending",
                months.into_iter().take(8),
            )
            .series(
                ChartSeries::bars("Income", income)
                    .dim(|i| i > 5)
                    .dim_label("Planned"),
            )
            .series(ChartSeries::bars("Spending", spending).dim(|i| i > 5))
            .series(
                ChartSeries::line("Net", income.into_iter().zip(spending).map(|(a, b)| a - b))
                    .color(t.chart_3),
            )
            .reference(ChartReference::value(0.0).negative())
            .height(px(140.0)),
        )
        .into_any_element()
}

fn donut() -> AnyElement {
    let parts = [
        ("Home", 280.0),
        ("Food", 145.0),
        ("Travel", 92.0),
        ("Fun", 61.0),
        ("Tips", 2.0),
    ]
    .map(|(label, value)| ChartPart::new(label, value));
    let money = |v: f64| format!("${v}");
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .gap(px(24.0))
                .child(
                    DonutChart::new("spending", "Spending by category", parts.clone())
                        .format_value(money)
                        .child(
                            div()
                                .text(TextSize::Lg)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("$580"),
                        ),
                )
                .child(
                    DonutChart::new("shades", "The same, in the theme's colours", parts.clone())
                        .palette(ChartPalette::Glow)
                        .thickness(0.5)
                        .diameter(px(140.0)),
                ),
        )
        .child(AllocationBar::new("income", "Income", parts).format_value(money))
        .into_any_element()
}

fn canvas() -> AnyElement {
    let tokens = zen::Theme::dark().tokens;
    let words = |text: &'static str| {
        div()
            .text(TextSize::Sm)
            .text_color(tokens.muted_foreground.color(1.0))
            .child(text)
    };
    let rects = [
        CanvasItemRect::new("a", 20.0, 16.0, 120.0, 56.0),
        CanvasItemRect::new("b", 190.0, 40.0, 100.0, 70.0),
        CanvasItemRect::new("c", 306.0, 16.0, 40.0, 40.0),
    ];
    let pair = [
        CanvasItemRect::new("d", 16.0, 16.0, 120.0, 40.0),
        CanvasItemRect::new("e", 200.0, 30.0, 90.0, 60.0),
        CanvasItemRect::new("f", 330.0, 60.0, 90.0, 40.0),
    ];
    let card = |id: &'static str, text: &'static str| {
        CanvasItem::new(id, text)
            .glass(&zen::Theme::dark())
            .rounded(px(10.0))
            .flex()
            .items_center()
            .justify_center()
            .child(words(text))
    };
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            Canvas::new("fit", "Layout", (360.0, 140.0), rects)
                .fit()
                .selected(["b"])
                .item(card("a", "20, 16"))
                .item(card("b", "Selected"))
                .item(
                    CanvasItem::new("c", "Dot").child(
                        div()
                            .size_full()
                            .rounded_full()
                            .bg(tokens.primary.color(1.0)),
                    ),
                ),
        )
        .child(
            Canvas::new("two", "Pair", (448.0, 120.0), pair)
                .selected(["d", "e"])
                .item(card("d", "Several"))
                .item(card("e", "Together"))
                .item(card("f", "Alone")),
        )
        .into_any_element()
}

pub const NAMES: &[&str] = &[
    "colors",
    "borders",
    "shadows",
    "gradients",
    "text",
    "glass",
    "radial",
    "effects",
    "motion",
    "dots",
    "contours",
    "buttons",
    "labels",
    "cards",
    "notices",
    "empty",
    "heading",
    "people",
    "measures",
    "choices",
    "groups",
    "tabs",
    "tabbar",
    "steps",
    "folds",
    "sliders",
    "fields",
    "entries",
    "popups",
    "menus",
    "selects",
    "combobox",
    "header",
    "calendar",
    "date-picker",
    "month-picker",
    "money",
    "dialog",
    "sheet",
    "command-palette",
    "confirm-dialog",
    "toasts",
    "navigation-menu",
    "image-viewer",
    "color-picker",
    "icon-picker",
    "repeat-picker",
    "code",
    "filters",
    "toolbar",
    "player",
    "table",
    "table-scrolled",
    "tree",
    "resizable",
    "table-swipe",
    "carousel",
    "calendar-heatmap",
    "chart",
    "donut",
    "canvas",
];

pub fn stage(t: &Tokens, content: impl IntoElement) -> Div {
    div()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .p(px(16.0))
        .overflow_hidden()
        .bg(t.background.color(1.0))
        .font_family("Geist")
        .text_color(t.foreground.color(1.0))
        .line_height(relative(1.5))
        .child(content)
}
