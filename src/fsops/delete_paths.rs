use super::*;

pub(crate) fn delete_paths(paths: &[PathBuf]) -> (usize, Vec<String>) {
    let mut deleted = 0;
    let mut errors = Vec::new();
    for path in paths {
        match remove_path(path) {
            Ok(()) => deleted += 1,
            Err(error) => errors.push(error),
        }
    }
    (deleted, errors)
}
