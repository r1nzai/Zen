use gpui::SharedString;

use crate::{
    Messages,
    intl::{Date, DateStyle, Month, NameStyle, format_date, format_unit_list, weekday_names},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepeatUnit {
    Day,
    Week,
    #[default]
    Month,
    Year,
}

impl RepeatUnit {
    pub const ALL: [Self; 4] = [Self::Day, Self::Week, Self::Month, Self::Year];

    /// What it's called in `Messages::repeat_unit`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

/// A day of the month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonthDay {
    /// In a shorter month, its last.
    Day(u32),
    Last,
}

/// How often something comes round: every `every` days, weeks, months or years. Weekly can name
/// `weekdays`; monthly a `day` of the month. Otherwise it falls on the start date's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repeat {
    pub every: u32,
    pub unit: RepeatUnit,
    /// Weekly: the days it falls on (0 for Sunday … 6); none for the start date's.
    pub weekdays: Vec<u32>,
    /// Monthly: the day it falls on; the start date's otherwise.
    pub day: Option<MonthDay>,
    /// Weekly: the day its weeks start on (0 for Sunday … 6), which decides the weeks `every`
    /// counts, e.g. whether a Sunday is in a Monday's week, and the order `describe_repeat` lists
    /// the days in. Sunday if not named; RepeatPicker names its own.
    pub week_starts_on: Option<u32>,
}

/// Every month.
impl Default for Repeat {
    fn default() -> Self {
        Self::every(1, RepeatUnit::Month)
    }
}

impl Repeat {
    pub fn every(every: u32, unit: RepeatUnit) -> Self {
        Self {
            every,
            unit,
            weekdays: Vec::new(),
            day: None,
            week_starts_on: None,
        }
    }

    pub fn weekdays(mut self, days: impl IntoIterator<Item = u32>) -> Self {
        self.weekdays = days.into_iter().collect();
        self
    }

    pub fn day(mut self, day: MonthDay) -> Self {
        self.day = Some(day);
        self
    }

    pub fn week_starts_on(mut self, day: u32) -> Self {
        self.week_starts_on = Some(day);
        self
    }
}

/// The weekdays in the order of a week that starts on `first`.
pub(crate) fn weekday_order(first: u32) -> impl Iterator<Item = u32> {
    (0..7).map(move |i| (first + i) % 7)
}

/// "Every 2 weeks on Mon, Thu", "Every month on day 5", "Every year on Sep 3" (from `start`), in
/// `messages`' words.
pub fn describe_repeat(
    repeat: &Repeat,
    locale: &str,
    start: Option<Date>,
    messages: &dyn Messages,
) -> String {
    let m = messages;
    let count = repeat.every as i64;
    let what = m.repeat_every(count, &m.repeat_unit(repeat.unit.key(), count));
    let when: SharedString = match repeat.unit {
        RepeatUnit::Week if !repeat.weekdays.is_empty() => {
            let names = weekday_names(locale, NameStyle::Short);
            let days: Vec<&str> = weekday_order(repeat.week_starts_on.unwrap_or(0))
                .filter(|d| repeat.weekdays.contains(d))
                .map(|d| names[d as usize].as_str())
                .collect();
            format_unit_list(&days, locale).into()
        }
        RepeatUnit::Month => match repeat.day {
            Some(MonthDay::Last) => m.repeat_last_day(),
            Some(MonthDay::Day(n)) => m.repeat_day(n as i64).into(),
            None => return what,
        },
        RepeatUnit::Year => match start {
            Some(start) => format_date(start, locale, DateStyle::Day).into(),
            None => return what,
        },
        _ => return what,
    };
    m.repeat_on(&what, &when)
}

/// The next `count` dates it falls on, from `start` (which sets the cycle) onwards, not before
/// `from` if given.
pub fn next_occurrences(
    repeat: &Repeat,
    start: Date,
    count: usize,
    from: Option<Date>,
) -> Vec<Date> {
    let from = from.unwrap_or(start).max(start);
    let every = repeat.every.max(1) as i32;
    // From the cycle just before `from`, so a far one is quick; each cycle has a date from then on.
    let first = (units_between(repeat.unit, start, from) / every - 1).max(0);
    (first..first + count as i32 + 2)
        .flat_map(|cycle| in_cycle(repeat, start, cycle * every))
        .filter(|date| *date >= from)
        .take(count)
        .collect()
}

fn units_between(unit: RepeatUnit, from: Date, to: Date) -> i32 {
    let months = to.month_of().index() - from.month_of().index();
    match unit {
        RepeatUnit::Day => from.days_until(to),
        RepeatUnit::Week => from.days_until(to) / 7,
        RepeatUnit::Month => months,
        RepeatUnit::Year => months / 12,
    }
}

