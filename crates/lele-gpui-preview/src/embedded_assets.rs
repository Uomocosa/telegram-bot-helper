use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

pub struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == "fonts/DejaVuSans.ttf" {
            return Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/DejaVuSans.ttf"
            ))));
        }
        Ok(None)
    }

    #[rustfmt::skip]
    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> { Ok(vec![SharedString::from("fonts/DejaVuSans.ttf")]) }
}

#[rustfmt::skip]
impl EmbeddedAssets {
    #[must_use]
    pub const fn font_bytes() -> Cow<'static, [u8]> { Cow::Borrowed(include_bytes!("../assets/DejaVuSans.ttf")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let assets = EmbeddedAssets;
        assert!(!EmbeddedAssets::font_bytes().is_empty());
        assert!(
            assets
                .load("fonts/DejaVuSans.ttf")
                .expect("embedded font")
                .is_some()
        );
    }
}
