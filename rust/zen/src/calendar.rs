use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, Entity, FocusHandle, FontWeight, IntoElement,
    KeyDownEvent, RenderOnce, Role, SharedString, StyleRefinement, Toggled, Window, div,
    prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, IconName, Messages, ZenTextExt,
    clock::today,
    css_shadow,
    interaction::{control_focus, kept},
    intl::{
        Date, DateRange, DateStyle, Month, NameStyle, NumberOptions, format_date, format_month,
        format_number, week_start, weekday_names,
    },
    pickers::{month_grid, picker_header, picker_nav},
    styles::{ring, transition},
};

pub(crate) type OnDate = Rc<dyn Fn(Date, &mut Window, &mut App)>;
type OnRange = Rc<dyn Fn(DateRange, &mut Window, &mut App)>;
type IsDisabled = Rc<dyn Fn(Date) -> bool>;

/// What a calendar is given besides its value: DatePicker's too.
#[derive(Clone, Default)]
pub(crate) struct CalendarProps {
    pub locale: Option<SharedString>,
    pub min: Option<Date>,
    pub max: Option<Date>,
    pub is_disabled: Option<IsDisabled>,
    pub week_starts_on: Option<u32>,
}

/// The builders those props have on each component.
macro_rules! calendar_props {
    ($component:ty, $($props:tt)+) => {
        impl $component {
            /// Decides month and weekday names, the date format and the first day of the week,
            /// e.g. "en-IN"; the app's otherwise.
            pub fn locale(mut self, locale: impl Into<gpui::SharedString>) -> Self {
                self.$($props)+.locale = Some(locale.into());
                self
            }

            /// Earliest date that can be picked.
            pub fn min(mut self, date: $crate::intl::Date) -> Self {
                self.$($props)+.min = Some(date);
                self
            }

            /// Latest date that can be picked.
            pub fn max(mut self, date: $crate::intl::Date) -> Self {
                self.$($props)+.max = Some(date);
                self
            }

            /// Dates that can't be picked, e.g. weekends or booked days.
            pub fn is_disabled(mut self, f: impl Fn($crate::intl::Date) -> bool + 'static) -> Self {
                self.$($props)+.is_disabled = Some(std::rc::Rc::new(f));
                self
            }

            /// 0 for Sunday … 6 for Saturday; the locale's otherwise.
            pub fn week_starts_on(mut self, day: u32) -> Self {
                self.$($props)+.week_starts_on = Some(day % 7);
                self
            }
        }
    };
}
pub(crate) use calendar_props;

enum Mode {
    Single {
        value: Option<Option<Date>>,
        default: Option<Date>,
        on_change: Option<OnDate>,
    },
    Range {
        value: Option<Option<DateRange>>,
        default: Option<DateRange>,
        on_change: Option<OnRange>,
    },
}

/// A month grid to pick a date, or a range of dates, fully keyboard-driven: arrows move by day
/// and week, Home and End to the week's ends, Page Up and Down by month (with Shift, by year).
/// The title opens a year and month grid to jump far. In a popup, use DatePicker.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    mode: Mode,
    calendar: CalendarProps,
    months: u32,
    default_month: Option<Month>,
    auto_focus: bool,
    style: StyleRefinement,
}

impl Calendar {
    fn with(id: impl Into<ElementId>, mode: Mode) -> Self {
        Self {
            id: id.into(),
            mode,
            calendar: CalendarProps::default(),
            months: 1,
            default_month: None,
            auto_focus: false,
            style: StyleRefinement::default(),
        }
    }

    /// Picks one date, and keeps it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self::with(
            id,
            Mode::Single {
                value: None,
                default: None,
                on_change: None,
            },
        )
    }

    /// Picks a start and then an end; the days between are highlighted, previewed while pointing.
    pub fn range(id: impl Into<ElementId>) -> RangeCalendar {
        RangeCalendar(Self::with(
            id,
            Mode::Range {
                value: None,
                default: None,
                on_change: None,
            },
        ))
    }

    /// The date, when you keep it; None for none.
    pub fn value(mut self, date: Option<Date>) -> Self {
        if let Mode::Single { value, .. } = &mut self.mode {
            *value = Some(date);
        }
        self
    }

    /// The first date, when it keeps its own.
    pub fn default_value(mut self, date: Date) -> Self {
        if let Mode::Single { default, .. } = &mut self.mode {
            *default = Some(date);
        }
        self
    }

    pub fn on_change(mut self, f: impl Fn(Date, &mut Window, &mut App) + 'static) -> Self {
        if let Mode::Single { on_change, .. } = &mut self.mode {
            *on_change = Some(Rc::new(f));
        }
        self
    }

    pub(crate) fn props(mut self, props: CalendarProps) -> Self {
        self.calendar = props;
        self
    }
}

