use super::egui;

pub(crate) fn stroke(color: egui::Color32, width: f32) -> egui::Stroke {
    egui::Stroke::new(width, color)
}
