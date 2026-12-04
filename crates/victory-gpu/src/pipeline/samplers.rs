<<<<<<< HEAD
//! Static samplers given to the card's driver in one order in every process
//! under `VICTORY_NVIDIA`.
//!
//! NVIDIA's D3D12 driver stores static samplers in an internal table indexed by
//! the order in which a process first creates each sampler, and bakes those
//! table indices into compiled pipelines stored in `ID3D12PipelineLibrary` and
//! in the driver's disk cache. Because title pipelines are compiled on worker
//! threads in nondeterministic order, two problems occur on NVIDIA without a
//! fixed priming order:
//! 1. Pipelines loaded from `ID3D12PipelineLibrary` in a later process sample
//!    textures/LUTs through the wrong static sampler (wrong filtering,
//!    clamping, border color, or color-grading LUT).
//! 2. Unloaded pipelines miss the driver's disk cache and recompile every
//!    launch.
//!
//! Every distinct static sampler is recorded in [`FILE`] beside the pipeline
//! library and primed in that fixed order immediately after `CreateDevice`
//! ([`prime`]), before FSR/Streamline or any pipeline creates a static sampler.
//! Pipelines whose static samplers are all primed keep the same table indices
//! across processes and can be safely stored in and loaded from the pipeline
//! library keyed by those indices ([`primed_places`]). Samplers first seen
//! mid-run are appended to [`FILE`] so the next launch primes them too.
//!
//! Active only when `VICTORY_NVIDIA` is enabled (`VICTORY_SAMPLER_ORDER=0`
//! disables it). Non-NVIDIA adapters are untouched.

use std::collections::{HashMap, HashSet};
=======
//! Static samplers given to the card's driver in one order in every process.
//!
//! The driver (NVIDIA, 4070 SUPER) keeps static samplers in a table of its
//! own, in the order in which a process first makes each, and a compiled
//! pipeline holds its samplers' places in that table (`library`'s
//! `with_static_samplers`). The driver's cache on disk finds a pipeline again
//! only where those places are the same. The title's pipelines are made by
//! several threads in the order the title asks for them, so the places
//! differed from run to run and from the processes of `victory warm`:
//!
//! - 120 pipelines made by `victory warm --these` from a folder never used
//!   before: 13.6 s the first time, 0.6 s again in the same order, 2.5 s in
//!   the reverse order (compiled again), 0.6 s in the reverse order again.
//! - The title started to its menu from a folder whose pipelines `victory
//!   warm` had all made: 15 pipelines a second with 12 processors busy for
//!   13 s, on the first start and on every later one; the opening then ran
//!   at 3 to 9 frames a second for 30 s with up to 900 draws dropped
//!   (launcher run rel3, 2026-11-27). The driver's cache grew by 46 MB with
//!   every such start. A folder used for two days of runs held 6.0 GB of
//!   such variants and found most of them.
//!
//! So every distinct static sampler is written to a list in the cache
//! ([`FILE`], one line each, in the order first met), and every process
//! makes them all in that order when its device is made ([`prime`]), in root
//! signatures of their own that live as long as the process: a sampler's
//! place is then its line in the list, whoever asks first. A sampler met
//! later ([`know`]) is added at the end, by one process at a time. The title
//! has 28 in all (the driver's table holds 2,032).
//!
//! `VICTORY_SAMPLER_ORDER=0`: in the order each process makes them, as before.

use std::collections::HashSet;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use victory_shader::emit::StaticSampler;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;

<<<<<<< HEAD
/// The list of primed static samplers, beside the pipeline library.
const FILE: &str = "static-samplers.txt";

/// A static sampler descriptor as passed to D3D12: filter, address U/V/W,
/// mip LOD bias bits, max anisotropy, comparison func, border color,
/// min/max LOD bits.
=======
/// The list, beside the pipeline library.
const FILE: &str = "static-samplers.txt";

/// A sampler as the host is given it: filter, the three address modes, the
/// LOD bias (bits), the anisotropy, the comparison, the border, the least
/// and the greatest LOD (bits).
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
type Words = [u32; 10];

static DIR: OnceLock<PathBuf> = OnceLock::new();

<<<<<<< HEAD
/// Samplers already created in this process, for [`know`]'s fast path.
=======
/// Those made so far in this process, for [`know`]'s quick answer.
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
static SEEN: RwLock<Option<HashSet<Words>>> = RwLock::new(None);

struct Made {
    known: HashSet<Words>,
<<<<<<< HEAD
    /// Kept alive for the lifetime of the process so the driver preserves
    /// each static sampler's internal table index.
    kept: Vec<ID3D12RootSignature>,
}

// SAFETY: D3D12 root signatures are free-threaded; these are only held alive.
=======
    /// The root signatures that hold them: kept, so that the driver keeps
    /// their places.
    kept: Vec<ID3D12RootSignature>,
}

