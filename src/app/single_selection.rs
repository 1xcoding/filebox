use super::*;

impl FileBoxApp {
    pub(crate) fn single_selection(&self) -> Option<PathBuf> {
        if self.selected.len() == 1 {
            self.selected.iter().next().cloned()
        } else {
            None
        }
    }
}
