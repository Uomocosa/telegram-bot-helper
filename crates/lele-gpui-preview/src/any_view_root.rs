use derive_more::Deref;
use gpui::{AnyView, Context, IntoElement, Render, Window};

#[derive(Deref)]
pub struct AnyViewRoot(pub AnyView);

#[rustfmt::skip]
impl Render for AnyViewRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        (*self).clone()
    }
}

#[cfg(test)]
mod tests {
    use gpui::AppContext as _;

    use super::*;
    use crate::HeadlessPreview;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let mut preview = HeadlessPreview::try_from_parts(16, 16, |_, cx| cx.new(|_| ProofScene))
            .expect("headless preview");
        let entity = preview.context.update(|cx| cx.new(|_| ProofScene));
        let root = AnyViewRoot(AnyView::from(entity));
        assert!(std::mem::size_of_val(&root) > 0);
    }
}