/// A [`Calendar`] that picks a range of dates.
#[derive(IntoElement)]
pub struct RangeCalendar(Calendar);

impl RangeCalendar {
    /// The range, when you keep it; its `end` is None while only the start is picked.
    pub fn value(mut self, range: Option<DateRange>) -> Self {
        if let Mode::Range { value, .. } = &mut self.0.mode {
            *value = Some(range);
        }
        self
    }

    /// The first range, when it keeps its own.
    pub fn default_value(mut self, range: DateRange) -> Self {
        if let Mode::Range { default, .. } = &mut self.0.mode {
            *default = Some(range);
        }
        self
    }

    pub fn on_change(mut self, f: impl Fn(DateRange, &mut Window, &mut App) + 'static) -> Self {
        if let Mode::Range { on_change, .. } = &mut self.0.mode {
            *on_change = Some(Rc::new(f));
        }
        self
    }

    pub(crate) fn props(mut self, props: CalendarProps) -> Self {
        self.0.calendar = props;
        self
    }
}

impl RenderOnce for RangeCalendar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

impl gpui::Styled for RangeCalendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0.style
    }
}

impl Calendar {
    /// Months shown side by side.
    pub fn months(mut self, months: u32) -> Self {
        self.months = months;
        self
    }

    /// The month shown first: the chosen date's, or this one, otherwise.
    pub fn default_month(mut self, month: Month) -> Self {
        self.default_month = Some(month);
        self
    }

    /// Focuses the chosen date (or today) when it appears, e.g. in a popup.
    pub fn auto_focus(mut self) -> Self {
        self.auto_focus = true;
        self
    }
}

impl RangeCalendar {
    /// Months shown side by side.
    pub fn months(mut self, months: u32) -> Self {
        self.0.months = months;
        self
    }

    /// The month shown first: the chosen date's, or this one, otherwise.
    pub fn default_month(mut self, month: Month) -> Self {
        self.0.default_month = Some(month);
        self
    }

    /// Focuses the chosen date (or today) when it appears, e.g. in a popup.
    pub fn auto_focus(mut self) -> Self {
        self.0.auto_focus = true;
        self
    }
}

calendar_props!(Calendar, calendar);
calendar_props!(RangeCalendar, 0.calendar);

impl gpui::Styled for Calendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Where a calendar has been moved to, kept from frame to frame.
struct At {
    /// The first month shown: till moved, the chosen date's, or today's.
    view: Month,
    /// The date that has keyboard focus, the one tab stop: till moved, the chosen date, or today.
    active: Date,
    hover: Option<Date>,
    /// The year whose months are shown to jump to, in place of days.
    picking: Option<i32>,
    days: FocusHandle,
    fresh: bool,
}

#[derive(Clone)]
struct Days {
    at: Entity<At>,
    months: u32,
    week_starts_on: u32,
    min: Option<Date>,
    max: Option<Date>,
    is_disabled: Option<IsDisabled>,
    /// The start of a range whose end is being picked.
    pending: Option<Date>,
    set: OnDate,
}

impl Days {
    fn blocked(&self, date: Date) -> bool {
        self.min.is_some_and(|min| date < min)
            || self.max.is_some_and(|max| date > max)
            || self.is_disabled.as_ref().is_some_and(|f| f(date))
    }

    fn shown(&self, view: Month, date: Date) -> bool {
        (view..=view.add(self.months as i32 - 1)).contains(&date.month_of())
    }

    /// The first day of a month's six weeks.
    fn first(&self, month: Month) -> Date {
        month.first_day().week_start(self.week_starts_on)
    }

    /// The tab stop follows the view: after the arrows change month, it's on a day in sight.
    fn tab_stop(&self, cx: &App) -> Date {
        let at = self.at.read(cx);
        let start = self.first(at.view);
        // One month shows the days either side of it too.
        let in_sight = self.shown(at.view, at.active)
            || self.months == 1 && (start..=start.add_days(41)).contains(&at.active);
        if in_sight {
            return at.active;
        }
        let by = at.view.index() - at.active.month_of().index();
        at.active.add_months(by)
    }

