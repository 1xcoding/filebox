pub(crate) use std::collections::HashSet;
pub(crate) use std::path::PathBuf;
pub(crate) use std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub created: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    pub readonly: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Type,
    Size,
    Modified,
    Path,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Replace,
    Toggle,
    Range,
}

#[derive(Clone, Debug)]
pub struct Clipboard {
    pub paths: Vec<PathBuf>,
    pub cut: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictMode {
    Replace,
    Skip,
    Rename,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone, Debug)]
pub enum InputKind {
    NewFolder,
    NewFile,
    Rename(PathBuf),
}

#[derive(Clone, Debug)]
pub enum ConfirmAction {
    Delete(Vec<PathBuf>),
}

#[derive(Clone, Debug)]
pub enum Dialog {
    Input {
        kind: InputKind,
        title: String,
        label: String,
        value: String,
        error: String,
    },
    Confirm {
        title: String,
        body: String,
        button: String,
        action: ConfirmAction,
    },
    PasteConflict {
        source: PathBuf,
        target: PathBuf,
        is_dir: bool,
    },
    Properties {
        path: PathBuf,
        folder_stats: Option<(u64, usize)>,
    },
    Info {
        title: String,
        body: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub show_hidden: bool,
    pub show_details: bool,
    pub show_preview: bool,
    pub recursive_search: bool,
    pub sort_column: SortColumn,
    pub sort_order: SortOrder,
    pub theme: ThemeMode,
}

#[derive(Clone, Debug)]
pub enum Command {
    Navigate(PathBuf),
    Back,
    Forward,
    Up,
    Home,
    Refresh,
    PathSubmit(String),
    Select(PathBuf, SelectMode),
    SelectAll,
    ClearSelection,
    Open(PathBuf),
    OpenSystem(PathBuf),
    OpenTerminal(PathBuf),
    Sort(SortColumn),
    NewFolder,
    NewFile,
    Rename,
    Delete,
    Copy,
    Cut,
    Paste,
    PasteInto(PathBuf),
    CopyPath,
    CopyName,
    Properties(PathBuf),
    CalculateFolderSize(PathBuf),
    ToggleTheme,
    AddBookmark,
    AddBookmarkPath(PathBuf),
    RemoveBookmark(PathBuf),
    Confirm(ConfirmAction),
    ResolvePaste(ConflictMode, bool),
    ShowShortcuts,
    ShowAbout,
    Close,
}

#[derive(Clone, Debug)]
pub struct PasteState {
    pub sources: Vec<PathBuf>,
    pub destination: PathBuf,
    pub index: usize,
    pub cut: bool,
    pub global_mode: Option<ConflictMode>,
    pub moved: Vec<PathBuf>,
    pub completed: usize,
    pub errors: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionInfo {
    pub count: usize,
    pub file_bytes: u64,
    pub directories: usize,
}

mod sort_column_title;
mod sort_order_marker;
mod settings_default;
mod selection_info;
pub(crate) use self::selection_info::selection_info;
