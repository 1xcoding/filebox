use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let center = rect.center();
    painter.line_segment(
        [
            egui::pos2(center.x, rect.top() + 2.0),
            egui::pos2(center.x, rect.bottom() - 2.0),
        ],
        stroke(color, 1.8),
    );
    painter.line_segment(
        [
            egui::pos2(center.x - 3.0, rect.bottom() - 5.0),
            egui::pos2(center.x, rect.bottom() - 2.0),
        ],
        stroke(color, 1.8),
    );
    painter.line_segment(
        [
            egui::pos2(center.x + 3.0, rect.bottom() - 5.0),
            egui::pos2(center.x, rect.bottom() - 2.0),
        ],
        stroke(color, 1.8),
    );
}
