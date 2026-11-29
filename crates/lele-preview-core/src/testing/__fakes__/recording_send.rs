use crate::Error;
use crate::deliver;

pub const RECORDING_SEND: fn(&[&deliver::Capture], &str) -> Result<usize, Error> =
    |items, caption| {
        let _ = caption;
        if items.is_empty() {
            return Err(Error::Scene(String::from("empty chunk")));
        }
        Ok(items.len())
    };

#[cfg(test)]
mod tests {
    use super::RECORDING_SEND;
    use crate::deliver;
    use crate::testing::capture;

    #[test]
    fn test_usage() {
        let item = capture(
            "shot.png",
            "rest",
            deliver::Media::Png,
            deliver::Status::New,
        );
        assert_eq!(RECORDING_SEND(&[&item], "caption").unwrap(), 1);
    }
}
