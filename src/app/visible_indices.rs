use super::*;

impl FileBoxApp {
    pub(crate) fn visible_indices(&self) -> Vec<usize> {
        let needle = self.search.trim().to_lowercase();
        (0..self.entries.len())
            .filter(|&index| {
                needle.is_empty()
                    || self.entries[index]
                        .name
                        .to_lowercase()
                        .contains(&needle)
            })
            .collect()
    }
}
