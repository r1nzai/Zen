use super::data::{
    COMPACT_PATTERNS, CURRENCY_FRACTION_DIGITS, NUMBER_DATA, NUMBERING_DIGITS, SYMBOL_EDGES,
    UNIT_PATTERNS,
};
use super::decimal::Decimal;
use super::{Records, locale, lookup, plural_category};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberStyle {
    #[default]
    Decimal,
    Percent,
    Currency,
    Unit,
}

/// How a unit is written: long ("12.5 kilometers"), short ("12.5 km") or narrow ("12.5km").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnitDisplay {
    Long,
    #[default]
    Short,
    Narrow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignDisplay {
    #[default]
    Auto,
    ExceptZero,
    Always,
    Never,
}

/// Numbers in full, or compact ("1.2K", "₹4.2L"), as Intl's short compact notation writes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Notation {
    #[default]
    Standard,
    Compact,
}

/// The options of Intl.NumberFormat that Zen formats with; unset digits take Intl's defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberOptions {
    pub style: NumberStyle,
    pub currency: Option<String>,
    /// For the Unit style: one of the units Intl.NumberFormat takes ("kilometer", "day"…).
    pub unit: Option<String>,
    pub unit_display: UnitDisplay,
    pub minimum_fraction_digits: Option<u32>,
    pub maximum_fraction_digits: Option<u32>,
    pub minimum_integer_digits: u32,
    pub use_grouping: bool,
    pub sign_display: SignDisplay,
    /// Compact takes the Decimal or Currency style.
    pub notation: Notation,
}

impl Default for NumberOptions {
    fn default() -> Self {
        Self {
            style: NumberStyle::Decimal,
            currency: None,
            unit: None,
            unit_display: UnitDisplay::Short,
            minimum_fraction_digits: None,
            maximum_fraction_digits: None,
            minimum_integer_digits: 1,
            use_grouping: true,
            sign_display: SignDisplay::Auto,
            notation: Notation::Standard,
        }
    }
}

static NUMBERS: Records = Records::new(NUMBER_DATA);
static UNITS: Records = Records::new(UNIT_PATTERNS);

pub(super) fn symbol(locale: &str, key: &str) -> &'static str {
    required(locale, key)
}

fn required(locale: &str, key: &str) -> &'static str {
    NUMBERS
        .get(locale, key)
        .unwrap_or_else(|| panic!("CLDR has no {key}"))
}

/// Decimal places a currency uses: 2 for USD and INR, 0 for JPY.
pub fn currency_digits(currency: &str) -> u32 {
    lookup(CURRENCY_FRACTION_DIGITS, &currency.to_uppercase()).map_or(2, |d| d.parse().unwrap_or(2))
}

/// A currency's symbol in a locale: "₹", "$", "US$", "€".
pub fn currency_symbol(currency: &str, locale: &str) -> String {
    let code = currency.to_uppercase();
    NUMBERS
        .get(locale, &format!("¤{code}"))
        .map_or(code, String::from)
}

