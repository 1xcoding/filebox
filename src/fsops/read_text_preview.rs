use super::*;

/// Reads at most `limit` bytes of a UTF-8 text file.
///
/// Returns the text and whether the file was longer than `limit`. When the cut
/// lands inside a multi-byte character, the incomplete character is dropped
/// instead of rejecting the whole file.
pub(crate) fn read_text_preview(path: &Path, limit: usize) -> Result<(String, bool), String> {
    let file = File::open(path).map_err(|error| format!("{}: {}", path.display(), error))?;
    let mut buffer = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut buffer)
        .map_err(|error| format!("{}: {}", path.display(), error))?;
    let truncated = buffer.len() > limit;
    if truncated {
        buffer.truncate(limit);
    }
    let valid_len = match std::str::from_utf8(&buffer) {
        Ok(_) => buffer.len(),
        Err(error) if truncated && error.error_len().is_none() => error.valid_up_to(),
        Err(_) => return Err(String::from("Preview is available for UTF-8 text files only")),
    };
    let text = std::str::from_utf8(&buffer[..valid_len])
        .map_err(|_| String::from("Preview is available for UTF-8 text files only"))?;
    Ok((text.to_string(), truncated))
}
