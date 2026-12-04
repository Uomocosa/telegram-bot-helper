use gpui::{IntoElement, ParentElement, Styled, Window, div};

pub fn centered(view: impl IntoElement, _window: &mut Window) -> impl IntoElement {
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .child(view)
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, IntoElement};

    use super::centered;
    use crate::HeadlessPreview;
    use crate::proof_scene::ProofScene;

    #[test]
    fn test_usage() {
        let mut preview = HeadlessPreview::try_from_parts(8, 8, |_, cx| cx.new(|_| ProofScene))
            .expect("headless preview");
        let window = preview.window;
        let element = preview
            .context
            .update_window(window, |_, window, _| {
                centered(gpui::div(), window).into_any_element()
            })
            .expect("centred element");
        assert!(std::mem::size_of_val(&element) > 0);
    }
}
