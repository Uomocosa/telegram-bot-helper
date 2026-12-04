use std::path::PathBuf;

use crate::pipeline;
use crate::preview;

#[must_use]
pub fn scratch_dir(spec: &pipeline::SceneSpec, config: &preview::Config) -> PathBuf {
    let folder = format!("{}_frames", spec.name);
    config.out_dir.join(folder)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::scratch_dir;
    use crate::pipeline;
    use crate::preview;
    use crate::scene;

    #[test]
    fn test_usage() {
        let config = preview::Config {
            out_dir: PathBuf::from("out"),
            ..preview::Config::default()
        };
        let spec = |name: &str| pipeline::SceneSpec {
            name: String::from(name),
            kind: scene::Kind::System,
            states: Vec::new(),
            timeline: None,
        };
        assert_eq!(
            scratch_dir(&spec("ui"), &config),
            PathBuf::from("out/ui_frames")
        );
        assert_eq!(
            scratch_dir(&spec("press_flow"), &config),
            PathBuf::from("out/press_flow_frames")
        );
    }
}
