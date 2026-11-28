use super::*;

impl FileBoxApp {
    pub(crate) fn show_toolbar(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                let can_back = self.history_index > 0;
                let can_forward = self.history_index + 1 < self.history.len();
                if ui.add_enabled(can_back, egui::Button::new("Back")).clicked() {
                    commands.push(Command::Back);
                }
                if ui.add_enabled(can_forward, egui::Button::new("Forward")).clicked() {
                    commands.push(Command::Forward);
                }
                if ui.button("Up").clicked() {
                    commands.push(Command::Up);
                }
                if ui.button("Home").clicked() {
                    commands.push(Command::Home);
                }
                if ui.button("Refresh").clicked() {
                    commands.push(Command::Refresh);
                }
                ui.separator();
                ui.label("Address");
                let address = ui.add_sized(
                    [320.0, 24.0],
                    egui::TextEdit::singleline(&mut self.path_edit).id_source("path_edit"),
                );
                let address_focused =
                    ctx.memory(|memory| memory.focused() == Some(egui::Id::new("path_edit")));
                if address_focused {
                    if ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                        commands.push(Command::PathSubmit(self.path_edit.clone()));
                        address.surrender_focus();
                    } else if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                        self.path_edit = self.current_path.display().to_string();
                        address.surrender_focus();
                    }
                }
                ui.separator();
                ui.label("Search");
                let search_field = ui.add_sized(
                    [180.0, 24.0],
                    egui::TextEdit::singleline(&mut self.search)
                        .id_source("search_edit")
                        .hint_text("Filter by name"),
                );
                let search_focused =
                    ctx.memory(|memory| memory.focused() == Some(egui::Id::new("search_edit")));
                if search_focused && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                    self.search.clear();
                    search_field.surrender_focus();
                }
                if ui
                    .checkbox(&mut self.settings.recursive_search, "Subfolders")
                    .clicked()
                {
                    commands.push(Command::Refresh);
                }
                ui.separator();
                if let Some(path) = self.single_selection() {
                    if ui.button("Open").clicked() {
                        commands.push(Command::Open(path.clone()));
                    }
                } else {
                    ui.add_enabled(false, egui::Button::new("Open"));
                }
                if ui.button("New folder").clicked() {
                    commands.push(Command::NewFolder);
                }
                if ui.button("New file").clicked() {
                    commands.push(Command::NewFile);
                }
                if ui.button("Rename").clicked() {
                    commands.push(Command::Rename);
                }
                if ui.button("Delete").clicked() {
                    commands.push(Command::Delete);
                }
                ui.separator();
                if ui.button("Copy").clicked() {
                    commands.push(Command::Copy);
                }
                if ui.button("Cut").clicked() {
                    commands.push(Command::Cut);
                }
                if ui.button("Paste").clicked() {
                    commands.push(Command::Paste);
                }
            });
        });
    }
}
