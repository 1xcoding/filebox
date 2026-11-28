use super::*;

impl FileBoxApp {
    pub(crate) fn save_settings(&self) {
        let text = format!(
            "show_hidden={}\nshow_details={}\nshow_preview={}\nrecursive_search={}\nsort_column={}\nsort_order={}\ntheme={}\n",
            bool_text(self.settings.show_hidden),
            bool_text(self.settings.show_details),
            bool_text(self.settings.show_preview),
            bool_text(self.settings.recursive_search),
            match self.settings.sort_column {
                SortColumn::Name => "name",
                SortColumn::Type => "type",
                SortColumn::Size => "size",
                SortColumn::Modified => "modified",
                SortColumn::Path => "path",
            },
            match self.settings.sort_order {
                SortOrder::Ascending => "asc",
                SortOrder::Descending => "desc",
            },
            match self.settings.theme {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
            }
        );
        let directory = fsops::config_dir();
        if fs::create_dir_all(&directory).is_ok() {
            let _ = fs::write(settings_path(), text);
        }
    }
}