    fn move_to(&self, date: Date, window: &mut Window, cx: &mut App) {
        let date = self.min.map_or(date, |min| date.max(min));
        let date = self.max.map_or(date, |max| date.min(max));
        let shown = self.shown(self.at.read(cx).view, date);
        self.at.update(cx, |at, _| {
            at.active = date;
            if self.pending.is_some() {
                at.hover = Some(date);
            }
            if !shown {
                let month = date.month_of();
                at.view = if month < at.view {
                    month
                } else {
                    month.add(1 - self.months as i32)
                };
            }
        });
        self.at.read(cx).days.clone().focus(window, cx);
        window.refresh();
    }

    fn pick(&self, date: Date, window: &mut Window, cx: &mut App) {
        if self.blocked(date) {
            return;
        }
        self.at.update(cx, |at, _| at.active = date);
        (self.set)(date, window, cx);
        window.refresh();
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let keys = event.keystroke.modifiers;
        if keys.alt || keys.control || keys.platform {
            return;
        }
        let from = self.tab_stop(cx);
        let week = from.week_start(self.week_starts_on);
        let months = if keys.shift { 12 } else { 1 };
        let to = match event.keystroke.key.as_str() {
            "left" => from.add_days(-1),
            "right" => from.add_days(1),
            "up" => from.add_days(-7),
            "down" => from.add_days(7),
            "home" => week,
            "end" => week.add_days(6),
            "pageup" => from.add_months(-months),
            "pagedown" => from.add_months(months),
            _ => return,
        };
        self.move_to(to, window, cx);
        cx.stop_propagation();
        window.prevent_default();
    }