/// Intl.NumberFormat(locale, options).format(value), from CLDR's data.
pub fn format_number(value: f64, locale: &str, options: &NumberOptions) -> String {
    let compact = options.notation == Notation::Compact;
    assert!(
        !compact || matches!(options.style, NumberStyle::Decimal | NumberStyle::Currency),
        "Compact notation takes the Decimal or Currency style"
    );
    let (default_min, default_max) = match options.style {
        _ if compact => (0, 3),
        NumberStyle::Decimal | NumberStyle::Unit => (0, 3),
        NumberStyle::Percent => (0, 0),
        NumberStyle::Currency => {
            let d = currency_digits(
                options
                    .currency
                    .as_deref()
                    .expect("Currency style needs a currency"),
            );
            (d, d)
        }
    };
    let min = options
        .minimum_fraction_digits
        .unwrap_or_else(|| default_min.min(options.maximum_fraction_digits.unwrap_or(default_min)));
    let max = options
        .maximum_fraction_digits
        .unwrap_or(default_max.max(min));
    let scaled = if options.style == NumberStyle::Percent {
        value * 100.0
    } else {
        value
    };
    let zero = (scaled.abs() * 10f64.powi(max as i32)).round() == 0.0;
    let plus = match options.sign_display {
        SignDisplay::Always => scaled >= 0.0,
        SignDisplay::ExceptZero => scaled > 0.0 && !zero,
        _ => false,
    };
    let magnitude = if options.sign_display == SignDisplay::Never
        || plus
        || (zero && options.sign_display == SignDisplay::ExceptZero)
    {
        value.abs()
    } else {
        value
    };
    let digits = (!(compact
        && options.minimum_fraction_digits.is_none()
        && options.maximum_fraction_digits.is_none()))
    .then_some((min, max));
    let format = |v: f64| {
        if compact {
            let currency = options
                .currency
                .as_deref()
                .filter(|_| options.style == NumberStyle::Currency);
            format_compact(v, locale, currency, digits, options.use_grouping)
        } else if options.style == NumberStyle::Unit {
            format_unit(
                v,
                locale,
                options.unit.as_deref().expect("Unit style needs a unit"),
                options.unit_display,
                min,
                max,
                options.minimum_integer_digits,
                options.use_grouping,
            )
        } else {
            format_plain(
                v,
                locale,
                options.style,
                options.currency.as_deref(),
                min,
                max,
                options.minimum_integer_digits,
                options.use_grouping,
            )
        }
    };
    if !plus {
        return format(magnitude);
    }
    // The plus goes where the locale puts its minus.
    let negative = format(-magnitude.max(f64::from_bits(1)));
    match negative
        .char_indices()
        .find(|(_, c)| *c == '-' || *c == '−')
    {
        Some((at, c)) => format!("{}+{}", &negative[..at], &negative[at + c.len_utf8()..]),
        None => format!("+{}", format(magnitude)),
    }
}

