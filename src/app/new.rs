use super::*;

impl FileBoxApp {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = load_settings();
        apply_theme(&cc.egui_ctx, settings.theme);

        let start = fsops::home_dir();
        let start = if start.is_dir() {
            start
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };
        let mut app = Self {
            current_path: start.clone(),
            history: vec![start.clone()],
            history_index: 0,
            entries: Vec::new(),
            search: String::new(),
            search_truncated: false,
            selected: HashSet::new(),
            anchor: None,
            clipboard: None,
            paste_state: None,
            dialog: None,
            bookmarks: load_bookmarks(),
            settings,
            path_edit: start.display().to_string(),
            details_folder_stats: None,
            locations: Vec::new(),
            drives: Vec::new(),
            status: String::from("Ready"),
            status_error: false,
        };
        app.refresh_entries();
        app.refresh_sidebar();
        app
    }
}
