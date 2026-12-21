//! A control's states, as CSS's pseudo-classes see them.

use gpui::{App, ElementId, FocusHandle, Window};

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
