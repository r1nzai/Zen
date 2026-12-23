//! A control's states, as CSS's pseudo-classes see them.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, Entity, FocusHandle, KeyDownEvent, KeyboardButton,
    KeyboardClickEvent, SharedString, Window,
};

/// The focus handle a control with `id` keeps from frame to frame, a tab stop, and whether it
/// shows :focus-visible: focused from the keyboard.
pub(crate) fn control_focus(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> (FocusHandle, bool) {
    let handle = window
        .use_keyed_state((id.clone(), "focus"), cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone();
    let visible = handle.is_focused(window) && window.last_input_was_keyboard();
    (handle, visible)
}

/// A value the component keeps itself unless its owner passes one (React's useControllable): the
/// value to show, and the store to write a change into.
pub(crate) fn kept<T: Clone + 'static>(
    id: &ElementId,
    key: &'static str,
    value: Option<T>,
    default: impl FnOnce() -> T,
    window: &mut Window,
    cx: &mut App,
) -> (T, Entity<T>) {
    let store = window.use_keyed_state((id.clone(), key), cx, |_, _| default());
    let shown = value.unwrap_or_else(|| store.read(cx).clone());
    (shown, store)
}

/// Whether a click is a press of the control: anything but Enter, which a native checkbox or
/// radio ignores.
pub(crate) fn pressed(event: &ClickEvent) -> bool {
    !matches!(
        event,
        ClickEvent::Keyboard(KeyboardClickEvent {
            button: KeyboardButton::Enter,
            ..
        })
    )
}

/// The option `delta` steps from `from` in a group, wrapping round and skipping disabled ones,
/// as arrow keys move in a radio group or a tab list.
pub(crate) fn step(from: usize, delta: isize, enabled: &[bool]) -> Option<usize> {
    let n = enabled.len() as isize;
    (1..=n)
        .map(|k| (from as isize + delta * k).rem_euclid(n) as usize)
        .find(|&i| enabled[i])
}

/// The step an arrow key takes along a group: forwards for Down and Right, back for Up and Left.
pub(crate) fn arrow_delta(key: &str) -> Option<isize> {
    match key {
        "down" | "right" => Some(1),
        "up" | "left" => Some(-1),
        _ => None,
    }
}

pub(crate) type OnChoose = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One of a group's options chosen, as native radios are: the group keeps the choice unless given
/// one, Tab reaches only the chosen option (or the first enabled), and the arrow keys move and
/// choose, wrapping and skipping disabled ones.
#[derive(Clone)]
pub(crate) struct OneOf {
    values: Rc<[SharedString]>,
    enabled: Rc<[bool]>,
    handles: Rc<[FocusHandle]>,
    pub chosen: Option<usize>,
    tab_stop: Option<usize>,
    choose: Rc<dyn Fn(usize, &mut Window, &mut App)>,
}

impl OneOf {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &ElementId,
        values: Vec<SharedString>,
        enabled: Vec<bool>,
        value: Option<Option<SharedString>>,
        default: Option<SharedString>,
        on_change: Option<OnChoose>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (value, store) = kept(id, "value", value, || default, window, cx);
        let values: Rc<[SharedString]> = values.into();
        let enabled: Rc<[bool]> = enabled.into();
        let handles: Rc<[FocusHandle]> = values
            .iter()
            .map(|v| {
                window
                    .use_keyed_state((id.clone(), v.clone()), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            })
            .collect();
        let chosen = values.iter().position(|v| Some(v) == value.as_ref());
        let tab_stop = chosen
            .filter(|&i| enabled[i])
            .or_else(|| enabled.iter().position(|&e| e));
        let choose = {
            let values = values.clone();
            Rc::new(move |i: usize, window: &mut Window, cx: &mut App| {
                let v = values[i].clone();
                store.update(cx, |s, _| *s = Some(v.clone()));
                if let Some(handler) = &on_change {
                    handler(&v, window, cx);
                }
                window.refresh();
            })
        };
        Self {
            values,
            enabled,
            handles,
            chosen,
            tab_stop,
            choose,
        }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn enabled(&self, i: usize) -> bool {
        self.enabled[i]
    }

    /// Option `i`'s focus handle, in the tab order only if it's the group's stop.
    pub fn focus(&self, i: usize) -> FocusHandle {
        self.handles[i].clone().tab_stop(self.tab_stop == Some(i))
    }

    /// Chooses option `i` and leaves the keyboard where it is, for a group that isn't a Tab stop.
    pub fn choose(&self, i: usize, window: &mut Window, cx: &mut App) {
        if self.chosen != Some(i) {
            (self.choose)(i, window, cx);
        }
    }

    /// Focuses and chooses option `i`, as a click on it does.
    pub fn pick(&self, i: usize, window: &mut Window, cx: &mut App) {
        self.handles[i].focus(window, cx);
        if self.chosen != Some(i) {
            (self.choose)(i, window, cx);
        }
    }

    /// Moves to and chooses the option an arrow key points at from option `i`.
    pub fn on_key(&self, i: usize, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let Some(delta) = arrow_delta(&event.keystroke.key) else {
            return;
        };
        cx.stop_propagation();
        if let Some(next) = step(i, delta, &self.enabled) {
            self.pick(next, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn steps_wrap_round_and_skip_disabled_options() {
        let enabled = [true, false, true, true];
        assert_eq!(step(0, 1, &enabled), Some(2));
        assert_eq!(step(3, 1, &enabled), Some(0));
        assert_eq!(step(0, -1, &enabled), Some(3));
        assert_eq!(step(2, -1, &enabled), Some(0));
        assert_eq!(step(0, 1, &[true]), Some(0));
        assert_eq!(step(0, 1, &[false, false]), None);
    }
}
