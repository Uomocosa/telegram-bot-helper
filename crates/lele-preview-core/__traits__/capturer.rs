use std::path::Path;
use std::time::Duration;

use crate::Error;

pub trait Capturer {
    /// # Errors
    /// Returns an error if the state cannot be rendered.
    fn capture_state(&mut self, label: &str, out: &Path) -> Result<image::RgbaImage, Error>;
    fn advance(&mut self, step: Duration);
    /// # Errors
    /// Returns an error if the frame cannot be rendered.
    fn capture_frame(&mut self, out: &Path) -> Result<image::RgbaImage, Error>;
}
// no test_usage necessary
