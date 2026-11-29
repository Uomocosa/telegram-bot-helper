use crate::Error;
use crate::deliver;

pub const FAIL_ON_SINGLE_CHUNK: fn(&[&deliver::Capture], &str) -> Result<usize, Error> =
    |items, caption| {
        let _ = caption;
        if items.len() < 10 {
            return Err(Error::Scene(String::from("injected failure")));
        }
        Ok(items.len())
    };

#[cfg(test)]
mod tests {
    use super::FAIL_ON_SINGLE_CHUNK;

    #[test]
    fn test_usage() {
        assert!(FAIL_ON_SINGLE_CHUNK(&[], "caption").is_err());
    }
}
