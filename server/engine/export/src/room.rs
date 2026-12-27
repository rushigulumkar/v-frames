//! How many frames are drawn at once, so that they fit the memory that is free now.
//!
//! An export takes minutes, and other programs need memory meanwhile. So this is asked before every
//! batch and every frame, not once at the start: Linux stops the largest program when memory runs
//! out, and that is the export. The file is the same however many frames are drawn at once.

use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{PoisonError, RwLock};

use rayon::prelude::*;

/// What an export leaves to the rest of the computer, and to frames that need more than most.
const SPARE: u64 = 2 << 30;
/// Bytes that drawing takes for every pixel of a frame.
const PER_PIXEL: u64 = 48;

static PROBE: RwLock<Option<fn() -> Option<u64>>> = RwLock::new(None);

/// Register what tells how many bytes are free for new work. Without it, or when it can't tell,
/// exports draw as many frames at once as they have threads.
pub fn register_free_memory(probe: fn() -> Option<u64>) {
    *PROBE.write().unwrap_or_else(PoisonError::into_inner) = Some(probe);
}

fn free() -> Option<u64> {
    let probe = *PROBE.read().unwrap_or_else(PoisonError::into_inner);
    probe.and_then(|probe| probe())
}

/// How many frames of `width` x `height` to draw at once when `free` bytes are free: at most
/// `limit`, and always one.
pub fn at_once(limit: usize, width: u32, height: u32, free: Option<u64>) -> usize {
    let limit = limit.max(1);
    let Some(free) = free else { return limit };
    let frame = (u64::from(width) * u64::from(height) * PER_PIXEL).max(1);
    usize::try_from(free.saturating_sub(SPARE) / frame).unwrap_or(limit).clamp(1, limit)
}

/// Draw the frames `first..end`, up to `tasks` at once, and give them in order. While `short` says
/// that memory is short, tasks stop after the frame they are at. The last one always goes on.
pub fn draw_all<T: Send>(first: i64, end: i64, tasks: usize, short: impl Fn() -> bool + Sync, draw: impl Fn(i64) -> T + Sync) -> Vec<T> {
    let tasks = tasks.max(1);
    let (next, going) = (AtomicI64::new(first), AtomicUsize::new(tasks));
    let stops = || {
        let mut left = going.load(Ordering::SeqCst);
        while left > 1 && short() {
            match going.compare_exchange(left, left - 1, Ordering::SeqCst, Ordering::SeqCst) {
                Ok(_) => return true,
                Err(now) => left = now,
            }
        }
        false
    };
    // each task takes the next frame as soon as it is free: the card gets no pause until all are drawn
    let mut frames: Vec<(i64, T)> = (0..tasks)
        .into_par_iter()
        .with_max_len(1)
        .flat_map_iter(|_| {
            std::iter::from_fn(|| {
                if stops() {
                    return None;
                }
                Some(next.fetch_add(1, Ordering::Relaxed)).filter(|f| *f < end).map(|f| (f, draw(f)))
            })
        })
        .collect();
    frames.sort_unstable_by_key(|(f, _)| *f);
    frames.into_iter().map(|(_, frame)| frame).collect()
}

/// Draw a batch of an export with what is free now.
pub(crate) fn draw_batch<T: Send>(first: i64, end: i64, limit: usize, size: (u32, u32), draw: impl Fn(i64) -> T + Sync) -> Vec<T> {
    let short = || free().is_some_and(|free| free < SPARE);
    draw_all(first, end, at_once(limit, size.0, size.1, free()), short, draw)
}
