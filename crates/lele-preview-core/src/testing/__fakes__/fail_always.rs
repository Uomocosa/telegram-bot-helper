use crate::Error;
use crate::deliver;

pub const FAIL_ALWAYS: fn(&[&deliver::Capture], &str) -> Result<usize, Error> =
    |_items, _caption| Err(Error::Scene(String::from("injected failure")));

#[cfg(test)]
mod tests {
    use super::FAIL_ALWAYS;

    #[test]
    fn test_usage() {
        assert!(FAIL_ALWAYS(&[], "caption").is_err());
    }
}
