//! What the pointer looks like while it holds something, wherever it goes.
use gpui_kit::{
    App, Context, CursorStyle, Entity, IntoElement, Pixels, Point, Render, Window, canvas, div,
    prelude::*,
};

/// A drag that shows nothing under the pointer.
pub(crate) struct NoPreview;

impl Render for NoPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Starts a drag that keeps the closed hand until it ends. For `on_drag`.
pub(crate) fn hold<T>(
    _: &T,
    _: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<NoPreview> {
    close_hand(window, cx);
    cx.new(|_| NoPreview)
}

/// Closes the hand for the drag that is starting. Call it while its preview is made.
pub(crate) fn close_hand(window: &mut Window, cx: &mut App) {
    // The drag takes the cursor of its element, and exists only after the preview.
    window.defer(cx, |window, cx| {
        cx.set_active_drag_cursor_style(CursorStyle::ClosedHand, window);
    });
}

/// Keeps `cursor` over the whole window while it is drawn, for what follows the
/// pointer by itself.
pub(crate) fn keep_cursor(cursor: CursorStyle) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| window.set_window_cursor_style(cursor),
    )
    .absolute()
    .size_0()
}
