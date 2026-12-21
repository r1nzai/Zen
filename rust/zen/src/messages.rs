use gpui::SharedString;

/// Every word Zen's components show or announce, in English, as the web library's messages.ts.
/// Implement it for your own type and override any of them (a translation, or just different
/// wording); the rest stay English. Set it with [`crate::set_locale`].
pub trait Messages: Send + Sync {
    // Shared
    fn clear(&self) -> SharedString {
        "Clear".into()
    }
    fn cancel(&self) -> SharedString {
        "Cancel".into()
    }
    fn close(&self) -> SharedString {
        "Close".into()
    }
    fn back(&self) -> SharedString {
        "Back".into()
    }
    fn dismiss(&self) -> SharedString {
        "Dismiss".into()
    }
    fn delete(&self) -> SharedString {
        "Delete".into()
    }
    fn remove(&self, item: &str) -> String {
        format!("Remove {item}")
    }
    fn no_results(&self) -> SharedString {
        "No results".into()
    }
    fn search(&self) -> SharedString {
        "Search…".into()
    }
    fn expand(&self) -> SharedString {
        "Expand".into()
    }
    fn collapse(&self) -> SharedString {
        "Collapse".into()
    }
    fn minimum(&self) -> SharedString {
        "Minimum".into()
    }
    fn increase(&self) -> SharedString {
        "Increase".into()
    }
    fn hour(&self) -> SharedString {
        "Hour".into()
    }
    fn minute(&self) -> SharedString {
        "Minute".into()
    }
    fn day_period(&self) -> SharedString {
        "AM/PM".into()
    }
    fn decrease(&self) -> SharedString {
        "Decrease".into()
    }
    fn maximum(&self) -> SharedString {
        "Maximum".into()
    }

    // Select, Combobox, CommandPalette
    fn select_placeholder(&self) -> SharedString {
        "Select…".into()
    }
    fn search_options(&self) -> SharedString {
        "Search options".into()
    }
    fn add(&self, text: &str) -> String {
        format!("Add {text}")
    }
    fn commands(&self) -> SharedString {
        "Commands".into()
    }

    // Calendar, DatePicker, MonthPicker
    fn pick_date(&self) -> SharedString {
        "Pick a date".into()
    }
    fn pick_dates(&self) -> SharedString {
        "Pick dates".into()
    }
    fn choose_date(&self) -> SharedString {
        "Choose date".into()
    }
    fn choose_dates(&self) -> SharedString {
        "Choose dates".into()
    }
    fn presets(&self) -> SharedString {
        "Presets".into()
    }
    fn pick_month(&self) -> SharedString {
        "Pick a month".into()
    }
    fn choose_month(&self) -> SharedString {
        "Choose month".into()
    }
    fn previous_month(&self) -> SharedString {
        "Previous month".into()
    }
    fn next_month(&self) -> SharedString {
        "Next month".into()
    }
    fn previous_year(&self) -> SharedString {
        "Previous year".into()
    }
    fn next_year(&self) -> SharedString {
        "Next year".into()
    }
    fn choose_month_and_year(&self, month: &str) -> String {
        format!("{month}, choose month and year")
    }
    fn back_to_days(&self, year: i64) -> String {
        format!("{year}, back to days")
    }

    // ColorPicker
    fn pick_colour(&self) -> SharedString {
        "Pick a colour".into()
    }
    fn choose_colour(&self) -> SharedString {
        "Choose colour".into()
    }
    fn saturation_brightness(&self) -> SharedString {
        "Saturation and brightness".into()
    }
    fn saturation_brightness_value(&self, saturation: i64, brightness: i64) -> String {
        format!("Saturation {saturation}%, brightness {brightness}%")
    }
    fn hue(&self) -> SharedString {
        "Hue".into()
    }
    fn hue_value(&self, degrees: i64) -> String {
        format!("Hue {degrees} degrees")
    }
    fn opacity(&self) -> SharedString {
        "Opacity".into()
    }
    fn opacity_value(&self, percent: i64) -> String {
        format!("Opacity {percent}%")
    }
    fn hex(&self) -> SharedString {
        "Hex".into()
    }
    fn swatches(&self) -> SharedString {
        "Swatches".into()
    }

