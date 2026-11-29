use std::time::Duration;

use crate::GpuiCapturer;
use crate::HeadlessPreview;

pub fn capturer_advance(capturer: &mut GpuiCapturer, step: Duration) {
    if capturer.advance_count == 0 {
        match HeadlessPreview::try_from_any_view(
            capturer.config.width,
            capturer.config.height,
            capturer.build,
        ) {
            Ok(fresh) => capturer.preview = fresh,
            Err(error) => capturer.pending_error = Some(error),
        }
    }
    if !capturer.is_warmed {
        for _ in 0..capturer.config.warmup_frames {
            capturer.preview.advance_clock(step);
            capturer.preview.run_until_parked();
        }
        capturer.is_warmed = true;
    }
    if capturer.advance_count >= capturer.lead_in_frames
        && let Some(apply) = capturer.timeline_apply
    {
        let window = capturer.preview.window;
        let _ = capturer
            .preview
            .context
            .update_window(window, |_, window, cx| apply(window, cx));
    }
    capturer.preview.advance_clock(step);
    capturer.preview.run_until_parked();
    capturer.advance_count = capturer.advance_count.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::AppContext as _;
    use lele_preview_core::preview;
    use lele_preview_core::scene as core_scene;

    use super::capturer_advance;
    use crate::GpuiCapturer;
    use crate::proof_scene::ProofScene;
    use crate::scene;

    #[test]
    fn test_usage() {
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
        capturer_advance(&mut capturer, Duration::from_millis(16));
        assert_eq!(capturer.advance_count, 1);
    }
}