/// An exact decimal ("-1234.56"), formatted as Intl.NumberFormat formats it given as a string: not
/// rounded through a double.
pub fn format_decimal(
    decimal: &str,
    locale: &str,
    style: NumberStyle,
    currency: Option<&str>,
    min_fraction: u32,
    max_fraction: u32,
) -> String {
    format_magnitude(
        decimal.starts_with('-'),
        &Decimal::parse(decimal),
        locale,
        style,
        currency,
        min_fraction,
        max_fraction,
        1,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn format_plain(
    value: f64,
    locale: &str,
    style: NumberStyle,
    currency: Option<&str>,
    min_fraction: u32,
    max_fraction: u32,
    min_integer: u32,
    grouping: bool,
) -> String {
    format_magnitude(
        value.is_sign_negative(),
        &Decimal::of(value),
        locale,
        style,
        currency,
        min_fraction,
        max_fraction,
        min_integer,
        grouping,
    )
}

#[allow(clippy::too_many_arguments)]
fn format_magnitude(
    negative: bool,
    magnitude: &Decimal,
    locale: &str,
    style: NumberStyle,
    currency: Option<&str>,
    min_fraction: u32,
    max_fraction: u32,
    min_integer: u32,
    grouping: bool,
) -> String {
    let symbol = match style {
        NumberStyle::Currency => {
            currency_symbol(currency.expect("Currency style needs a currency"), locale)
        }
        _ => String::new(),
    };
    let pattern = match style {
        NumberStyle::Decimal | NumberStyle::Unit => required(locale, "decimalPattern"),
        NumberStyle::Percent => required(locale, "percentPattern"),
        // A symbol with a letter next to the number takes the pattern that spaces it off.
        NumberStyle::Currency => {
            if Pattern::parse(required(locale, "currencyPattern")).letter_next_to(&symbol) {
                required(locale, "currencyAlphaPattern")
            } else {
                required(locale, "currencyPattern")
            }
        }
    };
    let shift = if style == NumberStyle::Percent { 2 } else { 0 };
    let rounded = magnitude.shift(shift).round(max_fraction as i32);
    let plain = rounded.plain(min_fraction as usize);
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
    let whole = format!("{whole:0>width$}", width = min_integer as usize);
    let parts: Vec<&str> = pattern.split(';').collect();
    // Without its own negative pattern, a number's minus goes before the whole positive one.
    let sub = Pattern::parse(if negative && parts.len() > 1 {
        parts[1]
    } else {
        parts[0]
    });
    let number = group(&whole, fraction, &sub, locale, grouping);
    let minus = required(locale, "minus");
    let text = sub.render(&number, &symbol, required(locale, "percent"), minus);
    if negative && parts.len() == 1 {
        format!("{minus}{text}")
    } else {
        text
    }
}

/// The digits in the locale's own numerals, grouped and with its separators, as the pattern groups them.
fn group(whole: &str, fraction: &str, pattern: &Pattern, locale: &str, grouping: bool) -> String {
    let minimum: usize = required(locale, "minimumGrouping").parse().unwrap_or(1);
    let mut groups = Vec::new();
    if grouping && pattern.primary > 0 && whole.len() >= pattern.primary + minimum {
        let mut rest = whole;
        groups.push(&rest[rest.len() - pattern.primary..]);
        rest = &rest[..rest.len() - pattern.primary];
        while rest.len() > pattern.secondary {
            groups.push(&rest[rest.len() - pattern.secondary..]);
            rest = &rest[..rest.len() - pattern.secondary];
        }
        groups.push(rest);
        groups.reverse();
    } else {
        groups.push(whole);
    }
    let numerals: Vec<char> = lookup(NUMBERING_DIGITS, required(locale, "ns"))
        .expect("digits for the numbering system")
        .chars()
        .collect();
    let native = |s: &str| -> String { s.bytes().map(|b| numerals[(b - b'0') as usize]).collect() };
    let integer = groups
        .iter()
        .map(|g| native(g))
        .collect::<Vec<_>>()
        .join(required(locale, "group"));
    if fraction.is_empty() {
        integer
    } else {
        format!(
            "{integer}{}{}",
            required(locale, "decimal"),
            native(fraction)
        )
    }
}

/// A CLDR number pattern: the text before and after its number, and the number's grouping sizes.
struct Pattern {
    prefix: String,
    suffix: String,
    primary: usize,
    secondary: usize,
}

impl Pattern {
    fn parse(text: &str) -> Self {
        let in_number = |c: char| "#0,.@".contains(c);
        let start = text
            .find(in_number)
            .unwrap_or_else(|| panic!("Not a number pattern: {text}"));
        let chars: Vec<(usize, char)> = text[start..].char_indices().collect();
        let mut end = start;
        for (i, &(at, c)) in chars.iter().enumerate() {
            let space_before_digit = c.is_ascii_whitespace()
                && chars.get(i + 1).is_some_and(|&(_, n)| n == '#' || n == '0');
            if in_number(c) || space_before_digit {
                end = start + at + c.len_utf8();
            } else {
                break;
            }
        }
        let number = &text[start..end];
        let integer = number.split('.').next().unwrap_or("");
        let sizes: Vec<usize> = integer.split(',').skip(1).map(str::len).collect();
        let primary = sizes.last().copied().unwrap_or(0);
        let secondary = if sizes.len() > 1 {
            sizes[sizes.len() - 2]
        } else {
            primary
        };
        Self {
            prefix: unquote(&text[..start]),
            suffix: unquote(&text[end..]),
            primary,
            secondary,
        }
    }

    /// Whether the currency symbol `symbol` would have a letter next to the number.
    fn letter_next_to(&self, symbol: &str) -> bool {
        if self.prefix.ends_with('¤') {
            symbol.chars().last().is_some_and(spaced)
        } else if self.suffix.starts_with('¤') {
            symbol.chars().next().is_some_and(spaced)
        } else {
            false
        }
    }

    fn render(&self, number: &str, currency: &str, percent: &str, minus: &str) -> String {
        let fill = |part: &str, before: bool| {
            let mut text = part
                .replace('¤', currency)
                .replace('%', percent)
                .replace('-', minus);
            // CLDR's currency spacing: a letter in the symbol next to a digit gets a no-break space.
            if !currency.is_empty() && part.contains('¤') {
                if before && part.ends_with('¤') && currency.chars().last().is_some_and(spaced) {
                    text.push('\u{a0}');
                }
                if !before && part.starts_with('¤') && currency.chars().next().is_some_and(spaced)
                {
                    text.insert(0, '\u{a0}');
                }
            }
            text
        };
        format!(
            "{}{number}{}",
            fill(&self.prefix, true),
            fill(&self.suffix, false)
        )
    }
}

fn unquote(text: &str) -> String {
    text.replace("''", "\0")
        .replace('\'', "")
        .replace('\0', "'")
}

/// [[:^S:]&[:^Z:]]: neither a symbol nor a space, so a digit beside it needs one.
fn spaced(c: char) -> bool {
    !c.is_whitespace() && !SYMBOL_EDGES.contains(c)
}

struct CompactPattern {
    zeros: i32,
    count: &'static str,
    pattern: &'static str,
}

fn compact_data(locale: &str, key: &str) -> Option<&'static str> {
    locale::chain(locale)
        .into_iter()
        .chain(["und".to_string()])
        .find_map(|l| lookup(COMPACT_PATTERNS, &format!("{l}\u{1f}{key}")))
}

/// A locale's short patterns, from its numbering system's (or, without them, the Latin digits').
fn compact_patterns(locale: &str, currency: bool) -> Vec<CompactPattern> {
    let kind = if currency { "c" } else { "d" };
    let ns = compact_data(locale, "ns").unwrap_or("latn");
    let text = compact_data(locale, &format!("{ns}:{kind}"))
        .or_else(|| compact_data(locale, &format!("latn:{kind}")))
        .expect("CLDR has compact patterns");
    text.split('\u{1d}')
        .map(|entry| {
            let mut parts = entry.splitn(3, '\u{1f}');
            CompactPattern {
                zeros: parts.next().and_then(|z| z.parse().ok()).unwrap_or(0),
                count: parts.next().unwrap_or("other"),
                pattern: parts.next().unwrap_or("0"),
            }
        })
        .collect()
}

/// `value` in Intl's compact notation ("1.2K", "₹4.2L", "1,5 Mio. €"): scaled by the locale's short
/// pattern for its magnitude and plural count, rounded to `fraction` digits (min, max) or, without
/// them, Intl's compact rounding (whole numbers from 10, else two significant digits).
fn format_compact(
    value: f64,
    locale: &str,
    currency: Option<&str>,
    fraction: Option<(u32, u32)>,
    grouping: bool,
) -> String {
    let patterns = compact_patterns(locale, currency.is_some());
    let most = patterns.iter().map(|p| p.zeros).max().unwrap_or(0);
    let negative = value.is_sign_negative();
    let abs = Decimal::of(value);
    let mut magnitude = abs.magnitude();
    loop {
        let at = magnitude.min(most);
        let find = |count: &str| {
            patterns
                .iter()
                .find(|p| p.zeros == at && p.count == count)
                .map(|p| p.pattern)
        };
        let other = find("other").unwrap_or("0");
        let shift = if other == "0" {
            0
        } else {
            at - (other.split(';').next().unwrap_or("").matches('0').count() as i32 - 1)
        };
        let scaled = abs.shift(-shift);
        let (min_f, max_f) = fraction.unwrap_or_else(|| {
            let m = scaled.magnitude();
            (
                0,
                if m >= 1 || scaled.is_zero() {
                    0
                } else {
                    (1 - m) as u32
                },
            )
        });
        let rounded = scaled.round(max_f as i32);
        // Rounded up into the next magnitude (999.96K is 1M): its pattern, then.
        if rounded.magnitude() + shift > magnitude && !rounded.is_zero() {
            magnitude = rounded.magnitude() + shift;
            continue;
        }
        // Grouped only from five digits (1234, 15,000), as Intl groups a compact number.
        let group = grouping && rounded.magnitude() >= 4;
        let signed = if negative {
            -rounded.to_f64()
        } else {
            rounded.to_f64()
        };
        if other == "0" {
            let style = if currency.is_some() {
                NumberStyle::Currency
            } else {
                NumberStyle::Decimal
            };
            return format_plain(signed, locale, style, currency, min_f, max_f, 1, group);
        }
        let count = plural_category(&rounded.plain(min_f as usize), locale).name();
        let mut pattern = find(count).unwrap_or(other);
        let symbol = currency.map(|c| currency_symbol(c, locale));
        if let Some(symbol) = &symbol
            && letter_next_to_number(pattern, symbol)
        {
            pattern = find(&format!("{count}+"))
                .or_else(|| find("other+"))
                .unwrap_or(pattern);
        }
        let symbol = symbol.unwrap_or_default();
        let number = format_plain(
            rounded.to_f64(),
            locale,
            NumberStyle::Decimal,
            None,
            min_f,
            max_f,
            1,
            group,
        );
        let positive = pattern.split(';').next().unwrap_or(pattern);
        if !negative {
            return render(positive, &number, &symbol, "");
        }
        // The locale's minus, as it writes -1 (marks and all): where a negative pattern puts it,
        // else before the whole.
        let one = format_plain(1.0, locale, NumberStyle::Decimal, None, 0, 0, 1, false);
        let minus_one = format_plain(-1.0, locale, NumberStyle::Decimal, None, 0, 0, 1, false);
        let before = minus_one.ends_with(&one);
        let minus = if before {
            minus_one.strip_suffix(&one).unwrap_or("")
        } else {
            minus_one.strip_prefix(&one).unwrap_or("")
        };
        if let Some((_, negative_pattern)) = pattern.split_once(';') {
            return render(negative_pattern, &number, &symbol, minus);
        }
        let text = render(pattern, &number, &symbol, "");
        return if before {
            format!("{minus}{text}")
        } else {
            format!("{text}{minus}")
        };
    }
}

/// Whether the currency symbol touches the number in `pattern` with a letter ("CHF" before "0K").
fn letter_next_to_number(pattern: &str, symbol: &str) -> bool {
    let (Some(s), Some(z)) = (pattern.find('¤'), pattern.find('0')) else {
        return false;
    };
    if s < z {
        s + '¤'.len_utf8() == z && symbol.chars().last().is_some_and(char::is_alphabetic)
    } else {
        pattern.rfind('0').is_some_and(|last| last + 1 == s)
            && symbol.chars().next().is_some_and(char::is_alphabetic)
    }
}

/// A CLDR pattern with its run of zeros as `number`, ¤ as `symbol`, - as `minus`, and quoted text
/// as it is.
fn render(pattern: &str, number: &str, symbol: &str, minus: &str) -> String {
    let mut out = String::new();
    let mut placed = false;
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                let quoted: String = chars.by_ref().take_while(|&c| c != '\'').collect();
                out.push_str(if quoted.is_empty() { "'" } else { &quoted });
            }
            '0' => {
                if !placed {
                    out.push_str(number);
                    placed = true;
                }
            }
            '¤' => out.push_str(symbol),
            '-' => out.push_str(minus),
            c => out.push(c),
        }
    }
    out
}

