use atomic_delegate_macros::atomic_delegates;
use lele_preview_core::Error;
use lele_preview_core::pipeline;
use lele_preview_core::preview;
use lele_preview_core::report::Report;
use lele_preview_core::scene as core_scene;

#[cfg(test)]
use gpui::{AppContext as _, ParentElement, Styled};
#[cfg(test)]
use lele_preview_core::deliver;
#[cfg(test)]
use lele_preview_core::testing::recording_send;
#[cfg(test)]
use std::path::{Path, PathBuf};

use crate::scene;

pub struct GpuiScene {
    pub name: String,
    pub kind: core_scene::Kind,
    pub build: fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView,
    pub states: Vec<scene::GpuiState>,
    pub timeline: Option<scene::GpuiTimeline>,
}

#[atomic_delegates]
impl GpuiScene {
    pub fn run(&self, config: &preview::Config) -> Result<Report, Error> {}
    pub fn centered(
        view: impl gpui::IntoElement,
        window: &mut gpui::Window,
    ) -> impl gpui::IntoElement {
    }
}

#[atomic_delegates]
impl GpuiScene {
    pub(crate) fn spec(&self) -> pipeline::SceneSpec {}
}

#[cfg(test)]
static TEST_VALUE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[cfg(test)]
struct CountingScene;

#[cfg(test)]
impl gpui::Render for CountingScene {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let value = TEST_VALUE.load(std::sync::atomic::Ordering::SeqCst);
        GpuiScene::centered(
            gpui::div()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::rgb(0x0018_1818))
                .text_color(gpui::rgb(0x00f8_f8f2))
                .text_3xl()
                .child(format!("count {value}")),
            window,
        )
    }
}

#[cfg(test)]
fn counting_build(_window: &mut gpui::Window, cx: &mut gpui::App) -> gpui::AnyView {
    cx.new(|_| CountingScene).into()
}

#[cfg(test)]
fn reset_value(window: &mut gpui::Window, _cx: &mut gpui::App) {
    TEST_VALUE.store(0, std::sync::atomic::Ordering::SeqCst);
    window.refresh();
}

#[cfg(test)]
fn grow_value(window: &mut gpui::Window, _cx: &mut gpui::App) {
    TEST_VALUE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    window.refresh();
}

#[cfg(test)]
fn out_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/lele-gpui-preview-e2e");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("e2e output directory");
    dir
}

#[cfg(test)]
fn config(dir: &Path) -> preview::Config {
    preview::Config {
        out_dir: dir.to_path_buf(),
        width: 320,
        height: 200,
        warmup_frames: 1,
        lead_in_frames: 2,
        max_capture_frames: 60,
        send_preview_group: recording_send,
        ..preview::Config::default()
    }
}

#[cfg(test)]
fn scene() -> GpuiScene {
    GpuiScene {
        name: String::from("gpui_card"),
        kind: core_scene::Kind::System,
        build: counting_build,
        states: vec![
            scene::GpuiState {
                label: String::from("rest"),
                apply: reset_value,
            },
            scene::GpuiState {
                label: String::from("count one"),
                apply: grow_value,
            },
        ],
        timeline: Some(scene::GpuiTimeline {
            label: String::from("counting"),
            frames: 4,
            fps: 10,
            apply: grow_value,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        unsafe { std::env::remove_var("LELE_PREVIEW_DRY_RUN") };
        let dir = out_dir();
        let config = config(&dir);
        let scene = scene();

        let first = scene.run(&config).expect("first delivery");
        assert_eq!(first.captures.len(), 2);
        assert_eq!(first.captures[0].status, deliver::Status::New);
        assert!(first.captures[0].path.is_file());
        let clip = first.clip.as_ref().expect("mp4 clip");
        assert_eq!(clip.status, deliver::Status::New);
        assert!(clip.path.is_file());

        unsafe { std::env::set_var("LELE_PREVIEW_DRY_RUN", "1") };
        let second = scene.run(&config).expect("dry-run delivery");
        unsafe { std::env::remove_var("LELE_PREVIEW_DRY_RUN") };
        assert_eq!(second.captures[0].status, deliver::Status::Same);
        assert_eq!(
            second.clip.as_ref().map(|clip| clip.status),
            Some(deliver::Status::Same)
        );
    }
}
