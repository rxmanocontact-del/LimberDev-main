//! What a slow frame was spent on, and where the memory is: in every build.
//!
//! The waits that stop a frame are added here as they happen, on whatever
//! thread they happen ([`add`]): new memory waited for until it is resident
//! or mapped, and host pipelines waited for. When a frame of the title began
//! [`SLOW_MS`] or more after the one before (`VICTORY_STALL_MS=<ms>`, `0`:
//! off), one line says how long it took and what of that went to each wait
//! (the waits of all threads in that time: those that overlap may add up to
//! more than the frame). Every 30 seconds one line sums the slow frames and
//! another says where the memory is, by kind.
//!
//! Made for the walk stutters of 2026-11-29: nothing said which of a
//! frame's waits made it 300 ms long.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// A wait that stops a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    /// New memory made resident (`crate::host::resident`).
    Resident,
    /// New memory waited for until the card has mapped it (`crate::host::mapped`).
    Mapped,
    /// A host pipeline waited for (`crate::pipeline::make`).
    Pipeline,
}

const CAUSES: usize = 3;

impl Cause {
    fn name(self) -> &'static str {
        match self {
            Cause::Resident => "new memory made resident",
            Cause::Mapped => "new memory mapped",
            Cause::Pipeline => "pipelines being compiled",
        }
    }

    const ALL: [Cause; CAUSES] = [Cause::Resident, Cause::Mapped, Cause::Pipeline];
}

/// The default of `VICTORY_STALL_MS`.
const SLOW_MS: u64 = 100;

/// Microseconds and count per cause since the last frame began.
static FRAME: [[AtomicU64; 2]; CAUSES] = [const { [const { AtomicU64::new(0) }; 2] }; CAUSES];

/// Draws and dispatches dropped for want of their pipeline since the last
/// frame began (what turns parts of the picture black for a moment).
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// One draw or dispatch dropped for want of its pipeline.
pub(crate) fn dropped_draw() {
    DROPPED.fetch_add(1, Ordering::Relaxed);
}

/// Adds a wait of `us` microseconds.
pub(crate) fn add(cause: Cause, us: u64) {
    let at = &FRAME[cause as usize];
    at[0].fetch_add(us, Ordering::Relaxed);
    at[1].fetch_add(1, Ordering::Relaxed);
}

fn slow_ms() -> u64 {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MS.get_or_init(|| slow_ms_of(std::env::var("VICTORY_STALL_MS").ok().as_deref()))
}

fn slow_ms_of(value: Option<&str>) -> u64 {
    value.and_then(|v| v.trim().parse().ok()).unwrap_or(SLOW_MS)
}

/// A frame's waits: per cause, microseconds and count.
type Waits = [[u64; 2]; CAUSES];

