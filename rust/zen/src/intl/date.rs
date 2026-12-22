use std::collections::HashSet;
use std::fmt;
use std::sync::OnceLock;

use super::data::{DATE_DATA, DATE_LOCALES, LANGUAGE_FIRST_DAYS, REGION_FIRST_DAYS};
use super::locale::{chain_in, intl_locale};
use super::{lookup, records};

/// A day on the calendar: no time and no time zone, so it never shifts a day. Orders by date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// A month on the calendar. Orders by date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    pub year: i32,
    pub month: u32,
}

/// Days from `start` to `end`, both in it; no `end` while only the start is picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateRange {
    pub start: Date,
    pub end: Option<Date>,
}

impl DateRange {
    pub fn new(start: Date, end: Date) -> Self {
        Self {
            start,
            end: Some(end),
        }
    }
}

/// The ranges people pick most, up to today: label them yourself, e.g. for DateRangePicker's
/// presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonRanges {
    pub today: DateRange,
    pub this_week: DateRange,
    pub last_7_days: DateRange,
    pub last_30_days: DateRange,
    pub this_month: DateRange,
    pub last_month: DateRange,
    pub this_year: DateRange,
}

impl CommonRanges {
    /// Weeks start on `week_starts_on` (0 for Sunday): e.g. `week_start(locale)`.
    pub fn new(today: Date, week_starts_on: u32) -> Self {
        let since = |start| DateRange::new(start, today);
        let first = today.month_of().first_day();
        Self {
            today: since(today),
            this_week: since(today.week_start(week_starts_on)),
            last_7_days: since(today.add_days(-6)),
            last_30_days: since(today.add_days(-29)),
            this_month: since(first),
            last_month: DateRange::new(first.add_months(-1), first.add_days(-1)),
            this_year: since(Date {
                month: 1,
                day: 1,
                ..today
            }),
        }
    }
}

fn month_length(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// The date, when it is one on the calendar.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        ((1..=12).contains(&month) && (1..=month_length(year, month)).contains(&day))
            .then_some(Self { year, month, day })
    }

    /// "YYYY-MM-DD", the month and day also without their 0 ("2026-9-3"); None when it isn't a day
    /// on the calendar ("2026-02-31", "3 Sep 2026").
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('-');
        let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some()
            || y.len() != 4
            || !(1..=2).contains(&m.len())
            || !(1..=2).contains(&d.len())
            || ![y, m, d]
                .iter()
                .all(|p| p.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        Self::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    }

    /// Days since 1970-01-01, so date arithmetic is plain integer maths.
    pub fn day_index(self) -> i32 {
        // Howard Hinnant's days_from_civil.
        let y = self.year - (self.month <= 2) as i32;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i32;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + self.day as i32 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    pub fn from_day_index(index: i32) -> Self {
        let z = index + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Self {
            year: yoe + era * 400 + (month <= 2) as i32,
            month,
            day,
        }
    }

    pub fn add_days(self, n: i32) -> Self {
        Self::from_day_index(self.day_index() + n)
    }

    /// The same day n months later, kept within the month (Jan 31 + 1 month is Feb 28 or 29).
    pub fn add_months(self, n: i32) -> Self {
        let m = self.month_of().add(n);
        Self {
            year: m.year,
            month: m.month,
            day: self.day.min(m.days()),
        }
    }

    pub fn month_of(self) -> Month {
        Month {
            year: self.year,
            month: self.month,
        }
    }

    /// 0 for Sunday … 6 for Saturday.
    pub fn day_of_week(self) -> u32 {
        // 1970-01-01 was a Thursday.
        (self.day_index() + 4).rem_euclid(7) as u32
    }

    /// The first day of its week, in weeks that start on `first` (0 for Sunday).
    pub fn week_start(self, first: u32) -> Self {
        self.add_days(-((self.day_of_week() as i32 - first as i32).rem_euclid(7)))
    }

    /// Days from `self` to `to` (negative if `to` is earlier).
    pub fn days_until(self, to: Date) -> i32 {
        to.day_index() - self.day_index()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Month {
    pub fn new(year: i32, month: u32) -> Option<Self> {
        (1..=12).contains(&month).then_some(Self { year, month })
    }

    /// "YYYY-MM", the month also without its 0 ("2026-9").
    pub fn parse(text: &str) -> Option<Self> {
        let (y, m) = text.split_once('-')?;
        if y.len() != 4
            || !(1..=2).contains(&m.len())
            || ![y, m].iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        Self::new(y.parse().ok()?, m.parse().ok()?)
    }

    /// Months since year 0, so month arithmetic is plain integer maths.
    pub fn index(self) -> i32 {
        self.year * 12 + self.month as i32 - 1
    }

    pub fn from_index(index: i32) -> Self {
        Self {
            year: index.div_euclid(12),
            month: index.rem_euclid(12) as u32 + 1,
        }
    }

    pub fn add(self, n: i32) -> Self {
        Self::from_index(self.index() + n)
    }

    pub fn days(self) -> u32 {
        month_length(self.year, self.month)
    }

    pub fn first_day(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }
}

impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// How much of a date to show; `Day` is the day and month without the year ("Sep 3").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateStyle {
    Day,
    Short,
    #[default]
    Medium,
    Long,
    Full,
}

impl DateStyle {
    fn key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Short => "short",
            Self::Medium => "medium",
            Self::Long => "long",
            Self::Full => "full",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NameStyle {
    Narrow,
    #[default]
    Short,
    Long,
}

fn date_locales() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| DATE_LOCALES.split(' ').collect())
}

