//! A hard ceiling on this process's working set (`VICTORY_WORKING_SET_MB`;
//! unset or 0, the default: none).
//!
//! On a PC with less RAM than the title asks for (16 GB: the Series S
//! profile commits 15 to 18 GB of private memory in the world, the RTX 4090
//! test PC holds 23.5 GB), Windows otherwise takes the pages it needs from
//! everything that runs, the desktop included, and the PC stalls on paging
//! before the game does. With a ceiling, the pages past it are the game's
//! own: Windows trims them to its standby and compressed lists, from where
//! they come back without a disk read while they last. Measured on a 16 GB
//! laptop (RTX 3050 6 GB, Series S profile; SmokinDoinksInAmish's
//! docs/laptop-16gb.md, where this comes from): with no ceiling, free RAM ran
//! out before the world loaded; with 4,500 MB the world ran for minutes.
//!
//! Not part of `--low-memory`: on a PC with the RAM the title wants (32 GB:
//! about 21 GB of working set on the 70 % save) a ceiling below that only
//! adds paging, and pages that cannot be trimmed (the layer's in-place heaps)
//! count against it. For 16 GB PCs about 4,500 MB.
//!
//! The ceiling is set once, before the title starts. Windows can require
//! the process's increase-working-set privilege, which ordinary user
//! accounts typically have.

/// The ceiling asked for, in bytes: `VICTORY_WORKING_SET_MB`, from 1,024 MB
/// (smaller would keep only the layer's own code in memory) up; `None`
/// for none (unset, 0, or not a number).
pub fn asked() -> Option<u64> {
    let spec = std::env::var("VICTORY_WORKING_SET_MB").ok()?;
    let ceiling = parse_mb(&spec);
    if ceiling.is_none() && spec.trim() != "0" {
        eprintln!(
            "VIctory: VICTORY_WORKING_SET_MB={spec}: expected megabytes, 1024 or more (0: none)"
        );
    }
    ceiling
}

/// [`asked`] for a setting: megabytes from 1,024 up, as bytes; `None` for
/// fewer, for a number that is not one, and for one whose bytes would not
/// fit in an address (`usize`) or in `u64`.
pub fn parse_mb(spec: &str) -> Option<u64> {
    let mb: u64 = spec.trim().parse().ok()?;
    if mb < 1024 {
        return None;
    }
    let bytes = mb.checked_mul(1 << 20)?;
    usize::try_from(bytes).ok()?;
    Some(bytes)
}

/// Sets the ceiling [`asked`] for, if any, and says what it did.
#[cfg(windows)]
pub fn apply_asked() {
    use windows_sys::Win32::System::Memory::{
        QUOTA_LIMITS_HARDWS_MAX_ENABLE, QUOTA_LIMITS_HARDWS_MIN_DISABLE, SetProcessWorkingSetSizeEx,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let Some(ceiling) = asked() else {
        return;
    };
    // Request a soft minimum so Windows can trim under RAM pressure.
    const FLOOR: usize = 64 << 20;
    // SAFETY: the pseudo-handle of this process, which needs no closing.
    let set = unsafe {
        SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            FLOOR,
            ceiling as usize, // fits: `parse_mb` checks it
            QUOTA_LIMITS_HARDWS_MAX_ENABLE | QUOTA_LIMITS_HARDWS_MIN_DISABLE,
        )
    } != 0;
    let error = if set {
        0
    } else {
        std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
    };
    tracing::info!(
        ceiling_mb = ceiling >> 20,
        set,
        error,
        "working set ceiling (VICTORY_WORKING_SET_MB): past it Windows trims the game's own pages"
    );
    eprintln!(
        "VIctory: working set ceiling {} MB: {}",
        ceiling >> 20,
        if set {
            "set".to_string()
        } else {
            format!("not set (error {error})")
        }
    );
}

