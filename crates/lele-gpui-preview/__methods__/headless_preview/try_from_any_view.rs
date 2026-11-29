use gpui::{AnyView, AppContext as _, Window};
use lele_preview_core::Error;

use crate::AnyViewRoot;
use crate::HeadlessPreview;

pub fn try_from_any_view(
    width: u32,
    height: u32,
    build: fn(&mut Window, &mut gpui::App) -> AnyView,
) -> Result<HeadlessPreview, Error> {
    HeadlessPreview::try_from_parts(width, height, |window, cx| {
        let view = build(window, cx);
        cx.new(|_| AnyViewRoot(view))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let preview = try_from_any_view(24, 16, |_, cx| cx.new(|_| ProofScene).into()).unwrap();
        assert_eq!(preview.window.window_id(), preview.window.window_id());
    }
}
