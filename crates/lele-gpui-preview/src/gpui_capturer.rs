use std::path::Path;
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
use lele_preview_core::Error;
use lele_preview_core::preview;
use lele_preview_core::traits::Capturer;

#[cfg(test)]
use crate::proof_scene::ProofScene;
#[cfg(test)]
use gpui::AppContext as _;

use crate::HeadlessPreview;
use crate::scene;

type StateApplies = Vec<(String, fn(&mut gpui::Window, &mut gpui::App))>;

pub struct GpuiCapturer {
    pub preview: HeadlessPreview,
    pub config: preview::Config,
    pub(crate) build: fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView,
    pub(crate) state_applies: StateApplies,
    pub(crate) timeline_apply: Option<fn(&mut gpui::Window, &mut gpui::App)>,
    pub(crate) lead_in_frames: u32,
    pub(crate) advance_count: u32,
    pub(crate) is_warmed: bool,
    pub(crate) pending_error: Option<Error>,
}

#[atomic_delegates]
impl GpuiCapturer {
    pub fn try_from_scene_and_config(
        scene: &scene::GpuiScene,
        config: &preview::Config,
    ) -> Result<Self, Error> {
    }
}

#[atomic_delegates]
impl Capturer for GpuiCapturer {
    fn capture_state(&mut self, label: &str, out: &Path) -> Result<image::RgbaImage, Error> {}
    fn advance(&mut self, step: Duration) {}
    fn capture_frame(&mut self, out: &Path) -> Result<image::RgbaImage, Error> {}
}

#[cfg(test)]
fn probe_build(_window: &mut gpui::Window, cx: &mut gpui::App) -> gpui::AnyView {
    cx.new(|_| ProofScene).into()
}

#[cfg(test)]
mod tests {
    use lele_preview_core::scene as core_scene;

    use super::*;

    #[test]
    fn test_usage() {
        let scene = scene::GpuiScene {
            name: String::from("probe"),
            kind: core_scene::Kind::System,
            build: probe_build,
            states: Vec::new(),
            timeline: None,
        };
        let capturer = GpuiCapturer::try_from_scene_and_config(&scene, &preview::Config::default())
            .expect("gpui capturer");
        assert_eq!(capturer.advance_count, 0);
    }
}
