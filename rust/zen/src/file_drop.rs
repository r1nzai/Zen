//! Somewhere to drop files, or click to choose them.

use std::{path::Path, path::PathBuf, rc::Rc};

use gpui::{
    AnyElement, App, CursorStyle, ElementId, ExternalPaths, FontWeight, IntoElement,
    PathPromptOptions, RenderOnce, Role, SharedString, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{
    ActiveTheme, GlowEdgeExt, TextSize, ZenTextExt, css_shadow,
    interaction::control_focus,
    macros::styled_parent,
    styles::{glow_focus, transition},
};

type OnFiles = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;

/// Somewhere to drop files, or click (or press Enter) to choose them: it lights up while files
/// are dragged over it. `on_files` gets those that `accept` allows (one, unless `multiple`),
/// `on_reject` the rest. Children are what it says, e.g. "Drop a CSV here".
#[derive(IntoElement)]
pub struct FileDrop {
    id: ElementId,
    accept: SharedString,
    multiple: bool,
    disabled: bool,
    label: Option<SharedString>,
    on_files: OnFiles,
    on_reject: Option<OnFiles>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl FileDrop {
    pub fn new(
        id: impl Into<ElementId>,
        on_files: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            accept: SharedString::default(),
            multiple: false,
            disabled: false,
            label: None,
            on_files: Rc::new(on_files),
            on_reject: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The files it didn't take: those `accept` refuses, and those past the first unless
    /// `multiple`. Say why.
    pub fn on_reject(mut self, f: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static) -> Self {
        self.on_reject = Some(Rc::new(f));
        self
    }

    /// As HTML's `accept`: ".csv,.xlsx", "image/*".
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = accept.into();
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its name for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

styled_parent!(FileDrop);

/// The type a browser gives a file with this extension.
fn media_type(extension: &str) -> &'static str {
    match extension {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "heic" => "image/heic",
        "tif" | "tiff" => "image/tiff",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "m4a" => "audio/x-m4a",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/ogg",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "mkv" => "video/x-matroska",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "md" => "text/markdown",
        "js" | "mjs" => "text/javascript",
        "xml" => "text/xml",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "xls" => "application/vnd.ms-excel",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "",
    }
}

/// Whether `file` is one an `accept` value allows: extensions (.csv), types (text/csv) and
/// wildcards (image/*).
pub fn accepts(file: &Path, accept: &str) -> bool {
    if accept.is_empty() {
        return true;
    }
    let lower = |s: Option<&std::ffi::OsStr>| {
        s.map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    let name = lower(file.file_name());
    let kind = media_type(&lower(file.extension()));
    accept.split(',').any(|rule| {
        let rule = rule.trim().to_lowercase();
        if rule.starts_with('.') {
            return name.ends_with(&rule);
        }
        match rule.strip_suffix('*') {
            Some(family) if family.ends_with('/') => kind.starts_with(family),
            _ => kind == rule,
        }
    })
}

impl RenderOnce for FileDrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let (accept, multiple) = (self.accept, self.multiple);
        let (on_files, on_reject) = (self.on_files, self.on_reject);
        let take: OnFiles = Rc::new(move |files, window, cx| {
            let (mut taken, mut rejected) = (Vec::new(), Vec::new());
            for file in files {
                if accepts(file, &accept) && (multiple || taken.is_empty()) {
                    taken.push(file.clone());
                } else {
                    rejected.push(file.clone());
                }
            }
            if !taken.is_empty() {
                on_files(&taken, window, cx);
            }
            if let Some(on_reject) = on_reject.as_ref().filter(|_| !rejected.is_empty()) {
                on_reject(&rejected, window, cx);
            }
            window.refresh();
        });
        let foreground = t.foreground.color(1.0);
        let hover_border = t.tint.color(0.25);
        let over = (
            t.primary.color(0.6),
            t.primary.color(0.1),
            vec![css_shadow(
                t.glow.color(0.8 * t.glow_k()),
                0.0,
                0.0,
                32.0,
                -8.0,
                false,
            )],
        );
        let mut drop = div()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .rounded(px(t.radius + 2.0))
            .border_1()
            .border_dashed()
            .border_color(if focus_visible {
                t.glow.color(0.6)
            } else {
                t.tint.color(0.15)
            })
            .bg(t.tint.color(0.02))
            .p(px(32.0))
            .text_center()
            .text(TextSize::Sm)
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.muted_foreground.color(1.0))
            .when(focus_visible, |d| d.shadow(glow_focus(&t)));
        drop.style().refine(&self.style);
        let drop = drop
            .id(self.id)
            .role(Role::Button)
            .when_some(self.label, |d, label| d.aria_label(label))
            .children(self.children);
        let drop = if self.disabled {
            drop.layer_opacity(0.5)
        } else {
            let dropped = take.clone();
            transition(drop, 200)
                .track_focus(&focus)
                .cursor(CursorStyle::PointingHand)
                .hover(move |s| {
                    let s = s.text_color(foreground);
                    if focus_visible {
                        s
                    } else {
                        s.border_color(hover_border)
                    }
                })
                .drag_over::<ExternalPaths>(move |s, _, _, _| {
                    s.border_color(over.0)
                        .bg(over.1)
                        .text_color(foreground)
                        .shadow(over.2.clone())
                })
                .on_drop(move |files: &ExternalPaths, window, cx| {
                    dropped(files.paths(), window, cx)
                })
                .on_click(move |_, window, cx| {
                    let chosen = cx.prompt_for_paths(PathPromptOptions {
                        files: true,
                        directories: false,
                        multiple,
                        prompt: None,
                    });
                    let take = take.clone();
                    window
                        .spawn(cx, async move |cx| {
                            if let Ok(Ok(Some(files))) = chosen.await {
                                cx.update(|window, cx| take(&files, window, cx)).ok();
                            }
                        })
                        .detach();
                })
        };
        drop.glow_edge(window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_extensions_types_and_wildcards() {
        let yes = |file: &str, accept: &str| accepts(Path::new(file), accept);
        assert!(yes("a/Report.CSV", ".csv, .xlsx"));
        assert!(!yes("a/report.pdf", ".csv,.xlsx"));
        assert!(yes("photo.JPG", "image/*"));
        assert!(!yes("song.mp3", "image/*"));
        assert!(yes("data.csv", "text/csv"));
        assert!(yes("anything", ""));
        assert!(!yes("noextension", "image/*"));
    }
}
