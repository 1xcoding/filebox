use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    painter.rect_stroke(r, 3.0, stroke(color, 1.5), egui::StrokeKind::Middle);
    painter.line_segment(
        [
            egui::pos2(r.left() + 3.0, r.center().y),
            egui::pos2(r.right() - 5.0, r.center().y),
        ],
        stroke(color, 1.3),
    );
    painter.circle_filled(
        egui::pos2(r.right() - 3.0, r.center().y),
        1.3,
        color,
    );
}
