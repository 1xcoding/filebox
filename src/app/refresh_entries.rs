use super::*;

impl FileBoxApp {
    pub(crate) fn refresh_entries(&mut self) {
        let mut load_error = None;
        let (entries, truncated) = if self.settings.recursive_search && !self.search.trim().is_empty()
        {
            fsops::search_recursive(
                &self.current_path,
                &self.search,
                self.settings.show_hidden,
                5000,
            )
        } else {
            match fsops::scan_directory(&self.current_path, self.settings.show_hidden) {
                Ok(entries) => (entries, false),
                Err(error) => {
                    load_error = Some(error);
                    (Vec::new(), false)
                }
            }
        };
        self.entries = entries;
        self.search_truncated = truncated;
        self.sort_entries();
        self.selected
            .retain(|path| self.entries.iter().any(|entry| entry.path == *path));
        self.anchor = self.anchor.take().filter(|path| self.selected.contains(path));
        if let Some(error) = load_error {
            self.set_message(error, true);
        } else if truncated {
            self.set_message("Search limited to the first 5000 matches", true);
        }
    }
}
