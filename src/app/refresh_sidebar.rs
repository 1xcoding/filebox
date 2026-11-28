use super::*;

impl FileBoxApp {
    /// Reloads the quick locations and drive list shown in the sidebar.
    /// Drive capacity is queried from the OS, so this runs on demand rather than every frame.
    pub(crate) fn refresh_sidebar(&mut self) {
        self.locations = fsops::quick_locations();
        self.drives = fsops::drives();
    }
}
