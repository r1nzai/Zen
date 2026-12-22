use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, Role, SharedString, StyleRefinement, Window, div,
    prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, IconName,
    clock::today,
    field_trigger::{FieldProps, field_props},
    interaction::kept,
    intl::{Month, NameStyle, format_month},
    options::field_chevron,
    pickers::{month_grid, opens, picker_clear, picker_header, picker_nav, picker_year},
    popup::{Anchored, Kind, OnOpen, Panel, Placement, Popup, PopupMotion, popup_look},
    styles::placeholder,
};

type OnMonth = Rc<dyn Fn(Option<Month>, &mut Window, &mut App)>;

/// Month selector: a field showing "Sep 2026" that opens a year and its twelve months. When
/// `clearable`, the popup also offers to empty it.
#[derive(IntoElement)]
pub struct MonthPicker {
    id: ElementId,
    value: Option<Option<Month>>,
    default_value: Option<Month>,
    default_open: bool,
    on_change: Option<OnMonth>,
    locale: Option<SharedString>,
    min: Option<Month>,
    max: Option<Month>,
    placeholder: Option<SharedString>,
    clear_label: Option<Option<SharedString>>,
    field: FieldProps,
    style: StyleRefinement,
}

impl MonthPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            default_open: false,
            on_change: None,
            locale: None,
            min: None,
            max: None,
            placeholder: None,
            clear_label: None,
            field: FieldProps::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The month, when you keep it; None for none.
    pub fn value(mut self, month: Option<Month>) -> Self {
        self.value = Some(month);
        self
    }

    /// The first month, when it keeps its own.
    pub fn default_value(mut self, month: Month) -> Self {
        self.default_value = Some(month);
        self
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the month picked, or None when it's cleared.
    pub fn on_change(mut self, f: impl Fn(Option<Month>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Decides month names and format, e.g. "en-IN"; the app's otherwise.
    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Earliest month that can be picked.
    pub fn min(mut self, month: Month) -> Self {
        self.min = Some(month);
        self
    }

    /// Latest month that can be picked.
    pub fn max(mut self, month: Month) -> Self {
        self.max = Some(month);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Offers to empty it, once a month is picked.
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

field_props!(MonthPicker);

impl RenderOnce for MonthPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = cx.locale();
        let m = locale.messages;
        let locale = self.locale.unwrap_or(locale.locale);
        let field = self.field.trigger(&self.id, window, cx);
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let year = window.use_keyed_state((self.id.clone(), "year"), cx, |_, cx| {
            value.map_or_else(|| today(cx).year, |v| v.year)
        });
        let shows: OnOpen = {
            let year = year.clone();
            // Opening shows the chosen month's year.
            Rc::new(move |open, window, cx| {
                if let Some(value) = value.filter(|_| open) {
                    year.update(cx, |y, _| *y = value.year);
                    window.refresh();
                }
            })
        };
        let popup = Popup::of(&self.id, Kind::Auto, Some(shows), window, cx);
        Popup::follow(&popup, &self.id, None, self.default_open, window, cx);
        let open = popup.read(cx).is_open();
        let set: OnMonth = {
            let (popup, on_change) = (popup.clone(), self.on_change);
            Rc::new(move |month, window, cx| {
                store.update(cx, |v, _| *v = month);
                if let Some(f) = &on_change {
                    f(month, window, cx);
                }
                Popup::set_open(&popup, false, window, cx);
                window.refresh();
            })
        };

        let text = value.map(|v| format_month(v, &locale, NameStyle::Short));
        let muted = t.muted_foreground.color(1.0);
        let trigger = field
            .shell(
                self.id.clone(),
                open,
                text.clone().map(Into::into),
                &self.style,
                |f| f,
                cx,
            )
            .child(
                div()
                    .whitespace_nowrap()
                    .when(text.is_none(), |l| l.text_color(placeholder(&t)))
                    .child(match text {
                        Some(text) => text.into(),
                        None => self.placeholder.unwrap_or_else(|| m.pick_month()),
                    }),
            )
            .child(field_chevron(&self.id, open, muted, window, cx))
            .when(!field.disabled, |f| opens(f, &popup));

        let id = self.id.clone();
        let clear = self
            .clear_label
            .filter(|_| value.is_some())
            .map(|label| label.unwrap_or_else(|| m.clear()));
        let (min, max) = (self.min, self.max);
        let place = Placement {
            offset: 4.0,
            ..Placement::default()
        };
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            trigger,
            move |window, cx| {
                let shown = *year.read(cx);
                let step = |by: i32| {
                    let year = year.clone();
                    move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                        year.update(cx, |y, _| *y += by);
                        window.refresh();
                    }
                };
                let header = picker_header(
                    picker_nav(
                        (id.clone(), "previous"),
                        IconName::ChevronLeft,
                        m.previous_year(),
                        window,
                        cx,
                        step(-1),
                    ),
                    picker_year(&id, shown),
                    picker_nav(
                        (id.clone(), "next"),
                        IconName::ChevronRight,
                        m.next_year(),
                        window,
                        cx,
                        step(1),
                    ),
                );
                let pick = set.clone();
                let months = month_grid(
                    &id,
                    shown,
                    value,
                    &locale,
                    |m| min.is_none_or(|min| m >= min) && max.is_none_or(|max| m <= max),
                    move |month, window, cx| pick(Some(month), window, cx),
                    window,
                    cx,
                );
                let mut children = vec![header.into_any_element(), months.into_any_element()];
                if let Some(label) = clear {
                    let id = (id.clone(), "clear");
                    children.push(picker_clear(id, label, window, cx, move |_, window, cx| {
                        set(None, window, cx)
                    }));
                }
                Panel {
                    shell: popup_look(div().id((id, "panel")), cx.theme())
                        .role(Role::Dialog)
                        .aria_label(m.choose_month())
                        .w(px(256.0))
                        .p(px(12.0)),
                    children,
                    rows: true,
                }
            },
        )
    }
}
