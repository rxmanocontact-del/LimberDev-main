//! D3D12.X on host D3D12.
//!
//! D3D12.X records commands from code inlined into the title, which writes
//! packets into the command list while its put pointer is below a limit and
//! calls the list's method otherwise. Our lists keep the limits at zero, so
//! every command arrives here as a call, to be run on host D3D12. The
//! title's GPU addresses are CPU addresses (console memory is unified).
//!
//! [`device`] is the device object titles create, [`dxgi`] its adapter side,
//! [`resource`] heaps and resources, [`fence`] fences, [`queue`] command
//! queues, [`list`] command allocators and lists, [`descriptor`]
//! descriptor heaps, [`root`] root signatures, [`query`] query heaps,
//! [`signature`] command signatures, [`pipeline`] pipeline states,
//! [`frame`] frame pacing, [`object`] what all console graphics objects
//! share, [`console`] which console model the title sees. Planned:
//! `present` (swap chain).

#[cfg(windows)]
<<<<<<< HEAD
mod ambient;
#[cfg(windows)]
mod lightprobe;
#[cfg(windows)]
mod texlate;
#[cfg(windows)]
mod texstore;
#[cfg(all(windows, feature = "diagnostics"))]
mod late;
=======
mod ahead;
mod ambient;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
#[cfg(all(windows, feature = "diagnostics"))]
mod capture;
#[cfg(windows)]
mod compose;
pub mod console;
<<<<<<< HEAD
#[cfg(windows)]
mod bigalloc;
#[cfg(all(windows, feature = "diagnostics"))]
mod copystat;
#[cfg(all(windows, feature = "diagnostics"))]
mod faultbook;
#[cfg(all(windows, feature = "diagnostics"))]
mod flash;
#[cfg(all(windows, feature = "diagnostics"))]
mod flashrec;
#[cfg(windows)]
mod bake;
=======
#[cfg(all(windows, feature = "diagnostics"))]
mod copystat;
#[cfg(all(windows, feature = "diagnostics"))]
mod cpumaps;
/// mimalloc as the global allocator (`mimalloc` feature, after OP-lite's) where the counting
/// allocator in `copystat` (which forwards to it) is not built.
#[cfg(all(feature = "mimalloc", not(all(windows, feature = "diagnostics"))))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;
#[cfg(all(windows, feature = "diagnostics"))]
mod faultbook;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
#[cfg(windows)]
mod cores;
pub mod descriptor;
pub mod device;
#[cfg(windows)]
<<<<<<< HEAD
pub mod dlss;
#[cfg(windows)]
mod draw;
pub mod dxgi;
#[cfg(windows)]
pub mod external;
pub mod fence;
pub mod frame;
#[cfg(windows)]
pub mod framegen;
#[cfg(all(windows, feature = "diagnostics"))]
mod book;
#[cfg(windows)]
mod host;
=======
mod draw;
pub mod dxgi;
#[cfg(windows)]
mod external;
pub mod fence;
pub mod frame;
#[cfg(all(windows, feature = "diagnostics"))]
mod book;
#[cfg(windows)]
mod heap_marks;
#[cfg(windows)]
mod host;
/// The F1 settings menu is shown (`host/menu.rs`): the title gets no keyboard meanwhile
/// (read by the input module).
pub static SETTINGS_MENU_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
#[cfg(windows)]
mod indirect;
#[cfg(windows)]
mod inplace;
#[cfg(windows)]
mod port;
#[cfg(windows)]
<<<<<<< HEAD
mod port_cbv;
#[cfg(windows)]
pub mod port_descriptors;
#[cfg(windows)]
mod port_journal;
#[cfg(windows)]
mod land;
#[cfg(windows)]
mod ledger;
pub mod list;
mod live;
pub mod object;
#[cfg(windows)]
pub mod overlay;
=======
mod land;
pub mod list;
pub mod object;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
pub mod pipeline;
#[cfg(windows)]
mod picked;
#[cfg(windows)]
<<<<<<< HEAD
mod card_pool;
#[cfg(windows)]
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
mod pool;
#[cfg(all(windows, feature = "diagnostics"))]
mod popwatch;
#[cfg(windows)]
mod primitive;
pub mod query;
pub mod queue;
#[cfg(all(windows, feature = "diagnostics"))]
pub mod replay;
#[cfg(windows)]
mod residency;
#[cfg(windows)]
<<<<<<< HEAD
mod commit;
pub mod resource;
=======
mod stall;
pub mod resource;
pub mod save_share;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
pub mod root;
#[cfg(windows)]
mod safecopy;
#[cfg(windows)]
mod sampler;
#[cfg(windows)]
pub mod shader_cache;
#[cfg(windows)]
mod memory;
#[cfg(windows)]
mod shadow;
#[cfg(windows)]
<<<<<<< HEAD
mod soft;
#[cfg(windows)]
mod tiles;
pub mod signature;
=======
mod tiles;
pub mod signature;
#[cfg(windows)]
pub mod streamline;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
mod switch;
#[cfg(all(windows, feature = "diagnostics"))]
mod ab;
#[cfg(windows)]
mod tdr;
#[cfg(windows)]
mod texture;
pub mod timeline;
#[cfg(windows)]
pub mod titlewrite;
#[cfg(windows)]
mod upload;
#[cfg(windows)]
<<<<<<< HEAD
mod vram;
#[cfg(windows)]
mod others;
#[cfg(windows)]
mod watch;
#[cfg(all(windows, feature = "diagnostics"))]
mod watchdraw;
#[cfg(windows)]
pub mod recomp_mem;
=======
mod watch;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
#[cfg(windows)]
mod texback;