/// The commit limit (RAM plus page file) below which the start warns: what the 70 % save
/// held at its peak with `--low-memory` (26.7 GB of private commit on a 32 GB PC) and a
/// little for Windows. Loading a save into the world is where it is reached first: on that
/// PC private commit went from 14.3 to 22.9 GB in about four seconds as the world appeared
/// (the black screen after the loading screen), faster than a page file Windows manages can
/// grow, and an allocation the system refuses there ends the game.
pub const COMMIT_NEEDED: u64 = 28 << 30;

/// What to tell a PC whose commit limit is `limit` bytes with `physical` bytes of RAM:
/// nothing at [`COMMIT_NEEDED`] or more, else how large a page file to set (enough for
/// 32 GiB with the RAM, rounded up to whole GB; 8 GB at least).
pub fn commit_advice(physical: u64, limit: u64) -> Option<String> {
    const GIB: u64 = 1 << 30;
    if limit >= COMMIT_NEEDED {
        return None;
    }
    let page_file_gb = ((32 * GIB).saturating_sub(physical)).div_ceil(GIB).max(8);
    Some(format!(
        "this PC can commit {:.1} GB (RAM {:.1} GB plus page file), and loading a save into the          world takes 23-27 GB, about 8 GB of it within seconds as the world appears. If the game          closes on the black screen after the loading screen, set a page file of at least {} GB          (initial size {} MB, so it need not grow while the world loads): System > About >          Advanced system settings > Performance > Advanced > Virtual memory. See README-LOWMEM.txt.",
        limit as f64 / GIB as f64,
        physical as f64 / GIB as f64,
        page_file_gb,
        page_file_gb * 1024,
    ))
}

/// Says [`commit_advice`] for this PC at the start (the log and the console), if any.
#[cfg(windows)]
pub fn check_commit() {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: a zeroed structure with its length set, as the call asks.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `status` is ours and sized.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return;
    }
    let (physical, limit) = (status.ullTotalPhys, status.ullTotalPageFile);
    tracing::info!(physical_mb = physical >> 20, commit_limit_mb = limit >> 20, "RAM and commit limit at the start");
    if let Some(advice) = commit_advice(physical, limit) {
        tracing::warn!(physical_mb = physical >> 20, commit_limit_mb = limit >> 20, "{advice}");
        eprintln!("VIctory: WARNING: {advice}");
    }
}

#[cfg(test)]
mod tests {
    use super::{COMMIT_NEEDED, commit_advice, parse_mb};

    #[test]
    fn a_small_commit_limit_is_told_the_page_file_it_needs() {
        const GIB: u64 = 1 << 30;
        // 32 GB with any page file, or with none: nothing said.
        assert_eq!(commit_advice(31 * GIB + GIB / 2, 31 * GIB + GIB / 2 + 2 * GIB), None);
        assert_eq!(commit_advice(32 * GIB, COMMIT_NEEDED), None);
        // 16 GB (15.8 GiB usable) with a 4 GB page file: a 17 GB page file.
        let said = commit_advice(15 * GIB + GIB * 8 / 10, 19 * GIB + GIB * 8 / 10).unwrap();
        assert!(said.contains("at least 17 GB") && said.contains("17408 MB"), "{said}");
        // 24 GB with no page file: 8 GB, the least it says.
        assert!(commit_advice(24 * GIB, 24 * GIB).unwrap().contains("at least 8 GB"));
    }

    #[test]
    fn the_working_set_ceiling_is_read_in_megabytes_from_1024() {
        assert_eq!(parse_mb("4500"), Some(4500 << 20));
        assert_eq!(parse_mb(" 1024 "), Some(1024 << 20));
        assert_eq!(parse_mb("1023"), None);
        assert_eq!(parse_mb("0"), None);
        assert_eq!(parse_mb("4.5"), None);
        assert_eq!(parse_mb(""), None);
        // Bytes that would not fit: refused, not wrapped around.
        assert_eq!(parse_mb(&u64::MAX.to_string()), None);
        assert_eq!(parse_mb(&((u64::MAX >> 20) + 1).to_string()), None);
        assert_eq!(
            parse_mb(&(u64::MAX >> 20).to_string()),
            Some((u64::MAX >> 20) << 20)
        );
        assert_eq!(parse_mb("18446744073709551616"), None);
    }
}
