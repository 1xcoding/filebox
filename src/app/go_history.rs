use super::*;

impl FileBoxApp {
    pub(crate) fn go_history(&mut self, direction: isize) {
        let target = self.history_index as isize + direction;
        if target < 0 || target >= self.history.len() as isize {
            return;
        }
        self.history_index = target as usize;
        self.current_path = self.history[self.history_index].clone();
        self.path_edit = self.current_path.display().to_string();
        self.search.clear();
        self.selected.clear();
        self.anchor = None;
        self.refresh_entries();
    }
}
