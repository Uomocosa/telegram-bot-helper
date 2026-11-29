use std::path::Path;

use lele_preview_core::Error;

use crate::GpuiCapturer;

pub fn capturer_capture_frame(
    capturer: &mut GpuiCapturer,
    out: &Path,
) -> Result<image::RgbaImage, Error> {
    if let Some(error) = capturer.pending_error.take() {
        return Err(error);
    }
    let image = capturer.preview.capture_screenshot()?;
    image.save(out).map_err(|source| Error::Image {
        path: out.to_path_buf(),
        source,
    })?;
    Ok(image)
}

#[cfg(test)]
mod tests {
    use gpui::AppContext as _;
    use lele_preview_core::preview;
    use lele_preview_core::scene as core_scene;

    use super::capturer_capture_frame;
    use crate::GpuiCapturer;
    use crate::proof_scene::ProofScene;
    use crate::scene;

    #[test]
    fn test_usage() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/lele-gpui-preview-frame-test.png");
        let scene = scene::GpuiScene {
            name: String::from("probe"),
            kind: core_scene::Kind::App,
            build: |_, cx| cx.new(|_| ProofScene).into(),
            states: Vec::new(),
            timeline: None,
        };
        let config = preview::Config {
            width: 64,
            height: 48,
            ..preview::Config::default()
        };
        let mut capturer = GpuiCapturer::try_from_scene_and_config(&scene, &config).unwrap();
        let image = capturer_capture_frame(&mut capturer, &dir).unwrap();
        assert_eq!(image.dimensions(), (64, 48));
        assert!(dir.is_file());
    }
}