fn resolved(locale: &str) -> String {
    intl_locale(locale, date_locales())
}

/// A key of a resolved locale, from it or its CLDR parents.
fn data(locale: &str, key: &str) -> &'static str {
    static TABLE: OnceLock<std::collections::HashMap<String, &'static str>> = OnceLock::new();
    let table = TABLE.get_or_init(|| records(DATE_DATA));
    chain_in(locale)
        .into_iter()
        .chain(["und".to_string()])
        .find_map(|l| table.get(&format!("{l}\u{1f}{key}")).copied())
        .unwrap_or_else(|| panic!("No date {key} for {locale}"))
}

/// Thin and narrow no-break spaces as plain ones, as the web library shows formatted dates.
fn plain_spaces(text: String) -> String {
    text.replace(['\u{2009}', '\u{202f}'], " ")
}

fn format_kind(key: &str, day: i32, locale: &str) -> String {
    let loc = resolved(locale);
    let date = CalendarDate::of(day, data(&loc, "cal"));
    render(data(&loc, key), &loc, &date, &date)
}

/// "Sep 30, 2026" (or the locale's equivalent) for Medium; `Day` is "Sep 30", `Short` "9/30/26",
/// `Long` "September 30, 2026", `Full` adds the weekday.
pub fn format_date(date: Date, locale: &str, style: DateStyle) -> String {
    plain_spaces(format_kind(style.key(), date.day_index(), locale))
}

/// "Sep 3 – 10, 2026" (or the locale's equivalent), sharing what the two dates have in common.
pub fn format_date_range(start: Date, end: Date, locale: &str, style: DateStyle) -> String {
    assert!(style != DateStyle::Full, "A range can't be Full");
    // Intl formats a range of one day as that day.
    if start == end {
        return format_date(start, locale, style);
    }
    let loc = resolved(locale);
    let calendar = data(&loc, "cal");
    let (from, to) = (
        CalendarDate::of(start.day_index(), calendar),
        CalendarDate::of(end.day_index(), calendar),
    );
    let diff = if from.year != to.year {
        "y"
    } else if from.month != to.month {
        "M"
    } else {
        "d"
    };
    plain_spaces(render(
        data(&loc, &format!("{}~{diff}", style.key())),
        &loc,
        &from,
        &to,
    ))
}

/// "Sep 2026" (or the locale's equivalent); "September 2026" with `Long`.
pub fn format_month(month: Month, locale: &str, style: NameStyle) -> String {
    assert!(style != NameStyle::Narrow, "A month is Short or Long");
    let key = if style == NameStyle::Long {
        "yMMMM"
    } else {
        "yMMM"
    };
    format_kind(key, month.first_day().day_index(), locale)
}

