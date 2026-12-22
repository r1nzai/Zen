use std::borrow::Cow;

use gpui::{App, Global};

use crate::{Tokens, themed::Scope};

static GEIST: &[u8] =
    include_bytes!("../../../kotlin/zen/src/commonMain/composeResources/font/geist.ttf");

/// Zen's theme: the tokens of the scheme in use.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub tokens: Tokens,
    pub dark: bool,
}

impl Global for Theme {}

impl Theme {
    pub fn dark() -> Self {
        Self {
            tokens: Tokens::dark(),
            dark: true,
        }
    }

    pub fn light() -> Self {
        Self {
            tokens: Tokens::light(),
            dark: false,
        }
    }
}

/// Loads Geist and sets the dark theme. Call once, before opening a window.
pub fn init(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(GEIST)])
        .expect("Geist is a valid font");
    cx.set_global(Theme::dark());
    cx.on_unhandled_key(crate::popup::unhandled_key);
}

/// Changes the theme in every window, at once: see [`theme_wave`](crate::theme_wave) for the water.
pub fn set_theme(cx: &mut App, theme: Theme) {
    cx.set_global(theme);
    cx.skip_transitions();
}

pub trait ActiveTheme {
    /// The theme where this is read: the page's, or a [`Themed`](crate::Themed) area's.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.try_global::<Scope>()
            .and_then(|scope| scope.0.as_ref())
            .unwrap_or_else(|| self.global::<Theme>())
    }
}
