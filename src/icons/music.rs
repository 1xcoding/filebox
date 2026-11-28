use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    painter.circle_stroke(
        egui::pos2(r.left() + 4.0, r.bottom() - 4.0),
        3.0,
        stroke(color, 1.5),
    );
    painter.line_segment(
        [
            egui::pos2(r.left() + 7.0, r.bottom() - 4.0),
            egui::pos2(r.right() - 2.0, r.top() + 2.0),
        ],
        stroke(color, 1.5),
    );
    painter.line_segment(
        [
            egui::pos2(r.right() - 2.0, r.top() + 2.0),
            egui::pos2(r.right() - 2.0, r.top() + 8.0),
        ],
        stroke(color, 1.5),
    );
}
