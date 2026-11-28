use super::{
    bookmark, desktop, documents, drive, drive_arrow, egui, file, folder, home, music, pictures,
    videos, Icon,
};

pub(crate) fn draw(ui: &mut egui::Ui, icon: Icon, rect: egui::Rect, color: egui::Color32) {
    match icon {
        Icon::Home => home::draw(ui, rect, color),
        Icon::Desktop => desktop::draw(ui, rect, color),
        Icon::Documents => documents::draw(ui, rect, color),
        Icon::Downloads => {
            let mut local = rect;
            local.max.y = rect.center().y + rect.height() * 0.5;
            documents::draw(ui, local, color);
            drive_arrow::draw(ui, rect, color);
        }
        Icon::Pictures => pictures::draw(ui, rect, color),
        Icon::Music => music::draw(ui, rect, color),
        Icon::Videos => videos::draw(ui, rect, color),
        Icon::Folder => folder::draw(ui, rect, color),
        Icon::File => file::draw(ui, rect, color),
        Icon::Bookmark => bookmark::draw(ui, rect, color),
        Icon::Drive => drive::draw(ui, rect, color),
    }
}