// SAFETY: D3D12 objects are free-threaded; these are only held.
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
unsafe impl Send for Made {}

static MADE: Mutex<Option<Made>> = Mutex::new(None);

<<<<<<< HEAD
/// Samplers primed at device creation and their fixed table indices.
static PRIMED: OnceLock<HashMap<Words, u32>> = OnceLock::new();

/// Cached `AnisoFilterWithPointMipSupported` capability for the active device.
static ANISO_POINT_MIP: OnceLock<bool> = OnceLock::new();

fn enabled_for(nvidia_mode: bool, env: Option<&str>) -> bool {
    nvidia_mode && !matches!(env.map(str::trim), Some("0"))
}

pub(crate) fn on() -> bool {
    enabled_for(
        victory_shader::emit::nvidia_mode(),
        std::env::var("VICTORY_SAMPLER_ORDER").ok().as_deref(),
    )
}

pub(crate) fn aniso_point_mip(device: &ID3D12Device) -> bool {
    *ANISO_POINT_MIP.get_or_init(|| {
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS19::default();
        // SAFETY: feature query writes a struct of matching size.
=======
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SAMPLER_ORDER").is_none_or(|v| v != "0"))
}

/// The list is kept in `dir` (the pipelines' folder of the cache) from now on.
pub(crate) fn use_folder(dir: PathBuf) {
    let _ = DIR.set(dir);
}

/// What `victory warm` adds to its fingerprint: pipelines made with the
/// samplers in another order are not the driver's to find again.
pub(crate) fn order() -> Vec<u8> {
    if !on() {
        return Vec::new();
    }
    // (The text names the scheme: changed when the samplers came to be made
    // first of all, before Streamline has the device.)
    let mut bytes = b"static samplers in one order, made first\n".to_vec();
    if let Some(listed) = DIR.get().and_then(|d| std::fs::read(d.join(FILE)).ok()) {
        bytes.extend(listed);
    }
    bytes
}

/// Makes the samplers of the list, in its order: called when the device is
/// made, before anything else has a static sampler.
pub(crate) fn prime(device: &ID3D12Device) {
    if on() {
        let made = sync(device, &[]);
        tracing::info!(samplers = made, "static samplers made in the order of the cache's list");
    }
}

/// A shader with these static samplers is about to get a pipeline, or was
/// translated: those not yet in the list are added to it and made.
pub(crate) fn know(samplers: &[StaticSampler]) {
    if samplers.is_empty() || !on() {
        return;
    }
    // Not `host()`: a translation must not open the device.
    let Some(host) = crate::host::host_made() else { return };
    let supported = aniso_point_mip(&host.device);
    let words: Vec<Words> = samplers.iter().map(|s| words(s, supported)).collect();
    {
        let seen = SEEN.read().unwrap_or_else(|e| e.into_inner());
        if seen.as_ref().is_some_and(|seen| words.iter().all(|w| seen.contains(w))) {
            return;
        }
    }
    sync(&host.device, &words);
}

fn aniso_point_mip(device: &ID3D12Device) -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| {
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS19::default();
        // SAFETY: the feature query writes the structure of the given size
        // (as `host::HostPipeline::new` asks it).
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        unsafe {
            device.CheckFeatureSupport(
                D3D12_FEATURE_D3D12_OPTIONS19,
                (&raw mut options).cast(),
                size_of_val(&options) as u32,
            )
        }
        .is_ok()
            && options.AnisoFilterWithPointMipSupported.as_bool()
    })
}

<<<<<<< HEAD
/// Sets the folder holding [`FILE`] (the pipeline cache folder).
pub(crate) fn use_folder(dir: PathBuf) {
    let _ = DIR.set(dir);
}

/// Primes every static sampler listed in [`FILE`] in fixed order right after
/// `CreateDevice`, before any other component creates a static sampler.
pub(crate) fn prime(device: &ID3D12Device) {
    if !on() {
        return;
    }
    let _ = aniso_point_mip(device);
    let (made, taken) = sync(device, &[]);
    let places = taken.into_iter().zip(0u32..).collect();
    let _ = PRIMED.set(places);
    tracing::info!(
        samplers = made,
        "NVIDIA static samplers primed in deterministic order (VICTORY_SAMPLER_ORDER)"
    );
}

/// Returns the primed table indices of `samplers` if every sampler in the
/// slice was primed at startup, or `None` if ordering is off, unprimed, or
/// any sampler was first seen mid-run.
pub(crate) fn primed_places(samplers: &[StaticSampler]) -> Option<Vec<u32>> {
    if !on() {
        return None;
    }
    let primed = PRIMED.get()?;
    let host = crate::host::made_host()?;
    let supported = aniso_point_mip(&host.device);
    samplers.iter().map(|s| primed.get(&words(s, supported)).copied()).collect()
}

