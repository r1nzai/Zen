//! Formatting as Intl formats in Chrome, from CLDR's own data (generated into data.rs): no ICU.

#[allow(clippy::invisible_characters)]
mod data;
mod date;
mod decimal;
mod list;
mod locale;
mod money;
mod number;
mod numerals;
mod plural;

pub use date::{
    ClockPart, ClockPattern, ClockSegment, CommonRanges, Date, DateRange, DateStyle, Month,
    NameStyle, clock, format_date, format_date_range, format_month, month_names, week_start,
    weekday_names,
};
pub use list::format_unit_list;
pub use money::{
    ForeignAmount, Money, RateTable, convert_minor, format_amount, format_money, parse_money,
    parse_money_input, rate_between,
};
pub use number::{
    Notation, NumberOptions, NumberStyle, SignDisplay, UnitDisplay, currency_digits,
    currency_symbol, format_decimal, format_number,
};
pub use numerals::{is_bidi_mark, number_symbols, to_ascii_digits};
pub use plural::{PluralCategory, plural_category};

use std::collections::HashMap;
use std::sync::OnceLock;

/// The value for `key` in a sorted table of pairs.
fn lookup(table: &'static [(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    table
        .binary_search_by(|(k, _)| (*k).cmp(key))
        .ok()
        .map(|i| table[i].1)
}

/// A table written "locale\u{1d}" then "key\u{1f}value\u{1e}" for each, read into
/// "locale\u{1f}key" → value.
fn records(text: &'static str) -> HashMap<String, &'static str> {
    let mut table = HashMap::new();
    let mut locale = "";
    for record in text.split('\u{1e}') {
        let mut rest = record;
        if let Some(header) = rest.find('\u{1d}') {
            locale = &rest[..header];
            rest = &rest[header + 1..];
        }
        if rest.is_empty() {
            continue;
        }
        let (key, value) = rest.split_once('\u{1f}').unwrap_or((rest, ""));
        table.insert(format!("{locale}\u{1f}{key}"), value);
    }
    table
}

/// Lazily read record tables.
struct Records(OnceLock<HashMap<String, &'static str>>, &'static str);

impl Records {
    const fn new(text: &'static str) -> Self {
        Self(OnceLock::new(), text)
    }

    /// `key` for `locale`, from it or the nearest of its CLDR parents that has it.
    fn get(&self, locale: &str, key: &str) -> Option<&'static str> {
        let table = self.0.get_or_init(|| records(self.1));
        locale::chain(locale)
            .into_iter()
            .chain(["und".to_string()])
            .find_map(|l| table.get(&format!("{l}\u{1f}{key}")).copied())
    }
}
