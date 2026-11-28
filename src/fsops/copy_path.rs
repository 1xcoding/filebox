use super::*;

pub(crate) fn copy_path(source: &Path, target: &Path, mode: ConflictMode) -> Result<CopyStats, String> {
    if source.is_dir() && target.starts_with(source) {
        return Err("Cannot copy a folder into itself".to_string());
    }
    let mut stats = CopyStats::new();
    if source.is_dir() {
        let Some(destination) = resolve_target(target, mode)? else {
            stats.skipped += 1;
            return Ok(stats);
        };
        if !destination.exists() {
            fs::create_dir(&destination)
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
    } else if let Some(destination) = resolve_target(target, mode)? {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {}", parent.display(), error))?;
        }
        fs::copy(source, &destination)
            .map_err(|error| format!("{}: {}", source.display(), error))?;
        stats.copied += 1;
    } else {
        stats.skipped += 1;
    }
    Ok(stats)
}
