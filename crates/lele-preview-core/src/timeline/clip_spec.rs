use std::path::{Path, PathBuf};

use atomic_delegate_macros::atomic_delegates;

use crate::Error;

pub struct ClipSpec {
    pub label: String,
    pub frames: u32,
    pub fps: u32,
}

#[atomic_delegates]
impl ClipSpec {
    pub fn check(&self, scene_name: &str) -> Result<(), Error> {}
    pub fn check_caps(&self, scene_name: &str) -> Result<(), Error> {}
    pub fn ffmpeg_encode(
        frames: &[PathBuf],
        fps: u32,
        out: &Path,
        scratch: &Path,
    ) -> Result<PathBuf, Error> {
    }
    #[must_use]
    pub fn ffmpeg_binary() -> String {}
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::ClipSpec;

    #[test]
    fn test_usage() {
        let spec = ClipSpec {
            label: String::from("hover_then_press"),
            frames: 3,
            fps: 30,
        };
        assert!(spec.check("press").is_ok());
        assert!(spec.check_caps("press").is_ok());
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("clip.mp4");
        assert!(ClipSpec::ffmpeg_encode(&[], 30, &out, Path::new("unused")).is_err());
        assert_ne!(ClipSpec::ffmpeg_binary(), "");
    }
}
