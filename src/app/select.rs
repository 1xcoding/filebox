use super::*;

impl FileBoxApp {
    pub(crate) fn select(&mut self, path: PathBuf, mode: SelectMode) {
        let visible = self.visible_indices();
        match mode {
            SelectMode::Replace => {
                self.selected.clear();
                self.selected.insert(path.clone());
                self.anchor = Some(path);
            }
            SelectMode::Toggle => {
                if !self.selected.remove(&path) {
                    self.selected.insert(path.clone());
                }
                self.anchor = Some(path);
            }
            SelectMode::Range => {
                let anchor = self.anchor.clone().unwrap_or_else(|| path.clone());
                let anchor_index = visible
                    .iter()
                    .position(|&index| self.entries[index].path == anchor);
                let target_index = visible
                    .iter()
                    .position(|&index| self.entries[index].path == path);
                if let (Some(from), Some(to)) = (anchor_index, target_index) {
                    let (start, end) = if from <= to { (from, to) } else { (to, from) };
                    for &index in &visible[start..=end] {
                        self.selected.insert(self.entries[index].path.clone());
                    }
                } else {
                    self.selected.insert(path.clone());
                }
            }
        }
    }
}
