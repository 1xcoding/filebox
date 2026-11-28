use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    painter.rect_stroke(r, 1.5, stroke(color, 1.5), egui::StrokeKind::Middle);
    let third = r.width() / 3.0;
    for index in 1..3 {
        let x = r.left() + third * index as f32;
        painter.line_segment(
            [egui::pos2(x, r.top()), egui::pos2(x, r.bottom())],
            stroke(color, 1.0),
        );
    }
    for index in 0..3 {
        let x = r.left() + third * index as f32 + third * 0.5;
        painter.circle_filled(egui::pos2(x, r.center().y), 1.2, color);
    }
}
