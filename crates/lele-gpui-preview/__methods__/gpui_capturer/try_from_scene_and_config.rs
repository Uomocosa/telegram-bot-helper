use lele_preview_core::Error;
use lele_preview_core::preview;

use crate::GpuiCapturer;
use crate::HeadlessPreview;
use crate::scene;

pub fn try_from_scene_and_config(
    scene: &scene::GpuiScene,
    config: &preview::Config,
) -> Result<GpuiCapturer, Error> {
    let headless = HeadlessPreview::try_from_any_view(config.width, config.height, scene.build)?;
    Ok(GpuiCapturer {
        preview: headless,
        config: config.clone(),
        build: scene.build,
        state_applies: scene
            .states
            .iter()
            .map(|state| (state.label.clone(), state.apply))
            .collect(),
        timeline_apply: scene.timeline.as_ref().map(|clip| clip.apply),
        lead_in_frames: config.lead_in_frames,
        advance_count: 0,
        is_warmed: false,
        pending_error: None,
    })
}

#[cfg(test)]
mod tests {
    use gpui::AppContext as _;
    use lele_preview_core::scene as core_scene;

    use super::*;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let scene = scene::GpuiScene {
            name: String::from("probe"),
            kind: core_scene::Kind::Component,
            build: |_, cx| cx.new(|_| ProofScene).into(),
            states: Vec::new(),
            timeline: None,
        };
        let capturer = try_from_scene_and_config(&scene, &preview::Config::default()).unwrap();
        assert_eq!(
            capturer.lead_in_frames,
            preview::Config::default().lead_in_frames
        );
    }
}
