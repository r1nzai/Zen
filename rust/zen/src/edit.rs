//! Text being edited: what it says, what's selected, and how to undo it. No window, no layout.

use std::ops::Range;

use gpui::{next_grapheme_boundary, previous_grapheme_boundary, word_segments};

/// How a run of edits undoes: typing or deleting straight on is one step, as browsers have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EditKind {
    Typing,
    Backspace,
    Delete,
    /// A step of its own: a paste, a cut, a replacement.
    Whole,
}

/// `removed`, which was at `at`, made way for `inserted`.
#[derive(Clone, Debug)]
struct Change {
    at: usize,
    removed: String,
    inserted: String,
    before: (usize, usize),
    kind: EditKind,
}

/// A direction to move or delete in, by character or word, or to the text's ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Left,
    Right,
    WordLeft,
    WordRight,
    Start,
    End,
}

/// Offsets are bytes of `text`, always between characters.
#[derive(Clone, Debug, Default)]
pub(crate) struct Buffer {
    text: String,
    /// Where the selection began, and where the caret is.
    anchor: usize,
    head: usize,
    /// Text an input method is still composing.
    pub marked: Option<Range<usize>>,
    undo: Vec<Change>,
    redo: Vec<Change>,
    /// Whether the next edit may join the last one's undo step.
    joining: bool,
}

