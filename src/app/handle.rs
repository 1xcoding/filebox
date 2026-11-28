use super::*;

impl FileBoxApp {
    pub(crate) fn handle(&mut self, command: Command, ctx: &egui::Context) {
        match command {
            Command::Navigate(path) => self.navigate(path),
            Command::Back => self.go_history(-1),
            Command::Forward => self.go_history(1),
            Command::Up => {
                if let Some(parent) = self.current_path.parent() {
                    self.navigate(parent.to_path_buf());
                } else {
                    self.set_message("Already at the top of the path", true);
                }
            }
            Command::Home => self.navigate(fsops::home_dir()),
            Command::Refresh => {
                self.refresh_entries();
                self.refresh_sidebar();
                self.set_message("Folder updated", false);
            }
            Command::PathSubmit(text) => {
                let mut path = PathBuf::from(text.trim());
                if path.is_relative() {
                    path = self.current_path.join(path);
                }
                if path.is_dir() {
                    self.navigate(path);
                } else {
                    self.set_message(format!("Folder not found: {}", text), true);
                    self.path_edit = self.current_path.display().to_string();
                }
            }
            Command::Select(path, mode) => self.select(path, mode),
            Command::SelectAll => {
                self.selected = self
                    .visible_indices()
                    .into_iter()
                    .map(|index| self.entries[index].path.clone())
                    .collect();
            }
            Command::ClearSelection => {
                self.selected.clear();
                self.anchor = None;
            }
            Command::Open(path) => {
                if path.is_dir() {
                    self.navigate(path);
                } else if let Err(error) = fsops::open_path(&path) {
                    self.set_message(error, true);
                } else {
                    self.set_message(format!("Opened {}", path_label(&path)), false);
                }
            }
            Command::OpenSystem(path) => match fsops::open_path(&path) {
                Ok(()) => self.set_message("Opened in system explorer", false),
                Err(error) => self.set_message(error, true),
            },
            Command::OpenTerminal(path) => match fsops::open_terminal(&path) {
                Ok(()) => self.set_message("Opened terminal in current folder", false),
                Err(error) => self.set_message(error, true),
            },
            Command::Sort(column) => {
                if self.settings.sort_column == column {
                    self.settings.sort_order = match self.settings.sort_order {
                        SortOrder::Ascending => SortOrder::Descending,
                        SortOrder::Descending => SortOrder::Ascending,
                    };
                } else {
                    self.settings.sort_column = column;
                    self.settings.sort_order = match column {
                        SortColumn::Size | SortColumn::Modified => SortOrder::Descending,
                        _ => SortOrder::Ascending,
                    };
                }
                self.sort_entries();
            }
            Command::NewFolder => self.open_input(
                InputKind::NewFolder,
                "New folder",
                "Folder name",
                String::from("New folder"),
            ),
            Command::NewFile => self.open_input(
                InputKind::NewFile,
                "New file",
                "File name",
                String::from("New file.txt"),
            ),
            Command::Rename => {
                if let Some(path) = self.single_selection() {
                    self.open_input(
                        InputKind::Rename(path.clone()),
                        "Rename",
                        "New name",
                        path_label(&path),
                    );
                } else {
                    self.set_message("Select exactly one item to rename", true);
                }
            }
            Command::Delete => {
                let paths = self.selected_paths();
                if paths.is_empty() {
                    self.set_message("Select items to delete", true);
                } else {
                    self.dialog = Some(Dialog::Confirm {
                        title: String::from("Delete items"),
                        body: format!(
                            "Permanently delete {} item(s)? This cannot be undone.",
                            paths.len()
                        ),
                        button: String::from("Delete"),
                        action: ConfirmAction::Delete(paths),
                    });
                }
            }
            Command::Copy => {
                let paths = self.selected_paths();
                if paths.is_empty() {
                    self.set_message("Select items to copy", true);
                } else {
                    self.clipboard = Some(Clipboard {
                        paths: paths.clone(),
                        cut: false,
                    });
                    self.set_message(format!("Copied {} item(s) to internal clipboard", paths.len()), false);
                }
            }
            Command::Cut => {
                let paths = self.selected_paths();
                if paths.is_empty() {
                    self.set_message("Select items to cut", true);
                } else {
                    self.clipboard = Some(Clipboard {
                        paths: paths.clone(),
                        cut: true,
                    });
                    self.set_message(format!("Cut {} item(s)", paths.len()), false);
                }
            }
            Command::Paste => {
                let destination = self.current_path.clone();
                self.start_paste(destination);
            }
            Command::PasteInto(path) => self.start_paste(path),
            Command::CopyPath => {
                let text = self.selected_paths().iter().map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                if text.is_empty() {
                    self.set_message("Select items to copy their paths", true);
                } else {
                    ctx.copy_text(text);
                    self.set_message("Full paths copied to clipboard", false);
                }
            }
            Command::CopyName => {
                let text = self.selected_paths().iter().map(|path| path_label(path))
                    .collect::<Vec<_>>()
                    .join("\n");
                if text.is_empty() {
                    self.set_message("Select items to copy their names", true);
                } else {
                    ctx.copy_text(text);
                    self.set_message("Names copied to clipboard", false);
                }
            }
            Command::Properties(path) => {
                self.dialog = Some(Dialog::Properties {
                    path,
                    folder_stats: None,
                });
            }
            Command::CalculateFolderSize(path) => match fsops::folder_stats(&path) {
                Ok(stats) => {
                    self.details_folder_stats = Some((path.clone(), stats.0, stats.1));
                    if let Some(Dialog::Properties {
                        path: dialog_path,
                        folder_stats,
                    }) = self.dialog.as_mut()
                    {
                        if *dialog_path == path {
                            *folder_stats = Some(stats);
                        }
                    }
                }
                Err(error) => self.set_message(error, true),
            },
            Command::ToggleTheme => apply_theme(ctx, self.settings.theme),
            Command::AddBookmark => {
                let path = self.current_path.clone();
                self.add_bookmark(path);
            }
            Command::AddBookmarkPath(path) => self.add_bookmark(path),
            Command::RemoveBookmark(path) => {
                self.bookmarks.retain(|bookmark| bookmark != &path);
                self.save_bookmarks();
                self.set_message("Bookmark removed", false);
            }
            Command::Confirm(action) => match action {
                ConfirmAction::Delete(paths) => {
                    let (deleted, errors) = fsops::delete_paths(&paths);
                    self.selected.clear();
                    self.refresh_entries();
                    if errors.is_empty() {
                        self.set_message(format!("Deleted {} item(s)", deleted), false);
                    } else {
                        self.set_message(
                            format!("Deleted {} item(s), {} error(s)", deleted, errors.len()),
                            true,
                        );
                    }
                }
            },
            Command::ResolvePaste(mode, apply_all) => {
                if let Some(state) = self.paste_state.as_mut() {
                    if apply_all {
                        state.global_mode = Some(mode);
                    }
                }
                self.perform_paste();
            }
            Command::ShowShortcuts => {
                self.dialog = Some(Dialog::Info {
                    title: String::from("Keyboard shortcuts"),
                    body: String::from(SHORTCUTS),
                });
            }
            Command::ShowAbout => {
                self.dialog = Some(Dialog::Info {
                    title: String::from("FileBox"),
                    body: String::from(concat!(
                        "File manager built with Rust and egui. Version ",
                        env!("CARGO_PKG_VERSION"),
                        "."
                    )),
                });
            }
            Command::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }
}
