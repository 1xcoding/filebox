use super::*;

impl FileBoxApp {
    pub(crate) fn show_menu(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New folder").clicked() {
                    commands.push(Command::NewFolder);
                    ui.close();
                }
                if ui.button("New file").clicked() {
                    commands.push(Command::NewFile);
                    ui.close();
                }
                ui.separator();
                if ui.button("Open selection").clicked() {
                    if let Some(path) = self.single_selection() {
                        commands.push(Command::Open(path));
                    } else {
                        self.set_message("Select one item to open", true);
                    }
                    ui.close();
                }
                if ui.button("Open in system explorer").clicked() {
                    commands.push(Command::OpenSystem(self.current_path.clone()));
                    ui.close();
                }
                if ui.button("Open in terminal").clicked() {
                    commands.push(Command::OpenTerminal(self.current_path.clone()));
                    ui.close();
                }
                ui.separator();
                if ui.button("Properties").clicked() {
                    if let Some(path) = self.single_selection() {
                        commands.push(Command::Properties(path));
                    } else {
                        self.set_message("Select one item to view properties", true);
                    }
                    ui.close();
                }
                if ui.button("Exit").clicked() {
                    commands.push(Command::Close);
                    ui.close();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui.button("Select all").clicked() {
                    commands.push(Command::SelectAll);
                    ui.close();
                }
                if ui.button("Clear selection").clicked() {
                    commands.push(Command::ClearSelection);
                    ui.close();
                }
                ui.separator();
                if ui.button("Copy").clicked() {
                    commands.push(Command::Copy);
                    ui.close();
                }
                if ui.button("Cut").clicked() {
                    commands.push(Command::Cut);
                    ui.close();
                }
                if ui.button("Paste").clicked() {
                    commands.push(Command::Paste);
                    ui.close();
                }
                ui.separator();
                if ui.button("Copy full path").clicked() {
                    commands.push(Command::CopyPath);
                    ui.close();
                }
                if ui.button("Copy name").clicked() {
                    commands.push(Command::CopyName);
                    ui.close();
                }
                if ui.button("Rename").clicked() {
                    commands.push(Command::Rename);
                    ui.close();
                }
                if ui.button("Delete").clicked() {
                    commands.push(Command::Delete);
                    ui.close();
                }
            });
            ui.menu_button("View", |ui| {
                if ui.button("Back").clicked() {
                    commands.push(Command::Back);
                    ui.close();
                }
                if ui.button("Forward").clicked() {
                    commands.push(Command::Forward);
                    ui.close();
                }
                if ui.button("Parent folder").clicked() {
                    commands.push(Command::Up);
                    ui.close();
                }
                if ui.button("Refresh").clicked() {
                    commands.push(Command::Refresh);
                    ui.close();
                }
                ui.separator();
                if ui.checkbox(&mut self.settings.show_hidden, "Hidden files").clicked() {
                    ui.close();
                }
                if ui.checkbox(&mut self.settings.show_details, "Details panel").clicked() {
                    ui.close();
                }
                if ui.checkbox(&mut self.settings.show_preview, "Text preview").clicked() {
                    ui.close();
                }
                if ui.checkbox(&mut self.settings.recursive_search, "Search subfolders").clicked() {
                    commands.push(Command::Refresh);
                    ui.close();
                }
                ui.separator();
                ui.menu_button("Theme", |ui| {
                    if ui.button("Dark").clicked() {
                        self.settings.theme = ThemeMode::Dark;
                        commands.push(Command::ToggleTheme);
                        ui.close();
                    }
                    if ui.button("Light").clicked() {
                        self.settings.theme = ThemeMode::Light;
                        commands.push(Command::ToggleTheme);
                        ui.close();
                    }
                });
            });
            ui.menu_button("Bookmarks", |ui| {
                if ui.button("Add current folder").clicked() {
                    commands.push(Command::AddBookmark);
                    ui.close();
                }
                for bookmark in &self.bookmarks {
                    if ui.button(path_label(bookmark)).clicked() {
                        commands.push(Command::Navigate(bookmark.clone()));
                        ui.close();
                    }
                }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Keyboard shortcuts").clicked() {
                    commands.push(Command::ShowShortcuts);
                    ui.close();
                }
                if ui.button("About").clicked() {
                    commands.push(Command::ShowAbout);
                    ui.close();
                }
            });
            });
        });
    }
}
