use super::*;

impl FileBoxApp {
    pub(crate) fn selected_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = self.selected.iter().cloned().collect();
        paths.sort();
        paths
    }
}
