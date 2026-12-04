use image::RgbaImage;
use lele_preview_core::Error;

use crate::headless_preview::HeadlessPreview;

pub fn capture_screenshot(preview: &mut HeadlessPreview) -> Result<RgbaImage, Error> {
    preview
        .context
        .capture_screenshot(preview.window)
        .map_err(|error| Error::Gpui(error.to_string()))
}

#[cfg(test)]
mod tests {
    use gpui::AppContext as _;

    use super::*;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let mut preview = HeadlessPreview::try_from_parts(32, 24, |_, cx| cx.new(|_| ProofScene))
            .expect("headless preview");
        preview.run_until_parked();
        let image = capture_screenshot(&mut preview).expect("headless screenshot");
        assert_eq!(image.dimensions(), (32, 24));
    }
}
