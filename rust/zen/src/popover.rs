use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Window, div, prelude::*,
};

use crate::{
    ActiveTheme, Align, Button, PopupTrigger, Side,
    popup::{Anchored, Kind, OnOpen, Panel, Placement, Popup, PopupMotion, PopupWidth, popup_look},
};

/// A panel that opens from a button: a small form, a profile card, settings. Clicks outside and
/// Escape close it, and focus returns to the button; Tab goes from the button into it. Its
/// children are the panel's, which is styled as any element (`p_4()`, a width). It opens and
/// closes on its own, or follows `open` (with `on_open_change` to hear the user close it). For a
/// hint on hover or focus, use Tooltip; for a list of actions, Menu.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<Box<dyn FnOnce(bool, OnToggle) -> AnyElement>>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpen>,
    align: Align,
    offset: f32,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    content: Option<Content>,
}

type Content = Box<dyn FnOnce(&mut Window, &mut App) -> Vec<AnyElement>>;

pub(crate) type OnToggle = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            open: None,
            default_open: false,
            on_open_change: None,
            align: Align::Center,
            offset: 5.0,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
            content: None,
        }
    }

    /// What's in it, built only while it shows.
    pub(crate) fn content(
        mut self,
        content: impl FnOnce(&mut Window, &mut App) -> Vec<AnyElement> + 'static,
    ) -> Self {
        self.content = Some(Box::new(content));
        self
    }

    /// The button that opens and closes it.
    pub fn trigger(mut self, trigger: impl PopupTrigger) -> Self {
        self.trigger = Some(Box::new(move |open, toggle| {
            trigger
                .opens(open, move |event, window, cx| toggle(event, window, cx))
                .into_any_element()
        }));
        self
    }

    /// Opens or closes it from your state; leave it out to let the trigger do it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Every open and close: the trigger, clicks outside, Escape, PopoverClose.
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    /// Centred on the trigger (the default), or lined up with its start or end edge.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The gap from the trigger, in pixels.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// Its name for assistive technology, when it holds a form.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl gpui::Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let popup = Popup::of(&self.id, Kind::Auto, self.on_open_change, window, cx);
        Popup::follow(&popup, &self.id, self.open, self.default_open, window, cx);
        let toggle = popup.clone();
        let trigger = self.trigger.map(|trigger| {
            trigger(
                popup.read(cx).is_open(),
                Rc::new(move |_, window, cx| Popup::toggle(&toggle, window, cx)),
            )
        });
        let place = Placement {
            side: Side::Below,
            align: self.align,
            offset: self.offset,
            width: PopupWidth::AtLeast,
            level: 0.0,
            edge: 0.0,
        };
        let (id, label, style) = (self.id.clone(), self.label, self.style);
        let (mut children, content) = (self.children, self.content);
        Anchored::new(
            self.id,
            popup,
            place,
            PopupMotion::Grow,
            trigger.unwrap_or_else(|| div().into_any_element()),
            move |window, cx| {
                if let Some(content) = content {
                    children.extend(content(window, cx));
                }
                let mut shell = popup_look(div().id((id, "panel")), cx.theme())
                    .role(Role::Dialog)
                    .when_some(label, |p, label| p.aria_label(label));
                shell.style().refine(&style);
                Panel {
                    shell,
                    children,
                    rows: true,
                }
            },
        )
    }
}

/// A button that closes the popover it's in, after its own `on_click`.
#[derive(IntoElement)]
pub struct PopoverClose(Button);

impl PopoverClose {
    pub fn new(button: Button) -> Self {
        Self(button)
    }
}

impl RenderOnce for PopoverClose {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let popup = Popup::around();
        self.0.on_click(move |_, window, cx| {
            if let Some(popup) = &popup {
                Popup::set_open(popup, false, window, cx);
            }
        })
    }
}
