//! Functions of the engine's own that ours are in the place of, for they come to the same sooner (`limberdev-sooner`, which the usual engine has too).
//!
//! Each group has a switch, `LIMBERDEV_NATIVE_SOONER_CURVES`, `_HIDDEN`, `_WAITS`, `_BALLS`, `_KEYS`, `_STAGES`, `_MARKS`, `_LINES` and `_GRIDS`: with `0` the engine's own run, as they did. So they do on a
//! processor without AVX2, and where the code is another than the one ours were compared with.

/// # Safety
/// The program is mapped at `base` and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) {
    let wanted = |group: &limberdev_sooner::Group| super::enabled(&format!("LIMBERDEV_NATIVE_{}", group.switch));
    // SAFETY: by contract; the bytes are compared.
    let replace = |put, at, begins: &[u8; 5], ours| unsafe {
        match put {
            limberdev_sooner::Put::Jump => limberdev_native_loader::replace(at, begins, ours),
            limberdev_sooner::Put::Call => limberdev_native_loader::call_site(at, begins, ours),
        }
        .map_err(|e| e.to_string())
    };
    // SAFETY: by contract.
    for (group, done) in unsafe { limberdev_sooner::place(base, wanted, replace) } {
        match done {
            Ok(()) => tracing::info!("the engine: {} by ours, sooner (LIMBERDEV_NATIVE_{})", group.name, group.switch),
            Err(why) => tracing::warn!("the engine: {} by its own: {why}", group.name),
        }
    }
}