    // IconPicker
    fn colour(&self) -> SharedString {
        "Colour".into()
    }
    fn icon(&self) -> SharedString {
        "Icon".into()
    }
    fn none(&self) -> SharedString {
        "none".into()
    }
    /// A colour's name by its key (blue, orange, teal, amber, pink, green, violet, red).
    fn colour_name(&self, key: &str) -> SharedString {
        match key {
            "blue" => "Blue".into(),
            "orange" => "Orange".into(),
            "teal" => "Teal".into(),
            "amber" => "Amber".into(),
            "pink" => "Pink".into(),
            "green" => "Green".into(),
            "violet" => "Violet".into(),
            "red" => "Red".into(),
            _ => SharedString::new(key.to_string()),
        }
    }

    // MoneyInput
    fn currency(&self) -> SharedString {
        "Currency".into()
    }
    fn your_currency(&self) -> SharedString {
        "Your currency".into()
    }
    fn change_currency(&self, currency: &str) -> String {
        format!("Currency: {currency}. Change to enter another currency")
    }
    fn enter_amount(&self) -> SharedString {
        "Enter an amount.".into()
    }
    fn not_an_amount(&self, example: &str, short: &str) -> String {
        format!("Not an amount. Try {example} or {short}.")
    }
    fn no_negative(&self) -> SharedString {
        "Amount can't be negative.".into()
    }
    fn rate_failed(&self) -> SharedString {
        "Couldn't get today's exchange rate.".into()
    }
    fn rate_loading(&self) -> SharedString {
        "Still getting today's rate…".into()
    }
    fn other_currencies(&self) -> SharedString {
        "Enter in another currency, converted at today’s rate".into()
    }
    fn getting_rate(&self) -> SharedString {
        "Getting today’s rate…".into()
    }
    fn rates_unavailable(&self, home: &str) -> String {
        format!("Couldn’t get exchange rates. Enter the amount in {home}.")
    }
    fn converted_from(&self, amount: &str, rate: &str) -> String {
        format!("Converted from {amount} at {rate}")
    }
    fn rate_of(&self, currency: &str, amount: &str) -> String {
        format!("1 {currency} = {amount}")
    }

    // RepeatPicker and describeRepeat
    fn repeats(&self) -> SharedString {
        "Repeats".into()
    }
    fn every(&self) -> SharedString {
        "Every".into()
    }
    fn how_many(&self) -> SharedString {
        "How many".into()
    }
    fn unit(&self) -> SharedString {
        "Unit".into()
    }
    fn on(&self) -> SharedString {
        "On".into()
    }
    fn day(&self, n: i64) -> String {
        format!("Day {n}")
    }
    fn last_day(&self) -> SharedString {
        "Last day".into()
    }
    fn next(&self) -> SharedString {
        "Next:".into()
    }
    /// `unit` is day, week, month or year.
    fn repeat_unit(&self, unit: &str, count: i64) -> String {
        if count == 1 {
            unit.to_string()
        } else {
            format!("{unit}s")
        }
    }
    fn repeat_every(&self, every: i64, unit: &str) -> String {
        if every == 1 {
            format!("Every {unit}")
        } else {
            format!("Every {every} {unit}")
        }
    }
    fn repeat_on(&self, rule: &str, when: &str) -> String {
        format!("{rule} on {when}")
    }
    fn repeat_day(&self, n: i64) -> String {
        format!("day {n}")
    }
    fn repeat_last_day(&self) -> SharedString {
        "the last day".into()
    }

    // Sortable
    fn reorder(&self, item: &str) -> String {
        format!("Reorder {item}")
    }
    fn picked_up(&self, item: &str, place: &str) -> String {
        format!(
            "{item} picked up, {place}. Arrow keys move it, Space drops it, Escape puts it back."
        )
    }
    fn dropped(&self, item: &str, place: &str) -> String {
        format!("{item} dropped, {place}.")
    }
    fn moved_to(&self, item: &str, place: &str) -> String {
        format!("{item}, {place}.")
    }
    fn put_back(&self, item: &str, place: Option<&str>) -> String {
        if let Some(place) = place {
            format!("{item} put back, {place}.")
        } else {
            format!("{item} put back.")
        }
    }
    fn place(&self, position: i64, count: i64) -> String {
        format!("{position} of {count}")
    }
    fn place_in(&self, position: i64, count: i64, group: &str) -> String {
        format!("{position} of {count} in {group}")
    }

