use super::*;

pub(crate) fn entry_from_path(path: PathBuf, metadata: Metadata) -> FileEntry {
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    FileEntry {
        name,
        is_dir: metadata.is_dir(),
        size: if metadata.is_dir() { 0 } else { metadata.len() },
        modified: metadata.modified().ok(),
        created: metadata.created().ok(),
        accessed: metadata.accessed().ok(),
        readonly: metadata.permissions().readonly(),
        path,
    }
}