    /// One month's days, those in `chosen` lit and a `band` across a range.
    #[allow(clippy::too_many_arguments)]
    fn table(
        &self,
        id: &ElementId,
        month: Month,
        chosen: &[Date],
        band: Option<(Date, Date)>,
        locale: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let t = cx.theme().tokens;
        let (radius, muted) = (px(t.radius), t.muted_foreground.color(1.0));
        let today = today(cx);
        let stop = self.tab_stop(cx);
        let focus = self.at.read(cx).days.clone().tab_stop(true);
        let visible = focus.is_focused(window) && window.last_input_was_keyboard();
        let names = weekday_names(locale, NameStyle::Narrow);
        let long = weekday_names(locale, NameStyle::Long);
        let several = self.months > 1;
        let weekdays = (0..7).map(|i| {
            let day = ((self.week_starts_on + i) % 7) as usize;
            div()
                .id((id.clone(), SharedString::from(format!("w{i}"))))
                .role(Role::ColumnHeader)
                .aria_label(long[day].clone())
                .size(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted)
                .child(names[day].clone())
        });
        let start = self.first(month);
        let (first, last) = (month.first_day(), month.add(1).first_day().add_days(-1));
        let weeks = (0..6).map(|week| {
            div().flex().h(px(36.0)).children((0..7).map(|i| {
                let date = start.add_days(week * 7 + i);
                let in_month = date.month_of() == month;
                // With several months, each shows only its own days.
                if !in_month && several {
                    return div().size(px(36.0)).into_any_element();
                }
                let is_chosen = chosen.contains(&date);
                let (is_start, is_end) =
                    band.map_or((false, false), |(from, to)| (date == from, date == to));
                let between = band.is_some_and(|(from, to)| date > from && date < to);
                let banded =
                    between || (is_start || is_end) && band.is_some_and(|(from, to)| from != to);
                // The band rounds off at each row's ends, and at the month's when months sit
                // side by side.
                let round_start = is_start || between && (i == 0 || several && date == first);
                let round_end = is_end || between && (i == 6 || several && date == last);
                let off = self.blocked(date);
                let hover = t.tint.color(0.08);
                let mut shadows: Vec<_> = (visible && date == stop)
                    .then(|| ring(&t))
                    .into_iter()
                    .collect();
                if is_chosen {
                    let glow = t.glow.color(0.8 * t.glow_k());
                    shadows.push(css_shadow(glow, 0.0, 0.0, 20.0, -4.0, false));
                }
                let (picks, points) = (self.clone(), self.clone());
                let label = format_date(date, locale, DateStyle::Full);
                let day = transition(
                    div().id((id.clone(), SharedString::from(date.day_index().to_string()))),
                    150,
                )
                .role(Role::GridCell)
                .aria_label(label)
                .aria_selected(is_chosen || between)
                .aria_toggled(Toggled::from(is_chosen))
                .relative()
                .size(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .text_size(px(14.0))
                .line_height(px(20.0))
                .tabular_nums()
                .shadow(shadows)
                .map(|d| match (is_chosen, in_month) {
                    (true, _) => d
                        .bg(t.primary.color(1.0))
                        .text_color(t.primary_foreground.color(1.0)),
                    (_, false) => d.text_color(muted),
                    _ => d,
                })
                .when(date == stop, |d| d.track_focus(&focus))
                .map(|d| {
                    if off {
                        d.layer_opacity(0.35)
                            .cursor(CursorStyle::OperationNotAllowed)
                    } else {
                        d.cursor(CursorStyle::PointingHand)
                            .when(!is_chosen, |d| d.hover(move |s| s.bg(hover)))
                    }
                })
                .child(format_number(
                    date.day as f64,
                    locale,
                    &NumberOptions::default(),
                ))
                .when(date == today, |d| {
                    d.child(
                        div()
                            .absolute()
                            .bottom(px(4.0))
                            .left(px(16.0))
                            .size(px(4.0))
                            .rounded_full()
                            .bg(if is_chosen {
                                t.primary_foreground.color(1.0)
                            } else {
                                t.primary.color(1.0)
                            }),
                    )
                })
                // The one it's on takes the focus, which only the tab stop holds.
                .on_mouse_down(gpui::MouseButton::Left, {
                    let (at, focus) = (self.at.clone(), focus.clone());
                    move |_, window, cx| {
                        at.update(cx, |at, _| at.active = date);
                        focus.focus(window, cx);
                        window.prevent_default();
                        window.refresh();
                    }
                })
                .on_click(move |_, window, cx| picks.pick(date, window, cx))
                .on_mouse_move(move |_, window, cx| {
                    if points.pending.is_some() && points.at.read(cx).hover != Some(date) {
                        points.at.update(cx, |at, _| at.hover = Some(date));
                        window.refresh();
                    }
                });
                div()
                    .when(banded, |c| c.bg(t.primary.color(0.15)))
                    .when(round_start, |c| c.rounded_l(radius))
                    .when(round_end, |c| c.rounded_r(radius))
                    .child(day)
                    .into_any_element()
            }))
        });
        div()
            .id(id.clone())
            .role(Role::Grid)
            .aria_label(format_month(month, locale, NameStyle::Long))
            .flex()
            .flex_none()
            .flex_col()
            .w(px(252.0))
            .when(several, |table| {
                table.child(
                    div()
                        .pb(px(4.0))
                        .text_center()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .child(format_month(month, locale, NameStyle::Long)),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .py(px(2.0))
                    .child(div().flex().children(weekdays))
                    .children(weeks),
            )
            .into_any_element()
    }
}

/// The month between the arrows, which opens the months to jump to.
#[allow(clippy::too_many_arguments)]
fn title(
    id: &ElementId,
    days: &Days,
    view: Month,
    picking: Option<i32>,
    locale: &str,
    m: &dyn Messages,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let t = cx.theme().tokens;
    let id: ElementId = (id.clone(), "title").into();
    let (focus, visible) = control_focus(&id, window, cx);
    let hover = t.tint.color(0.07);
    let month = |style| format_month(view, locale, style);
    let (text, label) = match picking {
        Some(year) => (year.to_string(), m.back_to_days(year.into())),
        None => {
            let text = if days.months == 1 {
                month(NameStyle::Long)
            } else {
                let last = view.add(days.months as i32 - 1);
                let last = format_month(last, locale, NameStyle::Short);
                format!("{} – {last}", month(NameStyle::Short))
            };
            (text, m.choose_month_and_year(&month(NameStyle::Long)))
        }
    };
    let at = days.at.clone();
    transition(div().id(id), 150)
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .rounded(px(t.radius - 2.0))
        .px(px(8.0))
        .py(px(4.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular_nums()
        .hover(move |s| s.bg(hover))
        .shadow(visible.then(|| ring(&t)).into_iter().collect())
        .child(text)
        .on_click(move |_, window, cx| {
            at.update(cx, |at, _| {
                at.picking = match at.picking {
                    None => Some(at.view.year),
                    Some(_) => None,
                };
            });
            window.refresh();
        })
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let app = cx.locale();
        let m = app.messages;
        let props = self.calendar;
        let locale = props.locale.unwrap_or(app.locale);
        // One date picked, or a range, and what picking a date does to it.
        let (single, range, set): (_, _, OnDate) = match self.mode {
            Mode::Single {
                value,
                default,
                on_change,
            } => {
                let (value, store) = kept(&id, "date", value, || default, window, cx);
                let set = move |date, window: &mut Window, cx: &mut App| {
                    store.update(cx, |v, _| *v = Some(date));
                    if let Some(f) = &on_change {
                        f(date, window, cx);
                    }
                };
                (value, None, Rc::new(set))
            }
            Mode::Range {
                value,
                default,
                on_change,
            } => {
                let (value, store) = kept(&id, "range", value, || default, window, cx);
                let set = move |date, window: &mut Window, cx: &mut App| {
                    // A new range starts on the first click, and ends on the second (either way
                    // round).
                    let next = match value {
                        Some(DateRange { start, end: None }) => {
                            DateRange::new(start.min(date), start.max(date))
                        }
                        _ => DateRange {
                            start: date,
                            end: None,
                        },
                    };
                    store.update(cx, |v, _| *v = Some(next));
                    if let Some(f) = &on_change {
                        f(next, window, cx);
                    }
                };
                (None, value, Rc::new(set))
            }
        };
        let selected = single.or(range.map(|r| r.start));
        let default_month = self.default_month;
        let at = window.use_keyed_state((id.clone(), "at"), cx, |_, cx| {
            let active = selected.unwrap_or_else(|| today(cx));
            At {
                view: default_month.unwrap_or(active.month_of()),
                active,
                hover: None,
                picking: None,
                days: cx.focus_handle(),
                fresh: true,
            }
        });
        if at.update(cx, |at, _| std::mem::take(&mut at.fresh)) && self.auto_focus {
            let days = at.read(cx).days.clone();
            window.defer(cx, move |window, cx| days.focus(window, cx));
        }
        let days = Days {
            at: at.clone(),
            months: self.months.max(1),
            week_starts_on: props.week_starts_on.unwrap_or_else(|| week_start(&locale)),
            min: props.min,
            max: props.max,
            is_disabled: props.is_disabled,
            pending: range.filter(|r| r.end.is_none()).map(|r| r.start),
            set,
        };
        let (view, picking, hover) = {
            let at = at.read(cx);
            (at.view, at.picking, at.hover)
        };

        let step = |by: i32| {
            let at = at.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                at.update(cx, |at, _| match &mut at.picking {
                    Some(year) => *year += by,
                    None => at.view = at.view.add(by),
                });
                window.refresh();
            }
        };
        let (previous, next) = match picking {
            Some(_) => (m.previous_year(), m.next_year()),
            None => (m.previous_month(), m.next_month()),
        };
        let nav = (id.clone(), "previous");
        let previous = picker_nav(nav, IconName::ChevronLeft, previous, window, cx, step(-1));
        let nav = (id.clone(), "next");
        let next = picker_nav(nav, IconName::ChevronRight, next, window, cx, step(1));
        let title = title(&id, &days, view, picking, &locale, &*m, window, cx);
        let mut root = div().id(id.clone()).flex_none();
        root.style().refine(&self.style);
        let root = root.child(picker_header(previous, title, next));

        if let Some(year) = picking {
            let (min, max) = (days.min, days.max);
            let grid = month_grid(
                &id,
                year,
                Some(view),
                &locale,
                |month| {
                    min.is_none_or(|min| month >= min.month_of())
                        && max.is_none_or(|max| month <= max.month_of())
                },
                move |month, window, cx| {
                    at.update(cx, |at, _| {
                        let by = month.index() - at.active.month_of().index();
                        at.view = month;
                        at.active = at.active.add_months(by);
                        at.picking = None;
                    });
                    at.read(cx).days.clone().focus(window, cx);
                    window.refresh();
                },
                window,
                cx,
            );
            return root.w(px(256.0)).child(grid);
        }

        // The end of the range being picked follows the pointer (or the keyboard), as a preview.
        let band = match range {
            Some(DateRange {
                start,
                end: Some(end),
            }) => Some((start, end)),
            Some(DateRange { start, end: None }) => {
                hover.map(|hover| (hover.min(start), hover.max(start)))
            }
            None => None,
        };
        let chosen: Vec<Date> = single
            .into_iter()
            .chain(range.map(|r| r.start))
            .chain(range.and_then(|r| r.end))
            .collect();
        let tables: Vec<_> = (0..days.months)
            .map(|k| {
                let month = view.add(k as i32);
                let id: ElementId = (id.clone(), SharedString::from(format!("t{k}"))).into();
                days.table(&id, month, &chosen, band, &locale, window, cx)
            })
            .collect();
        let width = days.months as f32 * 268.0 - 16.0;
        root.w(px(width)).child(
            div()
                .id((id, "days"))
                .flex()
                .gap(px(16.0))
                .children(tables)
                .on_key_down(move |event, window, cx| days.key(event, window, cx))
                .on_hover(move |on, window, cx| {
                    if !on {
                        at.update(cx, |at, _| at.hover = None);
                        window.refresh();
                    }
                }),
        )
    }
}
