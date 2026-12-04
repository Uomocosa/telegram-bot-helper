use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use lele_preview_core::Error;

use crate::GpuiCapturer;
use crate::HeadlessPreview;

pub fn capturer_capture_state(
    capturer: &GpuiCapturer,
    label: &str,
    out: &Path,
) -> Result<image::RgbaImage, Error> {
    let apply = capturer
        .state_applies
        .iter()
        .find(|(name, _)| name == label)
        .map(|(_, apply)| *apply)
        .ok_or_else(|| Error::Scene(format!("state `{label}` is not declared")))?;
    let mut preview = HeadlessPreview::try_from_any_view(
        capturer.config.width,
        capturer.config.height,
        capturer.build,
    )?;
    for _ in 0..capturer.config.warmup_frames {
        preview.advance_clock(Duration::from_millis(16));
        preview.run_until_parked();
    }
    let window = preview.window;
    preview
        .context
        .update_window(window, |_, window, cx| apply(window, cx))
        .map_err(|error| Error::Gpui(error.to_string()))?;
    for _ in 0..capturer.config.lead_in_frames {
        preview.advance_clock(Duration::from_millis(16));
        preview.run_until_parked();
        preview
            .context
            .update_window(window, |_, window, _| window.refresh())
            .map_err(|error| Error::Gpui(error.to_string()))?;
    }
    preview.run_until_parked();
    let image = preview.capture_screenshot()?;
    image.save(out).map_err(|source| Error::Image {
        path: out.to_path_buf(),
        source,
    })?;
    let distinct = image.as_raw().chunks(4).collect::<HashSet<_>>().len();
    if distinct < capturer.config.min_distinct_colors {
        return Err(Error::NoVisual {
            path: out.display().to_string(),
            distinct,
            min: capturer.config.min_distinct_colors,
        });
    }
    Ok(image)
}

#[cfg(test)]
mod tests {
    use gpui::AppContext as _;
    use lele_preview_core::preview;
    use lele_preview_core::scene as core_scene;

    use super::capturer_capture_state;
    use crate::GpuiCapturer;
    use crate::proof_scene::ProofScene;
    use crate::scene;

    #[test]
    fn test_usage() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/lele-gpui-preview-state-test.png");
        let scene = scene::GpuiScene {
            name: String::from("probe"),
            kind: core_scene::Kind::System,
            build: |_, cx| cx.new(|_| ProofScene).into(),
            states: vec![scene::GpuiState {
                label: String::from("rest"),
                apply: |_, _| {},
            }],
            timeline: None,
        };
        let config = preview::Config {
            width: 64,
            height: 48,
            warmup_frames: 0,
            lead_in_frames: 3,
            ..preview::Config::default()
        };
        let capturer = GpuiCapturer::try_from_scene_and_config(&scene, &config).unwrap();
        let image = capturer_capture_state(&capturer, "rest", &dir).unwrap();
        assert_eq!(image.dimensions(), (64, 48));
        assert!(dir.is_file());
    }
}
