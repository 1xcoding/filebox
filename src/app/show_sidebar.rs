use super::*;

impl FileBoxApp {
    pub(crate) fn show_sidebar(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        egui::SidePanel::left("sidebar")
            .default_width(220.0)
            .min_width(180.0)
            .show(ctx, |ui| {
                ui.heading("Locations");
                for (label, path) in fsops::quick_locations() {
                    ui.horizontal(|ui| {
                        icons::icon_widget(ui, icons::for_location(label));
                        if ui.button(label).clicked() {
                            commands.push(Command::Navigate(path));
                        }
                    });
                }
                ui.separator();
                ui.heading("Bookmarks");
                if ui.button("Add current folder").clicked() {
                    commands.push(Command::AddBookmark);
                }
                for bookmark in &self.bookmarks {
                    let response = ui.horizontal(|ui| {
                        icons::icon_widget(ui, icons::Icon::Bookmark);
                        ui.button(path_label(bookmark))
                    });
                    let response = response.inner;
                    if response.clicked() {
                        commands.push(Command::Navigate(bookmark.clone()));
                    }
                    response.context_menu(|ui| {
                        if ui.button("Remove bookmark").clicked() {
                            commands.push(Command::RemoveBookmark(bookmark.clone()));
                            ui.close();
                        }
                    });
                }
                ui.separator();
                ui.heading("Drives");
                for drive in fsops::drives() {
                    let capacity = match (drive.free, drive.total) {
                        (Some(free), Some(total)) if total > 0 => format!(
                            "{} free of {}",
                            fsops::format_size(free),
                            fsops::format_size(total)
                        ),
                        _ => String::from("capacity unavailable"),
                    };
                    ui.horizontal(|ui| {
                        icons::icon_widget(ui, icons::Icon::Drive);
                        if ui.button(&drive.label).clicked() {
                            commands.push(Command::Navigate(drive.root.clone()));
                        }
                        ui.label(egui::RichText::new(capacity).small().weak());
                    });
                }
            });
    }
}
