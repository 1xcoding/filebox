use super::*;

impl FileBoxApp {
    pub(crate) fn apply_input(&mut self, kind: &InputKind, value: &str) -> Result<(), String> {
        let name = fsops::validate_name(value)?;
        match kind {
            InputKind::NewFolder => {
                let path = self.current_path.join(&name);
                if path.exists() {
                    return Err(format!("{} already exists", path.display()));
                }
                fs::create_dir(&path)
                    .map_err(|error| format!("Cannot create folder: {}", error))?;
                self.refresh_entries();
                self.set_message(format!("Created folder {}", name), false);
            }
            InputKind::NewFile => {
                let path = self.current_path.join(&name);
                if path.exists() {
                    return Err(format!("{} already exists", path.display()));
                }
                fs::File::create(&path)
                    .map_err(|error| format!("Cannot create file: {}", error))?;
                self.refresh_entries();
                self.set_message(format!("Created file {}", name), false);
            }
            InputKind::Rename(source) => {
                let destination = source.with_file_name(&name);
                if destination == *source {
                    return Ok(());
                }
                if destination.exists() {
                    return Err(format!("{} already exists", destination.display()));
                }
                fs::rename(source, &destination)
                    .map_err(|error| format!("Cannot rename: {}", error))?;
                self.selected.remove(source);
                self.selected.insert(destination.clone());
                if self.anchor.as_ref() == Some(source) {
                    self.anchor = Some(destination);
                }
                self.refresh_entries();
                self.set_message(format!("Renamed to {}", name), false);
            }
        }
        Ok(())
    }
}
