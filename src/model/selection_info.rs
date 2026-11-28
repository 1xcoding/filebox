use super::*;

pub(crate) fn selection_info(paths: &HashSet<PathBuf>) -> SelectionInfo {
    let mut info = SelectionInfo::default();
    for path in paths {
        match std::fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => info.directories += 1,
            Ok(metadata) => {
                info.count += 1;
                info.file_bytes = info.file_bytes.saturating_add(metadata.len());
            }
            Err(_) => {}
        }
    }
    info
}
