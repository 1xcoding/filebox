use super::*;

impl FileBoxApp {
    pub(crate) fn show_status(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.status_error {
                    ui.colored_label(ui.visuals().error_fg_color, &self.status);
                } else {
                    ui.label(&self.status);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let info = model::selection_info(&self.selected);
                    let selection_text = if info.count + info.directories == 0 {
                        String::from("nothing selected")
                    } else {
                        format!(
                            "{} selected, {}",
                            info.count + info.directories,
                            fsops::format_size(info.file_bytes)
                        )
                    };
                    ui.label(format!(
                        "{} item(s) | {}",
                        self.visible_indices().len(),
                        selection_text
                    ));
                });
            });
        });
    }
}
