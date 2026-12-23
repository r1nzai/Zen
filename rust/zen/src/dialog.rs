use std::rc::Rc;

use gpui::{
    AnyElement, App, Corners, CursorStyle, Div, Edges, ElementId, FocusHandle, FontWeight,
    IntoElement, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, Stateful,
    StyleRefinement, Styled, Task, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Button, ButtonTone, ButtonVariant, GlassExt, Icon, IconName,
    TextSize, Theme, ZenTextExt,
    interaction::control_focus,
    macros::styled_parent,
    options::scroller,
    pointer::edge_light_layer,
    popup::{Modal, ModalPlace, OnOpen, Popup},
    styles::{ring, transition},
};

/// Which edge of the window a sheet slides in from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetSide {
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    #[default]
    Md,
    /// For dialogs holding a whole tool rather than a short form.
    Lg,
}

/// A dialog over the page, which is dimmed and out of reach until it closes: the focus goes to
/// what's first in it and back after, and Tab stays in it. Escape, the close button and a click
/// outside ask to close it: `open` is yours to change, from `on_open_change`. It grows out of
/// what opened it. With `side`, it's a sheet that slides in from that edge. Put it anywhere: it
/// takes no room in the page. Its children go under its title; style it as any element (a width).
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    on_open_change: Option<OnOpen>,
    title: SharedString,
    description: Option<SharedString>,
    dismissible: bool,
    initial_focus: Option<FocusHandle>,
    size: DialogSize,
    side: Option<SheetSide>,
    pub(crate) alert: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

styled_parent!(Dialog);

impl Dialog {
    pub fn new(id: impl Into<ElementId>, open: bool, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open,
            on_open_change: None,
            title: title.into(),
            description: None,
            dismissible: true,
            initial_focus: None,
            size: DialogSize::Md,
            side: None,
            alert: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Asked to close (Escape, the close button, a click outside, DialogClose): set `open` from it.
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Off for what must be finished: no Escape, click outside or close button.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// It asks before something that can't be undone: read as an alert dialog, as ConfirmDialog
    /// is.
    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }

    /// What gets the focus as it opens, in place of what's first in it.
    pub fn initial_focus(mut self, handle: &FocusHandle) -> Self {
        self.initial_focus = Some(handle.clone());
        self
    }

    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Slides in from this edge as a sheet, instead of appearing in the middle.
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = Some(side);
        self
    }
}

/// A modal panel's look, but for its corners: its glass is nearly opaque, over the scrim.
pub(crate) fn modal_look<E: Styled>(element: E, theme: &Theme) -> E {
    let t = &theme.tokens;
    // The glass gradient (0.82 to 0.7) over the card's own colour at 0.9.
    element
        .glass(theme)
        .glass_blur()
        .bg(linear_gradient(
            180.0,
            linear_color_stop(t.card.color(0.982), 0.0),
            linear_color_stop(t.card.color(0.97), 1.0),
        ))
        .text_color(t.card_foreground.color(1.0))
}

/// The pointer's light along a modal's border, over what's in it.
pub(crate) fn modal_light(corners: Corners<Pixels>) -> impl IntoElement {
    edge_light_layer(corners, Edges::all(px(1.0)))
        .absolute()
        .inset_0()
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let place = match self.side {
            None => ModalPlace::Center,
            Some(SheetSide::Bottom) => ModalPlace::Bottom,
            Some(SheetSide::Left) => ModalPlace::Left,
            Some(SheetSide::Right) => ModalPlace::Right,
        };
        let (id, on_open_change) = (self.id.clone(), self.on_open_change.clone());
        let (open, dismissible) = (self.open, self.dismissible);
        let initial_focus = self.initial_focus.clone();
        Modal::new(
            &id,
            open,
            place,
            dismissible,
            on_open_change,
            window,
            cx,
            move |view, window, cx| self.panel(view, Close::Modal, window, cx),
        )
        .initial_focus(initial_focus)
    }
}

/// What a dialog's close button closes: the modal around it, or what its owner runs.
#[derive(Clone)]
enum Close {
    Modal,
    Run(OnClose),
}

type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

