use super::*;

impl FileBoxApp {
    pub(crate) fn add_bookmark(&mut self, path: PathBuf) {
        if !path.is_dir() {
            self.set_message(format!("Folder not found: {}", path.display()), true);
            return;
        }
        if self.bookmarks.contains(&path) {
            self.set_message("This folder is already bookmarked", true);
            return;
        }
        self.bookmarks.push(path);
        self.save_bookmarks();
        self.set_message("Bookmark added", false);
    }
}
