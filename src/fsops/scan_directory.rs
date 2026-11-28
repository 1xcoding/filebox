use super::*;

pub(crate) fn scan_directory(path: &Path, show_hidden: bool) -> Result<Vec<FileEntry>, String> {
    let mut entries = Vec::new();
    let handle = fs::read_dir(path).map_err(|error| format!("{}: {}", path.display(), error))?;
    for item in handle {
        match item {
            Ok(item) => push_entry(&mut entries, item.path(), show_hidden),
            Err(_) => {
                // A file can disappear between listing and reading its metadata.
                // Such an entry is not usable, so it is skipped instead of being shown as an empty row.
            }
        }
    }
    Ok(entries)
}
