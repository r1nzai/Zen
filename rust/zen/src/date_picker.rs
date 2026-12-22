use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, Entity, IntoElement, RenderOnce, Role, SharedString,
    StyleRefinement, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Calendar, Icon, IconName,
    calendar::{CalendarProps, calendar_props},
    child_id,
    field_trigger::{FieldProps, field_props},
    interaction::{control_focus, kept},
    intl::{Date, DateRange, DateStyle, format_date, format_date_range},
    pickers::{opens, picker_clear},
    popup::{Anchored, Kind, Panel, Placement, Popup, PopupMotion, popup_look},
    styles::{placeholder, ring, transition},
};

type OnValue<T> = Rc<dyn Fn(Option<T>, &mut Window, &mut App)>;

macro_rules! picker {
    ($(#[$doc:meta])* $picker:ident, $value:ty $(, $field:ident: $type:ty = $default:expr)*) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $picker {
            id: ElementId,
            value: Option<Option<$value>>,
            default_value: Option<$value>,
            default_open: bool,
            on_change: Option<OnValue<$value>>,
            placeholder: Option<SharedString>,
            clear_label: Option<Option<SharedString>>,
            calendar: CalendarProps,
            field: FieldProps,
            style: StyleRefinement,
            $($field: $type,)*
        }

        impl $picker {
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self {
                    id: id.into(),
                    value: None,
                    default_value: None,
                    default_open: false,
                    on_change: None,
                    placeholder: None,
                    clear_label: None,
                    calendar: CalendarProps::default(),
                    field: FieldProps::default(),
                    style: StyleRefinement::default(),
                    $($field: $default,)*
                }
            }

            /// What's picked, when you keep it; None for nothing.
            pub fn value(mut self, value: Option<$value>) -> Self {
                self.value = Some(value);
                self
            }

            /// What's picked first, when it keeps its own.
            pub fn default_value(mut self, value: $value) -> Self {
                self.default_value = Some(value);
                self
            }

            /// Open when it first appears.
            pub fn default_open(mut self, open: bool) -> Self {
                self.default_open = open;
                self
            }

            /// Called with what's picked, or None when it's cleared.
            pub fn on_change(
                mut self,
                f: impl Fn(Option<$value>, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.on_change = Some(Rc::new(f));
                self
            }

            pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
                self.placeholder = Some(placeholder.into());
                self
            }

            /// Offers to empty it, once something is picked.
            pub fn clearable(mut self) -> Self {
                self.clear_label.get_or_insert(None);
                self
            }

            /// As `clearable`, saying it your way, e.g. "No end".
            pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
                self.clear_label = Some(Some(label.into()));
                self
            }
        }

        field_props!($picker);
        calendar_props!($picker, calendar);
    };
}

picker!(
    /// Date field: shows the date ("Sep 30, 2026" for the locale) and opens a Calendar to pick
    /// one, focused on the chosen date so the keyboard works at once. When `clearable`, the popup
    /// also offers to empty it.
    DatePicker,
    Date
);

picker!(
    /// Date range field: pick a start and then an end in a Calendar (the days between are
    /// previewed while pointing); it closes once the range is complete. Shows the range the
    /// locale's way, e.g. "Sep 3 – 10, 2026". With `presets`, common ranges ("Last 30 days") sit
    /// beside the calendar, one press each (see CommonRanges).
    DateRangePicker,
    DateRange,
    months: u32 = 1,
    presets: Vec<(SharedString, DateRange)> = Vec::new()
);

impl DateRangePicker {
    /// Months shown side by side (2 suits wide windows).
    pub fn months(mut self, months: u32) -> Self {
        self.months = months;
        self
    }

    /// Ranges picked in one press, beside the calendar: a label and its range.
    pub fn presets(
        mut self,
        presets: impl IntoIterator<Item = (impl Into<SharedString>, DateRange)>,
    ) -> Self {
        self.presets = presets
            .into_iter()
            .map(|(label, range)| (label.into(), range))
            .collect();
        self
    }
}

