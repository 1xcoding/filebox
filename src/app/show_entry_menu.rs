use super::*;

pub(crate) fn show_entry_menu(ui: &mut egui::Ui, commands: &mut Vec<Command>, paths: &[PathBuf]) {
    if paths.len() == 1 && ui.button("Open").clicked() {
        commands.push(Command::Open(paths[0].clone()));
        ui.close();
    }
    if paths.len() == 1 && paths[0].is_dir() {
        if ui.button("Open in system explorer").clicked() {
            commands.push(Command::OpenSystem(paths[0].clone()));
            ui.close();
        }
        if ui.button("Open in terminal").clicked() {
            commands.push(Command::OpenTerminal(paths[0].clone()));
            ui.close();
        }
        if ui.button("Add bookmark").clicked() {
            commands.push(Command::AddBookmarkPath(paths[0].clone()));
            ui.close();
        }
        if ui.button("Paste into folder").clicked() {
            commands.push(Command::PasteInto(paths[0].clone()));
            ui.close();
        }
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
    if ui.button("Paste here").clicked() {
        commands.push(Command::Paste);
        ui.close();
    }
    if ui.button("Copy full path").clicked() {
        commands.push(Command::CopyPath);
        ui.close();
    }
    if ui.button("Copy name").clicked() {
        commands.push(Command::CopyName);
        ui.close();
    }
    ui.separator();
    if paths.len() == 1 && ui.button("Rename").clicked() {
        commands.push(Command::Rename);
        ui.close();
    }
    if ui.button("Delete").clicked() {
        commands.push(Command::Delete);
        ui.close();
    }
    if paths.len() == 1 && ui.button("Properties").clicked() {
        commands.push(Command::Properties(paths[0].clone()));
        ui.close();
    }
}
