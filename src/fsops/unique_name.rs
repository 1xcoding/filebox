use super::*;

pub(crate) fn unique_name(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let (stem, extension) = match name.rfind('.') {
        Some(index) if index > 0 => (name[..index].to_string(), name[index..].to_string()),
        _ => (name, String::new()),
    };
    for number in 2..10_000 {
        let candidate = format!("{} ({}){}", stem, number, extension);
        let path = target.with_file_name(candidate);
        if !path.exists() {
            return path;
        }
    }
    target.to_path_buf()
}
