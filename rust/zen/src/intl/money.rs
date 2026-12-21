use super::{
    Date, NumberStyle, currency_digits, format_decimal, is_bidi_mark, number_symbols,
    to_ascii_digits,
};

/// Money as a whole number of minor units (paise, cents), never a float.
pub type Money = i64;

/// The most a double holds exactly, which the web's amounts are kept within.
const MOST: i128 = 9_007_199_254_740_991;

/// With its symbol: en-IN groups by lakh and crore (₹1,52,000.00), en-US by thousands
/// ($152,000.00).
pub fn format_money(amount: Money, currency: &str, locale: &str, show_decimals: bool) -> String {
    let digits = if show_decimals {
        currency_digits(currency)
    } else {
        0
    };
    format_decimal(
        &decimal(amount, currency_digits(currency)),
        locale,
        NumberStyle::Currency,
        Some(currency),
        digits,
        digits,
    )
}

/// The number without a symbol, "1,52,000" or "32,740.50": decimals only when there are some.
pub fn format_amount(amount: Money, currency: &str, locale: &str) -> String {
    let digits = currency_digits(currency);
    let whole = amount % 10_i64.pow(digits) == 0;
    format_decimal(
        &decimal(amount, digits),
        locale,
        NumberStyle::Decimal,
        None,
        if whole { 0 } else { digits },
        digits,
    )
}

/// Minor units as an exact decimal, "-1234.56".
fn decimal(amount: Money, digits: u32) -> String {
    let digits = digits as usize;
    let units = format!("{:0>width$}", amount.unsigned_abs(), width = digits + 1);
    let (whole, fraction) = units.split_at(units.len() - digits);
    let sign = if amount < 0 { "-" } else { "" };
    let point = if digits > 0 { "." } else { "" };
    format!("{sign}{whole}{point}{fraction}")
}

/// Reads an amount to minor units exactly: the locale's digits and decimal separator, any grouping
/// (its own, spaces, commas, underscores), a leading sign or currency symbol, and no more decimals
/// than the currency has. None when it isn't one.
pub fn parse_money(input: &str, currency: &str, locale: &str) -> Option<Money> {
    parse_plain(&normalize(input, locale), currency)
}

/// Like [`parse_money`], with shorthand, "1.5L" (lakh), "2cr" (crore), "10k", "1.2m", and sums,
/// "120 + 45.50 - 10", "3 * 12.99", "1200 / 4" (× and ÷ too). Amounts add exactly; times and
/// divide take plain numbers and round to the currency's smallest unit, halves away from zero.
pub fn parse_money_input(input: &str, currency: &str, locale: &str) -> Option<Money> {
    let text = normalize(input, locale);
    let (first, rest) = split_sum(text.trim());
    if rest.is_empty() {
        return parse_amount(&text, currency);
    }
    let mut total = 0_i128;
    let mut sign = 1;
    let mut term = i128::from(parse_amount(first, currency)?);
    for (operator, part) in rest {
        match operator {
            '+' | '-' => {
                total += sign * term;
                sign = if operator == '-' { -1 } else { 1 };
                term = i128::from(parse_amount(part, currency)?);
            }
            _ => term = scale(term, part, matches!(operator, '*' | '×'))?,
        }
    }
    safe(total + sign * term)
}

fn safe(amount: i128) -> Option<Money> {
    (amount.abs() <= MOST).then_some(amount as Money)
}

/// The amounts and what's between them. An operator comes after a digit, a point or a letter; a
/// sign before that belongs to its amount.
fn split_sum(text: &str) -> (&str, Vec<(char, &str)>) {
    let mut cuts = Vec::new();
    let mut from = 0;
    for (i, c) in text.char_indices() {
        if !matches!(c, '+' | '-' | '*' | '/' | '×' | '÷') || i < from {
            continue;
        }
        let before = text[from..i].trim_end();
        if before.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '.') {
            cuts.push((from, from + before.len(), c));
            let after = i + c.len_utf8();
            from = after + (text[after..].len() - text[after..].trim_start().len());
        }
    }
    let Some(&(_, first_end, _)) = cuts.first() else {
        return (text, Vec::new());
    };
    let parts = (0..cuts.len()).map(|n| {
        let next = cuts.get(n + 1);
        let start = next.map_or(from, |(start, ..)| *start);
        let end = next.map_or(text.len(), |(_, end, _)| *end);
        (cuts[n].2, &text[start..end])
    });
    (&text[..first_end], parts.collect())
}

/// ASCII digits, '.' for the locale's decimal and '-' for −, without its grouping or bidi marks.
fn normalize(input: &str, locale: &str) -> String {
    let (decimal, group) = number_symbols(locale);
    let mut out = String::new();
    for c in to_ascii_digits(input).chars().filter(|c| !is_bidi_mark(*c)) {
        let mut buffer = [0; 4];
        let text = &*c.encode_utf8(&mut buffer);
        if text == group {
            continue;
        }
        out.push(match c {
            _ if text == decimal => '.',
            '−' => '-',
            c => c,
        });
    }
    out
}

