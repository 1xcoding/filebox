#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod fsops;
mod icons;
mod model;

fn main() -> eframe::Result<()> {
    app::launch()
}
