//! Editing text in a window: the caret, the selection, the keys, the pointer and input methods.
//! Every text control is one of these in a box of its own.

use std::{ops::Range, rc::Rc, time::Duration};

use gpui::{
    App, Bounds, ClipboardItem, ClipboardKind, Context, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, GlobalElementId, Hsla, InspectorElementId,
    KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollHandle, SharedString, Style, Task, TextAlign, TextRun, UTF16Selection,
    UnderlineStyle, Window, WrappedLine, fill, point, previous_grapheme_boundary, px, relative,
    size,
};

use crate::{
    ActiveTheme,
    edit::{Buffer, EditKind, Step},
    styles,
};

pub(crate) type OnText = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(crate) type OnFocus = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// Takes what's pasted: gives back what to paste instead, or None to paste it as it is.
pub(crate) type OnPaste = Rc<dyn Fn(&str, &mut Window, &mut App) -> Option<String>>;

const BLINK: Duration = Duration::from_millis(500);
const BULLET: char = '•';

/// What a control asks of its editor, each time it renders.
#[derive(Clone, Default)]
pub(crate) struct EditorOptions {
    /// The text its owner holds; typing only shows once the owner passes it back.
    pub value: Option<SharedString>,
    pub placeholder: SharedString,
    pub multiline: bool,
    pub read_only: bool,
    pub disabled: bool,
    /// Shows bullets, and never copies.
    pub masked: bool,
    /// In UTF-16 units, as HTML counts it.
    pub max_length: Option<usize>,
    pub align: TextAlign,
    pub on_change: Option<OnText>,
    pub on_submit: Option<OnText>,
    /// Focused, or no longer.
    pub on_focus: Option<OnFocus>,
    pub on_paste: Option<OnPaste>,
    /// Keeps the caret after the last character, wherever it's pressed.
    pub at_end: bool,
}

/// How a drag selects: by the character, or by whole words or paragraphs after 2 or 3 clicks.
#[derive(Clone)]
struct Drag {
    clicks: usize,
    from: Range<usize>,
}

pub(crate) struct Editor {
    pub buffer: Buffer,
    pub focus: FocusHandle,
    options: EditorOptions,
    layout: Option<Layout>,
    /// How far a single line has scrolled to keep the caret in sight.
    scroll_x: Pixels,
    /// The scroll container of a multiline one.
    pub scroll: ScrollHandle,
    /// Whether to scroll the caret into sight at the next frame.
    reveal: bool,
    /// Where across the caret wants to be, while moving up and down.
    goal_x: Option<Pixels>,
    drag: Option<Drag>,
    was_focused: bool,
    blink_on: bool,
    blink: Option<Task<()>>,
}

impl Editor {
    /// The editor a control with `id` keeps from frame to frame, given this frame's options.
    pub fn of(
        id: &ElementId,
        focus: Option<FocusHandle>,
        default: impl FnOnce() -> SharedString,
        options: EditorOptions,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let initial = options.value.clone();
        let editor = window.use_keyed_state((id.clone(), "editor"), cx, |_, cx| {
            let text = initial.unwrap_or_else(default);
            Self {
                buffer: Buffer::new(text.as_ref()),
                focus: cx.focus_handle(),
                options: EditorOptions::default(),
                layout: None,
                scroll_x: px(0.0),
                scroll: ScrollHandle::new(),
                reveal: false,
                goal_x: None,
                drag: None,
                was_focused: false,
                blink_on: true,
                blink: None,
            }
        });
        editor.update(cx, |editor, cx| editor.sync(focus, options, window, cx));
        editor
    }

