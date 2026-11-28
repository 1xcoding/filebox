use super::*;

#[cfg(not(windows))]
pub(crate) fn drives() -> Vec<DriveInfo> {
    Vec::new()
}

#[cfg(windows)]
pub(crate) fn drives() -> Vec<DriveInfo> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalDrives() -> u32;
        fn GetDiskFreeSpaceExW(
            directory: *const u16,
            free_available: *mut u64,
            total_bytes: *mut u64,
            total_free: *mut u64,
        ) -> i32;
        fn GetVolumeInformationW(
            root: *const u16,
            volume_name: *mut u16,
            volume_name_size: u32,
            serial: *mut u32,
            max_component: *mut u32,
            flags: *mut u32,
            file_system_name: *mut u16,
            file_system_name_size: u32,
        ) -> i32;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let mut result = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for index in 0..26 {
        if mask & (1u32 << index) == 0 {
            continue;
        }
        let letter = (b'A' + index as u8) as char;
        let root_string = format!("{}:\\", letter);
        let root = PathBuf::from(&root_string);
        let root_wide = wide(&root_string);
        let mut free = 0u64;
        let mut total = 0u64;
        let mut total_free = 0u64;
        let capacity = unsafe {
            GetDiskFreeSpaceExW(
                root_wide.as_ptr(),
                &mut free,
                &mut total,
                &mut total_free,
            ) != 0
        };
        let mut name_buffer = [0u16; 261];
        let mut serial = 0u32;
        let mut max_component = 0u32;
        let mut flags = 0u32;
        let mut fs_buffer = [0u16; 261];
        let label = unsafe {
            GetVolumeInformationW(
                root_wide.as_ptr(),
                name_buffer.as_mut_ptr(),
                name_buffer.len() as u32,
                &mut serial,
                &mut max_component,
                &mut flags,
                fs_buffer.as_mut_ptr(),
                fs_buffer.len() as u32,
            )
        };
        let label = if label != 0 {
            let len = name_buffer.iter().position(|value| *value == 0).unwrap_or(name_buffer.len());
            String::from_utf16_lossy(&name_buffer[..len])
        } else {
            String::new()
        };
        let label = if label.is_empty() {
            format!("Local Disk ({})", letter)
        } else {
            format!("{} ({})", label, letter)
        };
        result.push(DriveInfo {
            label,
            root,
            total: capacity.then_some(total),
            free: capacity.then_some(free),
        });
    }
    result
}
