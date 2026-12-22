use std::borrow::Cow;

use gpui::{
    App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Transformation, Window, px,
    radians, svg,
};

use crate::IconName;

/// One of Zen's icons or the app's own, in the current text colour unless given one. Outline and solid icons are
/// 24px (size-6) by default, the micro set 16px (size-4).
#[derive(Clone, IntoElement)]
pub struct Icon {
    source: Source,
    size: Option<Pixels>,
    color: Option<Hsla>,
    turn: f32,
    stroke: Option<f32>,
}

#[derive(Clone)]
enum Source {
    Zen(IconName),
    Asset(SharedString),
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self::of(Source::Zen(name))
    }

    /// An SVG of the app's own, by its path in the app's `AssetSource`. It's drawn in one colour
    /// whatever its own are, and 24px unless given a size.
    pub fn path(path: impl Into<SharedString>) -> Self {
        Self::of(Source::Asset(path.into()))
    }

    fn of(source: Source) -> Self {
        Self {
            source,
            size: None,
            color: None,
            turn: 0.0,
            stroke: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// How thick an outline icon's lines are, in its own 24px box: 1.5 unless told otherwise. An
    /// app's icon takes it if it's drawn at 1.5 too, as Heroicons are.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke = Some(width);
        self
    }

    /// Turns the icon `degrees` clockwise, as a CSS rotate().
    pub fn turn(mut self, degrees: f32) -> Self {
        self.turn = degrees;
        self
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Icon::new(name)
    }
}

impl IconName {
    /// The icon's own size: 16px for the micro set, 24px for the rest.
    pub fn natural_size(self) -> Pixels {
        if self.svg().contains(r#"viewBox="0 0 16 16""#) {
            px(16.0)
        } else {
            px(24.0)
        }
    }
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let natural = match &self.source {
            Source::Zen(name) => name.natural_size(),
            Source::Asset(_) => px(24.0),
        };
        let restroked = |own: &str| {
            let width = self.stroke?;
            Some(own.replace(
                r#"stroke-width="1.5""#,
                &format!(r#"stroke-width="{width}""#),
            ))
        };
        let icon = match self.source {
            Source::Zen(name) => {
                let own = name.svg();
                let data = restroked(own).map_or(Cow::Borrowed(own), Cow::Owned);
                svg().data(data.as_bytes())
            }
            Source::Asset(path) => {
                let data = self.stroke.and_then(|_| {
                    let own = cx.asset_source().load(&path).ok()??;
                    restroked(std::str::from_utf8(&own).ok()?)
                });
                match data {
                    Some(data) => svg().data(data.as_bytes()),
                    None => svg().path(path),
                }
            }
        };
        let icon = icon
            .size(self.size.unwrap_or(natural))
            .flex_none()
            .with_transformation(Transformation::rotate(radians(self.turn.to_radians())));
        match self.color {
            Some(color) => icon.text_color(color),
            None => icon,
        }
    }
}