    fn sync(
        &mut self,
        focus: Option<FocusHandle>,
        options: EditorOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(focus) = focus {
            self.focus = focus;
        }
        self.focus = self.focus.clone().tab_stop(!options.disabled);
        // An input method's half-typed text isn't the owner's yet.
        if let Some(value) = &options.value
            && self.buffer.marked.is_none()
        {
            self.buffer.set(value);
        }
        self.options = options;
        let focused = self.focus.is_focused(window);
        if focused && !self.was_focused {
            // Tabbing into a line selects it all, as in browsers.
            if window.last_input_was_keyboard() && !self.options.multiline {
                self.buffer.select_all();
            }
            self.wake(cx);
        } else if !focused && self.was_focused {
            self.blink = None;
            self.buffer.marked = None;
            self.scroll_x = px(0.0);
        }
        if focused != self.was_focused
            && let Some(on_focus) = self.options.on_focus.clone()
        {
            window.defer(cx, move |window, cx| on_focus(focused, window, cx));
        }
        self.was_focused = focused;
        if self.options.at_end {
            self.buffer.step(Step::End, false);
        }
    }

    /// Whether a blinking caret shows just now.
    pub fn caret_on(&self) -> bool {
        self.blink_on
    }

    pub fn text(&self) -> SharedString {
        SharedString::from(self.buffer.text().to_string())
    }

