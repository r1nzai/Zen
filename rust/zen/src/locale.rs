use std::sync::Arc;

use gpui::{App, Global, SharedString};

use crate::{English, Messages};

/// The language components use: `locale` formats dates, numbers and money and picks month and
/// weekday names and the week's first day (a component's own `locale` still wins); `messages` are
/// the words they show or announce. Without [`set_locale`], "en-US" and English.
#[derive(Clone)]
pub struct Locale {
    pub locale: SharedString,
    pub messages: Arc<dyn Messages>,
}

impl Global for Locale {}

impl Default for Locale {
    fn default() -> Self {
        Self {
            locale: "en-US".into(),
            messages: Arc::new(English),
        }
    }
}

/// Sets the language for every window; `messages` None keeps the words as they are.
pub fn set_locale(
    cx: &mut App,
    locale: impl Into<SharedString>,
    messages: Option<Arc<dyn Messages>>,
) {
    let mut current = cx.try_global::<Locale>().cloned().unwrap_or_default();
    current.locale = locale.into().replace('_', "-").into();
    if let Some(messages) = messages {
        current.messages = messages;
    }
    cx.set_global(current);
}

pub trait ActiveLocale {
    fn locale(&self) -> Locale;
}

impl ActiveLocale for App {
    fn locale(&self) -> Locale {
        self.try_global::<Locale>().cloned().unwrap_or_default()
    }
}
