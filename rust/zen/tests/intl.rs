//! What Intl gives in Chrome (V8's ICU) for the same locale and options: the rows
//! scripts/intl-fixture.mjs writes for Kotlin's IntlTest.

use std::collections::BTreeMap;

use zen::intl::{
    Notation, NumberOptions, NumberStyle, SignDisplay, UnitDisplay, format_number, plural_category,
};

fn rows(file: &str) -> Vec<Vec<String>> {
    let path = format!(
        "{}/../../kotlin/zen/src/desktopTest/resources/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .expect("the fixture")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(String::from).collect())
        .collect()
}

/// Every row, with what differs grouped by its first two columns.
fn check(file: &str, actual: impl Fn(&[String]) -> String) {
    let mut wrong: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut count = 0;
    for row in rows(file) {
        let expected = row.last().unwrap();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| actual(&row)))
            .unwrap_or_else(|_| "! panicked".into());
        if &got != expected {
            count += 1;
            let entry = wrong.entry(format!("{} {}", row[0], row[1])).or_insert((
                0,
                format!(
                    "{:?}: expected <{expected}>, got <{got}>",
                    &row[..row.len() - 1]
                ),
            ));
            entry.0 += 1;
        }
    }
    let report: Vec<String> = wrong
        .into_iter()
        .map(|(k, (n, first))| format!("{k} x{n}: {first}"))
        .collect();
    assert!(report.is_empty(), "{count} differ:\n{}", report.join("\n"));
}

fn style(name: &str) -> NumberStyle {
    match name {
        "decimal" => NumberStyle::Decimal,
        "percent" => NumberStyle::Percent,
        "currency" => NumberStyle::Currency,
        _ => NumberStyle::Unit,
    }
}

fn options(row: &[String], notation: Notation) -> NumberOptions {
    NumberOptions {
        style: style(&row[1]),
        currency: (!row[2].is_empty()).then(|| row[2].clone()),
        minimum_fraction_digits: row[3].parse().ok(),
        maximum_fraction_digits: row[4].parse().ok(),
        use_grouping: row[5] == "true",
        notation,
        ..NumberOptions::default()
    }
}

#[test]
fn numbers_as_intl() {
    check("intl-numbers.tsv", |row| {
        format_number(
            row[6].parse().unwrap(),
            &row[0],
            &options(row, Notation::Standard),
        )
    });
}

#[test]
fn compact_as_intl() {
    check("intl-compact.tsv", |row| {
        format_number(
            row[6].parse().unwrap(),
            &row[0],
            &options(row, Notation::Compact),
        )
    });
}

#[test]
fn units_as_intl() {
    check("intl-units.tsv", |row| {
        let display = match row[2].as_str() {
            "long" => UnitDisplay::Long,
            "narrow" => UnitDisplay::Narrow,
            _ => UnitDisplay::Short,
        };
        let options = NumberOptions {
            style: NumberStyle::Unit,
            unit: Some(row[1].clone()),
            unit_display: display,
            ..NumberOptions::default()
        };
        format_number(row[3].parse().unwrap(), &row[0], &options)
    });
}

#[test]
fn plurals_as_intl() {
    check("intl-plurals.tsv", |row| {
        plural_category(&row[1], &row[0]).name().into()
    });
}

#[test]
fn trend_percent() {
    let trend = NumberOptions {
        style: NumberStyle::Percent,
        maximum_fraction_digits: Some(1),
        sign_display: SignDisplay::ExceptZero,
        ..NumberOptions::default()
    };
    assert_eq!(format_number(0.084, "en-US", &trend), "+8.4%");
    assert_eq!(format_number(-0.05, "en-US", &trend), "-5%");
    assert_eq!(format_number(0.0, "en-US", &trend), "0%");
    let usd = NumberOptions {
        style: NumberStyle::Currency,
        currency: Some("USD".into()),
        sign_display: SignDisplay::Always,
        ..NumberOptions::default()
    };
    assert_eq!(format_number(5.0, "en-US", &usd), "+$5.00");
    let padded = NumberOptions {
        minimum_integer_digits: 2,
        use_grouping: false,
        ..NumberOptions::default()
    };
    assert_eq!(format_number(7.0, "en-US", &padded), "07");
}

#[test]
fn dates_as_intl() {
    use zen::intl::{
        Date, DateStyle, Month, NameStyle, clock, format_date, format_date_range, format_month,
        month_names, week_start, weekday_names,
    };
    let style = |s: &str| match s {
        "day" => DateStyle::Day,
        "short" => DateStyle::Short,
        "long" => DateStyle::Long,
        "full" => DateStyle::Full,
        _ => DateStyle::Medium,
    };
    let names = |s: &str| match s {
        "narrow" => NameStyle::Narrow,
        "long" => NameStyle::Long,
        _ => NameStyle::Short,
    };
    check("intl-dates.tsv", |row| {
        let (kind, locale, s, value) = (&row[0], &row[1], &row[2], &row[3]);
        match kind.as_str() {
            "date" => format_date(Date::parse(value).unwrap(), locale, style(s)),
            "range" => {
                let (a, b) = value.split_once('/').unwrap();
                format_date_range(
                    Date::parse(a).unwrap(),
                    Date::parse(b).unwrap(),
                    locale,
                    style(s),
                )
            }
            "month" => format_month(Month::parse(value).unwrap(), locale, names(s)),
            "monthNames" => month_names(locale).join("|"),
            "weekdays" => weekday_names(locale, names(s)).join("|"),
            "weekStart" => week_start(locale).to_string(),
            "clock" => {
                let c = clock(locale);
                let order: String = c
                    .parts
                    .iter()
                    .map(|p| match p.segment {
                        Some(s) => {
                            let name = format!("{s:?}");
                            format!("{{{}{}}}", name[..1].to_lowercase(), &name[1..])
                        }
                        None => p.text.clone(),
                    })
                    .collect();
                format!("{order}|{}|{}|{}", c.h12, c.periods.0, c.periods.1)
            }
            _ => panic!("{kind}"),
        }
    });
}

#[test]
fn unit_lists_as_intl() {
    use zen::intl::format_unit_list;
    assert_eq!(format_unit_list(&["Mon", "Thu"], "en"), "Mon, Thu");
    assert_eq!(format_unit_list(&["A", "B", "C"], "en"), "A, B, C");
    assert_eq!(format_unit_list(&["A"], "de"), "A");
}
