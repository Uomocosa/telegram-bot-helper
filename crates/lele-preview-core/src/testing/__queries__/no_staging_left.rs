use std::path::Path;

use crate::basic;

pub const NO_STAGING_LEFT: fn(&Path) = |dir| {
    let staging = dir.join(basic::constants::STAGING_DIR);
    if staging.exists() {
        let is_empty = std::fs::read_dir(&staging).is_ok_and(|entries| entries.count() == 0);
        assert!(is_empty, "staging not cleaned: {}", staging.display());
    }
};

#[cfg(test)]
mod tests {
    use super::NO_STAGING_LEFT;
    use crate::basic;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(basic::constants::STAGING_DIR)).unwrap();
        NO_STAGING_LEFT(dir.path());
        assert!(dir.path().join(basic::constants::STAGING_DIR).exists());
    }
}
