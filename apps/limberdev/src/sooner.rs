//! Functions of the title's that ours are in the place of, for they come to
//! the same sooner (`limberdev-sooner`, which the native engine has too).
//!
//! Each group has a switch, on by default: `LIMBERDEV_SOONER_CURVES`,
//! `_HIDDEN`, `_WAITS`, `_BALLS`, `_KEYS`, `_STAGES`, `_MARKS`,
//! `_LINES` and `_GRIDS`. With `0` the title's own run. So they do
//! on a processor without AVX2, and where the code is another than the one
//! ours were compared with. With `LIMBERDEV_OCCLUSION_STATS=1` the one that it
//! times stays the title's.

use limberdev_core::switch;

/// # Safety
/// The title is mapped at `base` and none of its code runs yet.
pub unsafe fn install(base: usize) {
    let timed = switch::on("LIMBERDEV_OCCLUSION_STATS");
    let wanted = |group: &limberdev_sooner::Group| {
        !(timed && group.switch == "SOONER_HIDDEN")
            && switch::on_by_default(&format!("LIMBERDEV_{}", group.switch))
    };
    // SAFETY: by contract; the bytes are compared.
    let replace = |put, at, begins: &[u8; 5], ours| unsafe {
        match put {
            limberdev_sooner::Put::Jump => limberdev_loader::replace(at, begins, ours),
            limberdev_sooner::Put::Call => limberdev_loader::call_site(at, begins, ours),
        }
        .map_err(|e| e.to_string())
    };
    // SAFETY: by contract.
    for (group, done) in unsafe { limberdev_sooner::place(base, wanted, replace) } {
        match done {
            Ok(()) => tracing::info!("{} by ours, sooner (LIMBERDEV_{})", group.name, group.switch),
            Err(why) => tracing::warn!("{} by the title's own: {why}", group.name),
        }
    }
}