/// The dates in the cycle `n` units after the start's, in order.
fn in_cycle(repeat: &Repeat, start: Date, n: i32) -> Vec<Date> {
    match repeat.unit {
        RepeatUnit::Day => vec![start.add_days(n)],
        RepeatUnit::Week => {
            let first = repeat.week_starts_on.unwrap_or(0);
            let week = start.week_start(first).add_days(n * 7);
            let own = [start.day_of_week()];
            let days = match repeat.weekdays.as_slice() {
                [] => own.as_slice(),
                days => days,
            };
            (0..7)
                .filter(|i| days.contains(&((first + i) % 7)))
                .map(|i| week.add_days(i as i32))
                .collect()
        }
        RepeatUnit::Month => {
            let month: Month = start.month_of().add(n);
            let day = match repeat.day {
                Some(MonthDay::Last) => month.days(),
                Some(MonthDay::Day(day)) => day.clamp(1, month.days()),
                None => start.day.min(month.days()),
            };
            vec![month.first_day().add_days(day as i32 - 1)]
        }
        RepeatUnit::Year => vec![start.add_months(n * 12)],
    }
}

#[cfg(test)]
mod tests {
    use super::{MonthDay::Last, RepeatUnit::*, *};
    use crate::English;

    fn date(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn next(repeat: Repeat, start: &str, count: usize, from: Option<&str>) -> Vec<String> {
        next_occurrences(&repeat, date(start), count, from.map(date))
            .into_iter()
            .map(|d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day))
            .collect()
    }

    #[test]
    fn says_it_plainly() {
        let says = |repeat: Repeat, locale| describe_repeat(&repeat, locale, None, &English);
        assert_eq!(says(Repeat::every(1, Day), "en-US"), "Every day");
        let weekly = Repeat::every(2, Week).weekdays([4, 1]);
        assert_eq!(says(weekly, "en-US"), "Every 2 weeks on Mon, Thu");
        let monthly = Repeat::every(1, Month).day(MonthDay::Day(5));
        assert_eq!(says(monthly, "en-US"), "Every month on day 5");
        let last = Repeat::every(3, Month).day(Last);
        assert_eq!(says(last, "en-US"), "Every 3 months on the last day");
        let yearly = Repeat::every(1, Year);
        assert_eq!(
            describe_repeat(&yearly, "en-US", Some(date("2026-09-03")), &English),
            "Every year on Sep 3"
        );
        // In the order of the week the rule counts in, Sunday's if it names none.
        let rule = Repeat::every(2, Week).weekdays([0, 1]);
        assert_eq!(says(rule.clone(), "en-GB"), "Every 2 weeks on Sun, Mon");
        let monday = rule.week_starts_on(1);
        assert_eq!(says(monday, "en-US"), "Every 2 weeks on Mon, Sun");
    }

    #[test]
    fn steps_days_and_weeks_from_the_start() {
        assert_eq!(
            next(Repeat::every(3, Day), "2026-03-30", 3, None),
            ["2026-03-30", "2026-04-02", "2026-04-05"]
        );
        // 2026-03-04 is a Wednesday.
        assert_eq!(
            next(
                Repeat::every(2, Week).weekdays([1, 4]),
                "2026-03-04",
                4,
                None
            ),
            ["2026-03-05", "2026-03-16", "2026-03-19", "2026-03-30"]
        );
        // 1965-03-01 is a Monday.
        assert_eq!(
            next(Repeat::every(1, Week).weekdays([1]), "1965-03-01", 2, None),
            ["1965-03-01", "1965-03-08"]
        );
    }

    #[test]
    fn counts_weeks_from_the_rules_first_day() {
        // 2026-11-16 is a Monday: a week from Monday has the Sunday six days on, one from Sunday
        // doesn't.
        let rule = Repeat::every(2, Week).weekdays([1, 0]);
        assert_eq!(
            next(rule.clone().week_starts_on(1), "2026-11-16", 3, None),
            ["2026-11-16", "2026-11-22", "2026-11-30"]
        );
        assert_eq!(
            next(rule, "2026-11-16", 3, None),
            ["2026-11-16", "2026-11-29", "2026-11-30"]
        );
    }

    #[test]
    fn keeps_a_day_inside_short_months_and_years() {
        assert_eq!(
            next(Repeat::every(1, Month), "2026-01-31", 3, None),
            ["2026-01-31", "2026-02-28", "2026-03-31"]
        );
        assert_eq!(
            next(Repeat::every(1, Month).day(Last), "2026-01-10", 2, None),
            ["2026-01-31", "2026-02-28"]
        );
        assert_eq!(
            next(
                Repeat::every(1, Month).day(MonthDay::Day(5)),
                "2026-01-10",
                2,
                None
            ),
            ["2026-02-05", "2026-03-05"]
        );
        assert_eq!(
            next(Repeat::every(1, Year), "2028-02-29", 2, None),
            ["2028-02-29", "2029-02-28"]
        );
    }

    #[test]
    fn starts_from_a_day_far_past_the_start() {
        let from = Some("2026-10-06");
        assert_eq!(
            next(Repeat::every(1, Day), "2020-01-01", 2, from),
            ["2026-10-06", "2026-10-07"]
        );
        assert_eq!(
            next(Repeat::every(2, Week), "2020-01-01", 1, from),
            ["2026-10-14"]
        );
        assert_eq!(
            next(
                Repeat::every(1, Month).day(MonthDay::Day(5)),
                "2026-01-05",
                2,
                Some("2026-06-01")
            ),
            ["2026-06-05", "2026-07-05"]
        );
    }
}