/// Records `samplers` in [`FILE`] and creates them in deterministic order on
/// the host device if not yet seen in this process.
pub(crate) fn know(samplers: &[StaticSampler]) {
    if samplers.is_empty() || !on() {
        return;
    }
    let Some(host) = crate::host::made_host() else { return };
    let supported = aniso_point_mip(&host.device);
    let list: Vec<Words> = samplers.iter().map(|s| words(s, supported)).collect();
    {
        let seen = SEEN.read().unwrap_or_else(|e| e.into_inner());
        if seen.as_ref().is_some_and(|seen| list.iter().all(|w| seen.contains(w))) {
            return;
        }
    }
    sync(&host.device, &list);
}

/// Records any static samplers embedded in an internal root signature blob
/// (e.g. composer) before creating it so internal samplers also stay ordered.
pub(crate) fn know_own(device: &ID3D12Device, blob: &[u8]) {
    if !on() {
        return;
    }
    // SAFETY: `blob` stays alive through deserialization and reading.
    let list: Vec<Words> = unsafe {
        let mut d: Option<ID3D12VersionedRootSignatureDeserializer> = None;
        let made = D3D12CreateVersionedRootSignatureDeserializer(
            blob.as_ptr().cast(),
            blob.len(),
            &<ID3D12VersionedRootSignatureDeserializer as windows::core::Interface>::IID,
            std::ptr::from_mut(&mut d).cast(),
        );
        let Some(d) = d.filter(|_| made.is_ok()) else {
            return;
        };
        let Ok(desc) = d.GetRootSignatureDescAtVersion(D3D_ROOT_SIGNATURE_VERSION_1_1) else {
            return;
        };
        let desc = &(*desc).Anonymous.Desc_1_1;
        if desc.NumStaticSamplers == 0 {
            return;
        }
        std::slice::from_raw_parts(desc.pStaticSamplers, desc.NumStaticSamplers as usize)
            .iter()
            .map(|s| {
                [
                    s.Filter.0 as u32,
                    s.AddressU.0 as u32,
                    s.AddressV.0 as u32,
                    s.AddressW.0 as u32,
                    s.MipLODBias.to_bits(),
                    s.MaxAnisotropy,
                    s.ComparisonFunc.0 as u32,
                    s.BorderColor.0 as u32,
                    s.MinLOD.to_bits(),
                    s.MaxLOD.to_bits(),
                ]
            })
            .collect()
    };
    if !list.is_empty() {
        sync(device, &list);
    }
}

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
fn words(s: &StaticSampler, aniso_point_mip_supported: bool) -> Words {
    let [u, v, w] = s.address;
    [
        s.filter_for_host(aniso_point_mip_supported),
        u,
        v,
        w,
        s.mip_lod_bias.to_bits(),
        s.max_anisotropy,
        s.comparison,
        s.border,
        s.min_lod.to_bits(),
        s.max_lod.to_bits(),
    ]
}

fn line(w: &Words) -> String {
    w.iter().map(|v| format!("{v:x}")).collect::<Vec<_>>().join(" ")
}

fn parse(line: &str) -> Option<Words> {
    let mut words = [0u32; 10];
    let mut given = line.split_ascii_whitespace();
    for w in &mut words {
        *w = u32::from_str_radix(given.next()?, 16).ok()?;
    }
    given.next().is_none().then_some(words)
}

