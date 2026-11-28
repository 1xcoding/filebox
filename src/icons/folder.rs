use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    let tab = egui::Rect::from_min_max(
        egui::pos2(r.left(), r.top()),
        egui::pos2(r.center().x - 1.0, r.top() + 4.0),
    );
    painter.rect_filled(tab, 1.0, color.gamma_multiply(0.75));
    let body = egui::Rect::from_min_max(
        egui::pos2(r.left(), r.top() + 3.0),
        egui::pos2(r.right(), r.bottom()),
    );
    painter.rect_stroke(
        body,
        1.5,
        stroke(color, 1.5),
        egui::StrokeKind::Middle,
    );
}
