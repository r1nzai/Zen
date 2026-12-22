//! "On this page": links to a scrolled page's sections.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Instant,
};

use gpui::{
    App, CursorStyle, ElementId, FocusHandle, IntoElement, Pixels, RenderOnce, Role, ScrollHandle,
    SharedString, StyleRefinement, Window, canvas, div, point, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, TextSize, ZenTextExt, ease,
    interaction::control_focus,
    styles::{ring, transition},
};

/// How much of the view a heading counts as being read in, from its top.
const READ: f32 = 0.35;

/// Where a scrolled page's sections are, for a TableOfContents to follow. Keep one with the
/// page, and put [`Self::section`] in each heading.
#[derive(Clone)]
pub struct Contents(Rc<Inner>);

struct Inner {
    scroll: ScrollHandle,
    sections: RefCell<HashMap<SharedString, Section>>,
    current: RefCell<Option<SharedString>>,
    going: Cell<Option<Going>>,
}

struct Section {
    /// Its heading's edges, from the top of what's scrolled.
    top: Pixels,
    bottom: Pixels,
    focus: FocusHandle,
}

#[derive(Clone, Copy)]
struct Going {
    from: Pixels,
    to: Pixels,
    start: Instant,
}

impl Contents {
    /// For a page scrolled by `scroll`: see [`ScrollArea::track_scroll`](crate::ScrollArea).
    pub fn new(scroll: &ScrollHandle) -> Self {
        Self(Rc::new(Inner {
            scroll: scroll.clone(),
            sections: RefCell::default(),
            current: RefCell::default(),
            going: Cell::default(),
        }))
    }

    /// Marks the section called `id`: put it in its heading, which has to be `relative()`.
    pub fn section(&self, id: impl Into<SharedString>) -> impl IntoElement {
        Mark {
            contents: self.clone(),
            id: id.into(),
        }
    }

    /// The section being read: the first in the top part of the view, else the last that was.
    fn current(&self, items: &[ContentsItem]) -> Option<SharedString> {
        let inner = &self.0;
        let height = inner.scroll.bounds().size.height;
        let past = -inner.scroll.offset().y;
        let sections = inner.sections.borrow();
        let reading = items.iter().find(|item| {
            sections.get(&item.id).is_some_and(|section| {
                height > px(0.0)
                    && section.bottom > px(0.0)
                    && section.bottom >= past
                    && section.top <= past + height * READ
            })
        });
        let mut current = inner.current.borrow_mut();
        if let Some(item) = reading {
            *current = Some(item.id.clone());
        }
        current.clone()
    }

    /// Scrolls to a section, as a browser does smoothly, and moves the focus there, for the
    /// keyboard to carry on from.
    pub fn go_to(&self, id: &str, window: &mut Window, cx: &mut App) {
        let inner = &self.0;
        let Some((top, focus)) = inner
            .sections
            .borrow()
            .get(id)
            .map(|section| (section.top, section.focus.clone()))
        else {
            return;
        };
        let (from, most) = (-inner.scroll.offset().y, inner.scroll.max_offset().y);
        let to = top.min(most).max(px(0.0));
        focus.focus(window, cx);
        if cx.reduce_motion() {
            inner.scroll.set_offset(point(inner.scroll.offset().x, -to));
        } else {
            let start = cx.background_executor().now();
            inner.going.set(Some(Going { from, to, start }));
        }
        window.refresh();
    }

    fn step(&self, window: &mut Window, cx: &App) {
        let Some(going) = self.0.going.get() else {
            return;
        };
        let now = cx.background_executor().now();
        // Chrome's: a duration that grows with the square root of the distance.
        let distance = f32::from(going.to - going.from).abs();
        let t = now.saturating_duration_since(going.start).as_secs_f32()
            / (distance.sqrt() / 60.0).max(0.001);
        let at = going.from + (going.to - going.from) * ease::css_in_out()(t.min(1.0));
        let scroll = &self.0.scroll;
        scroll.set_offset(point(scroll.offset().x, -at));
        if t < 1.0 {
            window.request_animation_frame();
        } else {
            self.0.going.set(None);
        }
    }
}

#[derive(IntoElement)]
struct Mark {
    contents: Contents,
    id: SharedString,
}

