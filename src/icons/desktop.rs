use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    let screen = egui::Rect::from_min_max(
        egui::pos2(r.left(), r.top()),
        egui::pos2(r.right(), r.bottom() - 4.0),
    );
    painter.rect_stroke(screen, 2.0, stroke(color, 1.5), egui::StrokeKind::Middle);
    painter.line_segment(
        [
            egui::pos2(r.center().x, screen.bottom()),
            egui::pos2(r.center().x, r.bottom()),
        ],
        stroke(color, 1.5),
    );
    painter.line_segment(
        [
            egui::pos2(r.center().x - 4.0, r.bottom()),
            egui::pos2(r.center().x + 4.0, r.bottom()),
        ],
        stroke(color, 1.5),
    );
}
