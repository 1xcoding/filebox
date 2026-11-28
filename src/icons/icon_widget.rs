use super::{draw, egui, Icon};

pub(crate) fn icon_widget(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    let color = ui.visuals().text_color();
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    draw(ui, icon, rect, color);
    response
}
