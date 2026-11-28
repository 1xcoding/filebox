use super::*;

pub(crate) fn settings_path() -> PathBuf {
    fsops::config_dir().join("settings.txt")
}
