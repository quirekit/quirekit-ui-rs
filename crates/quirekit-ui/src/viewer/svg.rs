//! An SVG renderer of our own, for dropping the fonts it reads. Those of the
//! application's renderer stay until it quits.

use std::sync::Arc;

use gpui_kit::{App, AssetSource, SvgRenderer, TextSystem};

/// `SvgRenderer::new` as GPUI 0.3 has it, or with the text system, as later
/// versions do. The arguments tell the two apart.
trait Create<Arguments> {
    fn create(self, cx: &App) -> SvgRenderer;
}

impl<F: FnOnce(Arc<dyn AssetSource>) -> SvgRenderer> Create<(Arc<dyn AssetSource>,)> for F {
    fn create(self, cx: &App) -> SvgRenderer {
        self(cx.asset_source().clone())
    }
}

impl<F> Create<(Arc<dyn AssetSource>, Arc<TextSystem>)> for F
where
    F: FnOnce(Arc<dyn AssetSource>, Arc<TextSystem>) -> SvgRenderer,
{
    fn create(self, cx: &App) -> SvgRenderer {
        self(cx.asset_source().clone(), cx.text_system().clone())
    }
}

pub(crate) fn svg_renderer(cx: &App) -> SvgRenderer {
    SvgRenderer::new.create(cx)
}
