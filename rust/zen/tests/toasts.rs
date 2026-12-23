//! Toasts shown, held, answered and thrown away.

mod common;

use std::time::Duration;

use common::*;
use gpui::{
    Modifiers, MouseButton, ParentElement, TestAppContext, TestBackgroundExecutorExt as _,
    VisualTestContext, div,
};
use zen::*;

fn page(cx: &mut TestAppContext) -> VisualTestContext {
    let mut cx = stage(cx, || {
        div()
            .child(Button::new("b").child("Page"))
            .child(Toaster::new())
    });
    cx.simulate_mouse_move(at(5.0, 200.0), None, Modifiers::default());
    cx.run_until_parked_with_frame();
    cx
}

fn show(cx: &mut VisualTestContext, toast: Toast) -> ToastId {
    let id = cx.update(|window, cx| toast.show(window, cx));
    cx.run_until_parked_with_frame();
    id
}

fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked_with_frame();
}

/// Whether anything is at the bottom right, where the front toast is: its close button.
fn front(cx: &mut VisualTestContext, log: &Log<()>) -> bool {
    log.borrow_mut().clear();
    press(cx, "f8 tab enter");
    let hit = !log.borrow().is_empty();
    log.borrow_mut().clear();
    hit
}

fn with_action(log: &Log<()>) -> Toast {
    let log = log.clone();
    Toast::new("Deleted").action("Undo", move |_, _| log.borrow_mut().push(()))
}

#[gpui::test]
fn a_toast_goes_by_itself(cx: &mut TestAppContext) {
    let taken = log();
    let cx = &mut page(cx);
    // With an action it stays ten seconds.
    show(cx, with_action(&taken));
    wait(cx, 9_900);
    assert!(front(cx, &taken));
    wait(cx, 400);
    show(cx, with_action(&taken).timeout(1000));
    wait(cx, 1100);
    wait(cx, 400);
    assert!(!front(cx, &taken));
}

#[gpui::test]
fn pointing_at_the_deck_holds_it(cx: &mut TestAppContext) {
    let taken = log();
    let cx = &mut page(cx);
    show(cx, with_action(&taken).timeout(1000));
    let size = cx.update(|window, _| window.viewport_size());
    let (x, y) = (f32::from(size.width) - 100.0, f32::from(size.height) - 40.0);
    wait(cx, 600);
    cx.simulate_mouse_move(at(x, y), None, Modifiers::default());
    cx.run_until_parked_with_frame();
    wait(cx, 5000);
    cx.simulate_mouse_move(at(5.0, 5.0), None, Modifiers::default());
    cx.run_until_parked_with_frame();
    // Its time goes on from where it was.
    wait(cx, 300);
    assert!(front(cx, &taken));
}

#[gpui::test]
fn a_swipe_throws_it_away_and_a_nudge_does_not(cx: &mut TestAppContext) {
    let taken = log();
    let cx = &mut page(cx);
    show(cx, with_action(&taken).timeout(0));
    let size = cx.update(|window, _| window.viewport_size());
    let (x, y) = (f32::from(size.width) - 300.0, f32::from(size.height) - 85.0);
    let swipe = |cx: &mut VisualTestContext, by: f32| {
        let none = Modifiers::default();
        cx.simulate_mouse_move(at(x, y), None, none);
        cx.run_until_parked_with_frame();
        cx.simulate_mouse_down(at(x, y), MouseButton::Left, none);
        cx.run_until_parked_with_frame();
        for i in 1..=10 {
            wait(cx, 50);
            let x = x + by * i as f32 / 10.0;
            cx.simulate_mouse_move(at(x, y), MouseButton::Left, none);
            cx.run_until_parked_with_frame();
        }
        cx.simulate_mouse_up(at(x + by, y), MouseButton::Left, none);
        cx.run_until_parked_with_frame();
        cx.simulate_mouse_move(at(5.0, 5.0), None, none);
        cx.run_until_parked_with_frame();
        wait(cx, 400);
    };
    swipe(cx, 40.0);
    swipe(cx, -200.0);
    assert!(front(cx, &taken));
    wait(cx, 400);
    show(cx, with_action(&taken).timeout(0));
    swipe(cx, 80.0);
    assert!(!front(cx, &taken));
}

#[gpui::test]
fn a_toast_can_say_something_else(cx: &mut TestAppContext) {
    let taken = log();
    let cx = &mut page(cx);
    let id = show(cx, Toast::new("Uploading…").timeout(0));
    let next = with_action(&taken).timeout(1000);
    cx.update(|window, cx| next.update(id, window, cx));
    cx.run_until_parked_with_frame();
    wait(cx, 900);
    assert!(front(cx, &taken));
    wait(cx, 400);
    let id = show(cx, with_action(&taken).timeout(0));
    cx.update(|window, cx| Toast::dismiss(id, window, cx));
    wait(cx, 400);
    assert!(!front(cx, &taken));
}

#[gpui::test]
fn toasts_can_be_reached_from_a_dialog(cx: &mut TestAppContext) {
    let (taken, closed) = (log(), log::<()>());
    let c = closed.clone();
    let cx = &mut stage(cx, move || {
        let c = c.clone();
        div()
            .child(
                Dialog::new("d", true, "Edit")
                    .on_open_change(move |_, _, _| c.borrow_mut().push(())),
            )
            .child(Toaster::new())
    });
    show(cx, with_action(&taken).timeout(0));
    // From the dialog's close button on to the toast's buttons, and back around.
    press(cx, "tab enter");
    assert_eq!(taken.borrow().len(), 1);
    assert!(closed.borrow().is_empty());
    wait(cx, 400);
    press(cx, "tab enter");
    assert_eq!(closed.borrow().len(), 1);
}

/// A toast's card by itself, placed by its owner: its children inside, its owner's size.
#[gpui::test]
fn a_toast_card_holds_what_its_owner_puts_in_it(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, Styled as _, px};
    let cx = &mut stage(cx, || {
        div().w(px(300.0)).child(
            ToastCard::new("card")
                .tone(Tone::Negative)
                .element(|el| el.debug_selector(|| "card".into()))
                .p(px(12.0))
                .child(
                    div()
                        .debug_selector(|| "said".into())
                        .w(px(100.0))
                        .h(px(20.0)),
                ),
        )
    });
    let card = cx.debug_bounds("card").expect("drawn");
    let said = cx.debug_bounds("said").expect("drawn");
    assert_eq!(card.size.width, px(300.0));
    // What it holds, its padding and the glass's 1px edge.
    assert_eq!(card.size.height, px(46.0));
    assert!(card.contains(&said.center()));
}

/// A job's bar, filled as far as the job is, and no further than full.
#[gpui::test]
fn a_progress_bar_fills_as_far_as_the_job_is(cx: &mut TestAppContext) {
    use gpui::{InteractiveElement as _, Styled as _, px};
    let cx = &mut stage(cx, || {
        div()
            .w(px(200.0))
            .child(
                ProgressBar::new("half", 0.5)
                    .element(|el| el.debug_selector(|| "half".into()))
                    .fill_element(|el| el.debug_selector(|| "half-fill".into())),
            )
            .child(
                ProgressBar::new("over", 3.0)
                    .paused(true)
                    .fill_element(|el| el.debug_selector(|| "over-fill".into())),
            )
    });
    let bar = cx.debug_bounds("half").expect("drawn");
    assert_eq!(bar.size.height, px(4.0));
    assert_eq!(
        cx.debug_bounds("half-fill").expect("drawn").size.width,
        px(100.0)
    );
    assert_eq!(
        cx.debug_bounds("over-fill").expect("drawn").size.width,
        px(200.0)
    );
}
