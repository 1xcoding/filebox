use super::*;

pub(crate) fn load_bookmarks() -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(bookmarks_path()) else {
        return Vec::new();
    };
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .collect()
}
