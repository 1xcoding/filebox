use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    painter.rect_stroke(r, 1.5, stroke(color, 1.5), egui::StrokeKind::Middle);
    painter.circle_filled(
        egui::pos2(r.left() + 4.0, r.top() + 4.0),
        1.5,
        color,
    );
    painter.line_segment(
        [
            egui::pos2(r.left() + 2.0, r.bottom() - 2.0),
            egui::pos2(r.center().x - 1.0, r.top() + 6.0),
        ],
        stroke(color, 1.4),
    );
    painter.line_segment(
        [
            egui::pos2(r.center().x - 1.0, r.top() + 6.0),
            egui::pos2(r.right() - 2.0, r.bottom() - 2.0),
        ],
        stroke(color, 1.4),
    );
    painter.line_segment(
        [
            egui::pos2(r.left() + 2.0, r.bottom() - 2.0),
            egui::pos2(r.right() - 2.0, r.bottom() - 2.0),
        ],
        stroke(color, 1.4),
    );
}