struct State {
    last: Option<Instant>,
    /// Since the last summary: when it began, frames, slow frames, their
    /// milliseconds, the longest, and the waits of the slow ones.
    since: Instant,
    frames: u64,
    slow: u64,
    slow_ms: f64,
    longest_ms: f64,
    waits: Waits,
    /// Draws dropped for want of their pipeline, in all frames.
    dropped: u64,
    /// Slow-frame lines said so far.
    said: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// The most slow-frame lines a run writes (the summaries go on).
const MOST_LINES: u64 = 3000;

/// Called when a frame of the title begins.
pub(crate) fn frame_begun(frame: u64) {
    let slow = slow_ms();
    if slow == 0 {
        return;
    }
    let now = Instant::now();
    let waits: Waits = std::array::from_fn(|i| {
        [
            FRAME[i][0].swap(0, Ordering::Relaxed),
            FRAME[i][1].swap(0, Ordering::Relaxed),
        ]
    });
    let dropped = DROPPED.swap(0, Ordering::Relaxed);
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = state.get_or_insert_with(|| State {
        last: None,
        since: now,
        frames: 0,
        slow: 0,
        slow_ms: 0.0,
        longest_ms: 0.0,
        waits: [[0; 2]; CAUSES],
        dropped: 0,
        said: 0,
    });
    s.dropped += dropped;
    if let Some(last) = s.last {
        let ms = now.duration_since(last).as_secs_f64() * 1000.0;
        s.frames += 1;
        if ms >= slow as f64 {
            s.slow += 1;
            s.slow_ms += ms;
            s.longest_ms = s.longest_ms.max(ms);
            for (sum, w) in s.waits.iter_mut().zip(waits) {
                sum[0] += w[0];
                sum[1] += w[1];
            }
            if s.said < MOST_LINES {
                s.said += 1;
                tracing::info!(
                    "slow frame {frame}: {ms:.0} ms; {}{}",
                    waits_line(&waits, ms),
                    dropped_note(dropped)
                );
            }
        }
    }
    s.last = Some(now);
    if now.duration_since(s.since).as_secs() >= 30 {
        let secs = now.duration_since(s.since).as_secs_f64();
        tracing::info!(
            "slow frames (VICTORY_STALL_MS={slow}) in the last {secs:.0} s: {} of {} frames, {:.0} ms in all, the longest {:.0} ms; of them {}; {} draws dropped in all frames for want of their pipeline",
            s.slow,
            s.frames,
            s.slow_ms,
            s.longest_ms,
            waits_line(&s.waits, s.slow_ms),
            s.dropped
        );
        (
            s.since,
            s.frames,
            s.slow,
            s.slow_ms,
            s.longest_ms,
            s.waits,
            s.dropped,
        ) = (now, 0, 0, 0.0, 0.0, [[0; 2]; CAUSES], 0);
        drop(state);
        log_memory();
    }
}

/// The waits of `ms` milliseconds of frames: each cause with some, then
/// what none of them explains.
fn waits_line(waits: &Waits, ms: f64) -> String {
    let mut parts: Vec<String> = Cause::ALL
        .iter()
        .zip(waits)
        .filter(|(_, w)| w[1] > 0)
        .map(|(c, w)| format!("{} {:.0} ms ({}x)", c.name(), w[0] as f64 / 1000.0, w[1]))
        .collect();
    let waited: f64 = waits.iter().map(|w| w[0] as f64 / 1000.0).sum();
    if waited + 0.5 < ms {
        parts.push(format!(
            "{:.0} ms none of these (the title, the card, uploads)",
            ms - waited
        ));
    }
    parts.join(", ")
}

/// The slow-frame line's note of draws dropped in the frame before it.
fn dropped_note(dropped: u64) -> String {
    if dropped == 0 {
        String::new()
    } else {
        format!(
            "; {dropped} draws dropped for want of their pipeline (parts of the picture missing)"
        )
    }
}

/// The process's memory: working set and private commit.
fn process_memory() -> (u64, u64) {
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (c.WorkingSetSize as u64, c.PagefileUsage as u64)
}

/// Where the memory is, by kind (all in MB).
fn log_memory() {
    let mb = |v: u64| v >> 20;
    let (working, private) = process_memory();
    let card = crate::host::host()
        .and_then(|h| h.video_memory())
        .unwrap_or_default();
    let alive = |i: usize| crate::host::ALIVE[i].load(Ordering::Relaxed);
    let kept = crate::pipeline::kept();
    let [texture_blocks, staging_blocks] = crate::pool::memory();
    tracing::info!(
        "memory: the process {} MB private ({} MB in RAM); the card {} of {} MB, {} MB of the PC's shared with it; \
         of ours: title buffers' host copies on the card {} MB, title textures' host copies {} MB ({} of them), \
         texture blocks {} MB, staging blocks {} MB, texture staging {} MB, list scratch {} MB ({} MB of it spare), \
         list uploads {} MB, upload memory of submissions kept spare {} MB, the pipeline library's file {} MB mapped, \
         shader translations {} MB; textures made in the PC's memory for want of room {} ({} MB, since the start), \
         put in free space of card blocks instead {}; free in the PC {} MB (pressure: {})",
        mb(private),
        mb(working),
        mb(card[1]),
        mb(card[0]),
        mb(card[3]),
        mb(crate::shadow::live_span_bytes()),
        mb(crate::resource::KINDS[1].load(Ordering::Relaxed)),
        crate::resource::KINDS[0].load(Ordering::Relaxed),
        texture_blocks,
        staging_blocks,
        mb(crate::texture::live_staging_bytes()),
        mb(alive(2)),
        mb(alive(4)),
        mb(alive(7)),
        mb(crate::host::send_spare_bytes()),
        mb(kept[4]),
        mb(kept[3]),
        crate::resource::IN_PC_MADE[0].load(Ordering::Relaxed),
        mb(crate::resource::IN_PC_MADE[1].load(Ordering::Relaxed)),
        crate::pool::HOLES_USED[0].load(Ordering::Relaxed),
        mb(crate::residency::headroom().unwrap_or(0)),
        crate::residency::pressured(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_threshold_reads_its_switch() {
        assert_eq!(slow_ms_of(None), SLOW_MS);
        assert_eq!(slow_ms_of(Some("250")), 250);
        assert_eq!(slow_ms_of(Some(" 0 ")), 0);
        assert_eq!(slow_ms_of(Some("fast")), SLOW_MS);
    }

    #[test]
    fn a_slow_frame_names_its_waits_and_the_rest() {
        let mut w: Waits = [[0; 2]; CAUSES];
        w[Cause::Resident as usize] = [180_000, 12];
        w[Cause::Pipeline as usize] = [40_000, 1];
        let line = waits_line(&w, 300.0);
        assert_eq!(
            line,
            "new memory made resident 180 ms (12x), pipelines being compiled 40 ms (1x), 80 ms none of these (the title, the card, uploads)"
        );
        // Waits on several threads may add up to more than the frame.
        w[Cause::Mapped as usize] = [200_000, 3];
        assert!(!waits_line(&w, 300.0).contains("none of these"));
        assert_eq!(
            waits_line(&[[0; 2]; CAUSES], 120.0),
            "120 ms none of these (the title, the card, uploads)"
        );
    }

    #[test]
    fn dropped_draws_are_noted_only_when_there_are_some() {
        assert_eq!(dropped_note(0), "");
        assert_eq!(
            dropped_note(42),
            "; 42 draws dropped for want of their pipeline (parts of the picture missing)"
        );
    }

    #[test]
    fn waits_add_up_per_cause() {
        add(Cause::Mapped, 5);
        add(Cause::Mapped, 7);
        let at = &FRAME[Cause::Mapped as usize];
        assert!(at[0].load(Ordering::Relaxed) >= 12);
        assert!(at[1].load(Ordering::Relaxed) >= 2);
    }
}
