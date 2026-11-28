use super::*;

impl FileBoxApp {
    pub(crate) fn show_file_list(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        let visible = self.visible_indices();
        let columns = [
            SortColumn::Name,
            SortColumn::Type,
            SortColumn::Size,
            SortColumn::Modified,
            SortColumn::Path,
        ];
        let mut accumulated = PathBuf::new();
        let mut breadcrumbs: Vec<(String, PathBuf)> = Vec::new();
        for component in self.current_path.components() {
            accumulated.push(component.as_os_str());
            if matches!(component, Component::Prefix(_)) {
                continue;
            }
            let label = match component {
                Component::RootDir => accumulated.display().to_string(),
                _ => component.as_os_str().to_string_lossy().into_owned(),
            };
            breadcrumbs.push((label, accumulated.clone()));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (index, (label, path)) in breadcrumbs.iter().enumerate() {
                    if index > 0 {
                        ui.separator();
                    }
                    ui.horizontal(|ui| {
                        icons::icon_widget(ui, icons::Icon::Folder);
                        if ui.button(label).clicked() {
                            commands.push(Command::Navigate(path.clone()));
                        }
                    });
                }
            });
            ui.separator();

            egui::Grid::new("column_headers")
                .num_columns(5)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    for column in columns {
                        let title = if self.settings.sort_column == column {
                            format!("{} {}", column.title(), self.settings.sort_order.marker())
                        } else {
                            column.title().to_string()
                        };
                        if ui.button(title).clicked() {
                            commands.push(Command::Sort(column));
                        }
                    }
                    ui.end_row();
                });
            ui.separator();

            let entries = &self.entries;
            let selected = &self.selected;
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("entries")
                    .num_columns(5)
                    .spacing([16.0, 6.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for &index in &visible {
                            let entry = &entries[index];
                            let is_selected = selected.contains(&entry.path);
                            let mut name_response = None;
                            ui.horizontal(|ui| {
                                icons::icon_widget(ui, icons::for_entry(entry));
                                name_response = Some(ui.selectable_label(
                                    is_selected,
                                    egui::RichText::new(&entry.name),
                                ));
                            });
                            let response = name_response.expect("name label was allocated");
                            let modifiers = ui.ctx().input(|input| input.modifiers);
                            let mode = if modifiers.shift {
                                SelectMode::Range
                            } else if modifiers.command {
                                SelectMode::Toggle
                            } else {
                                SelectMode::Replace
                            };
                            if response.double_clicked() {
                                commands.push(Command::Open(entry.path.clone()));
                            } else if response.clicked()
                                || (response.secondary_clicked() && !is_selected)
                            {
                                commands.push(Command::Select(entry.path.clone(), mode));
                            }
                            let menu_paths = if is_selected && selected.len() > 1 {
                                selected.iter().cloned().collect::<Vec<_>>()
                            } else {
                                vec![entry.path.clone()]
                            };
                            response.context_menu(|ui| {
                                show_entry_menu(ui, commands, &menu_paths);
                            });

                            ui.label(fsops::file_kind(entry));
                            ui.label(if entry.is_dir {
                                String::new()
                            } else {
                                fsops::format_size(entry.size)
                            });
                            ui.label(
                                entry
                                    .modified
                                    .map(fsops::format_timestamp)
                                    .unwrap_or_else(|| String::from("unavailable")),
                            );
                            ui.add(
                                egui::Label::new(entry.path.display().to_string()).truncate(),
                            );
                            ui.end_row();
                        }
                    });
                if visible.is_empty() {
                    ui.weak("No items to show");
                }
            });
        });
    }
}
