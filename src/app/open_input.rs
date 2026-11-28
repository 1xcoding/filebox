use super::*;

impl FileBoxApp {
    pub(crate) fn open_input(&mut self, kind: InputKind, title: &str, label: &str, value: String) {
        self.dialog = Some(Dialog::Input {
            kind,
            title: title.to_string(),
            label: label.to_string(),
            value,
            error: String::new(),
        });
    }
}
