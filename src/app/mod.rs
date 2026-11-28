pub(crate) use crate::{fsops, icons, model};
pub(crate) use eframe::egui;
pub(crate) use model::{
    Clipboard, Command, ConfirmAction, Dialog, FileEntry, InputKind, PasteState, SelectMode,
    Settings, SortColumn, SortOrder, ThemeMode,
};
pub(crate) use std::cmp::Ordering;
pub(crate) use std::collections::HashSet;
pub(crate) use std::fs;
pub(crate) use std::path::{Component, Path, PathBuf};

pub(crate) use constants::SHORTCUTS;

struct FileBoxApp {
    current_path: PathBuf,
    history: Vec<PathBuf>,
    history_index: usize,
    entries: Vec<FileEntry>,
    search: String,
    search_truncated: bool,
    selected: HashSet<PathBuf>,
    anchor: Option<PathBuf>,
    clipboard: Option<Clipboard>,
    paste_state: Option<PasteState>,
    dialog: Option<Dialog>,
    bookmarks: Vec<PathBuf>,
    settings: Settings,
    path_edit: String,
    details_folder_stats: Option<(PathBuf, u64, usize)>,
    locations: Vec<(&'static str, PathBuf)>,
    drives: Vec<fsops::DriveInfo>,
    status: String,
    status_error: bool,
}

mod add_bookmark;
mod apply_input;
mod apply_theme;
mod bookmarks_path;
mod bool_text;
mod collect_shortcuts;
mod constants;
mod detail_row;
mod go_history;
mod handle;
mod launch;
mod load_bookmarks;
mod load_settings;
mod navigate;
mod new;
mod open_input;
mod parse_bool;
mod path_label;
mod perform_paste;
mod refresh_entries;
mod refresh_sidebar;
mod save_bookmarks;
mod save_settings;
mod select;
mod selected_paths;
mod set_message;
mod settings_path;
mod show_details;
mod show_dialogs;
mod show_entry_menu;
mod show_file_list;
mod show_menu;
mod show_sidebar;
mod show_status;
mod show_toolbar;
mod single_selection;
mod sort_entries;
mod start_paste;
mod update;
mod visible_indices;

pub(crate) use apply_theme::apply_theme;
pub(crate) use bookmarks_path::bookmarks_path;
pub(crate) use bool_text::bool_text;
pub(crate) use detail_row::detail_row;
pub(crate) use launch::launch;
pub(crate) use load_bookmarks::load_bookmarks;
pub(crate) use load_settings::load_settings;
pub(crate) use parse_bool::parse_bool;
pub(crate) use path_label::path_label;
pub(crate) use settings_path::settings_path;
pub(crate) use show_entry_menu::show_entry_menu;
