use crate::Error;
use crate::pipeline;

pub fn check(spec: &pipeline::SceneSpec) -> Result<(), Error> {
    if spec.name.trim().is_empty() {
        return Err(Error::Scene(String::from("scene name must not be empty")));
    }
    if spec.states.is_empty() {
        return Err(Error::Scene(format!(
            "scene `{}` declares no states, so it would render nothing",
            spec.name
        )));
    }
    for state in &spec.states {
        if state.trim().is_empty() {
            return Err(Error::Scene(format!(
                "scene `{}` has a state with an empty label",
                spec.name
            )));
        }
    }
    if let Some(timeline) = &spec.timeline {
        timeline.check(&spec.name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::Error;
    use crate::pipeline;
    use crate::scene;

    #[test]
    fn test_usage() {
        let spec = pipeline::SceneSpec {
            name: String::from("ui"),
            kind: scene::Kind::System,
            states: vec![String::from("rest")],
            timeline: None,
        };
        assert!(check(&spec).is_ok());
        let spec = pipeline::SceneSpec {
            states: Vec::new(),
            ..spec
        };
        assert!(matches!(check(&spec), Err(Error::Scene(_))));
    }
}
