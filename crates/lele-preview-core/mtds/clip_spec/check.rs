use crate::Error;
use crate::timeline;

pub fn check(spec: &timeline::ClipSpec, scene_name: &str) -> Result<(), Error> {
    if spec.frames == 0 {
        return Err(Error::Scene(format!(
            "scene `{scene_name}` timeline `{}` declares zero frames",
            spec.label
        )));
    }
    spec.check_caps(scene_name)
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::timeline;

    #[test]
    fn test_usage() {
        let zero = timeline::ClipSpec {
            label: String::from("clip"),
            frames: 0,
            fps: 30,
        };
        assert!(matches!(check(&zero, "ui"), Err(crate::Error::Scene(_))));
        let ok = timeline::ClipSpec {
            label: String::from("clip"),
            frames: 3,
            fps: 30,
        };
        assert!(check(&ok, "ui").is_ok());
    }
}
