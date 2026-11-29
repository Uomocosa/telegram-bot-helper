use lele_preview_core::timeline;

use crate::Error;
use crate::scene;

pub fn check_timeline(scene: &scene::Scene) -> Result<(), Error> {
    let Some(declared) = scene.timeline.as_ref() else {
        return Ok(());
    };
    let spec = timeline::ClipSpec {
        label: declared.label.clone(),
        frames: declared.frames,
        fps: declared.fps,
    };
    spec.check(&scene.name)
}

#[cfg(test)]
mod tests {
    use super::check_timeline;
    use crate::Error;
    use crate::scene;
    use crate::testing::noop;
    use crate::testing::scene_with;
    use crate::testing::timeline_with;

    #[test]
    fn test_usage() {
        let scene = scene::Scene {
            name: String::from("ui"),
            kind: scene::Kind::System,
            build: |_app| {},
            states: Vec::new(),
            timeline: None,
        };
        assert!(check_timeline(&scene).is_ok());
        let zero = scene_with("ui", &["rest"], Some(timeline_with("clip", 0, 30, noop)));
        assert!(matches!(check_timeline(&zero), Err(Error::Scene(_))));
    }
}
