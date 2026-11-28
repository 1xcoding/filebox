use super::*;

impl FileBoxApp {
    pub(crate) fn collect_shortcuts(&self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        if self.dialog.is_some() {
            return;
        }
        let typing = ctx.memory(|memory| {
            matches!(
                memory.focused(),
                Some(id)
                    if id == egui::Id::new("path_edit")
                        || id == egui::Id::new("search_edit")
            )
        });
        if typing {
            return;
        }
        ctx.input(|input| {
            let modifiers = &input.modifiers;
            if input.key_pressed(egui::Key::F5) {
                commands.push(Command::Refresh);
            }
            if input.key_pressed(egui::Key::F2) {
                commands.push(Command::Rename);
            }
            if input.key_pressed(egui::Key::Delete) {
                commands.push(Command::Delete);
            }
            if input.key_pressed(egui::Key::Enter) {
                if let Some(path) = self.single_selection() {
                    commands.push(Command::Open(path));
                }
            }
            if input.key_pressed(egui::Key::Backspace)
                || (modifiers.alt && input.key_pressed(egui::Key::ArrowLeft))
            {
                commands.push(Command::Back);
            }
            if modifiers.alt && input.key_pressed(egui::Key::ArrowRight) {
                commands.push(Command::Forward);
            }
            if modifiers.alt && input.key_pressed(egui::Key::ArrowUp) {
                commands.push(Command::Up);
            }
            if modifiers.command && input.key_pressed(egui::Key::A) {
                commands.push(Command::SelectAll);
            }
            if modifiers.command && input.key_pressed(egui::Key::C) {
                commands.push(Command::Copy);
            }
            if modifiers.command && input.key_pressed(egui::Key::X) {
                commands.push(Command::Cut);
            }
            if modifiers.command && input.key_pressed(egui::Key::V) {
                commands.push(Command::Paste);
            }
            if modifiers.command && modifiers.shift && input.key_pressed(egui::Key::N) {
                commands.push(Command::NewFolder);
            }
            if input.key_pressed(egui::Key::Escape) {
                commands.push(Command::ClearSelection);
            }
        });
    }
}
