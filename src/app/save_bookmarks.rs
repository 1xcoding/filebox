use super::*;

impl FileBoxApp {
    pub(crate) fn save_bookmarks(&self) {
        let text = self
            .bookmarks
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let directory = fsops::config_dir();
        if fs::create_dir_all(&directory).is_ok() {
            let _ = fs::write(bookmarks_path(), text);
        }
    }
}
