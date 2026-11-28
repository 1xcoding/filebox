use super::*;

pub(crate) fn apply_theme(ctx: &egui::Context, theme: ThemeMode) {
    let mut style = (*ctx.style()).clone();
    style.visuals = match theme {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    match theme {
        ThemeMode::Dark => {
            style.visuals.panel_fill = egui::Color32::from_rgb(18, 22, 28);
            style.visuals.window_fill = egui::Color32::from_rgb(24, 29, 36);
            style.visuals.extreme_bg_color = egui::Color32::from_rgb(10, 13, 17);
            style.visuals.selection.bg_fill = egui::Color32::from_rgb(39, 80, 59);
            style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(30, 36, 44);
            style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(44, 52, 62);
        }
        ThemeMode::Light => {
            style.visuals.panel_fill = egui::Color32::from_rgb(242, 244, 247);
            style.visuals.window_fill = egui::Color32::from_rgb(250, 250, 252);
            style.visuals.selection.bg_fill = egui::Color32::from_rgb(179, 214, 192);
        }
    }
    ctx.set_style(style);
}
