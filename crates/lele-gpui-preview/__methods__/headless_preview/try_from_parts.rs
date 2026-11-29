use std::sync::Arc;

use gpui::{
    AnyWindowHandle, Entity, HeadlessAppContext, Pixels, PlatformHeadlessRenderer, Render, Window,
    size,
};
use gpui_wgpu::WgpuHeadlessRenderer;
use lele_preview_core::Error;

use crate::embedded_assets::EmbeddedAssets;
use crate::headless_preview::HeadlessPreview;

pub fn try_from_parts<V: Render + 'static>(
    width: u32,
    height: u32,
    build: impl FnOnce(&mut Window, &mut gpui::App) -> Entity<V>,
) -> Result<HeadlessPreview, Error> {
    let mut context = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(EmbeddedAssets),
        || {
            WgpuHeadlessRenderer::new().map(|renderer| {
                let boxed: Box<dyn PlatformHeadlessRenderer> = Box::new(renderer);
                Some(boxed)
            })
        },
    );
    context
        .text_system()
        .add_fonts(vec![EmbeddedAssets::font_bytes()])
        .map_err(|error| Error::Gpui(error.to_string()))?;
    let window = AnyWindowHandle::from(
        context
            .open_window(size(Pixels::from(width), Pixels::from(height)), build)
            .map_err(|error| Error::Gpui(error.to_string()))?,
    );
    context.simulate_window_scale_factor_change(window, 1.0);
    Ok(HeadlessPreview { context, window })
}

#[cfg(test)]
mod tests {
    use gpui::AppContext as _;

    use super::*;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let preview = try_from_parts(64, 48, |_, cx| cx.new(|_| ProofScene)).unwrap();
        assert!(
            preview
                .context
                .text_system()
                .all_font_names()
                .contains(&String::from("DejaVu Sans"))
        );
    }
}
