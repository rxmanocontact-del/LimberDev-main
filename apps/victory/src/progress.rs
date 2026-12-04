//! `progress:` lines of `victory preload`, for a launcher's progress bar
//! (`scripts\launcher.ps1` reads them): `progress: <stage> <done> / <total>
//! (<percent>%)`, then anything after a comma. Stages: `shaders` (translated,
//! of those the last whole scan found) or, the first time, `files` (megabytes
//! of the title's files read), then `pipelines` (made in processes of their
//! own) and `library` (stored in the pipeline library). At most two a second per
//! stage, and always one at its start and end; the other lines stay as they were.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Says when the next line is due (every 500 ms).
pub(crate) struct Ticker {
    began: Instant,
    last: AtomicU64,
}

impl Ticker {
    pub(crate) fn new() -> Self {
        Self { began: Instant::now(), last: AtomicU64::new(0) }
    }

    /// True for one caller each 500 ms.
    pub(crate) fn due(&self) -> bool {
        let now = self.began.elapsed().as_millis() as u64;
        let last = self.last.load(Ordering::Relaxed);
        now >= last + 500 && self.last.compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed).is_ok()
    }
}

/// The line for `done` of `total` in `stage`, with `more` after a comma if any.
pub(crate) fn line(stage: &str, done: u64, total: u64, more: &str) -> String {
    let done = done.min(total);
    let percent = (done * 100).checked_div(total).unwrap_or(100);
    let more = if more.is_empty() { String::new() } else { format!(", {more}") };
    format!("progress: {stage} {done} / {total} ({percent}%){more}")
}

/// Prints [`line`] (stdout, flushed by its newline).
pub(crate) fn say(stage: &str, done: u64, total: u64, more: &str) {
    println!("{}", line(stage, done, total, more));
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn a_progress_line_says_done_total_and_percent() {
        assert_eq!(line("pipelines", 1200, 5300, ""), "progress: pipelines 1200 / 5300 (22%)");
        assert_eq!(line("shaders", 512, 2048, "15000 in the cache"), "progress: shaders 512 / 2048 (25%), 15000 in the cache");
        // Nothing to do is done; past the total is the total.
        assert_eq!(line("library", 0, 0, ""), "progress: library 0 / 0 (100%)");
        assert_eq!(line("library", 9, 7, ""), "progress: library 7 / 7 (100%)");
    }
}
