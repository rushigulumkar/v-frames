//! How much room is left on a disk. Rust's own library can't tell.

use std::path::Path;

/// Bytes this person may still write to the disk that `path` is on. `path` has to exist.
#[cfg(unix)]
pub fn free(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut about = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `path` ends in a zero byte, and `about` has room for the answer.
    if unsafe { libc::statvfs(path.as_ptr(), about.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: the call above succeeded, so the answer was filled in. All zeroes is valid too.
    let about = unsafe { about.assume_init() };
    // the number types differ between Linux and macOS
    #[allow(clippy::unnecessary_cast, clippy::useless_conversion)]
    Some((about.f_bavail as u64).saturating_mul(about.f_frsize as u64))
}

#[cfg(windows)]
pub fn free(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(folder: *const u16, for_me: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: `path` ends in a zero, `free` is written during the call only, and the other two may be null.
    let worked = unsafe { GetDiskFreeSpaceExW(path.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (worked != 0).then_some(free)
}

#[cfg(not(any(unix, windows)))]
pub fn free(_: &Path) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_disk_has_a_size() {
        let free_here = free(&std::env::temp_dir()).unwrap();
        assert!((1..1 << 60).contains(&free_here), "{free_here}");
        assert_eq!(free(Path::new("/no/such/folder/anywhere")), None);
    }
}
