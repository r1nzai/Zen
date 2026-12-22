use gpui::{
    App, FontWeight, GradientPosition, ImageSource, IntoElement, ObjectFit, RadialExtent,
    RadialShape, RenderOnce, Role, SharedString, StyleRefinement, StyledImage, Window, div, img,
    linear_color_stop, prelude::*, px, radial_gradient,
};

use crate::{ActiveTheme, TextSize, ZenTextExt, css_shadow};

/// A round profile picture; without an image, or if it fails to load, the name's initial on the
/// glowing accent. Size it with the style (36px by default, its text 14px).
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    src: Option<ImageSource>,
    alt: Option<SharedString>,
    style: StyleRefinement,
}

impl Avatar {
    /// `name` (or an email) gives the initial.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            src: None,
            alt: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn src(mut self, src: impl Into<ImageSource>) -> Self {
        self.src = Some(src.into());
        self
    }

    /// Who it shows, for screen readers, where no name is beside it; it's decorative otherwise.
    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }
}

impl Styled for Avatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let initial: SharedString = self
            .name
            .trim()
            .chars()
            .next()
            .map_or("?".into(), |c| c.to_uppercase().collect::<String>())
            .into();
        let mut avatar = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded_full()
            .size(px(36.0))
            .text(TextSize::Sm)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.primary_foreground.color(1.0))
            .bg(radial_gradient(
                RadialShape::CircleTo(RadialExtent::FarthestCorner),
                GradientPosition::fraction(0.3, 0.25),
                &[
                    linear_color_stop(t.glow.color(0.9), 0.0),
                    linear_color_stop(t.primary.color(0.55), 1.0),
                ],
            ))
            .shadow(vec![
                css_shadow(t.tint.color(0.12), 0.0, 0.0, 0.0, 1.0, false),
                css_shadow(
                    t.glow.color(0.9 * t.glow_strength),
                    0.0,
                    0.0,
                    18.0,
                    -6.0,
                    false,
                ),
            ]);
        avatar.style().refine(&self.style);
        // The initial stays under a photo, unseen, so the avatar sits on a line by the initial's
        // baseline either way; it shows in the photo's place if that fails.
        let shown = initial.clone();
        let avatar = avatar
            .child(
                div()
                    .when(self.src.is_some(), |d| d.invisible())
                    .child(initial),
            )
            .children(self.src.map(|src| {
                img(src)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .with_fallback(move || {
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(shown.clone())
                            .into_any_element()
                    })
            }));
        match self.alt {
            Some(alt) => avatar
                .id(alt.clone())
                .role(Role::Image)
                .aria_label(alt)
                .into_any_element(),
            None => avatar.into_any_element(),
        }
    }
}
