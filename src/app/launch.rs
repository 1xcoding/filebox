use super::*;

pub(crate) fn launch() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 740.0])
            .with_min_inner_size([820.0, 500.0])
            .with_title("FileBox"),
        ..Default::default()
    };

    eframe::run_native(
        "FileBox",
        options,
        Box::new(|cc| Ok(Box::new(FileBoxApp::new(cc)))),
    )
}
