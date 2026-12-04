use crate::Error;
use crate::pipeline;
use crate::preview;
use crate::report::Report;
use crate::traits::Capturer;

pub fn run(
    spec: &pipeline::SceneSpec,
    config: &preview::Config,
    capturer: &mut impl Capturer,
) -> Result<Report, Error> {
    let mut report = pipeline::Pipeline::build_report(spec, config, capturer)?;
    pipeline::Pipeline::deliver_report(spec, &mut report, config)?;
    pipeline::Pipeline::announce_artifacts(&report.captures, report.clip.as_ref());
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::pipeline;
    use crate::preview;
    use crate::scene;
    use crate::testing::fakes::no_capturer::NoCapturer;

    #[test]
    fn test_usage() {
        let spec = pipeline::SceneSpec {
            name: String::from("ui"),
            kind: scene::Kind::System,
            states: Vec::new(),
            timeline: None,
        };
        assert!(
            run(&spec, &preview::Config::default(), &mut NoCapturer).is_err(),
            "an invalid scene is rejected before delivery"
        );
    }
}
