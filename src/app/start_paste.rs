use super::*;

impl FileBoxApp {
    pub(crate) fn start_paste(&mut self, destination: PathBuf) {
        let Some(clipboard) = self.clipboard.clone() else {
            self.set_message("Clipboard is empty", true);
            return;
        };
        if clipboard.paths.is_empty() {
            self.set_message("Clipboard is empty", true);
            return;
        }
        self.paste_state = Some(PasteState {
            sources: clipboard.paths,
            destination,
            index: 0,
            cut: clipboard.cut,
            global_mode: None,
            moved: Vec::new(),
            completed: 0,
            errors: Vec::new(),
        });
        self.perform_paste();
    }
}
