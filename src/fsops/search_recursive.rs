use super::*;

pub(crate) fn search_recursive(
    root: &Path,
    query: &str,
    show_hidden: bool,
    limit: usize,
) -> (Vec<FileEntry>, bool) {
    let needle = query.trim().to_lowercase();
    let mut results = Vec::new();
    if needle.is_empty() {
        return (results, false);
    }
    let mut stack = vec![root.to_path_buf()];
    let mut truncated = false;
    while let Some(directory) = stack.pop() {
        let Ok(handle) = fs::read_dir(&directory) else {
            continue;
        };
        for item in handle.flatten() {
            let path = item.path();
            let Ok(link_metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            let name = path
                .file_name()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !show_hidden && is_hidden(&path, &link_metadata, &name) {
                continue;
            }
            if name.to_lowercase().contains(&needle) {
                if let Ok(metadata) = fs::metadata(&path) {
                    results.push(entry_from_path(path.clone(), metadata));
                    if results.len() >= limit {
                        truncated = true;
                        return (results, truncated);
                    }
                }
            }
            if link_metadata.file_type().is_dir() {
                stack.push(path);
            }
        }
    }
    (results, truncated)
}
