use super::*;

pub(crate) fn file_kind(entry: &FileEntry) -> &'static str {
    if entry.is_dir {
        return "Folder";
    }
    let extension = Path::new(&entry.name)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    match extension.as_str() {
        "" => "File",
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ico" | "webp" | "tif" | "tiff" | "svg" => {
            "Image"
        }
        "txt" | "md" | "log" | "rtf" | "csv" => "Text document",
        "pdf" | "doc" | "docx" | "odt" | "xls" | "xlsx" | "ods" | "ppt" | "pptx" => "Document",
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" => "Archive",
        "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "html" | "htm" | "css" | "java" | "c"
        | "cpp" | "h" | "hpp" | "go" | "rb" | "php" | "sh" | "ps1" | "json" | "xml"
        | "yaml" | "yml" | "toml" | "sql" => "Source code",
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "mp4" | "mkv" | "avi" | "mov" | "wmv"
        | "webm" => "Media",
        "exe" | "msi" | "bat" | "cmd" | "com" | "app" => "Executable",
        _ => "Other",
    }
}
