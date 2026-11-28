use super::Icon;

pub(crate) fn for_location(label: &str) -> Icon {
    match label.to_ascii_lowercase().as_str() {
        "home" => Icon::Home,
        "desktop" => Icon::Desktop,
        "documents" => Icon::Documents,
        "downloads" => Icon::Downloads,
        "pictures" => Icon::Pictures,
        "music" => Icon::Music,
        "videos" => Icon::Videos,
        _ => Icon::Folder,
    }
}
