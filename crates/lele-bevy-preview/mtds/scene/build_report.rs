use crate::Error;
use crate::PreviewApp;
use crate::preview;
use crate::report::Report;
use crate::scene;
use lele_preview_core::pipeline;

pub fn build_report(scene: &scene::Scene, config: &preview::Config) -> Result<Report, Error> {
    scene.check()?;
    let spec = scene.spec();
    let mut capturer = PreviewApp::from_scene(scene, config);
    pipeline::Pipeline::build_report(&spec, config, &mut capturer)
}

#[cfg(test)]
mod tests {
    use crate::testing::fast_config;
    use crate::testing::scene_with;

    use super::build_report;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let report = build_report(
            &scene_with("ui", &["one room"], None),
            &fast_config(dir.path()),
        )
        .unwrap();
        assert_eq!(report.captures.len(), 1);
        assert!(report.clip.is_none());
    }
}
