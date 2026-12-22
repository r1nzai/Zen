use gpui::{App, Global, LocalTime};

use crate::{TimeOfDay, intl::Date};

#[derive(Default)]
struct Clock(Option<(Date, TimeOfDay)>);

impl Global for Clock {}

fn read(cx: &App) -> (Date, TimeOfDay) {
    if let Some(set) = cx.try_global::<Clock>().and_then(|clock| clock.0) {
        return set;
    }
    let now = LocalTime::now();
    let date = Date {
        year: now.year,
        month: now.month,
        day: now.day,
    };
    let time = TimeOfDay::new(now.hour as u8, now.minute as u8);
    (date, time.expect("the clock's hour and minute"))
}

/// Today in the user's time zone.
pub fn today(cx: &App) -> Date {
    read(cx).0
}

/// The time of day now, in the user's time zone.
pub fn now(cx: &App) -> TimeOfDay {
    read(cx).1
}

/// Stops the clock components go by (today's dot in a Calendar), for tests and screenshots; None
/// goes back to the real one.
pub fn set_clock(cx: &mut App, at: Option<(Date, TimeOfDay)>) {
    cx.set_global(Clock(at));
}
