//! A value edited in place, e.g. in a table cell.

use std::{rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, CursorStyle, ElementId, IntoElement, RenderOnce,
    Role, SharedString, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, ZenTextExt, css_shadow, ease,
    interaction::{control_focus, kept},
    styles::{ring, transition},
};

/// Ends the editing.
pub type CloseEditor = Rc<dyn Fn(&mut Window, &mut App)>;
type Editor = Box<dyn FnOnce(CloseEditor, &mut Window, &mut App) -> AnyElement>;
type OnEditingChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Shows a value as a button, and on click (or Enter) swaps in your editor, which calls `close`
/// when it's done (committed or cancelled): a compact MoneyInput, an Input, a Select. A value
/// changed by an edit glows briefly when the editor closes.
#[derive(IntoElement)]
pub struct EditableCell {
    id: ElementId,
    value: SharedString,
    editor: Editor,
    label: Option<SharedString>,
    read_only: bool,
    editing: Option<bool>,
    on_editing_change: Option<OnEditingChange>,
    style: StyleRefinement,
}

impl EditableCell {
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        editor: impl FnOnce(CloseEditor, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            editor: Box::new(move |close, window, cx| editor(close, window, cx).into_any_element()),
            label: None,
            read_only: false,
            editing: None,
            on_editing_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The value's name for assistive technology, e.g. "Rent, Oct 2026: ₹18,500".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows the value without making it editable.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Whether it's being edited, when you keep that.
    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = Some(editing);
        self
    }

    pub fn on_editing_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_editing_change = Some(Rc::new(f));
        self
    }
}

impl gpui::Styled for EditableCell {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct Edit {
    before: Option<SharedString>,
    /// How many edits have changed the value: which glow this is.
    changes: usize,
}

impl RenderOnce for EditableCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        if self.read_only {
            let mut cell = div()
                .px(px(4.0))
                .text_right()
                .tabular_nums()
                .child(self.value);
            cell.style().refine(&self.style);
            return cell.into_any_element();
        }
        let (editing, store) = kept(&self.id, "editing", self.editing, || false, window, cx);
        let edit = window.use_keyed_state((self.id.clone(), "edit"), cx, |_, _| Edit::default());
        let heard = self.on_editing_change;
        let set: Rc<dyn Fn(bool, &mut Window, &mut App)> = Rc::new(move |editing, window, cx| {
            store.update(cx, |e, _| *e = editing);
            if let Some(heard) = &heard {
                heard(editing, window, cx);
            }
            window.refresh();
        });
        if editing {
            let close = Rc::new(move |window: &mut Window, cx: &mut App| set(false, window, cx));
            return (self.editor)(close, window, cx);
        }
        let value = self.value.clone();
        let changes = edit.update(cx, |edit, _| {
            if edit.before.take().is_some_and(|before| before != value) {
                edit.changes += 1;
            }
            edit.changes
        });
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let hover = t.primary.color(0.1);
        let radius = px(t.radius - 2.0);
        let glow = (changes > 0 && !cx.reduce_motion()).then(|| {
            div().absolute().inset_0().rounded(radius).with_animation(
                (self.id.clone(), format!("changed-{changes}")),
                Animation::new(Duration::from_secs(1)).with_easing(ease::out_soft()),
                move |glow, p| {
                    glow.bg(t.primary.color(0.22 * (1.0 - p)))
                        .shadow(vec![css_shadow(
                            t.glow.color(0.45 * t.glow_k() * (1.0 - p)),
                            0.0,
                            0.0,
                            14.0 * (1.0 - p),
                            0.0,
                            false,
                        )])
                },
            )
        });
        let mut cell = div()
            .id(self.id)
            .relative()
            .w_full()
            .rounded(radius)
            .px(px(6.0))
            .py(px(2.0))
            .text_right()
            .tabular_nums()
            .hover(move |s| s.bg(hover))
            .shadow(focus_visible.then(|| ring(&t)).into_iter().collect());
        cell.style().refine(&self.style);
        transition(cell, 150)
            .role(Role::Button)
            .when_some(self.label, |c, label| {
                c.aria_label(format!("{label}. Edit"))
            })
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .children(glow)
            .child(self.value)
            .on_click(move |_, window, cx| {
                edit.update(cx, |edit, _| edit.before = Some(value.clone()));
                set(true, window, cx);
            })
            .into_any_element()
    }
}
