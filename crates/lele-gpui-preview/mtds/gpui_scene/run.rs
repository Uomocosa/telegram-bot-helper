use lele_preview_core::Error;
use lele_preview_core::pipeline;
use lele_preview_core::preview;
use lele_preview_core::report::Report;

use crate::GpuiCapturer;
use crate::scene;

pub fn run(scene: &scene::GpuiScene, config: &preview::Config) -> Result<Report, Error> {
    let mut capturer = GpuiCapturer::try_from_scene_and_config(scene, config)?;
    pipeline::Pipeline::run(&scene.spec(), config, &mut capturer)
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
            kind: core_scene::Kind::System,
            build: |_, cx| cx.new(|_| ProofScene).into(),
            states: Vec::new(),
            timeline: None,
        };
        assert!(run(&scene, &preview::Config::default()).is_err());
    }
}
