use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    let band = egui::Rect::from_min_max(
        egui::pos2(r.left() + 3.0, r.top()),
        egui::pos2(r.right() - 3.0, r.bottom()),
    );
    painter.rect_filled(band, 0.0, color.gamma_multiply(0.65));
    painter.rect_stroke(band, 0.0, stroke(color, 1.2), egui::StrokeKind::Middle);
    painter.line_segment(
        [
            egui::pos2(band.left(), band.bottom()),
            egui::pos2(band.center().x, band.bottom() - 4.0),
        ],
        stroke(color, 1.2),
    );
    painter.line_segment(
        [
            egui::pos2(band.center().x, band.bottom() - 4.0),
            egui::pos2(band.right(), band.bottom()),
        ],
        stroke(color, 1.2),
    );
}