impl Dialog {
    fn panel(
        self,
        view: gpui::Size<Pixels>,
        close: Close,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let in_place = matches!(close, Close::Run(_));
        let t = cx.theme().tokens;
        let (id, side, none) = (self.id, self.side, px(0.0));
        let (xl, big) = (px(t.radius + 2.0), px(t.radius + 6.0));
        let corners = match side {
            None => Corners::all(xl),
            Some(SheetSide::Bottom) => Corners {
                top_left: big,
                top_right: big,
                ..Corners::all(none)
            },
            Some(SheetSide::Right) => Corners {
                top_left: big,
                bottom_left: big,
                ..Corners::all(none)
            },
            Some(SheetSide::Left) => Corners {
                top_right: big,
                bottom_right: big,
                ..Corners::all(none)
            },
        };
        let shell = modal_look(div().id((id.clone(), "panel")), cx.theme())
            .role(if self.alert {
                Role::AlertDialog
            } else {
                Role::Dialog
            })
            .aria_modal(true)
            .aria_label(self.title.clone())
            .when_some(self.description.clone(), |d, said| d.aria_description(said))
            .relative()
            .flex()
            .flex_col()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_br(corners.bottom_right)
            .rounded_bl(corners.bottom_left);
        let tall = match side {
            // Drawn in place, it is the window, which its owner sizes to it.
            None if in_place => view.height,
            None => view.height - px(32.0),
            Some(SheetSide::Bottom) => view.height * 0.85,
            Some(_) => view.height,
        };
        let mut shell = match side {
            None if in_place => shell.w_full(),
            None => shell.max_w(view.width - px(32.0)).w(match self.size {
                DialogSize::Md => px(448.0),
                DialogSize::Lg => px(960.0),
            }),
            Some(SheetSide::Bottom) => shell.w(view.width).max_w(px(672.0)),
            Some(_) => shell
                .w(px(384.0))
                .max_w(view.width - px(40.0))
                .h(view.height),
        }
        .max_h(tall);
        shell.style().refine(&self.style);

        let header = div()
            .flex()
            .flex_none()
            .flex_col()
            .gap(px(8.0))
            .when(self.dismissible, |d| d.pr(px(32.0)))
            .child(
                div()
                    .text(TextSize::Lg)
                    .font_weight(FontWeight::SEMIBOLD)
                    .tracking_tight()
                    .child(self.title),
            )
            .children(self.description.map(|description| {
                div()
                    .text(TextSize::Sm)
                    .text_color(t.muted_foreground.color(1.0))
                    .child(description)
            }));
        let handle = window
            .use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let children = self.children;
        // Its border is outside its content's height, as in CSS.
        let inner = tall - px(2.0);
        let content = scroller(
            &id,
            &handle,
            inner.into(),
            |view| {
                view.gap(px(16.0))
                    .p(px(24.0))
                    .when(side == Some(SheetSide::Bottom), |view| {
                        // Its grip: says it came up from the edge.
                        let grip = div()
                            .mx_auto()
                            .h(px(4.0))
                            .w(px(40.0))
                            .flex_none()
                            .rounded_full()
                            .bg(t.tint.color(0.2));
                        view.pt(px(12.0)).child(grip)
                    })
                    .child(header)
                    .children(children)
            },
            window,
            cx,
        );
        shell
            .child(content)
            .child(modal_light(corners))
            .when(self.dismissible, |shell| {
                shell.child(close_button(
                    &id,
                    side == Some(SheetSide::Bottom),
                    close,
                    window,
                    cx,
                ))
            })
    }
}

fn close_button(
    id: &ElementId,
    under_grip: bool,
    close: Close,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let id = ElementId::from((id.clone(), "close"));
    let t = cx.theme().tokens;
    let (focus, visible) = control_focus(&id, window, cx);
    let (lit, foreground) = (t.tint.color(0.07), t.foreground.color(1.0));
    let modal = Modal::around(cx);
    transition(div().id(id), 150)
        .role(Role::Button)
        .aria_label(cx.locale().messages.close())
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .absolute()
        .right(px(16.0))
        .top(px(if under_grip { 30.0 } else { 22.0 }))
        .size(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(t.radius))
        .text_color(t.muted_foreground.color(1.0))
        .hover(move |s| s.bg(lit).text_color(foreground))
        .shadow(visible.then(|| ring(&t)).into_iter().collect())
        .child(Icon::new(IconName::XMarkMicro).size(px(16.0)))
        .on_click(move |_, window, cx| match &close {
            Close::Run(close) => close(window, cx),
            Close::Modal => {
                if let Some(modal) = &modal {
                    Popup::set_open(modal, false, window, cx);
                }
            }
        })
}

/// A dialog's card drawn in place, with no page under it: for a dialog in a window of its own,
/// which its owner opens, sizes to the card ([`DialogSize`] gives its width) and closes. It
/// looks and reads as a Dialog: its title and description, its children under them, and the
/// close button, which runs `on_close`, as Escape does.
#[derive(IntoElement)]
pub struct DialogPanel {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    dismissible: bool,
    alert: bool,
    on_close: Option<OnClose>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

styled_parent!(DialogPanel);

impl DialogPanel {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            dismissible: true,
            alert: false,
            on_close: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Off for what must be finished: no Escape and no close button.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Read as an alert: a question that wants an answer, as ConfirmDialog's.
    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }

    /// Asked to close: the close button or Escape.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DialogPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_close: OnClose = self.on_close.unwrap_or_else(|| Rc::new(|_, _| {}));
        let dismissible = self.dismissible;
        let escape = on_close.clone();
        let dialog = Dialog {
            id: self.id,
            open: true,
            on_open_change: None,
            title: self.title,
            description: self.description,
            dismissible,
            initial_focus: None,
            size: DialogSize::Md,
            side: None,
            alert: self.alert,
            style: self.style,
            children: self.children,
        };
        dialog
            .panel(
                window.viewport_size(),
                Close::Run(on_close),
                window,
                cx,
            )
            .size_full()
            .when(dismissible, |panel| {
                panel.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        escape(window, cx);
                    }
                })
            })
    }
}

