use atomic_delegate_macros::atomic_delegates;

use crate::Error;
use crate::scene;
use crate::timeline;

pub struct SceneSpec {
    pub name: String,
    pub kind: scene::Kind,
    pub states: Vec<String>,
    pub timeline: Option<timeline::ClipSpec>,
}

#[atomic_delegates]
impl SceneSpec {
    pub fn check(&self) -> Result<(), Error> {}
}

#[cfg(test)]
mod tests {
    use super::SceneSpec;
    use crate::Error;
    use crate::scene;
    use crate::timeline;

    #[test]
    fn test_usage() {
        let spec = SceneSpec {
            name: String::from("ui"),
            kind: scene::Kind::System,
            states: vec![String::from("rest")],
            timeline: None,
        };
        assert!(spec.check().is_ok());
        let spec = SceneSpec {
            states: vec![String::from(" ")],
            timeline: Some(timeline::ClipSpec {
                label: String::from("clip"),
                frames: 0,
                fps: 30,
            }),
            ..spec
        };
        assert!(matches!(spec.check(), Err(Error::Scene(_))));
    }
}
