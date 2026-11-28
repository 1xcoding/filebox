use super::*;

impl FileBoxApp {
    pub(crate) fn show_dialogs(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        let mut close = false;
        let mut submit_input: Option<String> = None;
        let mut input_error = String::new();

        match &mut dialog {
            Dialog::Input {
                kind,
                title,
                label,
                value,
                error,
            } => {
                egui::Modal::new(egui::Id::new("input_dialog")).show(ctx, |ui| {
                    ui.set_min_width(420.0);
                    ui.heading(title.as_str());
                    ui.label(label.as_str());
                    ui.add_sized(
                        [380.0, 24.0],
                        egui::TextEdit::singleline(value).id_source("dialog_input"),
                    );
                    if !error.is_empty() {
                        ui.colored_label(ui.visuals().error_fg_color, error.as_str());
                    }
                    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
                    ui.horizontal(|ui| {
                        if ui.button("OK").clicked() && submit_input.is_none() {
                            submit_input = Some(value.clone());
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                    if enter && submit_input.is_none() && !close {
                        submit_input = Some(value.clone());
                    }
                    if escape {
                        close = true;
                        submit_input = None;
                    }
                });
                if let Some(value) = submit_input.take() {
                    match self.apply_input(kind, &value) {
                        Ok(()) => close = true,
                        Err(error) => input_error = error,
                    }
                }
                if !input_error.is_empty() {
                    *error = input_error;
                }
            }
            Dialog::Confirm {
                title,
                body,
                button,
                action,
            } => {
                egui::Modal::new(egui::Id::new("confirm_dialog")).show(ctx, |ui| {
                    ui.set_min_width(360.0);
                    ui.heading(title.as_str());
                    ui.label(body.as_str());
                    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
                    ui.horizontal(|ui| {
                        if ui.button(button.as_str()).clicked() {
                            commands.push(Command::Confirm(action.clone()));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() || escape {
                            close = true;
                        }
                    });
                });
            }
            Dialog::PasteConflict {
                source,
                target,
                is_dir,
            } => {
                let mut mode = model::ConflictMode::Rename;
                let mut apply_all = false;
                egui::Modal::new(egui::Id::new("paste_dialog")).show(ctx, |ui| {
                    ui.set_min_width(440.0);
                    ui.heading("Item already exists");
                    ui.label(format!("Source: {}", source.display()));
                    ui.label(format!("Destination: {}", target.display()));
                    if *is_dir {
                        ui.weak("The folder will be merged with the destination");
                    }
                    ui.separator();
                    ui.radio_value(&mut mode, model::ConflictMode::Rename, "Keep both (rename)");
                    ui.radio_value(&mut mode, model::ConflictMode::Replace, "Replace");
                    ui.radio_value(&mut mode, model::ConflictMode::Skip, "Skip");
                    ui.checkbox(&mut apply_all, "Apply to all conflicts");
                    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
                    ui.horizontal(|ui| {
                        if ui.button("Continue").clicked() {
                            commands.push(Command::ResolvePaste(mode, apply_all));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() || escape {
                            close = true;
                            self.paste_state = None;
                            self.clipboard = None;
                        }
                    });
                });
            }
            Dialog::Properties {
                path,
                folder_stats,
            } => {
                egui::Modal::new(egui::Id::new("properties_dialog")).show(ctx, |ui| {
                    ui.set_min_width(440.0);
                    ui.heading("Properties");
                    match fs::metadata(path.as_path()) {
                        Ok(metadata) => {
                            detail_row(ui, "Name", &path_label(path));
                            detail_row(
                                ui,
                                "Type",
                                if metadata.is_dir() {
                                    "Folder"
                                } else {
                                    fsops::file_kind(&FileEntry {
                                        name: path_label(path),
                                        path: path.clone(),
                                        is_dir: false,
                                        size: metadata.len(),
                                        modified: None,
                                        created: None,
                                        accessed: None,
                                        readonly: false,
                                    })
                                },
                            );
                            detail_row(ui, "Size", &fsops::format_size(metadata.len()));
                            detail_row(
                                ui,
                                "Modified",
                                &metadata
                                    .modified()
                                    .map(fsops::format_timestamp)
                                    .unwrap_or_else(|_| String::from("unavailable")),
                            );
                            detail_row(ui, "Read only", if metadata.permissions().readonly() { "yes" } else { "no" });
                            detail_row(ui, "Path", &path.display().to_string());
                            if metadata.is_dir() {
                                ui.horizontal(|ui| {
                                    if ui.button("Calculate size").clicked() {
                                        commands.push(Command::CalculateFolderSize(path.clone()));
                                    }
                                    if let Some((bytes, items)) = folder_stats {
                                        ui.label(format!(
                                            "{} in {} item(s)",
                                            fsops::format_size(*bytes),
                                            items
                                        ));
                                    }
                                });
                            }
                        }
                        Err(error) => {
                            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
                        }
                    }
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            }
            Dialog::Info { title, body } => {
                egui::Modal::new(egui::Id::new("info_dialog")).show(ctx, |ui| {
                    ui.set_min_width(360.0);
                    ui.heading(title.as_str());
                    ui.label(body.as_str());
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            }
        }

        if !close {
            self.dialog = Some(dialog);
        }
    }
}