#[cfg(windows)]
<<<<<<< HEAD
pub use cores::{title_named_processors, title_names_processors};
#[cfg(windows)]
pub use host::on_failure;
=======
pub use host::on_failure;
/// Reserves the address space for memory shaders read by address; call it
/// first thing, before the process's other allocations can fill [4 GiB, 2^37).
#[cfg(windows)]
pub use upload::reserve_space as reserve_upload_space;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66

/// Whether `switch` is on now, if it is one of those `VICTORY_AB` turns on and
/// off while the title runs (`ab`).
#[cfg(all(windows, feature = "diagnostics"))]
pub fn switched(switch: &str) -> Option<bool> {
    ab::pick(switch)
}

/// What the frame is at (`copystat::phase`), for the sampling profiler.
#[cfg(all(windows, feature = "diagnostics"))]
pub fn frame_phase() -> u32 {
    copystat::phase()
}

<<<<<<< HEAD
/// `VICTORY_BORDERLESS=1`: the title's window covers the primary screen
/// without a frame (`victory_hle::modules::lifecycle`), and the picture is
/// shown at its own size in the middle of it, black around it, where it fits
/// (3840x2160 on a 5120x2160 screen: 640 black columns each side); where it
/// does not, it is scaled to the window as without the switch.
pub fn borderless() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| switch::on("VICTORY_BORDERLESS"))
}

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// Frames the title has begun (its frame waits that ended), for logs.
pub fn frames_begun() -> u64 {
    frame::current()
}
<<<<<<< HEAD
#[cfg(windows)]
pub use inplace::{title_memory_freeing, title_memory_section, title_memory_section_gone, title_memory_view};
#[cfg(windows)]
pub use soft::{
    Coming, SoftHooks, soft_counts, soft_pages_level, soft_told, title_memory_asking, title_memory_coming, title_memory_leaving, title_memory_soft,
    title_memory_soft_mapped, title_memory_soft_shown, title_memory_there, title_memory_unchanged, use_soft_pages, use_soft_pages_batch,
};
/// DirectStorage's bytes are at an address the title sees them at (counts,
/// diagnostics builds: `late`).
#[cfg(all(windows, feature = "diagnostics"))]
pub use late::landed as title_memory_landed;
#[cfg(windows)]
pub use shadow::{title_memory_gpu_readonly, title_memory_gpu_writable};
#[cfg(windows)]
pub use texback::waiting_now as texback_waiting;
#[cfg(windows)]
pub use watch::{
    kernel_writing, title_memory_allocated, title_memory_freed, title_memory_reading, title_memory_remapped,
    title_memory_remapping, title_memory_splitting, title_memory_unmapping, title_memory_written,
    title_memory_gpu_only, title_memory_streamed, title_memory_write_combined, writing as kernel_will_write,
=======

/// When the first second of presented frames averaged more than 1000 draws
/// a frame: the world (the title screen and loading draw far fewer).
static WORLD_AT: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Notes the draws a frame of the last second of presents ([`world_seconds`]).
pub(crate) fn note_draws_per_frame(draws: f64) {
    if draws > 1000.0 {
        WORLD_AT.get_or_init(std::time::Instant::now);
    }
}

/// Seconds since the world's first frames (see [`WORLD_AT`]), if they came.
pub fn world_seconds() -> Option<f64> {
    WORLD_AT.get().map(|at| at.elapsed().as_secs_f64())
}

/// The card's own memory and the PC's memory shared with the card that this
/// process uses, in bytes, as the system counts them; `None` before the
/// device is made.
#[cfg(windows)]
pub fn video_memory_used() -> Option<(u64, u64)> {
    let [_, own, _, shared] = host::host()?.video_memory()?;
    Some((own, shared))
}
#[cfg(windows)]
pub use inplace::{title_memory_freeing, title_memory_section, title_memory_section_gone, title_memory_view};
#[cfg(windows)]
pub use shadow::{BANDWIDTH_GPU_OPTIMAL, BANDWIDTH_STANDARD, title_memory_bandwidth, title_memory_write_combined};
#[cfg(windows)]
pub use watch::{
    SoftViews, kernel_writing, soft_view_guards, title_memory_allocated, title_memory_freed, title_memory_made_real,
    title_memory_reading, title_memory_remapped, title_memory_remapping, title_memory_splitting, title_memory_unmapping,
    title_memory_written, use_lazy_views, use_soft_views, writing as kernel_will_write,
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
};