/// A sign, then digits with at most one point, as minor units with `shift` decimals in all.
fn minor_units(sign: &str, number: &str, shift: u32) -> Option<Money> {
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() && fraction.is_empty()
        || !digits(whole)
        || !digits(fraction)
        || fraction.len() > shift as usize
    {
        return None;
    }
    let text = format!("0{whole}{fraction:0<width$}", width = shift as usize);
    let minor = safe(text.parse().ok()?)?;
    Some(if sign == "-" { -minor } else { minor })
}

fn split_sign(text: &str) -> (&str, &str) {
    match text.as_bytes().first() {
        Some(b'+' | b'-') => text.split_at(1),
        _ => ("", text),
    }
}

fn is_number_part(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | '+' | '-')
}

fn is_grouping(c: char) -> bool {
    c.is_whitespace() || matches!(c, ',' | '_')
}

fn parse_plain(text: &str, currency: &str) -> Option<Money> {
    let bare: String = text.chars().filter(|c| !is_grouping(*c)).collect();
    let (mut sign, rest) = split_sign(&bare);
    // The symbol, which a sign may follow as well as come before.
    let mut number = rest.trim_start_matches(|c| !is_number_part(c));
    if sign.is_empty() {
        (sign, number) = split_sign(number);
    }
    minor_units(sign, number, currency_digits(currency))
}

fn power_of(suffix: &str) -> Option<u32> {
    Some(match suffix.to_lowercase().as_str() {
        "k" | "thousand" => 3,
        "l" | "lac" | "lakh" | "lakhs" => 5,
        "cr" | "crore" | "crores" => 7,
        "m" | "mn" | "million" => 6,
        _ => return None,
    })
}

/// One amount, with shorthand.
fn parse_amount(text: &str, currency: &str) -> Option<Money> {
    let trimmed = text.trim();
    let before = trimmed.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let Some(power) = power_of(&trimmed[before.len()..]) else {
        return parse_plain(text, currency);
    };
    let (sign, rest) = split_sign(before.trim());
    let number: String = rest
        .trim_start_matches(|c| !is_number_part(c))
        .chars()
        .filter(|c| !is_grouping(*c))
        .collect();
    minor_units(sign, &number, power + currency_digits(currency))
}

