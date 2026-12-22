use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, Entity, FontWeight, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StyleRefinement, Task, TextAlign, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Align, FieldSize, Icon, IconName, InputGroup, InputGroupAddon,
    InputGroupInput, Menu, MenuEntry, MenuItem, PopupTrigger, Spinner, TextSize, ZenTextExt,
    animated_value, ease,
    interaction::{control_focus, kept},
    intl::{
        DateStyle, ForeignAmount, Money, RateTable, convert_minor, currency_digits,
        currency_symbol, format_amount, format_date, format_money, parse_money_input, rate_between,
    },
    styles::ring,
};

type OnMoney = Rc<dyn Fn(Option<Money>, &mut Window, &mut App)>;
type OnForeign = Rc<dyn Fn(Option<&ForeignAmount>, &mut Window, &mut App)>;
type LoadRates = Rc<dyn Fn(&mut Window, &mut App) -> Task<Option<RateTable>>>;

/// Typing amounts in other currencies, converted into the field's own.
#[derive(Clone)]
pub struct Conversion {
    currencies: Vec<SharedString>,
    load_rates: LoadRates,
    source: Option<SharedString>,
    on_foreign: Option<OnForeign>,
    initial: Option<ForeignAmount>,
}

impl Conversion {
    /// The currencies to offer besides the field's own, in order (those the loaded rates lack are
    /// left out), and what gets the rates, the first time another currency is picked: a
    /// `Task::ready` from a cache, or one that fetches them; None when unavailable.
    pub fn new(
        currencies: impl IntoIterator<Item = impl Into<SharedString>>,
        load_rates: impl Fn(&mut Window, &mut App) -> Task<Option<RateTable>> + 'static,
    ) -> Self {
        Self {
            currencies: currencies.into_iter().map(Into::into).collect(),
            load_rates: Rc::new(load_rates),
            source: None,
            on_foreign: None,
            initial: None,
        }
    }

