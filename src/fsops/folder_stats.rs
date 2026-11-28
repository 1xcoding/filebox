use super::*;

pub(crate) fn folder_stats(path: &Path) -> Result<(u64, usize), String> {
    let mut bytes = 0u64;
    let mut items = 0usize;
    let mut stack = vec![path.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let handle =
            fs::read_dir(&directory).map_err(|error| format!("{}: {}", directory.display(), error))?;
        for item in handle.flatten() {
            let path = item.path();
            let Ok(metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            items += 1;
            if metadata.file_type().is_dir() {
                stack.push(path);
            } else {
                bytes = bytes.saturating_add(metadata.len());
            }
        }
    }
    Ok((bytes, items))
}
