use lele_preview_core::pipeline;
use lele_preview_core::timeline;

use crate::scene;

pub fn spec(scene: &scene::GpuiScene) -> pipeline::SceneSpec {
    pipeline::SceneSpec {
        name: scene.name.clone(),
        kind: scene.kind,
        states: scene
            .states
            .iter()
            .map(|state| state.label.clone())
            .collect(),
        timeline: scene.timeline.as_ref().map(|clip| timeline::ClipSpec {
            label: clip.label.clone(),
            frames: clip.frames,
            fps: clip.fps,
        }),
    }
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
            name: String::from("ui"),
            kind: core_scene::Kind::System,
            build: |_, cx| cx.new(|_| ProofScene).into(),
            states: vec![scene::GpuiState {
                label: String::from("rest"),
                apply: |_, _| {},
            }],
            timeline: Some(scene::GpuiTimeline {
                label: String::from("clip"),
                frames: 3,
                fps: 30,
                apply: |_, _| {},
            }),
        };
        let spec = spec(&scene);
        assert_eq!(spec.states, ["rest"]);
        assert_eq!(spec.timeline.expect("clip").label, "clip");
    }
}
