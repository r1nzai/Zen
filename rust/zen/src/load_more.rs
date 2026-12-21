//! The foot of a list that loads more as it comes into view: Zen's LoadMore.

use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Window, canvas, div, prelude::*, px,
};

use crate::{ActiveLocale, ActiveTheme, Button, ButtonSize, ButtonVariant, Spinner};

type OnLoadMore = Rc<dyn Fn(&mut Window, &mut App)>;

/// Loads the next page when scrolled into view (once per page), or by its button. After a failure
/// it waits for the button. Nothing once there's no more.
#[derive(IntoElement)]
pub struct LoadMore {
    id: ElementId,
    has_more: bool,
    loading: bool,
    failed: bool,
    auto: bool,
    label: Option<SharedString>,
    on_load_more: OnLoadMore,
}

impl LoadMore {
    pub fn new(
        id: impl Into<ElementId>,
        has_more: bool,
        on_load_more: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            has_more,
            loading: false,
            failed: false,
            auto: true,
            label: None,
            on_load_more: Rc::new(on_load_more),
        }
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The last load failed: says so, and the button tries again.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failed = failed;
        self
    }

    /// Whether coming into view loads more, or only the button does.
    pub fn auto(mut self, auto: bool) -> Self {
        self.auto = auto;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for LoadMore {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Whether it has loaded since it last began waiting to come into view.
        let asked = window.use_keyed_state((self.id.clone(), "asked"), cx, |_, _| false);
        let waiting = self.auto && self.has_more && !self.loading && !self.failed;
        if !waiting {
            asked.update(cx, |a, _| *a = false);
        }
        if !self.has_more {
            return div().into_any_element();
        }
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let load = self.on_load_more.clone();
        let probe = canvas(
            move |bounds, window, cx| {
                if waiting && !*asked.read(cx) && bounds.intersects(&window.content_mask().bounds) {
                    asked.update(cx, |a, _| *a = true);
                    window.defer(cx, move |window, cx| load(window, cx));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let click = self.on_load_more;
        let button = Button::new(self.id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .disabled(self.loading)
            .on_click(move |_, window, cx| click(window, cx));
        let button = if self.loading {
            button
                .child(Spinner::new().size(px(14.0)))
                .child(m.loading_more())
        } else if self.failed {
            button.child(m.try_again())
        } else {
            button.child(self.label.unwrap_or_else(|| m.load_more()))
        };
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .py_3()
            .child(probe)
            .when(self.failed && !self.loading, |d| {
                d.child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(t.destructive.color(1.0))
                        .child(m.load_more_failed()),
                )
            })
            .child(button)
            .into_any_element()
    }
}
