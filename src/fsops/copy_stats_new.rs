use super::*;

impl CopyStats {
    pub(crate) fn new() -> Self {
        Self {
            copied: 0,
            created_dirs: 0,
            skipped: 0,
        }
    }
}
