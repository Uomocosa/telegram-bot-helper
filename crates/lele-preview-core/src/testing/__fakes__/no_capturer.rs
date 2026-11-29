use std::path::Path;
use std::time::Duration;

use crate::Error;
use crate::traits::Capturer;

pub struct NoCapturer;

#[rustfmt::skip]
impl Capturer for NoCapturer {
    fn capture_state(&mut self, _label: &str, _out: &Path) -> Result<image::RgbaImage, Error> { Err(Error::NoFrame(0)) }
    fn advance(&mut self, step: Duration) { let _ = step; }
    fn capture_frame(&mut self, _out: &Path) -> Result<image::RgbaImage, Error> { Err(Error::NoFrame(0)) }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::NoCapturer;
    use crate::Error;
    use crate::traits::Capturer;

    #[test]
    fn test_usage() {
        let mut capturer = NoCapturer;
        assert!(matches!(
            capturer.capture_frame(Path::new("out.png")),
            Err(Error::NoFrame(0))
        ));
    }
}
