use super::*;

pub(crate) fn detail_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [86.0, 20.0],
            egui::Label::new(egui::RichText::new(label).weak()),
        );
        ui.add(egui::Label::new(value.to_string()).truncate());
    });
}
