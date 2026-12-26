//! Big blocks of memory, kept for the next picture.
//!
//! One 4K picture in linear light is 130 MB, and drawing a frame needs several. The system's
//! allocators hand blocks that big back to the system at once and ask for new ones, which come
//! page by page, each one cleared first. In an export at 4K that took more time than drawing
//! did. [`Keeping`] is the system's allocator, except that it keeps such blocks for a moment, and
//! asks Linux to hand out new ones in pages of 2 MB instead of 4 KB.

pub mod disk;
mod system;

pub use system::{settle, tidy};

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Smaller blocks are the system's: it keeps those itself.
const BIG: usize = 1 << 20;
/// Sizes no picture has. They fail in the system's allocator, as they would without this one.
const TOO_BIG: usize = 1 << 40;
const ALIGN: usize = 16;
const SLOTS: usize = 128;

/// The allocator, for `#[global_allocator]`.
pub struct Keeping;

/// A block nobody uses: `size` bytes from the system's allocator, aligned to [`ALIGN`].
#[derive(Clone, Copy)]
struct Block {
    start: *mut u8,
    size: usize,
    /// The [`release_unused`] round it was put away in.
    round: u64,
}

struct Shelf {
    blocks: [Block; SLOTS],
    count: usize,
    held: usize,
    most: usize,
    round: u64,
}

// SAFETY: a block on the shelf belongs to nobody else, so any thread may take or free it.
unsafe impl Send for Shelf {}

static SHELF: Mutex<Shelf> = Mutex::new(Shelf::new(64 << 20));

impl Shelf {
    const fn new(most: usize) -> Self {
        Self { blocks: [Block { start: std::ptr::null_mut(), size: 0, round: 0 }; SLOTS], count: 0, held: 0, most, round: 0 }
    }

    fn remove(&mut self, i: usize) -> Block {
        let block = self.blocks[i];
        self.blocks.copy_within(i + 1..self.count, i);
        self.count -= 1;
        self.held -= block.size;
        block
    }

    /// The block of exactly `size` bytes put away last: most of it is still in the processor's caches.
    fn take(&mut self, size: usize) -> Option<*mut u8> {
        let i = self.blocks[..self.count].iter().rposition(|b| b.size == size)?;
        Some(self.remove(i).start)
    }

    /// Put `size` bytes at `start` away, unless they are more than may be kept at all.
    fn put(&mut self, start: *mut u8, size: usize) -> bool {
        if size > self.most || self.count == SLOTS || self.held + size > self.most {
            return false;
        }
        self.blocks[self.count] = Block { start, size, round: self.round };
        self.count += 1;
        self.held += size;
        true
    }

    /// The block put away longest ago, if there is no room for `size` more bytes.
    fn make_room(&mut self, size: usize) -> Option<Block> {
        let full = self.count == SLOTS || self.held + size > self.most;
        (size <= self.most && full && self.count > 0).then(|| self.remove(0))
    }
}

fn shelf() -> MutexGuard<'static, Shelf> {
    SHELF.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The block to ask the system for when `wanted` is big: up to an eighth larger, so that pictures
/// of nearly the same size can use each other's. The same for the same `wanted` every time.
fn block(wanted: Layout) -> Option<Layout> {
    let size = wanted.size();
    if !(BIG..=TOO_BIG).contains(&size) || wanted.align() > ALIGN {
        return None;
    }
    Layout::from_size_align(size.next_multiple_of(size.next_power_of_two() / 16), ALIGN).ok()
}