/// Short month names for a locale, January first.
pub fn month_names(locale: &str) -> Vec<String> {
    (1..=12)
        .map(|m| {
            format_kind(
                "MMM",
                Date {
                    year: 2000,
                    month: m,
                    day: 1,
                }
                .day_index(),
                locale,
            )
        })
        .collect()
}

/// Weekday names for a locale, Sunday first.
pub fn weekday_names(locale: &str, style: NameStyle) -> Vec<String> {
    let key = match style {
        NameStyle::Narrow => "EEEEE",
        NameStyle::Short => "E",
        NameStyle::Long => "EEEE",
    };
    // 2023-01-01 was a Sunday.
    (0..7)
        .map(|i| format_kind(key, 19358 + i, locale))
        .collect()
}

/// The first day of the week for a locale: 0 for Sunday, 1 for Monday, 6 for Saturday.
pub fn week_start(locale: &str) -> u32 {
    let tags: Vec<&str> = locale.split(['-', '_']).collect();
    let region = tags.iter().skip(1).take_while(|t| t.len() > 1).find(|t| {
        t.len() == 2 && t.chars().all(|c| c.is_ascii_alphabetic())
            || t.len() == 3 && t.chars().all(|c| c.is_ascii_digit())
    });
    let day = |d: &str| d.parse().unwrap_or(1);
    if let Some(region) = region {
        return lookup(REGION_FIRST_DAYS, &region.to_uppercase()).map_or(1, day);
    }
    let language = tags[0].to_lowercase();
    let script = tags
        .get(1)
        .filter(|t| t.len() == 4)
        .map(|t| t[..1].to_uppercase() + &t[1..].to_lowercase());
    script
        .and_then(|s| lookup(LANGUAGE_FIRST_DAYS, &format!("{language}-{s}")))
        .or_else(|| lookup(LANGUAGE_FIRST_DAYS, &language))
        .map_or(1, day)
}

/// A time's part as a locale shows it: the hour, the minute, AM/PM, or the text between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSegment {
    Hour,
    Minute,
    DayPeriod,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockPart {
    pub segment: Option<ClockSegment>,
    pub text: String,
}

/// A locale's clock, as Intl shows hour "numeric" and minute "2-digit": its parts in order (as at
/// 15:05), whether its hours count round 12, and its names for 9:05 and 15:05.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockPattern {
    pub parts: Vec<ClockPart>,
    pub h12: bool,
    pub periods: (String, String),
}

pub fn clock(locale: &str) -> ClockPattern {
    let loc = resolved(locale);
    let pattern = data(&loc, "time");
    let mut parts = Vec::new();
    let mut h12 = false;
    let mut periods = (String::new(), String::new());
    let mut rest = pattern;
    while !rest.is_empty() {
        let open = rest.find('\u{1}').unwrap_or(rest.len());
        if open > 0 {
            parts.push(ClockPart {
                segment: None,
                text: plain_spaces(rest[..open].into()),
            });
        }
        if open == rest.len() {
            break;
        }
        let after = &rest[open + 1..];
        let close = after.find('\u{1}').expect("a closed field");
        let code = &after[..close];
        let segment = match code.as_bytes()[0] {
            b'h' | b'K' => {
                h12 = true;
                ClockSegment::Hour
            }
            b'H' | b'k' => ClockSegment::Hour,
            b'm' => ClockSegment::Minute,
            // The names of each hour at :05.
            b'@' => {
                let names: Vec<&str> = data(&loc, &code[1..]).split('\u{1f}').collect();
                periods = (
                    plain_spaces(names[9].into()),
                    plain_spaces(names[15].into()),
                );
                ClockSegment::DayPeriod
            }
            _ => panic!("No time field {code}"),
        };
        parts.push(ClockPart {
            segment: Some(segment),
            text: String::new(),
        });
        rest = &after[close + 1..];
    }
    ClockPattern {
        parts,
        h12,
        periods,
    }
}

/// A date in a calendar: its year, month (1 to 12) and day, with the day it is for weekdays.
struct CalendarDate {
    year: i32,
    month: u32,
    day: u32,
    epoch_day: i32,
}

