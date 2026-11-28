use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    let roof = egui::pos2(r.center().x, r.top());
    painter.line_segment([roof, r.left_bottom()], stroke(color, 1.6));
    painter.line_segment([roof, r.right_bottom()], stroke(color, 1.6));
    let body = egui::Rect::from_min_max(
        egui::pos2(r.left() + 2.0, r.center().y + 1.0),
        egui::pos2(r.right() - 2.0, r.bottom()),
    );
    painter.rect_stroke(body, 1.0, stroke(color, 1.4), egui::StrokeKind::Middle);
    let door = egui::Rect::from_min_max(
        egui::pos2(r.center().x - 1.5, r.center().y + 2.0),
        egui::pos2(r.center().x + 1.5, r.bottom()),
    );
    painter.rect_filled(door, 0.0, color);
}
