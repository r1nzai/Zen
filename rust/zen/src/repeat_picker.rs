use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, Live, RenderOnce, Role, SharedString, StyleRefinement, TextAlign,
    Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Chip, Input, MonthDay, Repeat, RepeatUnit, Select, SelectItem,
    TextSize, ZenTextExt, child_id, describe_repeat,
    interaction::{control_focus, kept},
    intl::{Date, DateStyle, NameStyle, format_date, to_ascii_digits, week_start, weekday_names},
    next_occurrences,
    repeat::weekday_order,
};

type OnRepeat = Rc<dyn Fn(&Repeat, &mut Window, &mut App)>;

/// How often something recurs, e.g. a bill: every n days, weeks, months or years, on chosen
/// weekdays or a day of the month. Says what it means in words, and with a `start` date, the next
/// few dates it falls on.
#[derive(IntoElement)]
pub struct RepeatPicker {
    id: ElementId,
    value: Option<Repeat>,
    default_value: Repeat,
    on_change: Option<OnRepeat>,
    locale: Option<SharedString>,
    start: Option<Date>,
    week_starts_on: Option<u32>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl RepeatPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: Repeat::default(),
            on_change: None,
            locale: None,
            start: None,
            week_starts_on: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// The rule, when you keep it.
    pub fn value(mut self, value: Repeat) -> Self {
        self.value = Some(value);
        self
    }

