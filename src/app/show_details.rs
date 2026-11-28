use super::*;

impl FileBoxApp {
    pub(crate) fn show_details(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        let selected: Vec<PathBuf> = self.selected.iter().cloned().collect();
        egui::SidePanel::right("details")
            .default_width(300.0)
            .min_width(220.0)
            .show(ctx, |ui| {
                ui.heading("Details");
                ui.separator();
                if selected.is_empty() {
                    ui.label(format!("Folder: {}", self.current_path.display()));
                    ui.label(format!("Items: {}", self.entries.len()));
                    ui.weak("Select an item to see its properties");
                    return;
                }
                if selected.len() > 1 {
                    let info = model::selection_info(&self.selected);
                    ui.label(format!("Selected items: {}", selected.len()));
                    ui.label(format!("Files: {}", info.count));
                    ui.label(format!("Folders: {}", info.directories));
                    ui.label(format!("File size: {}", fsops::format_size(info.file_bytes)));
                    return;
                }
                let path = &selected[0];
                let Ok(metadata) = fs::metadata(path) else {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        "The selected item is no longer available",
                    );
                    return;
                };
                let entry = FileEntry {
                    name: path_label(path),
                    path: path.clone(),
                    is_dir: metadata.is_dir(),
                    size: metadata.len(),
                    modified: metadata.modified().ok(),
                    created: metadata.created().ok(),
                    accessed: metadata.accessed().ok(),
                    readonly: metadata.permissions().readonly(),
                };
                ui.horizontal(|ui| {
                    icons::icon_widget(ui, icons::for_entry(&entry));
                    ui.heading(&entry.name);
                });
                detail_row(ui, "Type", fsops::file_kind(&entry));
                if entry.is_dir {
                    ui.horizontal(|ui| {
                        if ui.button("Calculate size").clicked() {
                            commands.push(Command::CalculateFolderSize(path.clone()));
                        }
                        if let Some((cached_path, bytes, items)) = &self.details_folder_stats {
                            if cached_path == path {
                                ui.label(format!(
                                    "{} in {} item(s)",
                                    fsops::format_size(*bytes),
                                    items
                                ));
                            }
                        }
                    });
                } else {
                    detail_row(ui, "Size", &fsops::format_size(entry.size));
                }
                detail_row(
                    ui,
                    "Modified",
                    &entry
                        .modified
                        .map(fsops::format_timestamp)
                        .unwrap_or_else(|| String::from("unavailable")),
                );
                detail_row(
                    ui,
                    "Created",
                    &entry
                        .created
                        .map(fsops::format_timestamp)
                        .unwrap_or_else(|| String::from("unavailable")),
                );
                detail_row(
                    ui,
                    "Accessed",
                    &entry
                        .accessed
                        .map(fsops::format_timestamp)
                        .unwrap_or_else(|| String::from("unavailable")),
                );
                detail_row(ui, "Read only", if entry.readonly { "yes" } else { "no" });
                ui.separator();
                ui.label("Path");
                ui.add(egui::Label::new(path.display().to_string()).wrap());
                if self.settings.show_preview && !entry.is_dir {
                    ui.separator();
                    ui.label("Preview");
                    egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                        match fsops::read_text_preview(path, 16 * 1024) {
                            Ok((text, truncated)) => {
                                ui.monospace(text.as_str());
                                if truncated {
                                    ui.weak("Preview truncated at 16 KB");
                                }
                            }
                            Err(error) => {
                                ui.weak(error);
                            }
                        }
                    });
                }
            });
    }
}
