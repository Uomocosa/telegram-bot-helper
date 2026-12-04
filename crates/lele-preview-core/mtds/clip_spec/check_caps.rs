use crate::Error;
use crate::timeline;
use crate::timeline::{MAX_FPS, MAX_TIMELINE_FRAMES};

pub fn check_caps(spec: &timeline::ClipSpec, scene_name: &str) -> Result<(), Error> {
    if spec.frames > MAX_TIMELINE_FRAMES {
        return Err(Error::Scene(format!(
            "scene `{scene_name}` timeline `{}` declares {} frames, over the cap of {MAX_TIMELINE_FRAMES}",
            spec.label, spec.frames
        )));
    }
    if spec.fps == 0 || spec.fps > MAX_FPS {
        return Err(Error::Scene(format!(
            "scene `{scene_name}` timeline `{}` fps {} is outside 1..={MAX_FPS}",
            spec.label, spec.fps
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_caps;
    use crate::timeline;
    use crate::timeline::{MAX_FPS, MAX_TIMELINE_FRAMES};

    #[test]
    fn test_usage() {
        let too_many = timeline::ClipSpec {
            label: String::from("clip"),
            frames: MAX_TIMELINE_FRAMES + 1,
            fps: 30,
        };
        assert!(matches!(
            check_caps(&too_many, "ui"),
            Err(crate::Error::Scene(_))
        ));
        let bad_fps = timeline::ClipSpec {
            label: String::from("clip"),
            frames: 3,
            fps: MAX_FPS + 1,
        };
        assert!(matches!(
            check_caps(&bad_fps, "ui"),
            Err(crate::Error::Scene(_))
        ));
        let ok = timeline::ClipSpec {
            label: String::from("clip"),
            frames: 3,
            fps: 30,
        };
        assert!(check_caps(&ok, "ui").is_ok());
    }
}