    /// Shows the caret now and starts its blinking over.
    fn wake(&mut self, cx: &mut Context<Self>) {
        self.blink_on = true;
        self.blink = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(BLINK).await;
                let gone = this.update(cx, |editor, cx| {
                    editor.blink_on = !editor.blink_on;
                    cx.notify();
                });
                if gone.is_err() {
                    break;
                }
            }
        }));
    }

    fn moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal = true;
        self.wake(cx);
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.moved(window, cx);
        window.notify_text_input_changed(&self.focus);
        if let Some(on_change) = self.options.on_change.clone() {
            let text = self.text();
            window.defer(cx, move |window, cx| on_change(&text, window, cx));
        }
    }

    /// Changes the text as if typed: it's told and can be undone.
    pub fn edit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Buffer),
    ) {
        let before = self.buffer.text().to_string();
        f(&mut self.buffer);
        if self.buffer.text() != before {
            self.changed(window, cx);
        } else {
            self.moved(window, cx);
        }
    }

    fn editable(&self) -> bool {
        !self.options.disabled && !self.options.read_only
    }

    /// `text` as it may be put in place of `range`: in one line if there's only one, and no longer
    /// than fits.
    fn fitting(&self, text: &str, range: &Range<usize>) -> String {
        let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
        if !self.options.multiline {
            // Browsers drop line breaks from what's pasted into an input.
            text.retain(|c| c != '\n');
        }
        if let Some(max) = self.options.max_length {
            let units = |s: &str| s.encode_utf16().count();
            let kept = units(self.buffer.text()) - units(&self.buffer.text()[range.clone()]);
            let mut room = max.saturating_sub(kept);
            let end = text
                .char_indices()
                .find(|(_, c)| {
                    let over = c.len_utf16() > room;
                    room = room.saturating_sub(c.len_utf16());
                    over
                })
                .map_or(text.len(), |(i, _)| i);
            text.truncate(end);
        }
        text
    }

    fn insert(&mut self, text: &str, kind: EditKind, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        let text = self.fitting(text, &self.buffer.selection());
        self.edit(window, cx, |buffer| buffer.insert(&text, kind));
    }

    fn copy(&self, cx: &mut App) -> bool {
        let selected = self.buffer.selected();
        let copied = !selected.is_empty() && !self.options.masked;
        if copied {
            cx.write_clipboard(
                ClipboardKind::Standard,
                ClipboardItem::new_string(selected.to_string()),
            );
        }
        copied
    }

    /// Acts on a key as a browser's text field does. False if it isn't one it takes.
    pub fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keys = event.keystroke.modifiers;
        let mac = cfg!(target_os = "macos");
        // Whole commands, whole words, and going to a line's ends with the arrows.
        let (command, word, line) = if mac {
            (keys.platform, keys.alt, keys.platform)
        } else {
            // AltGr is Ctrl+Alt: it types.
            (keys.control && !keys.alt, keys.control, false)
        };
        let shift = keys.shift;
        let multiline = self.options.multiline;
        let key = event.keystroke.key.as_str();
        // An input method has these keys while it's composing.
        if self.buffer.marked.is_some() {
            return false;
        }
        if key != "up" && key != "down" {
            self.goal_x = None;
        }
        match key {
            "left" | "right" if line => self.to_row_end(key == "right", shift, window, cx),
            "left" => self.walk(
                if word { Step::WordLeft } else { Step::Left },
                shift,
                window,
                cx,
            ),
            "right" => {
                let step = if word { Step::WordRight } else { Step::Right };
                self.walk(step, shift, window, cx);
            }
            "home" | "end" if command => {
                let step = if key == "end" { Step::End } else { Step::Start };
                self.walk(step, shift, window, cx);
            }
            "home" | "end" => self.to_row_end(key == "end", shift, window, cx),
            "up" | "down" if line => {
                let step = if key == "down" {
                    Step::End
                } else {
                    Step::Start
                };
                self.walk(step, shift, window, cx);
            }
            "up" | "down" if multiline => {
                self.by_rows(if key == "down" { 1.0 } else { -1.0 }, shift, window, cx);
            }
            "pageup" | "pagedown" if multiline => {
                let rows = self.layout.as_ref().map_or(1.0, |layout| {
                    (self.scroll.bounds().size.height / layout.line_height).floor()
                });
                let rows = (rows - 1.0).max(1.0);
                self.by_rows(
                    if key == "pagedown" { rows } else { -rows },
                    shift,
                    window,
                    cx,
                );
                self.goal_x = None;
            }
            "delete" if shift && !mac => self.cut(window, cx),
            "insert" if shift => self.paste_clipboard(window, cx),
            "insert" if command => {
                self.copy(cx);
            }
            "backspace" | "delete" => {
                if self.editable() {
                    let step = match (key, word, line) {
                        ("backspace", _, true) => Step::Start,
                        ("backspace", true, _) => Step::WordLeft,
                        ("backspace", ..) => Step::Left,
                        (_, _, true) => Step::End,
                        (_, true, _) => Step::WordRight,
                        _ => Step::Right,
                    };
                    self.edit(window, cx, |buffer| {
                        buffer.delete(step);
                    });
                }
            }
            "a" if command => {
                self.buffer.select_all();
                cx.notify();
            }
            "c" if command => {
                self.copy(cx);
            }
            "x" if command => self.cut(window, cx),
            "v" if command => self.paste_clipboard(window, cx),
            "z" | "y" if command => {
                if self.editable() {
                    let redo = key == "y" || shift;
                    self.edit(window, cx, |buffer| {
                        if redo {
                            buffer.redo()
                        } else {
                            buffer.undo()
                        };
                    });
                }
            }
            "enter" if multiline && !command && !keys.alt => {
                self.insert("\n", EditKind::Whole, window, cx);
            }
            "enter" => {
                let Some(on_submit) = self.options.on_submit.clone() else {
                    return false;
                };
                let text = self.text();
                window.defer(cx, move |window, cx| on_submit(&text, window, cx));
            }
            _ => return false,
        }
        true
    }

    fn cut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editable() && self.copy(cx) {
            self.insert("", EditKind::Whole, window, cx);
        }
    }

    fn paste_clipboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(item) = cx.read_clipboard(ClipboardKind::Standard) {
            self.paste(item, window, cx);
        }
    }

    fn walk(&mut self, step: Step, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.buffer.step(step, extend);
        self.moved(window, cx);
    }

    /// To the end or start of the row the caret is in, wrapped or not.
    fn to_row_end(&mut self, end: bool, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(layout) = &self.layout {
            let y = layout.position(self.shown(self.buffer.head())).y;
            let x = px(if end { f32::MAX } else { 0.0 });
            let to = self.real(layout.index_at(point(x, y)));
            self.buffer.move_to(to, extend);
        }
        self.moved(window, cx);
    }

    fn by_rows(&mut self, rows: f32, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(layout) = &self.layout {
            let at = layout.position(self.shown(self.buffer.head()));
            let x = self.goal_x.unwrap_or(at.x);
            let y = at.y + layout.line_height * rows;
            let to = if y < px(0.0) {
                0
            } else if y >= layout.height() {
                self.buffer.text().len()
            } else {
                self.real(layout.index_at(point(x, y)))
            };
            self.goal_x = Some(x);
            self.buffer.move_to(to, extend);
        }
        self.moved(window, cx);
    }

    /// Where in the text a point of the window falls.
    fn index_at(&self, position: Point<Pixels>) -> usize {
        self.layout.as_ref().map_or(0, |layout| {
            self.real(layout.index_at(position - layout.origin))
        })
    }

    /// Presses the pointer in the control: puts the caret there, or selects a word or a paragraph.
    pub fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.options.disabled {
            return;
        }
        window.request_virtual_keyboard();
        let at = self.index_at(event.position);
        self.goal_x = None;
        if self.options.at_end {
            self.wake(cx);
            return;
        }
        if event.modifiers.shift && event.click_count == 1 {
            self.buffer.move_to(at, true);
            let anchor = self.buffer.anchor();
            self.drag = Some(Drag {
                clicks: 1,
                from: anchor..anchor,
            });
        } else {
            let clicks = (event.click_count.max(1) - 1) % 3 + 1;
            let from = self.unit_at(at, clicks);
            self.buffer.select(from.start, from.end);
            self.drag = Some(Drag { clicks, from });
        }
        self.moved(window, cx);
    }

    /// What `clicks` clicks select at `at`.
    fn unit_at(&self, at: usize, clicks: usize) -> Range<usize> {
        match clicks {
            1 => at..at,
            // Nothing of a password's words shows.
            2 if !self.options.masked => self.buffer.word_at(at),
            _ => self.buffer.paragraph_at(at),
        }
    }

    fn drag_to(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Drag { clicks, from }) = self.drag.clone() else {
            return;
        };
        let unit = self.unit_at(self.index_at(position), clicks);
        if unit.start < from.start {
            self.buffer.select(from.end, unit.start);
        } else {
            self.buffer.select(from.start, unit.end.max(from.end));
        }
        self.moved(window, cx);
    }

    /// Where a byte of the text is in what's shown, and back: a password shows a bullet for each
    /// character.
    fn shown(&self, at: usize) -> usize {
        if self.options.masked {
            self.buffer.text()[..at].chars().count() * BULLET.len_utf8()
        } else {
            at
        }
    }

    fn real(&self, at: usize) -> usize {
        if self.options.masked {
            let text = self.buffer.text();
            text.char_indices()
                .nth(at / BULLET.len_utf8())
                .map_or(text.len(), |(i, _)| i)
        } else {
            at.min(self.buffer.text().len())
        }
    }

    fn display(&self) -> SharedString {
        if self.buffer.text().is_empty() {
            self.options.placeholder.clone()
        } else if self.options.masked {
            let bullets = self.buffer.text().chars().map(|_| BULLET);
            bullets.collect::<String>().into()
        } else {
            self.text()
        }
    }
}

impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let b = &self.buffer;
        let range = b.from_utf16(range.start)..b.from_utf16(range.end);
        *adjusted = Some(b.to_utf16(range.start)..b.to_utf16(range.end));
        Some(b.text()[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if !ignore_disabled_input && !self.editable() {
            return None;
        }
        let selection = self.buffer.selection();
        Some(UTF16Selection {
            range: self.buffer.to_utf16(selection.start)..self.buffer.to_utf16(selection.end),
            reversed: self.buffer.head() < self.buffer.anchor(),
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (start, end) = (
            self.buffer.from_utf16(range.start),
            self.buffer.from_utf16(range.end),
        );
        self.buffer.select(start, end);
        self.moved(window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.buffer.to_utf16(self.buffer.text().len()))
    }

    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        self.editable()
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let marked = self.buffer.marked.as_ref()?;
        Some(self.buffer.to_utf16(marked.start)..self.buffer.to_utf16(marked.end))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.buffer.marked.take().is_some() {
            self.moved(window, cx);
        }
    }

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text()
            && self.editable()
        {
            let on_paste = self.options.on_paste.clone();
            let text = on_paste
                .and_then(|on_paste| on_paste(&text, window, cx))
                .unwrap_or(text);
            self.insert(&text, EditKind::Whole, window, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        let b = &self.buffer;
        let range = range
            .map(|r| b.from_utf16(r.start)..b.from_utf16(r.end))
            .or_else(|| b.marked.clone())
            .unwrap_or_else(|| b.selection());
        let text = self.fitting(text, &range);
        self.buffer.marked = None;
        self.buffer.replace(range, &text, EditKind::Typing);
        self.changed(window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        let b = &self.buffer;
        let range = range
            .map(|r| b.from_utf16(r.start)..b.from_utf16(r.end))
            .or_else(|| b.marked.clone())
            .unwrap_or_else(|| b.selection());
        let start = range.start;
        self.buffer.replace(range, text, EditKind::Typing);
        self.buffer.marked = (!text.is_empty()).then(|| start..start + text.len());
        if let Some(selected) = selected {
            let base = self.buffer.to_utf16(start);
            let at = |units: usize| self.buffer.from_utf16(base + units);
            let (from, to) = (at(selected.start), at(selected.end));
            self.buffer.select(from, to);
        }
        self.changed(window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let at = |units| layout.position(self.shown(self.buffer.from_utf16(units)));
        let (start, end) = (at(range.start), at(range.end));
        Some(Bounds::from_corners(
            layout.origin + start,
            layout.origin + point(end.x, end.y + layout.line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        self.layout.as_ref()?;
        Some(self.buffer.to_utf16(self.index_at(point)))
    }
}

/// A row of text as wrapped: bytes `start..end` of what's shown.
struct Row {
    line: usize,
    /// Where its paragraph starts.
    base: usize,
    start: usize,
    end: usize,
    /// How far along the unwrapped paragraph it begins.
    x: Pixels,
    /// Whether the paragraph goes on in the next row.
    wraps: bool,
}

/// The text as laid out in the last frame, to find its way around in.
struct Layout {
    lines: Vec<WrappedLine>,
    rows: Vec<Row>,
    line_height: Pixels,
    /// Where the text starts, in the window.
    origin: Point<Pixels>,
}

impl Layout {
    fn new(lines: Vec<WrappedLine>, line_height: Pixels) -> Self {
        let mut rows = Vec::new();
        let mut base = 0;
        for (i, line) in lines.iter().enumerate() {
            let breaks = line.wrap_boundaries().iter().map(|b| {
                let glyph = &line.runs()[b.run_ix].glyphs[b.glyph_ix];
                (glyph.index, glyph.position.x)
            });
            let (mut start, mut x) = (0, px(0.0));
            for (end, next_x) in breaks {
                rows.push(Row {
                    line: i,
                    base,
                    start: base + start,
                    end: base + end,
                    x,
                    wraps: true,
                });
                (start, x) = (end, next_x);
            }
            rows.push(Row {
                line: i,
                base,
                start: base + start,
                end: base + line.len(),
                x,
                wraps: false,
            });
            // And the line break.
            base += line.len() + 1;
        }
        Self {
            lines,
            rows,
            line_height,
            origin: Point::default(),
        }
    }

    fn height(&self) -> Pixels {
        self.line_height * self.rows.len().max(1) as f32
    }

    fn row_of(&self, index: usize) -> usize {
        self.rows
            .iter()
            .rposition(|row| row.start <= index)
            .unwrap_or(0)
    }

    fn x(&self, row: &Row, index: usize) -> Pixels {
        self.lines[row.line]
            .unwrapped_layout
            .x_for_index(index - row.base)
            - row.x
    }

    /// The top of the caret at `index`, from where the text starts.
    fn position(&self, index: usize) -> Point<Pixels> {
        let i = self.row_of(index);
        let Some(row) = self.rows.get(i) else {
            return Point::default();
        };
        let x = self.x(row, index.min(row.end));
        point(x, self.line_height * i as f32)
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        let i = (position.y / self.line_height).floor().max(0.0) as usize;
        let Some(row) = self.rows.get(i.min(self.rows.len().saturating_sub(1))) else {
            return 0;
        };
        let line = &self.lines[row.line];
        let index = row.base
            + line
                .unwrapped_layout
                .closest_index_for_x(position.x + row.x);
        let index = index.clamp(row.start, row.end);
        if row.wraps && index == row.end {
            // That's where the next row starts: stay on this side of the space between.
            return row.base + previous_grapheme_boundary(&line.text, index - row.base);
        }
        index
    }

    /// The boxes of a selection, from where the text starts.
    fn boxes(&self, range: Range<usize>, newline: Pixels) -> Vec<Bounds<Pixels>> {
        let rows = self.rows.iter().enumerate();
        rows.filter(|(_, row)| range.start <= row.end && range.end > row.start)
            .filter_map(|(i, row)| {
                let from = self.x(row, range.start.max(row.start));
                let mut to = self.x(row, range.end.min(row.end));
                // A selected line break shows as a little width.
                if range.end > row.end && !row.wraps {
                    to += newline;
                }
                (to > from).then(|| {
                    Bounds::new(
                        point(from, self.line_height * i as f32),
                        size(to - from, self.line_height),
                    )
                })
            })
            .collect()
    }
}

/// The text of an [`Editor`]: as wide as it's given, and as tall as its rows.
pub(crate) struct EditorElement {
    editor: Entity<Editor>,
}

impl EditorElement {
    pub fn new(editor: Entity<Editor>) -> Self {
        Self { editor }
    }
}

fn runs(editor: &Editor, window: &Window, cx: &App) -> (SharedString, Vec<TextRun>) {
    let mut style = window.text_style();
    if editor.buffer.text().is_empty() {
        style.color = styles::placeholder(&cx.theme().tokens);
    }
    let text = editor.display();
    let marked = editor
        .buffer
        .marked
        .as_ref()
        .map(|marked| editor.shown(marked.start)..editor.shown(marked.end));
    let run = |len: usize, underlined: bool| {
        let mut run = style.to_run(len);
        run.underline = underlined.then_some(UnderlineStyle {
            color: Some(style.color),
            thickness: px(1.0),
            ..UnderlineStyle::default()
        });
        run
    };
    let runs = match marked {
        Some(marked) => vec![
            run(marked.start, false),
            run(marked.len(), true),
            run(text.len() - marked.end, false),
        ],
        None => vec![run(text.len(), false)],
    };
    (text, runs)
}

fn shape(
    editor: &Entity<Editor>,
    width: Option<Pixels>,
    font_size: Pixels,
    line_height: Pixels,
    (text, runs): &(SharedString, Vec<TextRun>),
    window: &Window,
    cx: &App,
) -> Layout {
    let wrap = width.filter(|_| editor.read(cx).options.multiline);
    let lines = window
        .text_system()
        .shape_text(text.clone(), font_size, runs, wrap, None)
        .map(|lines| lines.into_vec())
        .unwrap_or_default();
    Layout::new(lines, line_height)
}

pub(crate) struct Painted {
    selection: Vec<Bounds<Pixels>>,
    caret: Option<Bounds<Pixels>>,
}

impl Element for EditorElement {
    type RequestLayoutState = ();
    type PrepaintState = Painted;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        let line_height = window.line_height();
        if !self.editor.read(cx).options.multiline {
            style.size.height = line_height.into();
            return (window.request_layout(style, [], cx), ());
        }
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let shown = runs(self.editor.read(cx), window, cx);
        let editor = self.editor.clone();
        let id = window.request_measured_layout(style, move |known, available, window, cx| {
            let width = known.width.or(match available.width {
                gpui::AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let layout = shape(&editor, width, font_size, line_height, &shown, window, cx);
            size(width.unwrap_or(px(0.0)), layout.height())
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
    ) -> Painted {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let shown = runs(self.editor.read(cx), window, cx);
        let mut layout = shape(
            &self.editor,
            Some(bounds.size.width),
            font_size,
            window.line_height(),
            &shown,
            window,
            cx,
        );
        let active = window.is_window_active();
        let start = point(window.unsnapped_bounds().left(), bounds.top());
        self.editor.update(cx, |editor, _| {
            let focused = editor.focus.is_focused(window);
            let empty = editor.buffer.text().is_empty();
            let caret = if empty {
                Point::default()
            } else {
                layout.position(editor.shown(editor.buffer.head()))
            };
            let width = bounds.size.width;
            let mut left = px(0.0);
            if !editor.options.multiline {
                let text = if empty && !focused {
                    layout.lines.first().map_or(px(0.0), |line| line.width())
                } else if empty {
                    px(0.0)
                } else {
                    layout.position(shown.0.len()).x
                };
                let slack = width - text;
                if slack > px(0.0) {
                    left = match editor.options.align {
                        TextAlign::Left => px(0.0),
                        TextAlign::Center => slack / 2.0,
                        TextAlign::Right => slack,
                    };
                }
                // Room for the caret itself past the last character.
                let most = (text + px(1.0) - width).max(px(0.0));
                if editor.reveal {
                    editor.scroll_x = editor.scroll_x.max(caret.x + px(1.0) - width).min(caret.x);
                }
                editor.scroll_x = editor.scroll_x.min(most).max(px(0.0));
                left -= editor.scroll_x;
            } else if editor.reveal {
                let view = editor.scroll.bounds();
                let offset = editor.scroll.offset();
                let top = bounds.top() + caret.y;
                let bottom = top + layout.line_height;
                let dy = if top < view.top() {
                    view.top() - top
                } else if bottom > view.bottom() {
                    view.bottom() - bottom
                } else {
                    px(0.0)
                };
                if dy != px(0.0) {
                    editor.scroll.set_offset(point(offset.x, offset.y + dy));
                    window.request_animation_frame();
                }
            }
            editor.reveal = false;
            layout.origin = start + point(left, px(0.0));
            let selection = if focused && !empty {
                let range = editor.buffer.selection();
                layout
                    .boxes(
                        editor.shown(range.start)..editor.shown(range.end),
                        font_size * 0.25,
                    )
                    .into_iter()
                    .map(|b| b + layout.origin)
                    .collect()
            } else {
                Vec::new()
            };
            let shows_caret = focused
                && active
                && editor.blink_on
                && editor.editable()
                && editor.buffer.selection().is_empty();
            let caret = shows_caret.then(|| {
                // As tall as the font, not the line.
                let line = layout.lines.first();
                let tall = line.map_or(font_size, |line| line.ascent() + line.descent());
                let at = layout.origin + caret;
                Bounds::new(
                    point(at.x, at.y + (layout.line_height - tall) / 2.0),
                    size(px(1.0), tall),
                )
            });
            editor.layout = Some(layout);
            Painted { selection, caret }
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        painted: &mut Painted,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.editor.read(cx).focus.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.editor.clone()),
            cx,
        );
        let selection: Hsla = styles::selection(&cx.theme().tokens);
        let caret = window.text_style().color;
        let mask = gpui::ContentMask { bounds };
        window.with_content_mask(Some(mask), |window| {
            for part in painted.selection.drain(..) {
                window.paint_quad(fill(part, selection));
            }
            let layout = self.editor.update(cx, |editor, _| editor.layout.take());
            let Some(layout) = layout else {
                return;
            };
            for (i, line) in layout.lines.iter().enumerate() {
                let row = layout.rows.iter().position(|row| row.line == i);
                let y = layout.line_height * row.unwrap_or(0) as f32;
                line.paint(
                    layout.origin + point(px(0.0), y),
                    layout.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
            }
            self.editor
                .update(cx, |editor, _| editor.layout = Some(layout));
            if let Some(at) = painted.caret.take() {
                window.paint_quad(fill(at, caret));
            }
        });
        if self.editor.read(cx).drag.is_some() {
            let editor = self.editor.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase.capture() {
                    editor.update(cx, |editor, cx| {
                        if event.pressed_button == Some(MouseButton::Left) {
                            editor.drag_to(event.position, window, cx);
                        } else {
                            editor.drag = None;
                        }
                    });
                }
            });
            let editor = self.editor.clone();
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase.capture() {
                    editor.update(cx, |editor, cx| {
                        editor.drag = None;
                        cx.notify();
                    });
                }
            });
        }
    }
}
