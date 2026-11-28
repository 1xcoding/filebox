pub(crate) fn hidden_from_name(name: &str) -> bool {
    name.starts_with('.') && name != "." && name != ".."
}
