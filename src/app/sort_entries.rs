use super::*;

impl FileBoxApp {
    pub(crate) fn sort_entries(&mut self) {
        let column = self.settings.sort_column;
        let ascending = self.settings.sort_order == SortOrder::Ascending;
        self.entries.sort_by(|a, b| {
            let directories_first = b.is_dir.cmp(&a.is_dir);
            if directories_first != Ordering::Equal {
                return directories_first;
            }
            let order = match column {
                SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortColumn::Type => fsops::file_kind(a)
                    .cmp(fsops::file_kind(b))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
                SortColumn::Size => a.size.cmp(&b.size),
                SortColumn::Modified => a.modified.cmp(&b.modified),
                SortColumn::Path => a
                    .path
                    .to_string_lossy()
                    .cmp(&b.path.to_string_lossy()),
            };
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
    }
}
