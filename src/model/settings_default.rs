use super::*;

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_hidden: false,
            show_details: true,
            show_preview: false,
            recursive_search: false,
            sort_column: SortColumn::Name,
            sort_order: SortOrder::Ascending,
            theme: ThemeMode::Dark,
        }
    }
}
