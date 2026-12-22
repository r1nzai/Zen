//! Calendar and the date pickers used as a person does.

mod common;

use common::*;
use gpui::{ParentElement, Styled, TestAppContext, VisualTestContext, div, px};
use zen::{
    intl::{Date, DateRange, Month},
    *,
};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn iso(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

fn clock(cx: &mut TestAppContext) {
    let noon = TimeOfDay::new(12, 0).unwrap();
    cx.update(|cx| set_clock(cx, Some((date("2026-10-06"), noon))));
}

/// The middle of the day `n` cells into the grid (Sunday first), under the header, the weekdays
/// and their gaps.
fn cell(cx: &mut VisualTestContext, n: usize) {
    let (x, y) = ((n % 7) as f32, (n / 7) as f32);
    click(cx, 18.0 + 36.0 * x, 40.0 + 40.0 + 18.0 + 38.0 * y);
}

#[gpui::test]
fn calendars_go_by_the_keyboard(cx: &mut TestAppContext) {
    clock(cx);
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        Calendar::new("c")
            .auto_focus()
            .min(date("2025-01-01"))
            .is_disabled(|d| d == date("2026-10-08"))
            .on_change(move |d, _, _| p.borrow_mut().push(iso(d)))
    });
    let said = || picked.borrow_mut().split_off(0);
    // Today to start with; the disabled day is passed but not picked.
    press(cx, "enter right right enter right enter");
    assert_eq!(said(), ["2026-10-06", "2026-10-09"]);
    press(cx, "home enter end space down enter");
    assert_eq!(said(), ["2026-10-04", "2026-10-10", "2026-10-17"]);
    press(cx, "pageup enter shift-pageup enter");
    assert_eq!(said(), ["2026-09-17", "2025-09-17"]);
    // No further than the earliest.
    press(cx, "shift-pageup enter");
    assert_eq!(said(), ["2025-01-01"]);
}

#[gpui::test]
fn a_calendar_jumps_by_month_and_year(cx: &mut TestAppContext) {
    clock(cx);
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        Calendar::new("c")
            .default_value(date("2026-09-30"))
            .on_change(move |d, _, _| p.borrow_mut().push(iso(d)))
    });
    // September 2026 starts on a Tuesday; the 1st is the third cell. A day either side too.
    cell(cx, 2);
    cell(cx, 0);
    // The arrow on, then the title and February of the next year.
    click(cx, 236.0, 16.0);
    cell(cx, 4);
    click(cx, 126.0, 16.0);
    click(cx, 240.0, 16.0);
    click(cx, 126.0, 58.0);
    press(cx, "enter");
    assert_eq!(
        *picked.borrow(),
        ["2026-09-01", "2026-08-30", "2026-10-01", "2027-02-01"]
    );
}

#[gpui::test]
fn ranges_take_two_picks_either_way_round(cx: &mut TestAppContext) {
    clock(cx);
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        Calendar::range("c").months(2).on_change(move |r, _, _| {
            p.borrow_mut()
                .push((iso(r.start), r.end.map(iso).unwrap_or_default()))
        })
    });
    // Two months have captions, 20 tall. October 2026 starts on a Thursday.
    let day = |cx: &mut VisualTestContext, n: usize| {
        let (x, y) = ((n % 7) as f32, (n / 7) as f32);
        click(cx, 18.0 + 36.0 * x, 60.0 + 40.0 + 18.0 + 38.0 * y);
    };
    day(cx, 13);
    day(cx, 5);
    day(cx, 4);
    // Outside the month there's nothing to pick.
    day(cx, 0);
    let picks: Vec<_> = picked.borrow().clone();
    let picks: Vec<_> = picks.iter().map(|(a, b)| (&a[5..], b.as_str())).collect();
    assert_eq!(
        picks,
        [("10-10", ""), ("10-02", "2026-10-10"), ("10-01", "")]
    );
}

#[gpui::test]
fn date_pickers_open_on_their_date_and_close_on_a_pick(cx: &mut TestAppContext) {
    clock(cx);
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        div().w(px(224.0)).child(
            DatePicker::new("d")
                .default_value(date("2026-09-30"))
                .clearable()
                .on_change(move |d, _, _| p.borrow_mut().push(d.map(iso))),
        )
    });
    press(cx, "tab down right enter");
    assert_eq!(*picked.borrow(), [Some("2026-10-01".into())]);
    // Moved and left, it opens on the date again; the focus went back to the field.
    press(cx, "enter pagedown escape enter right enter");
    assert_eq!(
        picked.borrow().last().unwrap().as_deref(),
        Some("2026-10-02")
    );
    // Cleared: past the calendar's one tab stop.
    press(cx, "enter tab enter");
    assert_eq!(picked.borrow().last().unwrap(), &None);
    press(cx, "enter tab enter escape");
    assert_eq!(picked.borrow().len(), 3);
}

#[gpui::test]
fn range_pickers_close_once_the_range_is_whole(cx: &mut TestAppContext) {
    clock(cx);
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        let ranges = intl::CommonRanges::new(date("2026-10-06"), 0);
        DateRangePicker::new("d")
            .presets([
                ("This week", ranges.this_week),
                ("Last month", ranges.last_month),
            ])
            .on_change(move |r: Option<DateRange>, _, _| {
                let r = r.unwrap();
                p.borrow_mut().push((iso(r.start), r.end.map(iso)))
            })
    });
    press(cx, "tab enter enter right right enter");
    assert_eq!(
        *picked.borrow(),
        [
            ("2026-10-06".to_string(), None),
            ("2026-10-06".to_string(), Some("2026-10-08".to_string()))
        ]
    );
    // From 44 + 12: the presets are 32 tall, 4 apart.
    press(cx, "enter");
    click(cx, 50.0, 57.0 + 36.0 + 16.0);
    assert_eq!(
        picked.borrow().last().unwrap(),
        &("2026-09-01".to_string(), Some("2026-09-30".to_string()))
    );
}

#[gpui::test]
fn month_pickers_pick_a_month(cx: &mut TestAppContext) {
    clock(cx);
    let picked = log();
    let p = picked.clone();
    let cx = &mut stage(cx, move || {
        let p = p.clone();
        MonthPicker::new("m")
            .max(Month::new(2027, 3).unwrap())
            .clear_label("No end")
            .on_change(move |m, _, _| p.borrow_mut().push(m.map(|m| (m.year, m.month))))
    });
    // This year to start with; the arrow on, and only up to the latest.
    press(cx, "tab down");
    click(cx, 50.0, 114.0);
    assert_eq!(*picked.borrow(), [Some((2026, 1))]);
    press(cx, "down");
    click(cx, 228.0, 73.0);
    click(cx, 50.0, 154.0);
    assert_eq!(picked.borrow().len(), 1);
    click(cx, 200.0, 114.0);
    assert_eq!(picked.borrow().last(), Some(&Some((2027, 3))));
    press(cx, "down");
    click(cx, 128.0, 275.0);
    assert_eq!(picked.borrow().last(), Some(&None));
}
