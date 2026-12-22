//! One area in a theme of its own: a panel, a preview.

use std::mem;

use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, Global, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, TextStyleRefinement, Window, px,
};

use crate::{Theme, ThemeTarget, theme_wave::Themeable};

/// The theme of the area being drawn, when it isn't the page's.
#[derive(Default)]
pub(crate) struct Scope(pub Option<Theme>);

impl Global for Scope {}

/// What `build` makes in its own theme, whatever the page's. A [`ThemeToggle`](crate::ThemeToggle)
/// given its `target` switches it with the water inside it, the page around it as it is.
///
/// It themes only: it draws no background of its own.
pub struct Themed {
    theme: Theme,
    target: Option<ThemeTarget>,
    corner_radii: Corners<Pixels>,
    content: Content,
}

enum Content {
    Build(Option<Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>>),
    Built(AnyElement),
}

impl Themed {
    pub fn new<E: IntoElement>(
        theme: Theme,
        build: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            theme,
            target: None,
            corner_radii: Corners::default(),
            content: Content::Build(Some(Box::new(move |window, cx| {
                build(window, cx).into_any_element()
            }))),
        }
    }

    pub fn target(mut self, target: &ThemeTarget) -> Self {
        self.target = Some(target.clone());
        self
    }

    /// The corners of what's in it, for the water to keep inside.
    pub fn rounded(mut self, radius: impl Into<Pixels>) -> Self {
        self.corner_radii = Corners::all(radius.into());
        self
    }

    fn scoped<R>(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        draw: impl FnOnce(&mut AnyElement, &mut Window, &mut App) -> R,
    ) -> R {
        let outer = mem::replace(&mut cx.default_global::<Scope>().0, Some(self.theme));
        if let Content::Build(build) = &mut self.content {
            let build = build.take().expect("built once");
            self.content = Content::Built(build(window, cx));
        }
        let Content::Built(content) = &mut self.content else {
            unreachable!()
        };
        let text = TextStyleRefinement {
            color: Some(self.theme.tokens.foreground.color(1.0)),
            ..Default::default()
        };
        let drawn = window.with_text_style(Some(text), |window| draw(content, window, cx));
        cx.default_global::<Scope>().0 = outer;
        drawn
    }
}

/// `element` in the theme of the area it was made in, when it's to be drawn after that, on top.
pub(crate) fn keep_theme(element: AnyElement, cx: &App) -> AnyElement {
    match cx.try_global::<Scope>().and_then(|scope| scope.0) {
        Some(theme) => Themed {
            theme,
            target: None,
            corner_radii: Corners::default(),
            content: Content::Built(element),
        }
        .into_any_element(),
        None => element,
    }
}

impl Element for Themed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = self.scoped(window, cx, |content, window, cx| {
            content.request_layout(window, cx)
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(target) = &self.target {
            target.0.set(Some(Themeable {
                area: bounds,
                corner_radii: self.corner_radii.map(|r| {
                    (*r).min(bounds.size.width.min(bounds.size.height) / 2.0)
                        .max(px(0.0))
                }),
                theme: self.theme,
            }));
        }
        self.scoped(window, cx, |content, window, cx| {
            content.prepaint(window, cx)
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.scoped(window, cx, |content, window, cx| content.paint(window, cx));
    }
}
