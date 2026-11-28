use super::*;

pub(crate) fn location_path(name: &str) -> PathBuf {
    let home = home_dir();
    let mut candidates = Vec::new();

    if let Some(root) = std::env::var_os("OneDrive") {
        candidates.push(PathBuf::from(root).join(name));
    }

    if let Ok(entries) = fs::read_dir(&home) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_cloud_root = path
                .file_name()
                .map(|value| {
                    value
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .starts_with("onedrive")
                })
                .unwrap_or(false);
            if is_cloud_root && path.is_dir() {
                candidates.push(path.join(name));
            }
        }
    }

    candidates.push(home.join(name));
    candidates
        .into_iter()
        .find(|path| path.is_dir())
        .unwrap_or_else(|| home.join(name))
}
