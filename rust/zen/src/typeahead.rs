//! Type to jump, as in a native list.

use std::time::{Duration, Instant};

use gpui::KeyDownEvent;

use crate::fold::fold;

/// What's been typed at a list: keys within 700ms of each other search together.
#[derive(Default)]
pub(crate) struct Typeahead {
    text: String,
    at: Option<Instant>,
}

impl Typeahead {
    /// Where a key goes in `labels` from `current`: `Some` of the one to move to (or `current`,
    /// when nothing matches), or None when the key isn't typing, so it's yours. Space is typing
    /// only while a search goes on.
    pub fn key(
        &mut self,
        event: &KeyDownEvent,
        labels: &[impl AsRef<str>],
        current: Option<usize>,
        locale: &str,
    ) -> Option<Option<usize>> {
        let keys = event.keystroke.modifiers;
        let typed = event.keystroke.key_char.as_deref()?;
        let going = !self.text.is_empty()
            && self
                .at
                .is_some_and(|at| at.elapsed() < Duration::from_millis(700));
        if keys.control
            || keys.platform
            || keys.alt
            || typed.chars().count() != 1
            || typed.chars().all(char::is_control)
            || typed == " " && !going
        {
            return None;
        }
        if !going {
            self.text.clear();
        }
        self.text.push_str(typed);
        self.at = Some(Instant::now());
        Some(find(&self.text, labels, current, locale).or(current))
    }
}

/// A letter, or the same one again, moves on to the next label starting with it; more letters may
/// stay on the current label.
fn find(
    text: &str,
    labels: &[impl AsRef<str>],
    current: Option<usize>,
    locale: &str,
) -> Option<usize> {
    let typed = fold(text, locale);
    let first = typed.chars().next()?;
    let again = typed.chars().all(|c| c == first);
    let prefix = if again { first.to_string() } else { typed };
    let start = match current {
        Some(current) if again => current + 1,
        current => current.unwrap_or(0),
    };
    (0..labels.len())
        .map(|n| (start + n) % labels.len())
        .find(|i| fold(labels[*i].as_ref().trim_start(), locale).starts_with(&prefix))
}

#[cfg(test)]
mod tests {
    use super::find;

    #[test]
    fn a_letter_again_moves_on_and_more_letters_narrow() {
        let labels = ["Edit", "Export", "Éclair", "Delete"];
        let find = |text, current| find(text, &labels, current, "en");
        assert_eq!(find("e", None), Some(0));
        assert_eq!(find("e", Some(0)), Some(1));
        assert_eq!(find("ee", Some(1)), Some(2));
        assert_eq!(find("ex", Some(0)), Some(1));
        assert_eq!(find("de", Some(0)), Some(3));
        assert_eq!(find("z", Some(0)), None);
    }
}