/// The trigger field and its popup, shared by both pickers.
struct PickerField {
    id: ElementId,
    popup: Entity<Popup>,
    field: FieldProps,
    style: StyleRefinement,
    shown: Option<String>,
    placeholder: SharedString,
    label: SharedString,
    clear: Option<(SharedString, Rc<dyn Fn(&mut Window, &mut App)>)>,
}

impl PickerField {
    /// `calendar` is given an id of its own each time the popup opens, so each opening starts at
    /// the chosen date.
    fn anchored(
        self,
        calendar: impl FnOnce(ElementId, &mut Window, &mut App) -> AnyElement + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Anchored {
        let t = cx.theme().tokens;
        let open = self.popup.read(cx).is_open();
        let openings = window.use_keyed_state((self.id.clone(), "openings"), cx, |_, _| (0, false));
        let (nth, _) = openings.update(cx, |(nth, was), _| {
            *nth += usize::from(open && !*was);
            *was = open;
            (*nth, *was)
        });
        let field = self.field.trigger(&self.id, window, cx);
        let ink = if open {
            t.foreground
        } else {
            t.muted_foreground
        };
        let trigger = field
            .shell(
                self.id.clone(),
                open,
                self.shown.clone().map(Into::into),
                &self.style,
                |f| f,
                cx,
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(self.shown.is_none(), |l| l.text_color(placeholder(&t)))
                    .child(self.shown.map_or(self.placeholder, Into::into)),
            )
            .child(
                transition(div().id((self.id.clone(), "icon")), 150)
                    .flex_none()
                    .text_color(ink.color(1.0))
                    .child(Icon::new(IconName::CalendarMicro).size(px(16.0))),
            )
            .when(!field.disabled, |f| opens(f, &self.popup));
        let place = Placement {
            offset: 4.0,
            ..Placement::default()
        };
        let (id, label, clear, popup) =
            (self.id.clone(), self.label, self.clear, self.popup.clone());
        Anchored::new(
            self.id,
            self.popup,
            place,
            PopupMotion::Grow,
            trigger,
            move |window, cx| {
                let mut children = vec![calendar(child_id(&id, nth), window, cx)];
                if let Some((label, clear)) = clear {
                    let id = (id.clone(), "clear");
                    children.push(picker_clear(id, label, window, cx, move |_, window, cx| {
                        clear(window, cx);
                        Popup::set_open(&popup, false, window, cx);
                    }));
                }
                Panel {
                    shell: popup_look(div().id((id, "panel")), cx.theme())
                        .role(Role::Dialog)
                        .aria_label(label)
                        .p(px(12.0)),
                    children,
                    rows: true,
                }
            },
        )
    }
}

fn setter<T: Copy + 'static>(
    store: Entity<Option<T>>,
    on_change: Option<OnValue<T>>,
) -> OnValue<T> {
    Rc::new(move |value, window, cx| {
        store.update(cx, |v, _| *v = value);
        if let Some(f) = &on_change {
            f(value, window, cx);
        }
        window.refresh();
    })
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let app = cx.locale();
        let m = app.messages;
        let locale = self.calendar.locale.clone().unwrap_or(app.locale);
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let set = setter(store, self.on_change);
        let popup = Popup::of(&self.id, Kind::Auto, None, window, cx);
        Popup::follow(&popup, &self.id, None, self.default_open, window, cx);
        let clear = self.clear_label.filter(|_| value.is_some()).map(|label| {
            let set = set.clone();
            let clear: Rc<dyn Fn(&mut Window, &mut App)> =
                Rc::new(move |window, cx| set(None, window, cx));
            (label.unwrap_or_else(|| m.clear()), clear)
        });
        let props = self.calendar;
        PickerField {
            id: self.id,
            popup: popup.clone(),
            field: self.field,
            style: self.style,
            shown: value.map(|v| format_date(v, &locale, DateStyle::Medium)),
            placeholder: self.placeholder.unwrap_or_else(|| m.pick_date()),
            label: m.choose_date(),
            clear,
        }
        .anchored(
            move |id, _, _| {
                Calendar::new(id)
                    .props(props)
                    .auto_focus()
                    .value(value)
                    .on_change(move |date, window, cx| {
                        set(Some(date), window, cx);
                        Popup::set_open(&popup, false, window, cx);
                    })
                    .into_any_element()
            },
            window,
            cx,
        )
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let app = cx.locale();
        let m = app.messages;
        let locale = self.calendar.locale.clone().unwrap_or(app.locale);
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let set = setter(store, self.on_change);
        let popup = Popup::of(&self.id, Kind::Auto, None, window, cx);
        Popup::follow(&popup, &self.id, None, self.default_open, window, cx);
        let clear = self.clear_label.filter(|_| value.is_some()).map(|label| {
            let set = set.clone();
            let clear: Rc<dyn Fn(&mut Window, &mut App)> =
                Rc::new(move |window, cx| set(None, window, cx));
            (label.unwrap_or_else(|| m.clear()), clear)
        });
        let shown = value.map(|range| match range.end {
            Some(end) => format_date_range(range.start, end, &locale, DateStyle::Medium),
            None => format!(
                "{} – …",
                format_date(range.start, &locale, DateStyle::Medium)
            ),
        });
        let (props, months, presets) = (self.calendar, self.months, self.presets);
        let label = m.presets();
        PickerField {
            id: self.id,
            popup: popup.clone(),
            field: self.field,
            style: self.style,
            shown,
            placeholder: self.placeholder.unwrap_or_else(|| m.pick_dates()),
            label: m.choose_dates(),
            clear,
        }
        .anchored(
            move |id, window, cx| {
                let close: OnValue<DateRange> = {
                    let set = set.clone();
                    Rc::new(move |range, window, cx| {
                        set(range, window, cx);
                        if range.is_some_and(|r| r.end.is_some()) {
                            Popup::set_open(&popup, false, window, cx);
                        }
                    })
                };
                let picks = close.clone();
                let calendar = Calendar::range(id.clone())
                    .props(props)
                    .months(months)
                    .auto_focus()
                    .value(value)
                    .on_change(move |range, window, cx| picks(Some(range), window, cx));
                if presets.is_empty() {
                    return calendar.into_any_element();
                }
                let t = cx.theme().tokens;
                let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));
                let rows: Vec<_> = presets
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, range))| {
                        let on = value == Some(range);
                        let id: ElementId =
                            (id.clone(), SharedString::from(format!("p{i}"))).into();
                        let (focus, visible) = control_focus(&id, window, cx);
                        let (picks, hover) = (close.clone(), t.tint.color(0.06));
                        div()
                            .id(id)
                            .role(Role::Button)
                            .aria_toggled(Toggled::from(on))
                            .track_focus(&focus)
                            .cursor(CursorStyle::PointingHand)
                            .rounded(px(t.radius))
                            .px(px(10.0))
                            .py(px(6.0))
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .whitespace_nowrap()
                            .text_color(if on { foreground } else { muted })
                            .when(on, |p| p.bg(t.primary.color(0.12)))
                            .when(!on, |p| {
                                p.hover(move |s| s.bg(hover).text_color(foreground))
                            })
                            .shadow(visible.then(|| ring(&t)).into_iter().collect())
                            .child(label)
                            .on_click(move |_, window, cx| picks(Some(range), window, cx))
                    })
                    .collect();
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(
                        div()
                            .id((id, "presets"))
                            .role(Role::Group)
                            .aria_label(label)
                            .flex()
                            .flex_none()
                            .flex_col()
                            .gap(px(4.0))
                            .border_r_1()
                            .border_color(t.tint.color(0.06))
                            .pr(px(12.0))
                            .children(rows),
                    )
                    .child(calendar)
                    .into_any_element()
            },
            window,
            cx,
        )
    }
}
