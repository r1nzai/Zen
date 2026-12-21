use std::borrow::Cow;

use gpui::{App, Global};

use crate::Tokens;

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

/// Changes the theme in every window.
pub fn set_theme(cx: &mut App, theme: Theme) {
    cx.set_global(theme);
    cx.refresh_windows();
}

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}
