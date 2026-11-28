use super::*;

impl FileBoxApp {
    pub(crate) fn set_message(&mut self, text: impl Into<String>, error: bool) {
        self.status = text.into();
        self.status_error = error;
    }
}
