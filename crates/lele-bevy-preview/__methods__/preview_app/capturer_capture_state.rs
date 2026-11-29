use std::path::Path;

use crate::Error;
use crate::PreviewApp;
use crate::scene;

pub fn capturer_capture_state(
    app: &PreviewApp,
    label: &str,
    out: &Path,
) -> Result<image::RgbaImage, Error> {
    let apply = app
        .state_applies
        .iter()
        .find(|(name, _)| name == label)
        .map(|(_, apply)| *apply)
        .ok_or_else(|| Error::Scene(format!("state `{label}` is not declared")))?;
    let mut bevy_app = bevy::prelude::App::new();
    bevy_app.init_resource::<scene::Clock>();
    (app.build)(&mut bevy_app);
    let target = PreviewApp::install_harness(&mut bevy_app, &app.config);
    let mut fresh = PreviewApp {
        app: bevy_app,
        target,
        config: app.config.clone(),
        build: app.build,
        state_applies: Vec::new(),
        timeline_apply: None,
        lead_in_frames: 0,
        advance_count: 0,
        is_warmed: true,
    };
    fresh.warmup();
    apply(fresh.app.world_mut());
    fresh.app.update();
    let captured = fresh.settled(
        out,
        app.config.max_capture_frames,
        app.config.min_distinct_colors,
    )?;
    image::RgbaImage::from_raw(
        captured.width(),
        captured.height(),
        captured.bytes().to_vec(),
    )
    .ok_or_else(|| Error::BlankFrame(out.display().to_string()))
}

#[cfg(test)]
mod tests {
    use crate::Error;
    use crate::PreviewApp;
    use crate::testing::fast_config;
    use crate::testing::scene_with;

    use super::capturer_capture_state;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let config = fast_config(dir.path());
        let app = PreviewApp::from_scene(&scene_with("demo", &["one room"], None), &config);
        let out = dir.path().join("state.png");
        let image = capturer_capture_state(&app, "one room", &out).unwrap();
        assert_eq!(image.width(), config.width);
        assert!(out.exists());
        assert!(matches!(
            capturer_capture_state(&app, "missing", &out),
            Err(Error::Scene(_))
        ));
    }
}
