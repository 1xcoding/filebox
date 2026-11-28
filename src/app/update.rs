use super::*;

impl eframe::App for FileBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let settings_before = self.settings.clone();
        let search_before = self.search.clone();
        let mut commands = Vec::new();

        self.collect_shortcuts(ctx, &mut commands);
        self.show_menu(ctx, &mut commands);
        self.show_toolbar(ctx, &mut commands);
        self.show_sidebar(ctx, &mut commands);
        if self.settings.show_details {
            self.show_details(ctx, &mut commands);
        }
        self.show_file_list(ctx, &mut commands);
        self.show_status(ctx);
        self.show_dialogs(ctx, &mut commands);

        if self.search != search_before {
            self.refresh_entries();
        }
        for command in commands {
            self.handle(command, ctx);
        }
        if self.settings != settings_before {
            self.save_settings();
        }
    }
}