/// The row of actions at the end of a dialog, lined up at its end.
#[derive(IntoElement, Default)]
pub struct DialogFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogFooter {
    pub fn new() -> Self {
        Self::default()
    }
}

styled_parent!(DialogFooter);

impl RenderOnce for DialogFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut row = div().flex().flex_none().justify_end().gap(px(8.0));
        row.style().refine(&self.style);
        row.children(self.children)
    }
}

/// A button that asks the dialog it's in to close, after its own `on_click`.
#[derive(IntoElement)]
pub struct DialogClose(Button);

impl DialogClose {
    pub fn new(button: Button) -> Self {
        Self(button)
    }
}

impl RenderOnce for DialogClose {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let modal = Modal::around(cx);
        self.0.on_click(move |_, window, cx| {
            if let Some(modal) = &modal {
                Popup::set_open(modal, false, window, cx);
            }
        })
    }
}

type OnConfirm = Rc<dyn Fn(&mut Window, &mut App) -> Option<Task<bool>>>;

/// Asks before what can't be undone. Cancel has the focus, so Enter is the safe choice.
#[derive(IntoElement)]
pub struct ConfirmDialog {
    id: ElementId,
    open: bool,
    on_open_change: Option<OnOpen>,
    title: SharedString,
    description: Option<SharedString>,
    confirm_label: SharedString,
    cancel_label: Option<SharedString>,
    tone: ButtonTone,
    on_confirm: Option<OnConfirm>,
    style: StyleRefinement,
}

impl ConfirmDialog {
    pub fn new(
        id: impl Into<ElementId>,
        open: bool,
        title: impl Into<SharedString>,
        confirm_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            open,
            on_open_change: None,
            title: title.into(),
            description: None,
            confirm_label: confirm_label.into(),
            cancel_label: None,
            tone: ButtonTone::Default,
            on_confirm: None,
            style: StyleRefinement::default(),
        }
    }

    /// Asked to close, once confirmed too: set `open` from it.
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    /// Negative for what destroys: the confirm button is red.
    pub fn tone(mut self, tone: ButtonTone) -> Self {
        self.tone = tone;
        self
    }

    /// Does it, and closes.
    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(move |window, cx| {
            f(window, cx);
            None
        }));
        self
    }

    /// Starts it, and waits: the dialog stays open and busy until the task ends, then closes if it
    /// says true, or stays for another try (say why yourself, with a toast).
    pub fn on_confirm_task(
        mut self,
        f: impl Fn(&mut Window, &mut App) -> Task<bool> + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(move |window, cx| Some(f(window, cx))));
        self
    }
}

impl Styled for ConfirmDialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ConfirmDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let running =
            window.use_keyed_state((self.id.clone(), "running"), cx, |_, _| None::<Task<()>>);
        let confirm_focus = window
            .use_keyed_state((self.id.clone(), "confirm-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let busy = running.read(cx).is_some();
        let cancel = self
            .cancel_label
            .unwrap_or_else(|| cx.locale().messages.cancel());
        let change = self.on_open_change;
        let confirm = {
            let (change, on_confirm) = (change.clone(), self.on_confirm);
            let focus = confirm_focus.clone();
            move |window: &mut Window, cx: &mut App| {
                let close = {
                    let change = change.clone();
                    move |window: &mut Window, cx: &mut App| {
                        if let Some(change) = &change {
                            change(false, window, cx);
                        }
                    }
                };
                let task = on_confirm.as_ref().and_then(|f| f(window, cx));
                let Some(task) = task else {
                    return close(window, cx);
                };
                let (done, focus) = (running.downgrade(), focus.clone());
                let waits = window.spawn(cx, async move |cx| {
                    let went = task.await;
                    cx.update(|window, cx| {
                        let task = done.update(cx, |task, _| task.take()).ok().flatten();
                        if went {
                            close(window, cx);
                        } else {
                            // Busy, it couldn't have the focus.
                            focus.focus(window, cx);
                        }
                        window.refresh();
                        // Dropping it here would stop what's running: this.
                        if let Some(task) = task {
                            task.detach();
                        }
                    })
                    .ok();
                });
                running.update(cx, |task, _| *task = Some(waits));
                window.refresh();
            }
        };
        let mut dialog = Dialog::new(self.id.clone(), self.open, self.title);
        dialog.alert = true;
        dialog.description = self.description;
        dialog.on_open_change = change.filter(|_| !busy);
        dialog.style = StyleRefinement::default().w(px(416.0));
        dialog.style.refine(&self.style);
        dialog.child(
            DialogFooter::new()
                .child(DialogClose::new(
                    Button::new((self.id.clone(), "cancel"))
                        .variant(ButtonVariant::Outline)
                        .disabled(busy)
                        .child(cancel),
                ))
                .child(
                    Button::new((self.id, "confirm"))
                        .tone(self.tone)
                        .loading(busy)
                        .focus_handle(&confirm_focus)
                        .on_click(move |_, window, cx| confirm(window, cx))
                        .child(self.confirm_label),
                ),
        )
    }
}
