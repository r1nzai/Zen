use gpui::{
    App, Hsla, IntoElement, Pixels, RenderOnce, Styled, Transformation, Window, px, radians, svg,
};

use crate::IconName;

/// One of Zen's icons, in the current text colour unless given one. Outline and solid icons are
/// 24px (size-6) by default, the micro set 16px (size-4).
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: Option<Pixels>,
    color: Option<Hsla>,
    turn: f32,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: None,
            color: None,
            turn: 0.0,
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or(self.name.natural_size());
        let icon = svg()
            .data(self.name.svg().as_bytes())
            .size(size)
            .flex_none()
            .with_transformation(Transformation::rotate(radians(self.turn.to_radians())));
        match self.color {
            Some(color) => icon.text_color(color),
            None => icon,
        }
    }
}