impl RenderOnce for Mark {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { contents, id } = self;
        let focus = contents
            .0
            .sections
            .borrow_mut()
            .entry(id.clone())
            .or_insert_with(|| Section {
                top: px(0.0),
                bottom: px(0.0),
                focus: cx.focus_handle(),
            })
            .focus
            .clone();
        let measure = canvas(
            move |bounds, _, _| {
                let inner = &contents.0;
                let origin = inner.scroll.bounds().top() + inner.scroll.offset().y;
                if let Some(section) = inner.sections.borrow_mut().get_mut(&id) {
                    section.top = bounds.top() - origin;
                    section.bottom = bounds.bottom() - origin;
                }
            },
            |_, _, _, _| {},
        );
        div()
            .absolute()
            .inset_0()
            .track_focus(&focus)
            .child(measure.size_full())
    }
}

/// An entry in a TableOfContents.
#[derive(Clone, Debug)]
pub struct ContentsItem {
    id: SharedString,
    label: SharedString,
    nested: bool,
}

impl ContentsItem {
    /// `id` is the section's: see [`Contents::section`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            nested: false,
        }
    }

    /// Indents it, under the one before.
    pub fn nested(mut self) -> Self {
        self.nested = true;
        self
    }
}

/// Links to a page's headings, highlighting the section being read. Put it beside what scrolls,
/// not in it.
#[derive(IntoElement)]
pub struct TableOfContents {
    id: ElementId,
    contents: Contents,
    items: Vec<ContentsItem>,
    title: Option<SharedString>,
    style: StyleRefinement,
}

impl TableOfContents {
    pub fn new(
        id: impl Into<ElementId>,
        contents: &Contents,
        items: impl IntoIterator<Item = ContentsItem>,
    ) -> Self {
        Self {
            id: id.into(),
            contents: contents.clone(),
            items: items.into_iter().collect(),
            title: None,
            style: StyleRefinement::default(),
        }
    }

    /// Shown above the list, "On this page" otherwise. Empty: no heading (e.g. under a trigger
    /// that says it).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl gpui::Styled for TableOfContents {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TableOfContents {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        self.contents.step(window, cx);
        let current = self.contents.current(&self.items);
        // The page around may measure, or scroll, after this is drawn.
        let (contents, items, shown) = (self.contents.clone(), self.items.clone(), current.clone());
        window.on_next_frame(move |window, _| {
            if contents.current(&items) != shown {
                window.refresh();
            }
        });
        let title = self.title.unwrap_or_else(|| m.on_this_page());
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));
        let links: Vec<_> = self
            .items
            .into_iter()
            .map(|item| {
                let link = ElementId::from((self.id.clone(), item.id.clone()));
                let (focus, focus_visible) = control_focus(&link, window, cx);
                let active = current.as_ref() == Some(&item.id);
                let contents = self.contents.clone();
                let at = item.id;
                let link = div()
                    .id(link)
                    .border_l_1()
                    .border_color(if active {
                        t.primary.color(1.0)
                    } else {
                        gpui::transparent_black()
                    })
                    .pl(px(12.0))
                    .text_color(if active { foreground } else { muted })
                    .hover(move |s| s.text_color(foreground))
                    .shadow(focus_visible.then(|| ring(&t)).into_iter().collect());
                div()
                    .ml(px(-1.0))
                    .when(item.nested, |li| li.pl(px(12.0)))
                    .child(
                        transition(link, 150)
                            .role(Role::Link)
                            .when(active, |l| l.aria_current(true))
                            .track_focus(&focus)
                            .cursor(CursorStyle::PointingHand)
                            .child(item.label)
                            .on_click(move |_, window, cx| contents.go_to(&at, window, cx)),
                    )
            })
            .collect();
        let mut nav = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .when(links.is_empty(), |nav| nav.hidden());
        nav.style().refine(&self.style);
        nav.id(self.id)
            .role(Role::Navigation)
            .aria_label(if title.is_empty() {
                m.on_this_page()
            } else {
                title.clone()
            })
            .when(!title.is_empty(), |nav| {
                nav.child(
                    div()
                        .text(TextSize::Xs2)
                        .tracking_widest()
                        .text_color(muted)
                        .child(SharedString::from(title.to_uppercase())),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .border_l_1()
                    .border_color(t.tint.color(0.07))
                    .text(TextSize::Sm)
                    .children(links),
            )
    }
}
