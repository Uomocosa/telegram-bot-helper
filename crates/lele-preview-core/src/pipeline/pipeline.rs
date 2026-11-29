use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;

use crate::Error;
use crate::deliver;
use crate::pipeline;
use crate::preview;
use crate::report::Report;
use crate::traits::Capturer;

pub struct Pipeline;

#[atomic_delegates]
impl Pipeline {
    pub fn run(
        spec: &pipeline::SceneSpec,
        config: &preview::Config,
        capturer: &mut impl Capturer,
    ) -> Result<Report, Error> {
    }
    pub fn build_report(
        spec: &pipeline::SceneSpec,
        config: &preview::Config,
        capturer: &mut impl Capturer,
    ) -> Result<Report, Error> {
    }
    pub fn deliver_report(
        spec: &pipeline::SceneSpec,
        report: &mut Report,
        config: &preview::Config,
    ) -> Result<usize, Error> {
    }
    pub fn scratch_dir(spec: &pipeline::SceneSpec, config: &preview::Config) -> PathBuf {}
}

#[atomic_delegates]
impl Pipeline {
    pub(crate) fn announce_artifacts(
        captures: &[deliver::Capture],
        clip: Option<&deliver::Capture>,
    ) {
    }
    pub(crate) fn send_fresh_delivery_and_record(
        spec: &pipeline::SceneSpec,
        fresh: &mut deliver::FreshDelivery,
        config: &preview::Config,
        staging_root: &Path,
        log: &deliver::DeliveryLog,
    ) -> Result<usize, Error> {
    }
    pub(crate) fn stash_positions_to_unsent(
        spec: &pipeline::SceneSpec,
        fresh: &mut deliver::FreshDelivery,
        positions: &[(usize, bool)],
        config: &preview::Config,
        staging_root: &Path,
    ) {
    }
    pub(crate) fn settle_positions_sent(
        spec: &pipeline::SceneSpec,
        fresh: &mut deliver::FreshDelivery,
        positions: &[(usize, bool)],
        config: &preview::Config,
        staging_root: &Path,
        resend_all: bool,
    ) {
    }
    pub(crate) fn drop_positions_staged(
        spec: &pipeline::SceneSpec,
        fresh: &mut deliver::FreshDelivery,
        positions: &[(usize, bool)],
        config: &preview::Config,
        staging_root: &Path,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::Pipeline;
    use crate::pipeline;
    use crate::preview;
    use crate::scene;

    #[test]
    fn test_usage() {
        let spec = pipeline::SceneSpec {
            name: String::from("ui"),
            kind: scene::Kind::System,
            states: Vec::new(),
            timeline: None,
        };
        assert!(Pipeline::scratch_dir(&spec, &preview::Config::default()).ends_with("ui_frames"));
    }
}