    /// Named with the rate, e.g. "ECB".
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// The original after a conversion, or None when the amount was typed in the field's currency.
    pub fn on_foreign(
        mut self,
        f: impl Fn(Option<&ForeignAmount>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_foreign = Some(Rc::new(f));
        self
    }

    /// Opens showing a saved foreign amount (e.g. editing an entry that was converted).
    pub fn initial(mut self, amount: ForeignAmount) -> Self {
        self.initial = Some(amount);
        self
    }
}

/// Amount input in one currency. Shows grouped digits for the locale (1,52,000 for en-IN) and
/// accepts shorthand: 1.5L, 2cr, 10k, 1.2m, and sums: 120+45.50, 3*12.99. `on_change` reports
/// every keystroke; leaving the field or Enter tidies the text and commits; Escape goes back.
/// Values are integer minor units (paise, cents), or None when empty.
///
/// With `convert`, the symbol becomes a currency switch: type an amount in e.g. USD and it's
/// converted at the rates you load (the amount is never sent anywhere).
#[derive(IntoElement)]
pub struct MoneyInput {
    id: ElementId,
    value: Option<Option<Money>>,
    default_value: Option<Money>,
    on_change: Option<OnMoney>,
    on_commit: Option<OnMoney>,
    on_cancel: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    currency: SharedString,
    locale: Option<SharedString>,
    allow_negative: bool,
    allow_empty: bool,
    convert: Option<Conversion>,
    start: Option<AnyElement>,
    end: Option<AnyElement>,
    compact: bool,
    auto_focus: bool,
    size: FieldSize,
    disabled: bool,
    label: Option<SharedString>,
    placeholder: SharedString,
    style: StyleRefinement,
}

impl MoneyInput {
    /// `currency` is an ISO 4217 code, e.g. "INR" (any case).
    pub fn new(id: impl Into<ElementId>, currency: impl Into<SharedString>) -> Self {
        let currency: SharedString = currency.into();
        assert!(
            currency.len() == 3 && currency.bytes().all(|b| b.is_ascii_alphabetic()),
            "MoneyInput: {currency:?} isn't a currency code, e.g. \"INR\""
        );
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            on_change: None,
            on_commit: None,
            on_cancel: None,
            currency: currency.to_uppercase().into(),
            locale: None,
            allow_negative: false,
            allow_empty: false,
            convert: None,
            start: None,
            end: None,
            compact: false,
            auto_focus: false,
            size: FieldSize::Default,
            disabled: false,
            label: None,
            placeholder: SharedString::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The amount in minor units (paise, cents), when you keep it; None when empty.
    pub fn value(mut self, value: Option<Money>) -> Self {
        self.value = Some(value);
        self
    }

    /// The first amount, when it keeps its own.
    pub fn default_value(mut self, value: Money) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Every change, as it's typed: the amount (converted, when typed in another currency), or
    /// None while the text isn't one, so a Save button never misses it.
    pub fn on_change(mut self, f: impl Fn(Option<Money>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Each finished edit, on leaving the field or Enter, once what's typed is an amount
    /// (converted, when foreign).
    pub fn on_commit(mut self, f: impl Fn(Option<Money>, &mut Window, &mut App) + 'static) -> Self {
        self.on_commit = Some(Rc::new(f));
        self
    }

    /// Called on Escape, after going back to the amount from before the edit.
    pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(f));
        self
    }

    /// Decides digit grouping and the symbol, e.g. "en-IN" (1,52,000) or "en-US" (152,000); the
    /// app's otherwise.
    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn allow_negative(mut self) -> Self {
        self.allow_negative = true;
        self
    }

    pub fn allow_empty(mut self) -> Self {
        self.allow_empty = true;
        self
    }

    /// Lets people type in another currency, converted at the rates you load.
    pub fn convert(mut self, convert: Conversion) -> Self {
        self.convert = Some(convert);
        self
    }

    /// Replaces the currency symbol (or the currency switch), e.g. with your own.
    pub fn start(mut self, start: impl IntoElement) -> Self {
        self.start = Some(start.into_any_element());
        self
    }

    /// Content after the input, e.g. a unit or a clear button.
    pub fn end(mut self, end: impl IntoElement) -> Self {
        self.end = Some(end.into_any_element());
        self
    }

    /// Smaller still and right-aligned, for editing inside table rows.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Takes the focus when it appears.
    pub fn auto_focus(mut self) -> Self {
        self.auto_focus = true;
        self
    }

    /// Height, matching Button's: sm (32px), default (40px) or lg (44px).
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its name for assistive technology; a Field's label otherwise.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl gpui::Styled for MoneyInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What typed text reads as: an amount, none when it's empty; an error when it isn't one.
type Reading = Result<Option<Money>, ()>;

#[derive(Clone)]
struct Draft {
    text: SharedString,
    amount: Reading,
}

#[derive(Default)]
enum Rates {
    #[default]
    Idle,
    Loading(#[allow(dead_code)] Task<()>),
    Ready(RateTable),
    Failed,
}

impl Rates {
    fn table(&self) -> Option<&RateTable> {
        match self {
            Rates::Ready(table) => Some(table),
            _ => None,
        }
    }
}

/// Whether a table that came back can be gone by: it's often a fetched response.
fn sound(table: &RateTable) -> bool {
    let code = |c: &str| c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase());
    code(&table.base)
        && table
            .rates
            .iter()
            .all(|(c, r)| code(c) && r.is_finite() && *r > 0.0)
}

/// An edit under way, kept from frame to frame.
struct Edit {
    /// The currency being typed in: the field's, or a foreign one converted into it.
    currency: SharedString,
    /// Text that isn't the value written in the field's currency: typed, or a saved foreign
    /// amount. None shows the value.
    draft: Option<Draft>,
    /// What the edit started from, which Escape goes back to.
    before: Option<(Option<Money>, Option<ForeignAmount>)>,
    error: Option<SharedString>,
    /// What the shown amount was last converted from.
    converted: Option<ForeignAmount>,
    rates: Rates,
    /// Whether the rates are being asked for, for as long as another currency is typed in.
    asked: bool,
    reported: bool,
    fresh: bool,
}

#[derive(Clone)]
struct Field {
    edit: Entity<Edit>,
    value: Option<Money>,
    home: SharedString,
    locale: SharedString,
    allow_negative: bool,
    allow_empty: bool,
    convert: Option<Conversion>,
    set: OnMoney,
    on_commit: Option<OnMoney>,
    on_cancel: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Field {
    fn foreign(&self, cx: &App) -> bool {
        self.convert.is_some() && self.edit.read(cx).currency != self.home
    }

    fn rate(&self, from: &str, cx: &App) -> Option<f64> {
        rate_between(self.edit.read(cx).rates.table()?, from, &self.home)
    }

    fn read(&self, text: &str, currency: &str) -> Reading {
        let text = text.trim();
        if text.is_empty() {
            return Ok(None);
        }
        parse_money_input(text, currency, &self.locale)
            .map(Some)
            .ok_or(())
    }

    /// Why `amount`, typed in `currency`, can't be the value.
    fn problem(&self, amount: Reading, currency: &str, cx: &App) -> Option<SharedString> {
        let m = cx.locale().messages;
        match amount {
            Err(()) => {
                let example = format_amount(3_274_000, currency, &self.locale);
                let short = if self.locale.ends_with("-IN") {
                    "1.5L"
                } else {
                    "10k"
                };
                Some(m.not_an_amount(&example, short).into())
            }
            Ok(None) => (!self.allow_empty).then(|| m.enter_amount()),
            Ok(Some(amount)) => (amount < 0 && !self.allow_negative).then(|| m.no_negative()),
        }
    }

    fn tell_foreign(&self, original: Option<&ForeignAmount>, window: &mut Window, cx: &mut App) {
        if let Some(f) = self.convert.as_ref().and_then(|c| c.on_foreign.as_ref()) {
            f(original, window, cx);
        }
    }

    /// Reports what's typed: the amount in the field's currency, or None while it isn't one.
    fn report(&self, amount: Reading, currency: &str, window: &mut Window, cx: &mut App) {
        let usable = self.problem(amount, currency, cx).is_none();
        let Some(amount) = amount.ok().flatten().filter(|_| usable) else {
            (self.set)(None, window, cx);
            if amount == Ok(None) {
                self.tell_foreign(None, window, cx);
            }
            return;
        };
        if *currency == *self.home {
            (self.set)(Some(amount), window, cx);
            self.tell_foreign(None, window, cx);
            return;
        }
        let Some(original) = self.original(amount, currency, cx) else {
            // The rate isn't here yet: never report an unconverted amount.
            return (self.set)(None, window, cx);
        };
        let home = convert_minor(amount, original.rate, currency, &self.home);
        (self.set)(Some(home), window, cx);
        self.tell_foreign(Some(&original), window, cx);
    }

    fn original(&self, amount: Money, currency: &str, cx: &App) -> Option<ForeignAmount> {
        Some(ForeignAmount {
            currency: currency.to_string(),
            amount,
            rate: self.rate(currency, cx)?,
            date: self.edit.read(cx).rates.table()?.date,
        })
    }

    /// Text the person changed: an edit starts, if it hadn't.
    fn change(&self, text: SharedString, window: &mut Window, cx: &mut App) {
        let currency = self.edit.read(cx).currency.clone();
        let amount = self.read(&text, &currency);
        self.edit.update(cx, |edit, _| {
            let converted = edit.converted.take();
            edit.before.get_or_insert((self.value, converted));
            edit.draft = Some(Draft { text, amount });
        });
        self.report(amount, &currency, window, cx);
        window.refresh();
    }

    fn finish(&self, cx: &mut App) {
        self.edit.update(cx, |edit, _| {
            edit.error = None;
            edit.draft = None;
            edit.before = None;
        });
    }

    /// Ends an edit: checks what's typed, shows it tidied, and commits it.
    fn commit(&self, window: &mut Window, cx: &mut App) {
        let edit = self.edit.read(cx);
        if edit.before.is_none() {
            return;
        }
        let currency = edit.currency.clone();
        let amount = edit.draft.as_ref().map_or(Ok(self.value), |d| d.amount);
        window.refresh();
        let refuse = |why, cx: &mut App| self.edit.update(cx, |edit, _| edit.error = Some(why));
        if let Some(why) = self.problem(amount, &currency, cx) {
            return refuse(why, cx);
        }
        let mut home = amount.unwrap_or(None);
        if let Some(typed) = home.filter(|_| self.foreign(cx)) {
            let Some(original) = self.original(typed, &currency, cx) else {
                let m = cx.locale().messages;
                let failed = matches!(self.edit.read(cx).rates, Rates::Failed);
                let why = if failed {
                    m.rate_failed()
                } else {
                    m.rate_loading()
                };
                return refuse(why, cx);
            };
            home = Some(convert_minor(typed, original.rate, &currency, &self.home));
            self.edit.update(cx, |edit, _| {
                edit.converted = Some(original);
                edit.currency = self.home.clone();
            });
        }
        self.finish(cx);
        if let Some(f) = &self.on_commit {
            f(home, window, cx);
        }
    }

    /// Back to the amount from before the edit.
    fn cancel(&self, window: &mut Window, cx: &mut App) {
        let before = self.edit.update(cx, |edit, _| {
            edit.currency = self.home.clone();
            let before = edit.before.take();
            if let Some((_, converted)) = &before {
                edit.converted = converted.clone();
            }
            before
        });
        if let Some((value, converted)) = before {
            (self.set)(value, window, cx);
            self.tell_foreign(converted.as_ref(), window, cx);
        }
        self.finish(cx);
        if let Some(f) = &self.on_cancel {
            f(window, cx);
        }
        window.refresh();
    }

    fn text(&self, cx: &App) -> SharedString {
        match &self.edit.read(cx).draft {
            Some(draft) => draft.text.clone(),
            None => self.value.map_or(SharedString::default(), |v| {
                format_amount(v, &self.home, &self.locale).into()
            }),
        }
    }

    /// Switches the currency being typed in: what's there is now read in that one.
    fn pick(&self, currency: SharedString, window: &mut Window, cx: &mut App) {
        let text = self.text(cx);
        self.edit.update(cx, |edit, _| {
            edit.currency = currency;
            edit.error = None;
        });
        if !text.trim().is_empty() {
            self.change(text, window, cx);
        }
        window.refresh();
    }

    /// Loads the rates the first time they're needed, and again after a failure when next needed;
    /// once here, what's already typed is reported converted.
    fn keep_rates(&self, window: &mut Window, cx: &mut App) {
        let foreign = self.foreign(cx);
        let edit = self.edit.read(cx);
        let ask = foreign && !edit.asked && matches!(edit.rates, Rates::Idle | Rates::Failed);
        let arrived = matches!(edit.rates, Rates::Ready(_)) && !edit.reported;
        self.edit.update(cx, |edit, _| {
            edit.asked = foreign;
            edit.reported |= arrived;
        });
        if arrived && foreign && self.edit.read(cx).before.is_some() {
            let field = self.clone();
            window.defer(cx, move |window, cx| {
                let edit = field.edit.read(cx);
                let currency = edit.currency.clone();
                if let Some(draft) = edit.draft.clone() {
                    field.report(draft.amount, &currency, window, cx);
                }
            });
        }
        let Some(convert) = self.convert.as_ref().filter(|_| ask) else {
            return;
        };
        let loading = (convert.load_rates)(window, cx);
        let edit = self.edit.downgrade();
        let task = window.spawn(cx, async move |cx| {
            let table = loading.await.filter(sound);
            edit.update_in(cx, |edit, window, _| {
                edit.rates = table.map_or(Rates::Failed, Rates::Ready);
                window.refresh();
            })
            .ok();
        });
        self.edit
            .update(cx, |edit, _| edit.rates = Rates::Loading(task));
    }

    fn currencies(&self, id: ElementId, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let convert = self.convert.as_ref()?;
        let m = cx.locale().messages;
        let edit = self.edit.read(cx);
        let foreign = self.foreign(cx);
        let table = edit.rates.table();
        let choices: Vec<_> = convert
            .currencies
            .iter()
            .filter(|c| **c != self.home && table.is_none_or(|t| t.per_base(c).is_some()))
            .cloned()
            .collect();
        let trigger = CurrencyTrigger {
            id: (id.clone(), "trigger").into(),
            text: if foreign {
                edit.currency.clone()
            } else {
                currency_symbol(&self.home, &self.locale).into()
            },
            label: m.change_currency(&edit.currency).into(),
            foreign,
            open: false,
            toggle: None,
        };
        let t = cx.theme().tokens;
        let row = |code: &SharedString, says: SharedString| {
            let (field, picked) = (self.clone(), code.clone());
            MenuItem::new(code.clone())
                .content(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(36.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(code.clone()),
                        )
                        .child(div().text_color(t.muted_foreground.color(1.0)).child(says)),
                )
                .py(px(6.0))
                .on_select(move |window, cx| field.pick(picked.clone(), window, cx))
        };
        let others = div()
            .px(px(12.0))
            .pt(px(4.0))
            .pb(px(6.0))
            .text(TextSize::Xs)
            .text_color(t.muted_foreground.color(1.0))
            .child(m.other_currencies());
        let rows: Vec<_> = choices
            .iter()
            .map(|code| row(code, currency_symbol(code, "en").into()))
            .collect();
        let _ = window;
        Some(
            Menu::new(id)
                .trigger(trigger)
                .align(Align::Start)
                .offset(8.0)
                .aria_label(m.currency())
                .w(px(240.0))
                .max_h(px(288.0))
                .item(row(&self.home, m.your_currency()))
                .separator()
                .item(MenuEntry::element(others))
                .items(rows)
                .into_any_element(),
        )
    }

    /// The line under a converting field: getting the rate, the rate and what the typed amount
    /// comes to, or what the last amount was converted from; and what it says.
    fn hint(&self, cx: &App) -> Option<(AnyElement, SharedString)> {
        self.convert.as_ref()?;
        let edit = self.edit.read(cx);
        let m = cx.locale().messages;
        let t = cx.theme().tokens;
        let icon = |name, color| Icon::new(name).size(px(14.0)).color(color);
        let info = || icon(IconName::InformationCircleMicro, t.primary.color(1.0));
        let row = || {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text(TextSize::Xs)
                .text_color(t.muted_foreground.color(1.0))
        };
        if !self.foreign(cx) {
            let from = edit.converted.as_ref()?;
            let amount = format_money(from.amount, &from.currency, &self.locale, true);
            let says: SharedString = m.converted_from(&amount, &rounded(from.rate)).into();
            let line = row().child(info()).child(says.clone());
            return Some((line.into_any_element(), says));
        }
        let currency = &edit.currency;
        let table = match &edit.rates {
            Rates::Idle | Rates::Loading(_) => {
                let says = m.getting_rate();
                let line = row()
                    .child(Spinner::new().size(px(12.0)))
                    .child(says.clone());
                return Some((line.into_any_element(), says));
            }
            Rates::Ready(table) => Some(table),
            Rates::Failed => None,
        };
        let Some((table, rate)) = table.zip(self.rate(currency, cx)) else {
            let says: SharedString = m.rates_unavailable(&self.home).into();
            let alert = icon(IconName::ExclamationTriangleMicro, t.destructive.color(1.0));
            let line = row().child(alert).child(says.clone());
            return Some((line.into_any_element(), says));
        };
        let typed = edit.draft.as_ref().and_then(|d| d.amount.ok().flatten());
        let preview = typed.map(|typed| {
            let home = convert_minor(typed, rate, currency, &self.home);
            format!(
                "≈ {} · ",
                format_money(home, &self.home, &self.locale, true)
            )
        });
        let one = (rate * 10_f64.powi(currency_digits(&self.home) as i32)).round() as Money;
        let one = format_money(one, &self.home, &self.locale, true);
        let day = format_date(table.date, &self.locale, DateStyle::Day);
        let source = self.convert.as_ref().and_then(|c| c.source.as_ref());
        let source = source.map_or(String::new(), |s| format!("{s}, "));
        let rest = format!("{} ({source}{day})", m.rate_of(currency, &one));
        let says = match &preview {
            Some(preview) => format!("{preview}{rest}"),
            None => rest,
        };
        let lit = preview.map(|p| {
            let look = gpui::HighlightStyle {
                color: Some(t.foreground.color(1.0)),
                font_weight: Some(FontWeight::MEDIUM),
                ..Default::default()
            };
            (0..p.len(), look)
        });
        let text = gpui::StyledText::new(says.clone()).with_highlights(lit);
        let line = row().child(info()).child(div().min_w_0().child(text));
        Some((line.into_any_element(), says.into()))
    }
}

/// An exchange rate, to as many places as tell it apart.
fn rounded(rate: f64) -> String {
    let places = if rate >= 100.0 {
        2
    } else if rate >= 1.0 {
        4
    } else {
        (3 - rate.log10().floor() as i32).max(0) as usize
    };
    format!("{rate:.places$}")
}

/// The currency being typed in, which opens the others.
#[derive(IntoElement)]
struct CurrencyTrigger {
    id: ElementId,
    text: SharedString,
    label: SharedString,
    foreign: bool,
    open: bool,
    toggle: Option<crate::popover::OnToggle>,
}

impl PopupTrigger for CurrencyTrigger {
    fn opens(
        mut self,
        open: bool,
        toggle: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = open;
        self.toggle = Some(Rc::new(toggle));
        self
    }
}

impl RenderOnce for CurrencyTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, visible) = control_focus(&self.id, window, cx);
        let color = if self.foreign {
            t.primary
        } else {
            t.muted_foreground
        }
        .color(1.0);
        let hover = t.tint.color(0.07);
        let to = if self.open { 180.0 } else { 0.0 };
        let turn = (self.id.clone(), "turn");
        let turn = animated_value(turn, to, to, 150, ease::standard(), window, cx);
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .aria_expanded(self.open)
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .ml(px(-4.0))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .rounded(px(t.radius - 2.0))
            .px(px(4.0))
            .py(px(2.0))
            .text(TextSize::Sm)
            .text_color(color)
            .hover(move |s| s.bg(hover))
            .shadow(visible.then(|| ring(&t)).into_iter().collect())
            .child(self.text)
            .child(
                Icon::new(IconName::ChevronDownMicro)
                    .size(px(16.0))
                    .turn(turn),
            )
            .when_some(self.toggle, |b, toggle| {
                b.on_click(move |event, window, cx| toggle(event, window, cx))
            })
    }
}

impl RenderOnce for MoneyInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let locale = self.locale.unwrap_or_else(|| cx.locale().locale);
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let initial = self.convert.as_ref().and_then(|c| c.initial.clone());
        let edit = window.use_keyed_state((self.id.clone(), "edit"), cx, |_, _| Edit {
            currency: initial
                .as_ref()
                .map_or(self.currency.clone(), |i| i.currency.clone().into()),
            draft: initial.map(|i| Draft {
                text: format_amount(i.amount, &i.currency, &locale).into(),
                amount: Ok(Some(i.amount)),
            }),
            before: None,
            error: None,
            converted: None,
            rates: Rates::Idle,
            asked: false,
            reported: false,
            fresh: true,
        });
        let on_change = self.on_change;
        let field = Field {
            edit: edit.clone(),
            value,
            home: self.currency,
            locale,
            allow_negative: self.allow_negative,
            allow_empty: self.allow_empty,
            convert: self.convert,
            set: Rc::new(move |value, window, cx| {
                store.update(cx, |v, _| *v = value);
                if let Some(f) = &on_change {
                    f(value, window, cx);
                }
                window.refresh();
            }),
            on_commit: self.on_commit,
            on_cancel: self.on_cancel,
        };
        field.keep_rates(window, cx);
        let foreign = field.foreign(cx);
        let error = edit.read(cx).error.clone();
        let hint = field.hint(cx).filter(|_| error.is_none());

