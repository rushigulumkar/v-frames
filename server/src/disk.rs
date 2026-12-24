//! Room on the disk: asked before something big is written, and watched while a video is.

use std::sync::Arc;

use serde_json::json;
use vframes_memory::disk;

use crate::engine::{Edit, Engine};
use crate::error::{AppError, Result};

/// Left free for the projects themselves and for the rest of the computer.
const SPARE: u64 = 500_000_000;
/// The person hears about it below this.
const SHORT: u64 = 2_000_000_000;
/// An export stops here, so that the project can still be saved.
const LAST: u64 = 200_000_000;

impl Engine {
    /// Bytes left on the disk with v-frames' files, if the system tells.
    pub fn free_space(&self) -> Option<u64> {
        disk::free(&self.folders.data)
    }

    /// Refuse something this big if it doesn't fit.
    pub fn room_for(&self, bytes: u64, what: &str) -> Result<()> {
        self.free_space().map_or(Ok(()), |free| fits(bytes, free, what))
    }

    /// Say it once when room runs short, and stop an export before the disk is full.
    pub async fn watch_disk(self: &Arc<Self>, short: &mut bool) {
        let Some(free) = self.free_space() else { return };
        if free < LAST {
            let jobs = self.with(|s| Ok(s.execute("jobs.list", json!({}))?)).await.unwrap_or_default();
            for job in jobs.as_array().into_iter().flatten().filter(|j| j["kind"] == "export" && j["finished"] == false) {
                if self.command(Edit::new("jobs.cancel", json!({"job": job["id"]}))).await.is_ok() {
                    self.announce(json!({"type": "note", "text": "The export was stopped because the disk is almost full. Make some room, then export again."}));
                }
            }
        }
        if free < SHORT && !*short {
            self.announce(json!({"type": "note", "text": format!("Only {} are free on this disk. Delete exports you no longer need, or make room elsewhere.", size(free))}));
        }
        *short = free < SHORT;
    }
}

fn fits(bytes: u64, free: u64, what: &str) -> Result<()> {
    if free >= bytes.saturating_add(SPARE) {
        return Ok(());
    }
    Err(AppError::full(format!("There is not enough room for {what}. It needs about {}, and {} are free. Make some room, then try again.", size(bytes.saturating_add(SPARE)), size(free))))
}

fn size(bytes: u64) -> String {
    if bytes < 1_000_000_000 { format!("{} MB", bytes / 1_000_000) } else { format!("{:.1} GB", bytes as f64 / 1e9) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_does_not_fit_is_refused() {
        assert!(fits(1_000_000_000, 1_600_000_000, "clip.mp4").is_ok());
        let no = fits(1_200_000_000, 1_600_000_000, "clip.mp4").unwrap_err();
        assert_eq!(no.code, "full");
        assert!(no.message.contains("clip.mp4") && no.message.contains("1.7 GB") && no.message.contains("1.6 GB are free"), "{}", no.message);
        assert!(fits(u64::MAX, u64::MAX - 1, "x").is_err());
    }
}