<<<<<<< HEAD
=======
/// The list's file, open for this process alone (others wait in their own
/// call of this), or `None` without a folder or after ten seconds.
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
fn open_alone() -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = DIR.get()?;
    let _ = std::fs::create_dir_all(dir);
    let began = Instant::now();
    loop {
<<<<<<< HEAD
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(dir.join(FILE))
        {
            Ok(file) => return Some(file),
            Err(_) if began.elapsed() < Duration::from_secs(10) => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => {
                tracing::warn!(error = %e, "static sampler list could not be opened");
=======
        match std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).share_mode(0).open(dir.join(FILE)) {
            Ok(file) => return Some(file),
            Err(e) if began.elapsed() < Duration::from_secs(10) => {
                // (32: another process has it open.)
                let _ = e;
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => {
                tracing::warn!(error = %e, "the list of static samplers could not be opened; their order is this process's own");
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
                return None;
            }
        }
    }
}

<<<<<<< HEAD
fn sync(device: &ID3D12Device, mine: &[Words]) -> (usize, Vec<Words>) {
=======
/// Makes what the list holds and this process has not made yet, in the
/// list's order, then `mine` where new (added to the list). How many this
/// process has made in all.
fn sync(device: &ID3D12Device, mine: &[Words]) -> usize {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let made = made.get_or_insert_with(|| Made { known: HashSet::new(), kept: Vec::new() });
    let mut file = open_alone();
    let mut listed = String::new();
    if let Some(file) = &mut file {
        let _ = file.read_to_string(&mut listed);
    }
    let mut new = Vec::new();
    for w in listed.lines().filter_map(parse) {
        if made.known.insert(w) {
            new.push(w);
        }
    }
    let mut added = String::new();
    for w in mine {
        if made.known.insert(*w) {
            new.push(*w);
            added.push_str(&line(w));
            added.push('\n');
        }
    }
<<<<<<< HEAD
    let mut taken = Vec::with_capacity(new.len());
    for w in &new {
        match root_with(device, w) {
            Ok(root) => {
                made.kept.push(root);
                taken.push(*w);
            }
            Err(e) => tracing::warn!(error = %e, sampler = line(w), "primed static sampler refused"),
=======
    for w in &new {
        match root_with(device, w) {
            Ok(root) => made.kept.push(root),
            Err(e) => tracing::warn!(error = %e, sampler = line(w), "a static sampler of the list was refused"),
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
    }
    if let Some(file) = &mut file
        && !added.is_empty()
    {
        if !listed.is_empty() && !listed.ends_with('\n') {
            added.insert(0, '\n');
        }
        if let Err(e) = file.seek(SeekFrom::End(0)).and_then(|_| file.write_all(added.as_bytes())) {
<<<<<<< HEAD
            tracing::warn!(error = %e, "static sampler list was not written");
=======
            tracing::warn!(error = %e, "the list of static samplers was not written");
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
    }
    drop(file);
    let mut seen = SEEN.write().unwrap_or_else(|e| e.into_inner());
    seen.get_or_insert_default().extend(new);
<<<<<<< HEAD
    (made.known.len(), taken)
}

=======
    made.known.len()
}

/// A root signature with the one static sampler `w`.
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
fn root_with(device: &ID3D12Device, w: &Words) -> windows::core::Result<ID3D12RootSignature> {
    let sampler = D3D12_STATIC_SAMPLER_DESC {
        Filter: D3D12_FILTER(w[0] as i32),
        AddressU: D3D12_TEXTURE_ADDRESS_MODE(w[1] as i32),
        AddressV: D3D12_TEXTURE_ADDRESS_MODE(w[2] as i32),
        AddressW: D3D12_TEXTURE_ADDRESS_MODE(w[3] as i32),
        MipLODBias: f32::from_bits(w[4]),
        MaxAnisotropy: w[5],
        ComparisonFunc: D3D12_COMPARISON_FUNC(w[6] as i32),
        BorderColor: D3D12_STATIC_BORDER_COLOR(w[7] as i32),
        MinLOD: f32::from_bits(w[8]),
        MaxLOD: f32::from_bits(w[9]),
        ShaderRegister: 0,
        RegisterSpace: 0,
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    };
    let desc = D3D12_VERSIONED_ROOT_SIGNATURE_DESC {
        Version: D3D_ROOT_SIGNATURE_VERSION_1_1,
        Anonymous: D3D12_VERSIONED_ROOT_SIGNATURE_DESC_0 {
            Desc_1_1: D3D12_ROOT_SIGNATURE_DESC1 {
                NumStaticSamplers: 1,
                pStaticSamplers: &sampler,
                ..Default::default()
            },
        },
    };
<<<<<<< HEAD
    // SAFETY: `desc` points at `sampler` for the call duration; serialized
    // bytes are read before `blob` drops.
=======
    // SAFETY: the description points at `sampler`, which lives through the
    // call; the blob is read in full before it is released.
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    unsafe {
        let mut blob: Option<ID3DBlob> = None;
        D3D12SerializeVersionedRootSignature(&desc, &mut blob, None)?;
        let blob = blob.ok_or_else(windows::core::Error::empty)?;
        let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
        device.CreateRootSignature(0, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
<<<<<<< HEAD
    fn sampler_line_round_trips() {
=======
    fn a_line_reads_back_as_its_sampler() {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        let w: Words = [0x15, 3, 3, 3, 0, 1, 1, 0, 0, 0x4140_0000];
        assert_eq!(parse(&line(&w)), Some(w));
        assert_eq!(parse("15 3 3"), None);
        assert_eq!(parse("15 3 3 3 0 1 1 0 0 41400000 7"), None);
        assert_eq!(parse(""), None);
    }
<<<<<<< HEAD

    #[test]
    fn sampler_ordering_is_gated_by_nvidia_mode() {
        assert!(!enabled_for(false, None));
        assert!(!enabled_for(false, Some("1")));
        assert!(enabled_for(true, None));
        assert!(enabled_for(true, Some("1")));
        assert!(!enabled_for(true, Some("0")));
    }
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}