        let mut input = InputGroupInput::new((self.id.clone(), "input"))
            .value(field.text(cx))
            .placeholder(self.placeholder)
            .tabular_nums()
            .on_change({
                let field = field.clone();
                move |text, window, cx| field.change(text.clone(), window, cx)
            });
        input.text.label = self.label;
        if self.compact {
            input.text.options.align = TextAlign::Right;
        }
        input.text.options.on_focus = Some({
            let field = field.clone();
            Rc::new(move |focused, window, cx| {
                if !focused {
                    field.commit(window, cx);
                }
            })
        });
        input.text.on_key = Some({
            let field = field.clone();
            Rc::new(move |event, window, cx| {
                match event.keystroke.key.as_str() {
                    "enter" => field.commit(window, cx),
                    "escape" => field.cancel(window, cx),
                    _ => return false,
                }
                true
            })
        });

        let mut group = InputGroup::new((self.id.clone(), "group"))
            .size(self.size)
            .invalid(error.is_some())
            .disabled(self.disabled)
            .when(self.compact, |g| g.h(px(28.0)));
        group.border = foreign.then(|| t.primary.color(0.5));
        group.description = error
            .clone()
            .or(hint.as_ref().map(|(_, says)| says.clone()));
        group.auto_focus =
            edit.update(cx, |edit, _| std::mem::take(&mut edit.fresh)) && self.auto_focus;
        let switch = if self.disabled || self.start.is_some() {
            None
        } else {
            field.currencies((self.id.clone(), "currencies").into(), window, cx)
        };
        let symbol = currency_symbol(&edit.read(cx).currency, &field.locale);
        let group = group
            .child(
                self.start
                    .or(switch)
                    .unwrap_or_else(|| InputGroupAddon::new().child(symbol).into_any_element()),
            )
            .child(input)
            .children(self.end);
        let mut root = div().id(self.id.clone()).flex().flex_col().gap(px(4.0));
        root.style().refine(&self.style);
        root.child(group)
            .when_some(error, |root, error| {
                root.child(
                    div()
                        .id((self.id, "error"))
                        .role(Role::Alert)
                        .aria_label(error.clone())
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text(TextSize::Xs)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.destructive.color(1.0))
                        .child(Icon::new(IconName::ExclamationTriangleMicro).size(px(14.0)))
                        .child(error),
                )
            })
            .children(hint.map(|(line, _)| line))
    }
}

#[cfg(test)]
mod tests {
    use super::rounded;

    #[test]
    fn rates_show_as_many_places_as_tell_them_apart() {
        assert_eq!(rounded(172.604), "172.60");
        assert_eq!(rounded(80.0), "80.0000");
        assert_eq!(rounded(0.0123456), "0.01235");
        assert_eq!(rounded(0.5), "0.5000");
    }
}
