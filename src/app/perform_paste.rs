use super::*;

impl FileBoxApp {
    pub(crate) fn perform_paste(&mut self) {
        let Some(mut state) = self.paste_state.take() else {
            return;
        };
        while state.index < state.sources.len() {
            let source = state.sources[state.index].clone();
            let Some(name) = source.file_name() else {
                state.index += 1;
                continue;
            };
            let target = state.destination.join(name);
            if target == source {
                state.index += 1;
                continue;
            }
            let mode = if target.exists() {
                match state.global_mode {
                    Some(mode) => mode,
                    None => {
                        self.paste_state = Some(state);
                        self.dialog = Some(Dialog::PasteConflict {
                            source,
                            target: target.clone(),
                            is_dir: target.is_dir(),
                        });
                        return;
                    }
                }
            } else {
                model::ConflictMode::Replace
            };
            if mode != model::ConflictMode::Skip {
                let result = if state.cut {
                    fsops::move_path(&source, &target, mode)
                } else {
                    fsops::copy_path(&source, &target, mode)
                };
                match result {
                    Ok(_) => {
                        state.completed += 1;
                        if state.cut {
                            state.moved.push(source.clone());
                        }
                    }
                    Err(error) => state.errors.push(error),
                }
            }
            state.index += 1;
        }

        if state.cut {
            let (_, errors) = fsops::delete_paths(&state.moved);
            state.errors.extend(errors);
        }
        let verb = if state.cut { "Moved" } else { "Copied" };
        let mut message = format!("{} {} item(s)", verb, state.completed);
        if !state.errors.is_empty() {
            message.push_str(&format!(", {} error(s)", state.errors.len()));
        }
        self.clipboard = None;
        self.selected.clear();
        self.refresh_entries();
        self.set_message(message, !state.errors.is_empty());
    }
}