    // Canvas
    fn resized(&self, item: &str, width: i64, height: i64) -> String {
        format!("{item} resized to {width} by {height}.")
    }
    fn moved(&self, item: &str, x: i64, y: i64) -> String {
        format!("{item} moved to {x}, {y}.")
    }
    fn selected(&self, count: i64) -> String {
        format!(
            "{count} {} selected.",
            if count == 1 { "item" } else { "items" }
        )
    }
    fn canvas_help(&self) -> SharedString {
        "Arrow keys move the selection, Shift with them by 10. Alt with the arrow keys resizes. Escape deselects.".into()
    }

    // Table
    fn nothing_here(&self) -> SharedString {
        "Nothing here yet.".into()
    }
    /// What a sorted column heading says of its order (the web has aria-sort, which the browser words).
    fn sorted_ascending(&self) -> SharedString {
        "Sorted ascending".into()
    }
    fn sorted_descending(&self) -> SharedString {
        "Sorted descending".into()
    }
    fn select_all(&self) -> SharedString {
        "Select all".into()
    }
    fn selected_count(&self, count: i64) -> String {
        format!("{count} selected")
    }
    fn clear_selection(&self) -> SharedString {
        "Clear selection".into()
    }
    fn selection(&self) -> SharedString {
        "Selection".into()
    }

    // Chart, Sparkline
    fn legend(&self) -> SharedString {
        "Legend".into()
    }
    fn read_chart(&self, label: &str) -> String {
        format!("{label}: use the arrow keys to read values")
    }
    fn from_to(&self, first: &str, last: &str) -> String {
        format!("From {first} to {last}")
    }

    // Others
    fn active_filters(&self) -> SharedString {
        "Active filters".into()
    }
    fn clear_all(&self) -> SharedString {
        "Clear all".into()
    }
    fn remove_filter(&self) -> SharedString {
        "Remove filter".into()
    }
    fn skip_to_content(&self) -> SharedString {
        "Skip to content".into()
    }
    fn keypad(&self) -> SharedString {
        "Keypad".into()
    }
    fn load_more(&self) -> SharedString {
        "Load more".into()
    }
    fn loading_more(&self) -> SharedString {
        "Loading more…".into()
    }
    fn load_more_failed(&self) -> SharedString {
        "Couldn’t load more.".into()
    }
    fn try_again(&self) -> SharedString {
        "Try again".into()
    }
    fn progress(&self) -> SharedString {
        "Progress".into()
    }
    fn on_this_page(&self) -> SharedString {
        "On this page".into()
    }
    fn switch_to_dark(&self) -> SharedString {
        "Switch to dark theme".into()
    }
    fn switch_to_light(&self) -> SharedString {
        "Switch to light theme".into()
    }
    fn copy(&self) -> SharedString {
        "Copy".into()
    }
    fn copied(&self) -> SharedString {
        "Copied".into()
    }
    fn show_more(&self, what: &str) -> String {
        format!("Show {what}")
    }
    fn pages(&self) -> SharedString {
        "Pages".into()
    }
    fn page(&self, n: i64) -> String {
        format!("Page {n}")
    }
    fn previous_page(&self) -> SharedString {
        "Previous page".into()
    }
    fn next_page(&self) -> SharedString {
        "Next page".into()
    }
    fn breadcrumb(&self) -> SharedString {
        "Breadcrumb".into()
    }
    fn carousel(&self) -> SharedString {
        "carousel".into()
    }
    fn slide(&self) -> SharedString {
        "slide".into()
    }
    fn slide_of(&self, n: i64, total: i64) -> String {
        format!("{n} of {total}")
    }
    fn go_to_slide(&self, n: i64) -> String {
        format!("Slide {n}")
    }
    fn previous_slide(&self) -> SharedString {
        "Previous slide".into()
    }
    fn next_slide(&self) -> SharedString {
        "Next slide".into()
    }
    fn resize(&self) -> SharedString {
        "Resize".into()
    }
    fn notifications(&self) -> SharedString {
        "Notifications (F8)".into()
    }

    // SeekBar
    fn seek(&self) -> SharedString {
        "Seek".into()
    }
    fn time_of(&self, time: &str, total: &str) -> String {
        format!("{time} of {total}")
    }
}

/// Zen's own words.
pub struct English;

impl Messages for English {}
