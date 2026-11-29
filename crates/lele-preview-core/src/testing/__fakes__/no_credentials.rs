use crate::Error;
use crate::deliver;

pub const NO_CREDENTIALS: fn(&[&deliver::Capture], &str) -> Result<usize, Error> =
    |items, _caption| {
        if items.is_empty() {
            return Err(Error::Scene(String::from("empty chunk")));
        }
        Ok(0)
    };

#[cfg(test)]
mod tests {
    use super::NO_CREDENTIALS;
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
        assert_eq!(NO_CREDENTIALS(&[&item], "caption").unwrap(), 0);
    }
}
