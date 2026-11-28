use super::*;

pub(crate) fn push_entry(target: &mut Vec<FileEntry>, path: PathBuf, show_hidden: bool) {
    let Ok(metadata) = fs::metadata(&path) else {
        return;
    };
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !show_hidden && is_hidden(&path, &metadata, &name) {
        return;
    }
    target.push(entry_from_path(path, metadata));
}