/// A number with its unit, as Intl.NumberFormat's unit style writes it: the number from the
/// locale's format, the unit's pattern and the plural form it takes from CLDR.
#[allow(clippy::too_many_arguments)]
fn format_unit(
    value: f64,
    locale: &str,
    unit: &str,
    display: UnitDisplay,
    min_fraction: u32,
    max_fraction: u32,
    min_integer: u32,
    grouping: bool,
) -> String {
    // As ICU writes it: short and narrow percent take the locale's percent pattern (its own spacing).
    if unit == "percent" && display != UnitDisplay::Long {
        return format_plain(
            value / 100.0,
            locale,
            NumberStyle::Percent,
            None,
            min_fraction,
            max_fraction,
            min_integer,
            grouping,
        );
    }
    let key = format!(
        "{unit}/{}",
        match display {
            UnitDisplay::Long => "l",
            UnitDisplay::Short => "s",
            UnitDisplay::Narrow => "n",
        }
    );
    let patterns = UNITS
        .get(locale, &key)
        .unwrap_or_else(|| panic!("Not a unit Intl formats: {unit}"));
    let number = format_plain(
        value,
        locale,
        NumberStyle::Decimal,
        None,
        min_fraction,
        max_fraction,
        min_integer,
        grouping,
    );
    let digits = format_plain(
        value,
        "en",
        NumberStyle::Decimal,
        None,
        min_fraction,
        max_fraction,
        1,
        false,
    );
    let count = plural_category(&digits, locale).name();
    let mut forms = patterns.split('\u{1f}');
    let other = forms.next().unwrap_or("{0}");
    let pattern = forms
        .find_map(|f| f.strip_prefix(count).and_then(|f| f.strip_prefix('=')))
        .unwrap_or(other);
    pattern.replace("{0}", &number)
}
