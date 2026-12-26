//! What Linux's own allocator (glibc) does with the memory it gets back.
//!
//! Left alone, it opens up to eight stores for every processor core and gives little of them back,
//! and after the first few pictures it puts blocks of up to 32 MB there too. After some looks, one
//! short export and one transcription, v-frames held 2 GB that nobody used. Other systems'
//! allocators don't do this.

/// Few stores, and big blocks go straight back to Linux. Call it first of all: a thread that is
/// already running keeps the store it has. False if the system refused.
pub fn settle() -> bool {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        const STORES: libc::c_int = 2;
        /// The blocks that [`crate::Keeping`] looks after, and larger ones.
        const STRAIGHT_BACK: libc::c_int = crate::BIG as libc::c_int;
        /// What may lie unused at the end of a store.
        const AT_THE_END: libc::c_int = 128 << 20;
        // SAFETY: these calls only set limits, and may be made at any time.
        unsafe {
            libc::mallopt(libc::M_ARENA_MAX, STORES) == 1
                && libc::mallopt(libc::M_MMAP_THRESHOLD, STRAIGHT_BACK) == 1
                && libc::mallopt(libc::M_TRIM_THRESHOLD, AT_THE_END) == 1
        }
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    true
}

/// Give what lies unused between used blocks back to Linux, if v-frames has grown since the last
/// time. Call it when nothing is being drawn or exported: others wait for memory meanwhile.
pub fn tidy() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        use std::sync::atomic::{AtomicUsize, Ordering};
        const GROWN: usize = 64 << 20;
        static AFTER: AtomicUsize = AtomicUsize::new(0);
        let Some(now) = held() else { return };
        let after = AFTER.load(Ordering::Relaxed);
        if now > after + GROWN {
            // SAFETY: it only gives back memory that is not in use, and may be called at any time.
            unsafe { libc::malloc_trim(0) };
            AFTER.store(held().unwrap_or(now), Ordering::Relaxed);
        } else if now < after {
            AFTER.store(now, Ordering::Relaxed);
        }
    }
}

/// The memory this program holds now, in bytes.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn held() -> Option<usize> {
    let pages: usize = std::fs::read_to_string("/proc/self/statm").ok()?.split(' ').nth(1)?.parse().ok()?;
    // SAFETY: it only reads a number.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    Some(pages * usize::try_from(page).ok()?)
}

#[cfg(all(test, target_os = "linux", target_env = "gnu"))]
mod tests {
    use super::*;

    const MB: usize = 1 << 20;

    /// `count` blocks of `size` bytes, each followed by a small one that stays in use.
    fn between(count: usize, size: usize) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        (0..count).map(|_| (vec![1u8; size], vec![1u8; 2000])).unzip()
    }

    #[test]
    fn freed_memory_goes_back_to_linux() {
        let _turn = crate::tests::turn();
        crate::keep(0);
        assert!(settle());
        // glibc learns from the first big blocks it gets back, unless it is told not to
        drop(vec![1u8; 30 * MB]);
        let before = held().unwrap();
        let (big, stay) = between(40, 8 * MB);
        assert!(held().unwrap() > before + 300 * MB);
        drop(big);
        assert!(held().unwrap() < before + 50 * MB, "big blocks go back at once");
        let (small, stay_too) = between(1000, MB / 4);
        drop(small);
        tidy();
        assert!(held().unwrap() < before + 50 * MB, "small ones go back when tidied");
        drop((stay, stay_too));
    }
}
