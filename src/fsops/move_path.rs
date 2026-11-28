use super::*;

pub(crate) fn move_path(source: &Path, target: &Path, mode: ConflictMode) -> Result<CopyStats, String> {
    if source == target {
        return Err("Source and destination are the same".to_string());
    }
    if source.is_dir() && target.starts_with(source) {
        return Err("Cannot move a folder into itself".to_string());
    }
    if !target.exists() && fs::rename(source, target).is_ok() {
        return Ok(CopyStats::new());
    }
    let stats = copy_path(source, target, mode)?;
    remove_path(source)?;
    Ok(stats)
}
