//! MoneyInput typed in as a person does.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::*;
use gpui::{ParentElement, Styled, Task, TestAppContext, VisualTestContext, div, px};
use zen::{
    intl::{Date, ForeignAmount, Money, RateTable},
    *,
};

#[derive(Default)]
struct Heard {
    values: RefCell<Vec<Option<Money>>>,
    commits: RefCell<Vec<Option<Money>>>,
    foreign: RefCell<Vec<Option<ForeignAmount>>>,
    cancels: RefCell<usize>,
}

fn money<'a>(
    cx: &'a mut TestAppContext,
    heard: &Rc<Heard>,
    look: impl Fn(MoneyInput) -> MoneyInput + 'static,
) -> &'a mut VisualTestContext {
    let heard = heard.clone();
    stage(cx, move || {
        let (v, c, x) = (heard.clone(), heard.clone(), heard.clone());
        div().w(px(288.0)).child(look(
            MoneyInput::new("m", "inr")
                .locale("en-IN")
                .on_change(move |a, _, _| v.values.borrow_mut().push(a))
                .on_commit(move |a, _, _| c.commits.borrow_mut().push(a))
                .on_cancel(move |_, _| *x.cancels.borrow_mut() += 1),
        ))
    })
}

fn retype(cx: &mut VisualTestContext, text: &str) {
    press(cx, "ctrl-a");
    if text.is_empty() {
        press(cx, "backspace");
    }
    cx.simulate_input(text);
}

fn last<T: Clone>(log: &RefCell<Vec<T>>) -> Option<T> {
    log.borrow().last().cloned()
}

#[gpui::test]
fn amounts_commit_on_enter_and_escape_goes_back(cx: &mut TestAppContext) {
    let heard = Rc::new(Heard::default());
    let cx = money(cx, &heard, |m| m.default_value(100_000));
    press(cx, "tab");
    retype(cx, "1200 + 450.50 - 1k");
    assert_eq!(last(&heard.values), Some(Some(65_050)));
    press(cx, "enter");
    assert_eq!(*heard.commits.borrow(), [Some(65_050)]);
    // Enter again, with nothing changed, commits nothing.
    press(cx, "enter");
    retype(cx, "999");
    press(cx, "escape");
    assert_eq!(last(&heard.values), Some(Some(65_050)));
    assert_eq!(
        (*heard.cancels.borrow(), heard.commits.borrow().len()),
        (1, 1)
    );
    // What it shows is tidied: more typed at its end carries on from it.
    press(cx, "end");
    cx.simulate_input("+1");
    assert_eq!(last(&heard.values), Some(Some(65_150)));
}

#[gpui::test]
fn what_is_not_an_amount_is_not_committed(cx: &mut TestAppContext) {
    let heard = Rc::new(Heard::default());
    let cx = money(cx, &heard, |m| m);
    press(cx, "tab");
    for text in ["five bananas", "-50", ""] {
        retype(cx, text);
        assert_eq!(last(&heard.values), Some(None));
        press(cx, "tab");
        press(cx, "shift-tab");
    }
    assert!(heard.commits.borrow().is_empty());
    retype(cx, "2cr");
    press(cx, "enter");
    assert_eq!(*heard.commits.borrow(), [Some(2_000_000_000)]);
}

fn table() -> RateTable {
    RateTable {
        base: "EUR".into(),
        date: Date::new(2026, 9, 29).unwrap(),
        rates: vec![("INR".into(), 100.0), ("USD".into(), 1.25)],
    }
}

fn converting<'a>(
    cx: &'a mut TestAppContext,
    heard: &Rc<Heard>,
    rates: fn() -> Option<RateTable>,
) -> &'a mut VisualTestContext {
    let originals = heard.clone();
    money(cx, heard, move |m| {
        let originals = originals.clone();
        m.default_value(5000).convert(
            Conversion::new(["GBP", "USD"], move |_, _| Task::ready(rates()))
                .source("ECB")
                .on_foreign(move |a, _, _| originals.foreign.borrow_mut().push(a.cloned())),
        )
    })
}

#[gpui::test]
fn foreign_amounts_are_converted(cx: &mut TestAppContext) {
    let heard = Rc::new(Heard::default());
    let cx = converting(cx, &heard, || Some(table()));
    // The switch, then USD, found by typing; the amount there is read in it.
    press(cx, "tab down u enter");
    cx.run_until_parked();
    assert_eq!(last(&heard.values), Some(Some(400_000)));
    press(cx, "tab");
    retype(cx, "10");
    assert_eq!(last(&heard.values), Some(Some(80_000)));
    press(cx, "enter");
    assert_eq!(*heard.commits.borrow(), [Some(80_000)]);
    let original = last(&heard.foreign).unwrap().unwrap();
    assert_eq!(
        (original.currency.as_str(), original.amount, original.rate),
        ("USD", 1000, 80.0)
    );
    // Back in rupees: typing is an amount in them, and the original's gone.
    retype(cx, "7");
    assert_eq!(last(&heard.values), Some(Some(700)));
    assert_eq!(last(&heard.foreign), Some(None));
    press(cx, "escape");
    assert_eq!(last(&heard.values), Some(Some(80_000)));
    assert_eq!(last(&heard.foreign), Some(Some(original)));
}

#[gpui::test]
fn nothing_is_committed_without_a_rate(cx: &mut TestAppContext) {
    let heard = Rc::new(Heard::default());
    let cx = converting(cx, &heard, || {
        let mut table = table();
        table.rates[1].1 = 0.0;
        Some(table)
    });
    press(cx, "tab down u enter tab");
    retype(cx, "10");
    press(cx, "enter");
    assert_eq!(last(&heard.values), Some(None));
    assert!(heard.commits.borrow().is_empty());
    press(cx, "escape");
    assert_eq!(last(&heard.values), Some(Some(5000)));
}
