pub(crate) fn format_size(size: u64) -> String {
    const KB: f64 = 1024.0;
    if size < 1024 {
        return format!("{} B", size);
    }
    let value = size as f64;
    if value < KB * KB {
        format!("{:.1} KB", value / KB)
    } else if value < KB * KB * KB {
        format!("{:.1} MB", value / (KB * KB))
    } else if value < KB * KB * KB * KB {
        format!("{:.2} GB", value / (KB * KB * KB))
    } else {
        format!("{:.2} TB", value / (KB * KB * KB * KB))
    }
}
