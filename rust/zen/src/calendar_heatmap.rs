//! A month's days shaded by a value: Zen's CalendarHeatmap.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, IntoElement, RenderOnce, Role, SharedString,
    StyleRefinement, Toggled, Window, div, prelude::*, px, rems,
};

use crate::{
    ActiveLocale, ActiveTheme, TextSize, Tooltip, ZenTextExt,
    calendar::OnDate,
    interaction::control_focus,
    intl::{
        Date, DateStyle, Month, NameStyle, NumberOptions, format_date, format_month, format_number,
        week_start, weekday_names,
    },
    styles::{ring, spread, transition},
};

type Format = Rc<dyn Fn(f64) -> String>;

/// Between the days, and around them.
const GAP: f32 = 4.0;

/// A month as a grid of days, each shaded by its value (what was spent that day): busy days stand
/// out at a glance. Point at a day for its figure; with [`Self::on_selected_change`], days are
/// buttons.
#[derive(IntoElement)]
pub struct CalendarHeatmap {
    id: ElementId,
    month: Month,
    values: Vec<(Date, f64)>,
    locale: Option<SharedString>,
    format: Option<Format>,
    week_starts_on: Option<u32>,
    selected: Option<Date>,
    on_selected_change: Option<OnDate>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl CalendarHeatmap {
    /// `values` are the days' that have one.
    pub fn new(
        id: impl Into<ElementId>,
        month: Month,
        values: impl IntoIterator<Item = (Date, f64)>,
    ) -> Self {
        Self {
            id: id.into(),
            month,
            values: values.into_iter().collect(),
            locale: None,
            format: None,
            week_starts_on: None,
            selected: None,
            on_selected_change: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Decides weekday names, dates, digits and the first day of the week; the app's otherwise.
    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Turns a value into text for a day's label, e.g. as money.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// 0 for Sunday … 6 for Saturday; the locale's otherwise.
    pub fn week_starts_on(mut self, day: u32) -> Self {
        self.week_starts_on = Some(day % 7);
        self
    }

    pub fn selected(mut self, day: Option<Date>) -> Self {
        self.selected = day;
        self
    }

    /// Makes the days buttons.
    pub fn on_selected_change(
        mut self,
        handler: impl Fn(Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_change = Some(Rc::new(handler));
        self
    }

    /// What a screen reader calls it: the month ("September 2026") otherwise.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for CalendarHeatmap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CalendarHeatmap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = self.locale.clone();
        let locale = locale.unwrap_or_else(|| cx.locale().locale.clone());
        let first = self.week_starts_on.unwrap_or_else(|| week_start(&locale));
        let days: Vec<Date> = (0..self.month.days() as i32)
            .map(|n| self.month.first_day().add_days(n))
            .collect();
        let value = |day: Date| {
            let mut values = self.values.iter().rev();
            values.find(|(d, _)| *d == day).map_or(0.0, |(_, v)| *v)
        };
        let peak = days.iter().map(|day| value(*day)).fold(0.0, f64::max);
        let lead = (days[0].day_of_week() + 7 - first) % 7;
        let mut cells: Vec<Option<Date>> = vec![None; lead as usize];
        cells.extend(days.iter().copied().map(Some));
        cells.resize(cells.len().next_multiple_of(7), None);

        let (narrow, long) = (
            weekday_names(&locale, NameStyle::Narrow),
            weekday_names(&locale, NameStyle::Long),
        );
        let row = || div().flex().gap(px(GAP));
        let heads = (0..7).map(|i| {
            let day = ((first + i) % 7) as usize;
            div()
                .id(("weekday", day))
                .role(Role::ColumnHeader)
                .aria_label(long[day].clone())
                .flex_1()
                .pb(px(4.0))
                .text(TextSize::Xs)
                .text_center()
                .text_color(t.muted_foreground.color(1.0))
                .child(narrow[day].clone())
        });
        let mut grid = div()
            .id(self.id.clone())
            .role(Role::Table)
            .aria_label(
                self.label
                    .clone()
                    .unwrap_or_else(|| format_month(self.month, &locale, NameStyle::Long).into()),
            )
            .w_full()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(GAP))
            .child(row().children(heads));
        for week in cells.chunks(7) {
            let week = week.iter().map(|day| {
                let day = day.map(|day| {
                    // A square root spreads small days apart, so one big day doesn't wash out
                    // the rest.
                    let value = value(day);
                    let share = if peak > 0.0 && value > 0.0 {
                        (value / peak).sqrt() as f32
                    } else {
                        0.0
                    };
                    self.day(day, value, share, &locale, window, cx)
                });
                div().flex_1().min_w_0().children(day)
            });
            let week: Vec<_> = week.collect();
            grid = grid.child(row().children(week));
        }
        grid.style().refine(&self.style);
        grid
    }
}

impl CalendarHeatmap {
    fn day(
        &self,
        day: Date,
        value: f64,
        share: f32,
        locale: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let t = cx.theme().tokens;
        let id = ElementId::from((self.id.clone(), format!("{day:?}")));
        let figure = match &self.format {
            Some(format) => format(value),
            None => value.to_string(),
        };
        let date = format_date(day, locale, DateStyle::Day);
        let said = SharedString::from(format!("{date}: {figure}"));
        let digits = format_number(day.day.into(), locale, &NumberOptions::default());
        let selected = self.selected == Some(day);
        let (fill, color) = if share > 0.0 {
            let alpha = ((0.14 + 0.81 * share) * 100.0).round() / 100.0;
            let color = if share > 0.6 {
                t.primary_foreground.color(1.0)
            } else {
                t.foreground.color(0.8)
            };
            (t.primary.color(alpha), color)
        } else {
            (t.tint.color(0.04), t.muted_foreground.color(1.0))
        };
        let cell = transition(div().id(id.clone()), 150)
            .aria_label(said.clone())
            .w_full()
            .aspect_square()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(t.radius - 2.0))
            .bg(fill)
            .text_size(rems(0.65))
            .tabular_nums()
            .text_color(color)
            .child(digits);
        let picked = spread(t.ring.color(1.0), 2.0);
        let cell = match self.on_selected_change.clone() {
            None => cell
                .role(Role::Cell)
                .when(selected, |cell| cell.shadow(vec![picked])),
            Some(on_change) => {
                let (focus, focus_visible) = control_focus(&id, window, cx);
                let hovered = spread(t.tint.color(0.3), 1.0);
                let shadow = if focus_visible {
                    Some(ring(&t))
                } else {
                    selected.then_some(picked)
                };
                cell.role(Role::Button)
                    .aria_toggled(if selected {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .track_focus(&focus)
                    .cursor(CursorStyle::PointingHand)
                    .when(shadow.is_none(), |cell| {
                        cell.hover(move |s| s.shadow(vec![hovered]))
                    })
                    .shadow(shadow.into_iter().collect())
                    .on_click(move |_, window, cx| on_change(day, window, cx))
            }
        };
        Tooltip::new((id, "tip"))
            .px_3()
            .py(px(6.0))
            .text(TextSize::Xs)
            .trigger(cell)
            .child(said)
            .into_any_element()
    }
}