    /// The first rule, when it keeps its own. Every month by default.
    pub fn default_value(mut self, value: Repeat) -> Self {
        self.default_value = value;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Repeat, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// For weekday and date names, and the week's first day; the app's otherwise.
    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// When it starts: its weekday and day of the month are the defaults, and the next dates are
    /// shown.
    pub fn start(mut self, start: Date) -> Self {
        self.start = Some(start);
        self
    }

    /// The week's first day, 0 for Sunday … 6: the chips' order, and the rule's `week_starts_on`.
    /// The locale's by default.
    pub fn week_starts_on(mut self, day: u32) -> Self {
        self.week_starts_on = Some(day % 7);
        self
    }

    /// The group's name for assistive technology ("Repeats" by default).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl gpui::Styled for RepeatPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RepeatPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let settings = cx.locale();
        let m = settings.messages;
        let locale = self.locale.unwrap_or(settings.locale);
        let first = self.week_starts_on.unwrap_or_else(|| week_start(&locale));
        let start = self.start;
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        // A weekly rule counts its weeks from the first day the chips show, unless it names its own.
        let mut rule = value.clone();
        if rule.unit == RepeatUnit::Week {
            rule.week_starts_on.get_or_insert(first);
        }
        let on_change = self.on_change;
        let set: OnRepeat = Rc::new(move |repeat, window, cx| {
            store.update(cx, |v, _| *v = repeat.clone());
            if let Some(f) = &on_change {
                f(repeat, window, cx);
            }
            window.refresh();
        });
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let muted = t.muted_foreground.color(1.0);

        // How many as typed, until it's left: it can be empty meanwhile.
        let draft = window.use_keyed_state(part("draft"), cx, |_, _| None::<SharedString>);
        let every = value.every;
        let count = draft
            .read(cx)
            .clone()
            .filter(|d| d.is_empty() || d.parse() == Ok(every))
            .unwrap_or_else(|| every.to_string().into());
        let (focus, _) = control_focus(&part("count"), window, cx);
        let mut many = Input::new(part("count"))
            .aria_label(m.how_many())
            .track_focus(&focus)
            .value(count)
            .align(TextAlign::Center)
            .tabular_nums()
            .w(px(64.0))
            .on_change({
                let (draft, set, value) = (draft.clone(), set.clone(), value.clone());
                move |text, window, cx| {
                    let digits: String = to_ascii_digits(text)
                        .chars()
                        .filter(char::is_ascii_digit)
                        .take(3)
                        .collect();
                    let every = digits.parse().unwrap_or(0);
                    draft.update(cx, |d, _| *d = Some(digits.into()));
                    if every >= 1 {
                        let value = value.clone();
                        set(&Repeat { every, ..value }, window, cx);
                    }
                    window.refresh();
                }
            });
        many.text.options.on_focus = Some(Rc::new(move |focused, window, cx| {
            if !focused {
                draft.update(cx, |d, _| *d = None);
                window.refresh();
            }
        }));
        let plural = if every == 1 { 1 } else { 2 };
        let unit = Select::new(part("unit"))
            .aria_label(m.unit())
            .value(Some(value.unit.key()))
            .items(
                RepeatUnit::ALL.map(|u| SelectItem::new(u.key(), m.repeat_unit(u.key(), plural))),
            )
            .w(px(128.0))
            .on_change({
                let set = set.clone();
                move |key, window, cx| {
                    let Some(unit) = RepeatUnit::ALL.into_iter().find(|u| u.key() == &**key) else {
                        return;
                    };
                    let mut next = Repeat::every(every, unit);
                    match unit {
                        RepeatUnit::Week => {
                            next.week_starts_on = Some(first);
                            next.weekdays = start.iter().map(|s| s.day_of_week()).collect();
                        }
                        RepeatUnit::Month => {
                            next.day = Some(MonthDay::Day(start.map_or(1, |s| s.day)));
                        }
                        _ => {}
                    }
                    set(&next, window, cx);
                }
            });

        let days = (value.unit == RepeatUnit::Week).then(|| {
            let names = weekday_names(&locale, NameStyle::Short);
            let chosen = if value.weekdays.is_empty() {
                start.iter().map(|s| s.day_of_week()).collect()
            } else {
                value.weekdays.clone()
            };
            let id = part("weekdays");
            let chips: Vec<_> = weekday_order(first)
                .map(|day| {
                    let on = chosen.contains(&day);
                    let (set, rule, chosen) = (set.clone(), rule.clone(), chosen.clone());
                    Chip::new(child_id(&id, day as usize))
                        .pressed(on)
                        .child(names[day as usize].clone())
                        .on_click(move |_, window, cx| {
                            let mut weekdays = chosen.clone();
                            if !on {
                                weekdays.push(day);
                            } else if weekdays.len() > 1 {
                                weekdays.retain(|d| *d != day);
                            } else {
                                // At least one day.
                                return;
                            }
                            let rule = rule.clone();
                            set(&Repeat { weekdays, ..rule }, window, cx);
                        })
                })
                .collect();
            div()
                .id(id)
                .role(Role::Group)
                .aria_label(m.on())
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(chips)
        });

        let day = (value.unit == RepeatUnit::Month).then(|| {
            let day = value.day;
            let day = day.unwrap_or(MonthDay::Day(start.map_or(1, |s| s.day)));
            let key = |day: MonthDay| match day {
                MonthDay::Day(n) => n.to_string(),
                MonthDay::Last => "last".to_string(),
            };
            let items = (1..=31).map(|n| SelectItem::new(n.to_string(), m.day(n)));
            Select::new(part("day"))
                .aria_label(m.on())
                .value(Some(key(day)))
                .items(items.chain([SelectItem::new(key(MonthDay::Last), m.last_day())]))
                .w(px(160.0))
                .on_change(move |key, window, cx| {
                    let day = key.parse().map_or(MonthDay::Last, MonthDay::Day);
                    set(&value.clone().day(day), window, cx);
                })
        });

        let says = describe_repeat(&rule, &locale, start, &*m);
        let next = start.map(|start| {
            let dates: Vec<_> = next_occurrences(&rule, start, 3, None)
                .into_iter()
                .map(|d| format_date(d, &locale, DateStyle::Medium))
                .collect();
            format!("{} {}", m.next(), dates.join(", "))
        });

        let mut group = div().flex().flex_col().gap(px(12.0));
        group.style().refine(&self.style);
        group
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label.unwrap_or_else(|| m.repeats()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text(TextSize::Sm)
                    .child(div().text_color(muted).child(m.every()))
                    .child(many)
                    .child(unit),
            )
            .children(days)
            .children(day)
            .child(
                div()
                    .id(part("says"))
                    .role(Role::Paragraph)
                    .aria_live(Live::Polite)
                    .text(TextSize::Sm)
                    .text_color(muted)
                    .child(says)
                    .children(next),
            )
    }
}
