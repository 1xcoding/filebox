use super::*;

impl FileBoxApp {
    pub(crate) fn navigate(&mut self, path: PathBuf) {
        if !path.is_dir() {
            self.set_message(format!("Not a folder: {}", path.display()), true);
            return;
        }
        if path == self.current_path {
            return;
        }
        self.history.truncate(self.history_index + 1);
        self.history.push(path.clone());
        if self.history.len() > 60 {
            self.history.remove(0);
        }
        self.history_index = self.history.len() - 1;
        self.current_path = path;
        self.path_edit = self.current_path.display().to_string();
        self.search.clear();
        self.selected.clear();
        self.anchor = None;
        self.refresh_entries();
        self.set_message(format!("Opened {}", self.current_path.display()), false);
    }
}
