use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;

use crate::Error;
use crate::deliver;
use crate::preview;
use crate::scene;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub path: PathBuf,
    pub artifact: deliver::Artifact,
    pub status: deliver::Status,
}

#[atomic_delegates]
impl Capture {
    #[must_use]
    pub const fn is_sendable(&self) -> bool {}
    #[must_use]
    pub const fn status_word(&self) -> &'static str {}
    #[must_use]
    pub fn is_resend_all_requested() -> bool {}
    pub fn collect(
        scene: &str,
        kind: scene::Kind,
        rendered: &[preview::RenderedState],
        out_dir: &std::path::Path,
        drift: &deliver::DriftTolerance,
    ) -> Result<Vec<Capture>, Error> {
    }
    pub fn assert_centered(&self, tolerance: u32) -> Result<(), Error> {}
    pub fn send_one(&self, caption: &str) -> Result<bool, Error> {}
    pub fn send_group(items: &[&Capture], caption: &str) -> Result<usize, Error> {}
    #[must_use]
    pub fn caption(kind: scene::Kind, scene_name: &str, items: &[&Self]) -> String {}
}

#[atomic_delegates]
impl Capture {
    pub(crate) fn drop_staged_file(&self, staging_root: &std::path::Path, scene_name: &str) {}
    pub(crate) fn stash_staged_to_unsent(
        &mut self,
        out_dir: &std::path::Path,
        scene_name: &str,
        staging_root: &std::path::Path,
    ) -> Result<(), Error> {
    }
    pub(crate) fn promote_staged_to_delivered(
        &mut self,
        out_dir: &std::path::Path,
        scene_name: &str,
        staging_root: &std::path::Path,
        resend_all: bool,
    ) -> Result<(), Error> {
    }
    pub(crate) fn clear_unsent_entry(&self, out_dir: &std::path::Path, scene_name: &str) {}
    pub(crate) fn send_album(items: &[&Capture], caption: &str) -> Result<usize, Error> {}
}

#[rustfmt::skip]
impl Capture {
    pub(crate) fn is_mp4(&self) -> bool { self.path.extension().and_then(std::ffi::OsStr::to_str) == Some("mp4") }
}

impl Capture {
    pub(crate) const fn telegram_media_kind(&self) -> telegram_bot_helper::MediaKind {
        match self.artifact.media {
            deliver::Media::Png => telegram_bot_helper::MediaKind::Photo,
            deliver::Media::Mp4 => telegram_bot_helper::MediaKind::Video,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::deliver;
    use crate::testing::capture;

    #[test]
    fn test_usage() {
        assert!(
            capture(
                "out/ui__one.png",
                "one",
                deliver::Media::Png,
                deliver::Status::New
            )
            .is_sendable()
        );
        assert!(
            !capture(
                "out/ui__one.png",
                "one",
                deliver::Media::Png,
                deliver::Status::Same
            )
            .is_sendable()
        );
        assert_eq!(
            capture(
                "out/ui__one.png",
                "one",
                deliver::Media::Png,
                deliver::Status::Changed
            )
            .status_word(),
            "changed"
        );
        let png = capture(
            "out/ui__one.png",
            "one",
            deliver::Media::Png,
            deliver::Status::New,
        );
        assert!(!png.is_mp4());
        assert_eq!(
            png.telegram_media_kind(),
            telegram_bot_helper::MediaKind::Photo
        );
        let mut clip = capture(
            "out/ui__one.png",
            "one",
            deliver::Media::Png,
            deliver::Status::New,
        );
        clip.path = std::path::PathBuf::from("out/ui__clip.mp4");
        clip.artifact.media = deliver::Media::Mp4;
        assert!(clip.is_mp4());
        assert_eq!(
            clip.telegram_media_kind(),
            telegram_bot_helper::MediaKind::Video
        );
    }
}
