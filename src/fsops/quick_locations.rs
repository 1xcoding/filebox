use super::*;

pub(crate) fn quick_locations() -> Vec<(&'static str, PathBuf)> {
    [
        "Home",
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Music",
        "Videos",
    ]
    .into_iter()
    .map(|name| {
        let path = if name == "Home" {
            home_dir()
        } else {
            location_path(name)
        };
        (name, path)
    })
    .filter(|(_, path)| path.is_dir())
    .collect()
}