/// Tell Linux that all of a new block will be used, so that it comes in large pages.
fn in_large_pages(start: *mut u8, size: usize) -> *mut u8 {
    #[cfg(target_os = "linux")]
    if !start.is_null() && size >= 4 << 20 {
        const PAGE: usize = 2 << 20;
        let before = start.align_offset(PAGE);
        let whole = size.saturating_sub(before) / PAGE * PAGE;
        if whole > 0 {
            // SAFETY: the range lies inside the block, which is ours alone, and this advice
            // changes nothing that is in it. (An error means that there are no large pages.)
            unsafe { libc::madvise(start.wrapping_add(before).cast(), whole, libc::MADV_HUGEPAGE) };
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = size;
    start
}

fn free(b: Block) {
    // SAFETY: every block on the shelf came from `System` with this layout (see `dealloc`), and
    // it has just been taken off, so it is freed once.
    unsafe { System.dealloc(b.start, Layout::from_size_align_unchecked(b.size, ALIGN)) }
}

// SAFETY: a big request is served with a block of `block(layout)` bytes, at least as large and as
// aligned as asked, that is on the shelf or in use but never both; it goes back to `System` with
// the layout it came with, since `block` depends on `layout` alone. The rest is `System`'s.
unsafe impl GlobalAlloc for Keeping {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let Some(big) = block(layout) else {
            // SAFETY: the caller's promises are the ones `System` asks for.
            return unsafe { System.alloc(layout) };
        };
        let kept = shelf().take(big.size());
        // SAFETY: `big` is not empty.
        kept.unwrap_or_else(|| in_large_pages(unsafe { System.alloc(big) }, big.size()))
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let Some(big) = block(layout) else {
            // SAFETY: the caller's promises are the ones `System` asks for.
            return unsafe { System.alloc_zeroed(layout) };
        };
        let kept = shelf().take(big.size());
        match kept {
            Some(start) => {
                // SAFETY: the block is ours alone and at least `layout.size()` bytes long.
                unsafe { start.write_bytes(0, layout.size()) };
                start
            }
            // SAFETY: `big` is not empty.
            None => in_large_pages(unsafe { System.alloc_zeroed(big) }, big.size()),
        }
    }

    unsafe fn dealloc(&self, start: *mut u8, layout: Layout) {
        let Some(big) = block(layout) else {
            // SAFETY: a block that is not big came from `System` with this layout.
            return unsafe { System.dealloc(start, layout) };
        };
        let size = big.size();
        loop {
            // (the lock is let go before anything is freed, which can take a while)
            let old = shelf().make_room(size);
            match old {
                Some(old) => free(old),
                None => break,
            }
        }
        let kept = shelf().put(start, size);
        if !kept {
            free(Block { start, size, round: 0 });
        }
    }

    unsafe fn realloc(&self, start: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller promises that `size` is a valid size for this alignment.
        let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        match (block(layout), block(new)) {
            // SAFETY: the block came from `System` with this layout, and stays its.
            (None, None) => unsafe { System.realloc(start, layout, size) },
            (Some(a), Some(b)) if a == b => start,
            _ => {
                // SAFETY: `new` is not empty: the caller promises that `size` is not 0.
                let to = unsafe { self.alloc(new) };
                if !to.is_null() {
                    // SAFETY: two different blocks, each at least this long; the old one is the
                    // caller's to give up once its contents have moved.
                    unsafe {
                        to.copy_from_nonoverlapping(start, layout.size().min(size));
                        self.dealloc(start, layout);
                    }
                }
                to
            }
        }
    }
}

/// Keep at most this many bytes.
pub fn keep(most: usize) {
    shelf().most = most;
    loop {
        let old = shelf().make_room(0);
        match old {
            Some(old) => free(old),
            None => break,
        }
    }
}

/// Free the blocks that have been lying unused since the last call. Call it every few seconds.
pub fn release_unused() {
    let round = {
        let mut shelf = shelf();
        shelf.round += 1;
        shelf.round
    };
    loop {
        let old = {
            let mut shelf = shelf();
            // (put away in order, so the oldest is first)
            (shelf.count > 0 && shelf.blocks[0].round + 1 < round).then(|| shelf.remove(0))
        };
        match old {
            Some(old) => free(old),
            None => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[global_allocator]
    static MEMORY: Keeping = Keeping;

    /// The shelf is shared by all threads, so the tests take turns.
    static TURN: Mutex<()> = Mutex::new(());

    pub(crate) fn turn() -> MutexGuard<'static, ()> {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        keep(0);
        keep(64 << 20);
        turn
    }

    #[test]
    fn a_picture_gets_the_last_ones_block_and_finds_it_empty() {
        let _turn = turn();
        let first = vec![7u8; 5 << 20];
        let at = first.as_ptr() as usize;
        drop(first);
        assert!(shelf().held >= 5 << 20);
        // nearly the same size, and zeroed although the block is not
        let next = vec![0u8; (5 << 20) - 1000];
        assert_eq!(next.as_ptr() as usize, at);
        assert!(next.iter().all(|v| *v == 0));
        assert_eq!(shelf().held, 0);
    }

    #[test]
    fn a_growing_list_keeps_what_is_in_it() {
        let _turn = turn();
        let mut list: Vec<u32> = Vec::new();
        for i in 0..3_000_000 {
            list.push(i);
        }
        assert!(list.iter().enumerate().all(|(i, v)| i as u32 == *v));
        list.truncate(300_000);
        list.shrink_to_fit();
        assert!(list.len() == 300_000 && list.iter().enumerate().all(|(i, v)| i as u32 == *v));
        list.truncate(10);
        list.shrink_to_fit();
        assert_eq!(list, (0..10).collect::<Vec<u32>>());
    }

    #[test]
    fn no_more_is_kept_than_allowed_and_nothing_for_long() {
        let _turn = turn();
        let many: Vec<Vec<u8>> = (0..20).map(|_| vec![1u8; 8 << 20]).collect();
        drop(many);
        assert_eq!(shelf().held, 64 << 20);
        drop(vec![1u8; 100 << 20]);
        assert_eq!(shelf().held, 64 << 20);
        release_unused();
        assert_eq!(shelf().held, 64 << 20);
        release_unused();
        assert_eq!(shelf().held, 0);
        assert_eq!(shelf().count, 0);
    }

    #[test]
    fn threads_never_share_a_block() {
        let _turn = turn();
        std::thread::scope(|s| {
            for t in 0..8u8 {
                s.spawn(move || {
                    for i in 0..60usize {
                        let len = (1 << 20) + (i % 5) * 300_000;
                        let mine = vec![t + 1; len];
                        std::thread::yield_now();
                        assert!(mine.iter().all(|v| *v == t + 1));
                        let empty = vec![0u8; len];
                        assert!(empty.iter().all(|v| *v == 0));
                    }
                });
            }
        });
    }

    #[test]
    fn blocks_are_large_enough_and_the_same_every_time() {
        for size in [BIG, BIG + 1, 132_710_400, (64 << 20) - 1, TOO_BIG] {
            let of = |size| Layout::from_size_align(size, 4).ok().and_then(block);
            let big = of(size).expect("big");
            assert!(big.size() >= size && big.size() - size <= size / 8 + 1, "{size}");
            assert_eq!(of(size), of(size));
        }
        assert!(Layout::from_size_align(BIG - 1, 4).ok().and_then(block).is_none());
        assert!(Layout::from_size_align(BIG, 4096).ok().and_then(block).is_none());
    }
}
