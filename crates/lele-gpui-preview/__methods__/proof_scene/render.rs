use gpui::{Context, IntoElement, Window, div, prelude::*, rgb};

use crate::proof_scene::ProofScene;

pub fn render(
    _scene: &mut ProofScene,
    _window: &mut Window,
    _cx: &mut Context<ProofScene>,
) -> impl IntoElement {
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .bg(rgb(0x0018_1818))
        .text_color(rgb(0x00f8_f8f2))
        .text_3xl()
        .child("lele-gpui-preview")
}
// no test_usage necessary
