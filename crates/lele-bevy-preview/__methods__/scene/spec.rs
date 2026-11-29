use crate::scene;
use lele_preview_core::pipeline;

#[must_use]
pub fn spec(scene: &scene::Scene) -> pipeline::SceneSpec {
    pipeline::SceneSpec {
        name: scene.name.clone(),
        kind: scene.kind,
        states: scene
            .states
            .iter()
            .map(|state| state.label.clone())
            .collect(),
        timeline: scene
            .timeline
            .as_ref()
            .map(|timeline| lele_preview_core::timeline::ClipSpec {
                label: timeline.label.clone(),
                frames: timeline.frames,
                fps: timeline.fps,
            }),
    }
}

#[cfg(test)]
mod tests {
    use super::spec;
    use crate::testing::noop;
    use crate::testing::scene_with;
    use crate::testing::timeline_with;

    #[test]
    fn test_usage() {
        let scene = scene_with(
            "ui",
            &["rest", "hover"],
            Some(timeline_with("clip", 3, 30, noop)),
        );
        let spec = spec(&scene);
        assert_eq!(spec.name, "ui");
        assert_eq!(spec.states, ["rest", "hover"]);
        let timeline = spec.timeline.unwrap();
        assert_eq!(timeline.label, "clip");
        assert_eq!(timeline.fps, 30);
    }
}