impl Buffer {
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let end = text.len();
        Self {
            text,
            anchor: end,
            head: end,
            ..Self::default()
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn head(&self) -> usize {
        self.head
    }

    pub fn anchor(&self) -> usize {
        self.anchor
    }

    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn selected(&self) -> &str {
        &self.text[self.selection()]
    }

    /// Replaces it all from outside, as setting an input's value does: the caret goes to the end
    /// and there's nothing to undo.
    pub fn set(&mut self, text: &str) {
        if self.text != text {
            *self = Self::new(text);
        }
    }

    pub fn select(&mut self, anchor: usize, head: usize) {
        self.anchor = self.floor(anchor);
        self.head = self.floor(head);
        self.joining = false;
    }

    pub fn select_all(&mut self) {
        self.select(0, self.text.len());
    }

    /// Puts the caret at `to`, or stretches the selection to it.
    pub fn move_to(&mut self, to: usize, extend: bool) {
        self.select(if extend { self.anchor } else { to }, to);
    }

    /// Moves the caret. A selection collapses to its near side instead of moving by a character.
    pub fn step(&mut self, step: Step, extend: bool) {
        let selection = self.selection();
        let to = match step {
            Step::Left if !extend && !selection.is_empty() => selection.start,
            Step::Right if !extend && !selection.is_empty() => selection.end,
            _ => self.target(step),
        };
        self.move_to(to, extend);
    }

    /// Deletes the selection, or from the caret to where `step` leads. False if nothing went.
    pub fn delete(&mut self, step: Step) -> bool {
        let (range, kind) = if !self.selection().is_empty() {
            (self.selection(), EditKind::Whole)
        } else {
            let to = self.target(step);
            let kind = match step {
                Step::Left => EditKind::Backspace,
                Step::Right => EditKind::Delete,
                _ => EditKind::Whole,
            };
            (self.head.min(to)..self.head.max(to), kind)
        };
        if range.is_empty() {
            return false;
        }
        self.replace(range, "", kind);
        true
    }

    /// Puts `text` in place of the selection.
    pub fn insert(&mut self, text: &str, kind: EditKind) {
        self.replace(self.selection(), text, kind);
    }

    /// Puts `text` in place of `range`, with the caret after it.
    pub fn replace(&mut self, range: Range<usize>, text: &str, kind: EditKind) {
        let before = (self.anchor, self.head);
        let removed = self.text[range.clone()].to_string();
        self.text.replace_range(range.clone(), text);
        self.head = range.start + text.len();
        self.anchor = self.head;
        self.redo.clear();
        let joined = self.joining
            && self
                .undo
                .last_mut()
                .is_some_and(|last| last.join(range.start, &removed, text, kind));
        if !joined && !(removed.is_empty() && text.is_empty()) {
            self.undo.push(Change {
                at: range.start,
                removed,
                inserted: text.to_string(),
                before,
                kind,
            });
        }
        self.joining = true;
    }

    /// Takes back the last step. False if there's none.
    pub fn undo(&mut self) -> bool {
        let Some(change) = self.undo.pop() else {
            return false;
        };
        let end = change.at + change.inserted.len();
        self.text.replace_range(change.at..end, &change.removed);
        (self.anchor, self.head) = change.before;
        self.redo.push(change);
        self.joining = false;
        self.marked = None;
        true
    }

    /// Does the last step taken back again. False if there's none.
    pub fn redo(&mut self) -> bool {
        let Some(change) = self.redo.pop() else {
            return false;
        };
        let end = change.at + change.removed.len();
        self.text.replace_range(change.at..end, &change.inserted);
        self.head = change.at + change.inserted.len();
        self.anchor = self.head;
        self.undo.push(change);
        self.joining = false;
        self.marked = None;
        true
    }

    /// The word, or the space or punctuation, at `at`: what a double click selects.
    pub fn word_at(&self, at: usize) -> Range<usize> {
        word_segments(&self.text)
            .map(|(start, word)| start..start + word.len())
            .find(|range| at < range.end)
            .or_else(|| {
                word_segments(&self.text)
                    .next_back()
                    .map(|(start, word)| start..start + word.len())
            })
            .unwrap_or(0..0)
    }

    /// The paragraph at `at`, without its line break: what a triple click selects.
    pub fn paragraph_at(&self, at: usize) -> Range<usize> {
        let start = self.text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = self.text[at..]
            .find('\n')
            .map_or(self.text.len(), |i| at + i);
        start..end
    }

    fn target(&self, step: Step) -> usize {
        let text = &self.text;
        match step {
            Step::Left => previous_grapheme_boundary(text, self.head),
            Step::Right => next_grapheme_boundary(text, self.head),
            Step::WordLeft => word_segments(text)
                .rev()
                .find(|(start, word)| *start < self.head && stops(word))
                .map_or(0, |(start, _)| start),
            // A Mac stops at the word's end; elsewhere at the next one's start.
            Step::WordRight if cfg!(target_os = "macos") => word_segments(text)
                .map(|(start, word)| (start + word.len(), word))
                .find(|(end, word)| *end > self.head && stops(word))
                .map_or(text.len(), |(end, _)| end),
            Step::WordRight => word_segments(text)
                .find(|(start, word)| *start > self.head && stops(word))
                .map_or(text.len(), |(start, _)| start),
            Step::Start => 0,
            Step::End => text.len(),
        }
    }

    fn floor(&self, at: usize) -> usize {
        self.text.floor_char_boundary(at)
    }

    pub fn from_utf16(&self, offset: usize) -> usize {
        let mut units = 0;
        self.text
            .char_indices()
            .find(|(_, c)| {
                let here = units >= offset;
                units += c.len_utf16();
                here
            })
            .map_or(self.text.len(), |(i, _)| i)
    }

    pub fn to_utf16(&self, at: usize) -> usize {
        self.text[..self.floor(at)].encode_utf16().count()
    }
}

/// Whether moving by word stops here: on a Mac only at words, elsewhere at punctuation too.
fn stops(segment: &str) -> bool {
    if cfg!(target_os = "macos") {
        segment.chars().any(char::is_alphanumeric)
    } else {
        !segment.chars().all(char::is_whitespace)
    }
}

impl Change {
    /// Takes the next edit into this step if it carries straight on.
    fn join(&mut self, at: usize, removed: &str, inserted: &str, kind: EditKind) -> bool {
        if kind != self.kind {
            return false;
        }
        match kind {
            EditKind::Typing if removed.is_empty() && at == self.at + self.inserted.len() => {
                self.inserted.push_str(inserted);
            }
            EditKind::Backspace if at + removed.len() == self.at => {
                self.removed.insert_str(0, removed);
                self.at = at;
            }
            EditKind::Delete if at == self.at => self.removed.push_str(removed),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Buffer, EditKind, Step};

    #[test]
    fn typing_is_one_step_until_the_caret_moves() {
        let mut b = Buffer::new("");
        for c in ["R", "e", "n", "t"] {
            b.insert(c, EditKind::Typing);
        }
        b.step(Step::Left, false);
        b.insert("d", EditKind::Typing);
        assert_eq!(b.text(), "Rendt");
        assert!(b.undo());
        assert_eq!((b.text(), b.head()), ("Rent", 3));
        assert!(b.undo());
        assert_eq!(b.text(), "");
        assert!(!b.undo());
        assert!(b.redo() && b.redo());
        assert_eq!((b.text(), b.head()), ("Rendt", 4));
        assert!(!b.redo());
    }

    #[test]
    fn deleting_joins_and_undoes_with_its_selection() {
        let mut b = Buffer::new("Groceries");
        b.delete(Step::Left);
        b.delete(Step::Left);
        assert_eq!(b.text(), "Groceri");
        b.undo();
        assert_eq!(b.text(), "Groceries");
        b.select(2, 5);
        assert!(b.delete(Step::Left));
        assert_eq!((b.text(), b.head()), ("Grries", 2));
        b.undo();
        assert_eq!(b.selected(), "oce");
        b.select(0, 0);
        assert!(!b.delete(Step::Left));
    }

    #[test]
    fn a_character_is_a_whole_grapheme() {
        let mut b = Buffer::new("a👩‍👩‍👧e\u{301}");
        b.delete(Step::Left);
        assert_eq!(b.text(), "a👩‍👩‍👧");
        b.step(Step::Left, false);
        assert_eq!(b.head(), 1);
        assert_eq!(b.to_utf16(b.text().len()), 9);
        assert_eq!(b.from_utf16(9), b.text().len());
        assert_eq!(b.from_utf16(1), 1);
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn words_step_to_starts_and_stop_at_punctuation() {
        let mut b = Buffer::new("Rent, paid today");
        b.step(Step::WordLeft, false);
        assert_eq!(b.head(), 11);
        b.step(Step::WordLeft, true);
        assert_eq!(b.selected(), "paid ");
        b.move_to(0, false);
        b.step(Step::WordRight, false);
        assert_eq!(b.head(), 4);
        b.step(Step::WordRight, false);
        assert_eq!(b.head(), 6);
    }

    #[test]
    fn a_selection_collapses_to_its_near_side() {
        let mut b = Buffer::new("Monthly");
        b.select(2, 5);
        b.step(Step::Right, false);
        assert_eq!((b.head(), b.selection().is_empty()), (5, true));
        b.select(5, 2);
        b.step(Step::Left, false);
        assert_eq!(b.head(), 2);
    }

    #[test]
    fn clicks_select_words_and_paragraphs() {
        let b = Buffer::new("One two\nthree");
        assert_eq!(b.word_at(5), 4..7);
        assert_eq!(b.word_at(13), 8..13);
        assert_eq!(b.paragraph_at(5), 0..7);
        assert_eq!(b.paragraph_at(9), 8..13);
        assert_eq!(Buffer::new("").word_at(0), 0..0);
    }
}
