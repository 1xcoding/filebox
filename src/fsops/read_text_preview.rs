use super::*;

pub(crate) fn read_text_preview(path: &Path, limit: usize) -> Result<(String, bool), String> {
    let mut file = File::open(path).map_err(|error| format!("{}: {}", path.display(), error))?;
    let mut buffer = vec![0u8; limit];
    let read = file
        .read(&mut buffer)
        .map_err(|error| format!("{}: {}", path.display(), error))?;
    buffer.truncate(read);
    let truncated = read == limit;
    match String::from_utf8(buffer) {
        Ok(text) => Ok((text, truncated)),
        Err(_) => Err(String::from("Preview is available for UTF-8 text files only")),
    }
}
