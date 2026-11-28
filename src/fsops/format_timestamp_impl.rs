use super::*;

#[cfg(not(windows))]
pub(crate) fn format_timestamp(time: SystemTime) -> String {
    format_utc(time)
}

#[cfg(windows)]
pub(crate) fn format_timestamp(time: SystemTime) -> String {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FileTimeToLocalFileTime(file_time: *const FileTime, local_time: *mut FileTime) -> i32;
        fn FileTimeToSystemTime(file_time: *const FileTime, system_time: *mut SystemTime) -> i32;
    }

    let Ok(duration) = time.duration_since(UNIX_EPOCH) else {
        return format_utc(time);
    };
    const EPOCH_OFFSET: u64 = 11_644_473_600;
    let ticks = EPOCH_OFFSET * 10_000_000
        + duration.as_secs() * 10_000_000
        + u64::from(duration.subsec_nanos()) / 100;
    let file_time = FileTime {
        low: ticks as u32,
        high: (ticks >> 32) as u32,
    };
    let mut local = FileTime::default();
    let mut system = SystemTime::default();
    let converted = unsafe {
        FileTimeToLocalFileTime(&file_time, &mut local) != 0
            && FileTimeToSystemTime(&local, &mut system) != 0
    };
    if !converted {
        return format_utc(time);
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        system.year,
        system.month,
        system.day,
        system.hour,
        system.minute,
        system.second
    )
}
