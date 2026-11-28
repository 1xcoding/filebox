use super::*;

/// Copies `source` to `target`.
///
/// Folders are merged into an existing destination folder: their children are
/// copied one by one, and `mode` decides what happens to every child that
/// already exists. Files follow `mode` directly.
pub(crate) fn copy_path(source: &Path, target: &Path, mode: ConflictMode) -> Result<CopyStats, String> {
    if source.is_dir() && target.starts_with(source) {
        return Err("Cannot copy a folder into itself".to_string());
    }
    let mut stats = CopyStats::new();
    if source.is_dir() {
        let destination = if target.is_dir() {
            target.to_path_buf()
        } else {
            match resolve_target(target, mode)? {
                Some(destination) => destination,
                None => {
                    stats.skipped += 1;
                    return Ok(stats);
                }
            }
        };
        if !destination.exists() {
            fs::create_dir_all(&destination)
                .map_err(|error| format!("{}: {}", destination.display(), error))?;
            stats.created_dirs += 1;
        }
        let handle = fs::read_dir(source)
            .map_err(|error| format!("{}: {}", source.display(), error))?;
        for item in handle.flatten() {
            let child_target = destination.join(item.file_name());
            let child_stats = copy_path(&item.path(), &child_target, mode)?;
            stats.copied += child_stats.copied;
            stats.created_dirs += child_stats.created_dirs;
            stats.skipped += child_stats.skipped;
        }
    } else {
        // Replacing an existing file is done by overwriting it in place, so a
        // failed copy never leaves the destination deleted.
        let destination = if mode == ConflictMode::Replace && target.is_file() {
            Some(target.to_path_buf())
        } else {
            resolve_target(target, mode)?
        };
        match destination {
            Some(destination) => {
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|error| format!("{}: {}", parent.display(), error))?;
                }
                fs::copy(source, &destination)
                    .map_err(|error| format!("{}: {}", source.display(), error))?;
                stats.copied += 1;
            }
            None => stats.skipped += 1,
        }
    }
    Ok(stats)
}
