use super::Icon;
use crate::model::FileEntry;

pub(crate) fn for_entry(entry: &FileEntry) -> Icon {
    if entry.is_dir {
        return Icon::Folder;
    }
    let extension = entry
        .path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "svg" | "ico" => Icon::Pictures,
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" => Icon::Music,
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" => Icon::Videos,
        "txt" | "md" | "pdf" | "doc" | "docx" | "rtf" | "csv" | "log" | "ini" | "json" => {
            Icon::Documents
        }
        _ => Icon::File,
    }
}
