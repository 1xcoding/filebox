use super::*;

pub(crate) fn load_settings() -> Settings {
    let mut settings = Settings::default();
    let Ok(text) = fs::read_to_string(settings_path()) else {
        return settings;
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "show_hidden" => settings.show_hidden = parse_bool(value),
            "show_details" => settings.show_details = parse_bool(value),
            "show_preview" => settings.show_preview = parse_bool(value),
            "recursive_search" => settings.recursive_search = parse_bool(value),
            "sort_column" => {
                settings.sort_column = match value {
                    "type" => SortColumn::Type,
                    "size" => SortColumn::Size,
                    "modified" => SortColumn::Modified,
                    "path" => SortColumn::Path,
                    _ => SortColumn::Name,
                };
            }
            "sort_order" => {
                settings.sort_order = if value == "desc" {
                    SortOrder::Descending
                } else {
                    SortOrder::Ascending
                };
            }
            "theme" => {
                settings.theme = if value == "light" {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                };
            }
            _ => {}
        }
    }
    settings
}
