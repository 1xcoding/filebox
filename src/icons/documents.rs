use super::{egui, stroke};

pub(crate) fn draw(ui: &mut egui::Ui, rect: egui::Rect, color: egui::Color32) {
    let painter = ui.painter();
    let r = rect.shrink(2.0);
    let fold = 4.0;
    painter.rect_stroke(r, 1.5, stroke(color, 1.5), egui::StrokeKind::Middle);
    painter.line_segment(
        [
            egui::pos2(r.right() - fold, r.top()),
            egui::pos2(r.right() - fold, r.top() + fold),
        ],
        stroke(color, 1.3),
    );
    painter.line_segment(
        [
            egui::pos2(r.right() - fold, r.top() + fold),
            egui::pos2(r.right(), r.top() + fold),
        ],
        stroke(color, 1.3),
    );
    for offset in [0.0, 4.0, 8.0] {
        let y = r.top() + fold + 4.0 + offset;
        painter.line_segment(
            [egui::pos2(r.left() + 2.0, y), egui::pos2(r.right() - 2.0, y)],
            stroke(color, 1.0),
        );
    }
}
