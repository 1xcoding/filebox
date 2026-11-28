use super::*;

pub(crate) fn home_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(value);
    }
    if let Some(value) = std::env::var_os("HOME") {
        return PathBuf::from(value);
    }
    PathBuf::from(".")
}
