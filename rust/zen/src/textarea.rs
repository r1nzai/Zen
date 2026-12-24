use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, ElementId, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PathBuilder, RenderOnce, StyleRefinement, Window, canvas, div,
    hsla, point, prelude::*, px, size,
};

use crate::{
    ActiveTheme, FieldSize,
    input::{TextProps, text_control},
    scroll::{BAR, Gutters, bars},
    styles::field_box,
};

const HEIGHT: f32 = 128.0;
const GRIP: f32 = 15.0;

/// A text field of several lines, which wrap; drag its corner to make it taller. Read only, it's
/// plain text.
#[derive(IntoElement)]
pub struct Textarea {
    id: ElementId,
    text: TextProps,
    style: StyleRefinement,
}

impl Textarea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let mut text = TextProps::default();
        text.options.multiline = true;
        Self {
            id: id.into(),
            text,
            style: StyleRefinement::default(),
        }
    }
}

text_control!(Textarea);

impl gpui::Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let plain = self.text.options.read_only;
        let control = self.text.resolve(&self.id, window, cx);
        let handle = control.editor.read(cx).scroll.clone();
        let gutters = Gutters::of(&self.id, window, cx);
        let gutter = if gutters.0.read(cx).x { BAR } else { 0.0 };
        // Dragged to a height of its own, and where along the corner it's held.
        let height = window.use_keyed_state((self.id.clone(), "height"), cx, |_, _| None::<f32>);
        let held = window.use_keyed_state((self.id.clone(), "grip"), cx, |_, _| None::<f32>);
        let shell = if plain {
            div()
                .id(self.id.clone())
                .relative()
                .text_size(px(14.0))
                .text_color(t.foreground.color(1.0))
        } else {
            field_box(
                self.id.clone(),
                &t,
                FieldSize::Default,
                control.look,
                &self.style,
            )
            .items_start()
            .p(px(0.0))
        };
        let mut shell = control
            .attach(shell, cx)
            .w_full()
            .h(px(HEIGHT))
            .line_height(px(20.0));
        shell.style().refine(&self.style);
        if let Some(height) = *height.read(cx) {
            shell = shell.h(px(height));
        }
        let grip = canvas(
            |bounds, window, _| {
                let corner = Bounds::new(
                    bounds.bottom_right() - point(px(GRIP), px(GRIP)),
                    size(px(GRIP), px(GRIP)),
                );
                window.insert_hitbox(corner, gpui::HitboxBehavior::Normal)
            },
            move |bounds, hitbox, window, _| {
                window.set_cursor_style(CursorStyle::ResizeUpDown, &hitbox);
                window.drag_by_touch(&hitbox);
                let end = bounds.bottom_right();
                for (from, to) in [((8.0, 2.0), (2.0, 8.0)), ((4.0, 2.0), (2.0, 4.0))] {
                    let mut line = PathBuilder::stroke(px(1.0));
                    line.move_to(end - point(px(from.0), px(from.1)));
                    line.line_to(end - point(px(to.0), px(to.1)));
                    if let Ok(line) = line.build() {
                        window.paint_path(line, hsla(0.0, 0.0, 0.64, 1.0));
                    }
                }
                let grab = held.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble
                        && event.button == MouseButton::Left
                        && hitbox.is_hovered(window)
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        let from = f32::from(bounds.bottom() - event.position.y);
                        grab.update(cx, |g, _| *g = Some(from));
                    }
                });
                let grab = held.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && let Some(from) = *grab.read(cx)
                    {
                        // The border is outside these bounds.
                        let to = f32::from(event.position.y - bounds.top()) + from + 2.0;
                        height.update(cx, |h, _| *h = Some(to.max(GRIP + 2.0)));
                        window.refresh();
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && held.read(cx).is_some() {
                        held.update(cx, |g, _| *g = None);
                    }
                });
            },
        )
        .absolute()
        .inset_0();
        shell
            .child(
                div()
                    .id((self.id.clone(), "view"))
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&handle)
                    .px(px(12.0))
                    .pr(px(12.0 + gutter))
                    .py(px(8.0))
                    .child(control.text()),
            )
            .child(bars(
                self.id, handle, true, false, gutters, GRIP, window, cx,
            ))
            .child(grip)
    }
}
