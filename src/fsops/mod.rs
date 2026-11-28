pub(crate) use crate::model::{ConflictMode, FileEntry};
pub(crate) use std::fs::{self, File, Metadata};
pub(crate) use std::io::Read;
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use std::time::{SystemTime, UNIX_EPOCH};

pub struct CopyStats {
    pub copied: usize,
    pub created_dirs: usize,
    pub skipped: usize,
}

pub struct DriveInfo {
    pub label: String,
    pub root: PathBuf,
    pub total: Option<u64>,
    pub free: Option<u64>,
}

mod civil_from_days;
mod config_dir;
mod copy_path;
mod copy_stats_new;
mod delete_paths;
mod drives_impl;
mod entry_from_path;
mod file_kind;
mod folder_stats;
mod format_size;
mod format_timestamp_impl;
mod format_utc;
mod hidden_from_name;
mod home_dir;
mod is_hidden_impl;
mod location_path;
mod move_path;
mod open_path;
mod open_terminal;
mod push_entry;
mod quick_locations;
mod read_text_preview;
mod remove_path;
mod resolve_target;
mod scan_directory;
mod search_recursive;
#[cfg(test)]
mod tests;
mod unique_name;
mod validate_name;

pub(crate) use self::civil_from_days::civil_from_days;
pub(crate) use self::config_dir::config_dir;
pub(crate) use self::copy_path::copy_path;
pub(crate) use self::delete_paths::delete_paths;
pub(crate) use self::drives_impl::drives;
pub(crate) use self::entry_from_path::entry_from_path;
pub(crate) use self::file_kind::file_kind;
pub(crate) use self::folder_stats::folder_stats;
pub(crate) use self::format_size::format_size;
pub(crate) use self::format_timestamp_impl::format_timestamp;
pub(crate) use self::format_utc::format_utc;
pub(crate) use self::hidden_from_name::hidden_from_name;
pub(crate) use self::home_dir::home_dir;
pub(crate) use self::is_hidden_impl::is_hidden;
pub(crate) use self::location_path::location_path;
pub(crate) use self::move_path::move_path;
pub(crate) use self::open_path::open_path;
pub(crate) use self::open_terminal::open_terminal;
pub(crate) use self::push_entry::push_entry;
pub(crate) use self::quick_locations::quick_locations;
pub(crate) use self::read_text_preview::read_text_preview;
pub(crate) use self::remove_path::remove_path;
pub(crate) use self::resolve_target::resolve_target;
pub(crate) use self::scan_directory::scan_directory;
pub(crate) use self::search_recursive::search_recursive;
pub(crate) use self::unique_name::unique_name;
pub(crate) use self::validate_name::validate_name;
