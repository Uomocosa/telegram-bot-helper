use atomic_delegate_macros::atomic_delegate;
use gpui::{Window, prelude::*};

pub struct ProofScene;

impl Render for ProofScene {
    #[atomic_delegate(ProofScene, Render)]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let scene = ProofScene;
        assert_eq!(std::mem::size_of_val(&scene), 0);
    }
}
