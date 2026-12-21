use gpui::{App, Bounds, Pixels, Size, WindowBounds, WindowOptions, point, px};

/// A window of `size` near the top left of the secondary display, or centred on the only one.
pub fn on_secondary_display(size: Size<Pixels>, cx: &App) -> WindowOptions {
    let primary = cx.primary_display().map(|d| d.id());
    let display = cx.displays().into_iter().find(|d| Some(d.id()) != primary);
    let bounds = match &display {
        Some(d) => Bounds {
            origin: d.bounds().origin + point(px(40.0), px(40.0)),
            size,
        },
        None => Bounds::centered(None, size, cx),
    };
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        display_id: display.map(|d| d.id()),
        ..Default::default()
    }
}
