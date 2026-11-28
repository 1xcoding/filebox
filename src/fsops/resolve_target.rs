use super::*;

pub(crate) fn resolve_target(target: &Path, mode: ConflictMode) -> Result<Option<PathBuf>, String> {
    if !target.exists() {
        return Ok(Some(target.to_path_buf()));
    }
    match mode {
        ConflictMode::Skip => Ok(None),
        ConflictMode::Rename => Ok(Some(unique_name(target))),
        ConflictMode::Replace => remove_path(target).map(|_| Some(target.to_path_buf())),
    }
}