/// `minor` times or divided by a plain decimal number, rounded to a whole minor unit.
fn scale(minor: i128, by: &str, times: bool) -> Option<i128> {
    let by = by.trim();
    let (whole, fraction) = by.split_once('.').unwrap_or((by, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() && fraction.is_empty()
        || !digits(whole)
        || !digits(fraction)
        || by.ends_with('.')
    {
        return None;
    }
    let n: i128 = format!("0{whole}{fraction}").parse().ok()?;
    let unit = 10_i128.checked_pow(fraction.len() as u32)?;
    let (top, bottom) = if times { (n, unit) } else { (unit, n) };
    let top = minor.checked_mul(top)?;
    if bottom == 0 {
        return None;
    }
    let rounded = (top.abs().checked_mul(2)? + bottom) / bottom.checked_mul(2)?;
    Some(if top < 0 { -rounded } else { rounded })
}

/// Exchange rates: units of each currency per 1 unit of `base`, as the ECB publishes them.
#[derive(Clone, Debug, PartialEq)]
pub struct RateTable {
    pub base: String,
    /// The day they're for.
    pub date: Date,
    pub rates: Vec<(String, f64)>,
}

/// What a converted amount was, kept so it's never lost.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignAmount {
    pub currency: String,
    /// Minor units of `currency`.
    pub amount: Money,
    /// Units of the home currency per 1 unit of `currency`.
    pub rate: f64,
    pub date: Date,
}

impl RateTable {
    /// Units of `currency` per 1 of the base, if it has a rate that makes sense.
    pub fn per_base(&self, currency: &str) -> Option<f64> {
        if currency == self.base {
            return Some(1.0);
        }
        let (_, rate) = self.rates.iter().find(|(code, _)| code == currency)?;
        (rate.is_finite() && *rate > 0.0).then_some(*rate)
    }
}

/// How many `to` per 1 `from`, by way of the table's base; None for a currency it lacks.
pub fn rate_between(table: &RateTable, from: &str, to: &str) -> Option<f64> {
    if from == to {
        return Some(1.0);
    }
    Some(table.per_base(to)? / table.per_base(from)?)
}

/// Converts minor units between currencies, rounded once to the nearest minor unit of `to`, halves
/// away from zero, so a refund mirrors its charge.
pub fn convert_minor(amount: Money, rate: f64, from: &str, to: &str) -> Money {
    let shift = currency_digits(to) as i32 - currency_digits(from) as i32;
    (amount as f64 * rate * 10_f64.powi(shift)).round() as Money
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_with_indian_and_western_grouping() {
        assert_eq!(
            format_money(15_200_000, "INR", "en-IN", true),
            "₹1,52,000.00"
        );
        assert_eq!(format_money(-3_274_000, "INR", "en-IN", false), "-₹32,740");
        assert_eq!(
            format_money(1_234_567_890, "INR", "en-IN", false),
            "₹1,23,45,679"
        );
        assert_eq!(format_amount(15_200_000, "INR", "en-IN"), "1,52,000");
        assert_eq!(format_amount(3_274_050, "INR", "en-IN"), "32,740.50");
        assert_eq!(
            format_amount(-9_007_199_254_740_991, "KWD", "en-US"),
            "-9,007,199,254,740.991"
        );
    }

    #[test]
    fn reads_amounts_exactly_and_refuses_the_rest() {
        let inr = |s: &str| parse_money(s, "INR", "en-IN");
        assert_eq!(inr("1,52,000"), Some(15_200_000));
        assert_eq!(inr("₹ 32,740.50"), Some(3_274_050));
        assert_eq!(inr("-7000"), Some(-700_000));
        assert_eq!(inr("0.1"), Some(10));
        assert_eq!(inr(".5"), Some(50));
        assert_eq!(parse_money("0.29", "USD", "en-US"), Some(29));
        assert_eq!(parse_money("500", "JPY", "en-US"), Some(500));
        for bad in ["", "abc", "1.234", "1.2.3", "--5", ".", "1e5"] {
            assert_eq!(inr(bad), None, "{bad}");
        }
        assert_eq!(parse_money("500.5", "JPY", "en-IN"), None);
    }

    #[test]
    fn reads_shorthand() {
        let inr = |s: &str| parse_money_input(s, "INR", "en-IN");
        assert_eq!(inr("1.5L"), Some(15_000_000));
        assert_eq!(inr("1.52 lakh"), Some(15_200_000));
        assert_eq!(inr("2cr"), Some(2_000_000_000));
        assert_eq!(inr("-32.74k"), Some(-3_274_000));
        assert_eq!(inr("0.123456L"), Some(1_234_560));
        assert_eq!(inr("1.2345678L"), Some(12_345_678));
        for bad in ["5 bananas", "L", "1.23456789L"] {
            assert_eq!(inr(bad), None, "{bad}");
        }
    }

    #[test]
    fn reads_sums() {
        let usd = |s: &str| parse_money_input(s, "USD", "en-US");
        assert_eq!(usd("120 + 45.50"), Some(16_550));
        assert_eq!(usd("0.10+0.20"), Some(30));
        assert_eq!(usd("1,200 - 300 + 12.25"), Some(91_225));
        assert_eq!(usd("$100 − $25"), Some(7_500));
        assert_eq!(usd("-20 + 5"), Some(-1_500));
        assert_eq!(usd("3 * 12.99"), Some(3_897));
        assert_eq!(usd("12.99 × 3 + 5"), Some(4_397));
        assert_eq!(usd("100 / 3"), Some(3_333));
        assert_eq!(usd("200 ÷ 3"), Some(6_667));
        assert_eq!(usd("10.01 * 0.5"), Some(501));
        assert_eq!(
            parse_money_input("10k+1.5k", "INR", "en-IN"),
            Some(1_150_000)
        );
        for bad in ["100 +", "100 / 0", "100 * $2", "5 bananas + 2"] {
            assert_eq!(usd(bad), None, "{bad}");
        }
    }

    #[test]
    fn reads_back_every_amount_it_shows() {
        let amounts = [
            0,
            1,
            -1,
            2000,
            -2000,
            123_456,
            -1_234_567,
            MOST as i64,
            -MOST as i64,
        ];
        for locale in ["fr", "de", "de-CH", "fi", "ar", "ar-EG", "fa", "hi", "mr"] {
            for currency in ["JPY", "EUR", "KWD"] {
                for amount in amounts {
                    let shown = format_amount(amount, currency, locale);
                    let read =
                        [parse_money, parse_money_input].map(|f| f(&shown, currency, locale));
                    assert_eq!(read, [Some(amount); 2], "{locale} {currency} {shown:?}");
                }
            }
        }
        assert_eq!(parse_money_input("1.234,56", "EUR", "de"), Some(123_456));
        assert_eq!(parse_money_input("12,50 + 3", "EUR", "de"), Some(1_550));
    }

    #[test]
    fn converts_by_way_of_the_base() {
        let table = RateTable {
            base: "EUR".into(),
            date: Date::new(2026, 12, 18).unwrap(),
            rates: vec![("USD".into(), 1.25), ("JPY".into(), 160.0)],
        };
        assert_eq!(rate_between(&table, "USD", "JPY"), Some(128.0));
        assert_eq!(rate_between(&table, "USD", "INR"), None);
        assert_eq!(convert_minor(1050, 128.0, "USD", "JPY"), 1344);
        assert_eq!(convert_minor(-1050, 128.0, "USD", "JPY"), -1344);
    }
}
