//! Picking a color from anywhere on the screen. Only macOS offers this to
//! applications, so elsewhere the button does not show.

pub(super) const AVAILABLE: bool = cfg!(target_os = "macos");

/// Shows the system's loupe. Nothing is sent when the person cancels.
#[cfg(target_os = "macos")]
pub(super) fn pick() -> futures_channel::oneshot::Receiver<super::ColorValue> {
    use super::ColorValue;
    use block2::RcBlock;
    use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
    use std::cell::Cell;

    let (send, receive) = futures_channel::oneshot::channel();
    let send = Cell::new(Some(send));
    let picked = RcBlock::new(move |color: *mut NSColor| {
        // SAFETY: the sampler passes a live color, or null when canceled.
        let color = unsafe { color.as_ref() }
            .and_then(|color| color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()));
        let sender = send.take();
        if let (Some(color), Some(sender)) = (color, sender) {
            let byte = |part: f64| (part.clamp(0., 1.) * 255.).round() as u32;
            let [r, g, b] = [
                color.redComponent(),
                color.greenComponent(),
                color.blueComponent(),
            ]
            .map(byte);
            // The panel may have closed in the meantime.
            let _ = sender.send(ColorValue::from(r << 16 | g << 8 | b));
        }
    });
    // SAFETY: called on the main thread, from a click. The sampler retains
    // itself and the block until it is done.
    unsafe { NSColorSampler::new().showSamplerWithSelectionHandler(&picked) };
    receive
}
