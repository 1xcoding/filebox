
use eframe::egui;
use std::fs;
use std::path::PathBuf;

struct FileEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
}

struct FileBoxApp {
    current_path: PathBuf,
    entries: Vec<FileEntry>,
    search: String,
    status: String,
}

impl FileBoxApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();

        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23);
        style.visuals.window_fill = egui::Color32::from_rgb(13, 17, 23);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(1, 4, 9);
        style.visuals.selection.bg_fill =
            egui::Color32::from_rgb(35, 75, 50);

        style.visuals.widgets.inactive.bg_fill =
            egui::Color32::from_rgb(22, 27, 34);

        style.visuals.widgets.hovered.bg_fill =
            egui::Color32::from_rgb(48, 54, 61);

        style.spacing.item_spacing = egui::vec2(8.0, 8.0);

        cc.egui_ctx.set_style(style);

        let current_path =
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        let mut app = Self {
            current_path,
            entries: Vec::new(),
            search: String::new(),
            status: "Ready".to_string(),
        };

        app.refresh();
        app
    }

    fn refresh(&mut self) {
        self.entries.clear();

        match fs::read_dir(&self.current_path) {
            Ok(items) => {
                for item in items {
                    if let Ok(item) = item {
                        let path = item.path();
                        let metadata = item.metadata().ok();

                        self.entries.push(FileEntry {
                            name: item.file_name().to_string_lossy().to_string(),
                            path,
                            is_dir: metadata
                                .as_ref()
                                .map(|m| m.is_dir())
                                .unwrap_or(false),
                            size: metadata
                                .as_ref()
                                .map(|m| m.len())
                                .unwrap_or(0),
                        });
                    }
                }

                self.entries.sort_by(|a, b| {
                    b.is_dir.cmp(&a.is_dir).then_with(|| {
                        a.name.to_lowercase().cmp(&b.name.to_lowercase())
                    })
                });

                self.status = format!("{} items", self.entries.len());
            }
            Err(error) => {
                self.status = format!("Error: {}", error);
            }
        }
    }

    fn format_size(size: u64) -> String {
        if size < 1024 {
            format!("{} B", size)
        } else if size < 1024 * 1024 {
            format!("{:.1} KB", size as f64 / 1024.0)
        } else {
            format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
        }
    }
}

impl eframe::App for FileBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut navigate_to: Option<PathBuf> = None;

        // TOP BAR
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("◈ FileBox")
                        .size(19.0)
                        .strong()
                        .color(egui::Color32::from_rgb(63, 185, 80)),
                );

                ui.separator();

                ui.add_sized(
                    [300.0, 28.0],
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Search files..."),
                );

                if ui.button("Refresh").clicked() {
                    self.refresh();
                }

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new("FILE MANAGER")
                                .small()
                                .color(egui::Color32::GRAY),
                        );
                    },
                );
            });
        });

        // STATUS BAR
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("●")
                        .color(egui::Color32::from_rgb(63, 185, 80)),
                );
                ui.label(&self.status);

                ui.separator();

                ui.label(
                    egui::RichText::new("FileBox 0.1.0")
                        .color(egui::Color32::GRAY),
                );
            });
        });

        // SIDEBAR
        egui::SidePanel::left("sidebar")
            .default_width(190.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.add_space(8.0);

                ui.label(
                    egui::RichText::new("EXPLORER")
                        .strong()
                        .color(egui::Color32::GRAY),
                );

                ui.add_space(12.0);

                if ui.button("⌂   Home").clicked() {
                    if let Some(home) = std::env::var_os("USERPROFILE") {
                        navigate_to = Some(PathBuf::from(home));
                    }
                }

                if let Some(home) = std::env::var_os("USERPROFILE") {
                    let home = PathBuf::from(home);

                    for (label, folder) in [
                        ("Desktop", "Desktop"),
                        ("Documents", "Documents"),
                        ("Downloads", "Downloads"),
                    ] {
                        let path = home.join(folder);

                        if ui.button(format!("   {}", label)).clicked()
                            && path.is_dir()
                        {
                            navigate_to = Some(path);
                        }
                    }
                }

                ui.add_space(20.0);

                ui.label(
                    egui::RichText::new("LOCATIONS")
                        .strong()
                        .color(egui::Color32::GRAY),
                );

                ui.add_space(8.0);

                if ui.button("▣   Current folder").clicked() {
                    navigate_to = Some(self.current_path.clone());
                }
            });

        // MAIN CONTENT
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("←").clicked() {
                    if let Some(parent) = self.current_path.parent() {
                        navigate_to = Some(parent.to_path_buf());
                    }
                }

                ui.label(
                    egui::RichText::new(self.current_path.display().to_string())
                        .strong()
                        .size(14.0),
                );
            });

            ui.add_space(12.0);
            ui.separator();

            // TABLE HEADER
            egui::Grid::new("table_header")
                .num_columns(3)
                .spacing([20.0, 8.0])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("NAME").strong().color(egui::Color32::GRAY));
                    ui.label(egui::RichText::new("TYPE").strong().color(egui::Color32::GRAY));
                    ui.label(egui::RichText::new("SIZE").strong().color(egui::Color32::GRAY));
                    ui.end_row();
                });

            ui.separator();

            let query = self.search.to_lowercase();

            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("file_list")
                    .num_columns(3)
                    .striped(true)
                    .spacing([20.0, 9.0])
                    .show(ui, |ui| {
                        for entry in &self.entries {
                            if !entry.name.to_lowercase().contains(&query) {
                                continue;
                            }

                            let icon = if entry.is_dir { "▸" } else { "·" };

                            let name = format!("{}  {}", icon, entry.name);

                            let response = ui.selectable_label(false, name);

                            if response.clicked() {
                                if entry.is_dir {
                                    navigate_to = Some(entry.path.clone());
                                } else {
                                    self.status = format!(
                                        "Selected: {}",
                                        entry.name
                                    );
                                }
                            }

                            ui.label(if entry.is_dir {
                                "Folder"
                            } else {
                                "File"
                            });

                            ui.label(if entry.is_dir {
                                "—".to_string()
                            } else {
                                Self::format_size(entry.size)
                            });

                            ui.end_row();
                        }
                    });
            });
        });

        if let Some(path) = navigate_to {
            if path.is_dir() {
                self.current_path = path;
                self.search.clear();
                self.refresh();
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_min_inner_size([750.0, 450.0]),
        ..Default::default()
    };

    eframe::run_native(
        "FileBox",
        options,
        Box::new(|cc| Ok(Box::new(FileBoxApp::new(cc)))),
    )
}