impl CalendarDate {
    fn of(epoch_day: i32, calendar: &str) -> Self {
        let g = Date::from_day_index(epoch_day);
        match calendar {
            "gregory" => Self {
                year: g.year,
                month: g.month,
                day: g.day,
                epoch_day,
            },
            "buddhist" => Self {
                year: g.year + 543,
                month: g.month,
                day: g.day,
                epoch_day,
            },
            "persian" => Self::persian(epoch_day),
            _ => panic!("No {calendar} calendar"),
        }
    }

    /// ICU's arithmetic Persian calendar: 8 leap years in every 33.
    fn persian(epoch_day: i32) -> Self {
        const MONTH_STARTS: [i64; 12] = [0, 31, 62, 93, 124, 155, 186, 216, 246, 276, 306, 336];
        // Julian days, from 1 Farvardin 1.
        let since = epoch_day as i64 + 2440588 - 1948320;
        let year = (33 * since + 3).div_euclid(12053) + 1;
        let day_of_year = since - (365 * (year - 1) + (8 * year + 21).div_euclid(33));
        let month = if day_of_year < 216 {
            day_of_year / 31
        } else {
            (day_of_year - 6) / 30
        };
        Self {
            year: year as i32,
            month: month as u32 + 1,
            day: (day_of_year - MONTH_STARTS[month as usize] + 1) as u32,
            epoch_day,
        }
    }
}

/// A generated pattern filled in: fields in \u{1}…\u{1} from `start`, in \u{2}…\u{2} from `end`.
fn render(pattern: &str, locale: &str, start: &CalendarDate, end: &CalendarDate) -> String {
    let digits: Vec<char> = data(locale, "digits").chars().collect();
    let native = |n: i32, width: usize| -> String {
        format!("{n:0width$}")
            .bytes()
            .map(|b| digits[(b - b'0') as usize])
            .collect()
    };
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(c) = rest.chars().next() {
        if c != '\u{1}' && c != '\u{2}' {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        let after = &rest[1..];
        let close = after.find(c).expect("a closed field");
        let code = &after[..close];
        let date = if c == '\u{1}' { start } else { end };
        out.push_str(&if let Some(key) = code.strip_prefix('@') {
            names(locale, key, date)
        } else if let Some(rule) = code.strip_prefix('Y') {
            native(week_year(date.epoch_day, rule), 1)
        } else {
            match code {
                "y" => native(date.year, 1),
                "yy" => native(date.year % 100, 2),
                "M" | "MM" => native(date.month as i32, code.len()),
                "d" | "dd" => native(date.day as i32, code.len()),
                _ => panic!("No date field {code}"),
            }
        });
        rest = &after[close + 1..];
    }
    out
}

/// The month or weekday name for `date`, from the names under `key` (m… months, w… weekdays).
fn names(locale: &str, key: &str, date: &CalendarDate) -> String {
    let names: Vec<&str> = data(locale, key).split('\u{1f}').collect();
    match key.as_bytes()[0] {
        b'm' => names[date.month as usize - 1].into(),
        b'w' => names[(date.epoch_day + 4).rem_euclid(7) as usize].into(),
        _ => panic!("No names {key} for a date"),
    }
}

/// The year a day's week belongs to, weeks starting on day f (0 for Sunday) with at least m days
/// in a year: "f/m".
fn week_year(epoch_day: i32, rule: &str) -> i32 {
    let (first, min_days) = rule.split_once('/').expect("f/m");
    let (first, min_days): (i32, i32) = (first.parse().unwrap(), min_days.parse().unwrap());
    let week_one = |year: i32| {
        let jan1 = Date {
            year,
            month: 1,
            day: 1,
        }
        .day_index();
        let offset = ((jan1 + 4).rem_euclid(7) - first).rem_euclid(7);
        if 7 - offset >= min_days {
            jan1 - offset
        } else {
            jan1 - offset + 7
        }
    };
    let year = Date::from_day_index(epoch_day).year;
    if epoch_day < week_one(year) {
        year - 1
    } else if epoch_day >= week_one(year + 1) {
        year + 1
    } else {
        year
    }
}
