use std::path::Path;

use crate::Error;
use crate::PreviewApp;

pub fn capturer_capture_frame(app: &mut PreviewApp, out: &Path) -> Result<image::RgbaImage, Error> {
    let captured = app.capture(out, app.config.max_capture_frames)?;
    captured.ensure_visual(out, app.config.min_distinct_colors)?;
    image::RgbaImage::from_raw(
        captured.width(),
        captured.height(),
        captured.bytes().to_vec(),
    )
    .ok_or_else(|| Error::BlankFrame(out.display().to_string()))
}

#[cfg(test)]
mod tests {
    use crate::PreviewApp;
    use crate::testing::fast_config;
    use crate::testing::scene_with;

    use super::capturer_capture_frame;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let config = fast_config(dir.path());
        let mut app = PreviewApp::from_scene(&scene_with("demo", &["one room"], None), &config);
        let out = dir.path().join("frame.png");
        let image = capturer_capture_frame(&mut app, &out).unwrap();
        assert_eq!(image.width(), config.width);
        assert!(out.exists());
    }
}
