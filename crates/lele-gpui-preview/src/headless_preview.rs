use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
use lele_preview_core::Error;

pub struct HeadlessPreview {
    pub context: gpui::HeadlessAppContext,
    pub window: gpui::AnyWindowHandle,
}

#[atomic_delegates]
impl HeadlessPreview {
    pub fn try_from_parts<V: gpui::Render + 'static>(
        width: u32,
        height: u32,
        build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V>,
    ) -> Result<Self, Error> {
    }
    pub fn try_from_any_view(
        width: u32,
        height: u32,
        build: fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView,
    ) -> Result<Self, Error> {
    }
}

#[atomic_delegates]
impl HeadlessPreview {
    pub fn capture_screenshot(&mut self) -> Result<image::RgbaImage, Error> {}
}

#[rustfmt::skip]
impl HeadlessPreview {
    pub fn advance_clock(&self, step: Duration) { self.context.advance_clock(step) }
    pub fn run_until_parked(&self) { self.context.run_until_parked() }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui::AppContext as _;

    use super::*;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let mut preview = HeadlessPreview::try_from_parts(320, 200, |_, cx| cx.new(|_| ProofScene))
            .expect("headless preview");
        preview.run_until_parked();
        preview.advance_clock(Duration::from_millis(16));
        let image = preview.capture_screenshot().expect("headless screenshot");
        assert_eq!(image.dimensions(), (320, 200));
        let distinct: HashSet<_> = image.as_raw().chunks(4).collect();
        assert!(distinct.len() > 1, "headless screenshot is blank");
        let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/lele-gpui-preview-proof.png");
        image.save(output).expect("save proof png");
    }
}
