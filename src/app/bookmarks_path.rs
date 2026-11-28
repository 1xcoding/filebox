use super::*;

pub(crate) fn bookmarks_path() -> PathBuf {
    fsops::config_dir().join("bookmarks.txt")
}
