use super::*;

#[cfg(not(windows))]
pub(crate) fn is_hidden(_path: &Path, _metadata: &Metadata, name: &str) -> bool {
    hidden_from_name(name)
}

#[cfg(windows)]
pub(crate) fn is_hidden(path: &Path, _metadata: &Metadata, name: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;

    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileAttributesW(path: *const u16) -> u32;
    }

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let attributes = unsafe { GetFileAttributesW(wide.as_ptr()) };
    attributes != u32::MAX && attributes & FILE_ATTRIBUTE_HIDDEN != 0 || hidden_from_name(name)
}
