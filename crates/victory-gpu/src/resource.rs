//! Heaps, committed and placed resources, and resource sizes.
//!
//! Heaps and resources are host memory and a resource's GPU address is its
//! CPU address, as on the console; textures also get a host copy, and
//! buffers a host copy when a draw reads them (`shadow`).
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::ffi::c_void;
use std::ptr::NonNull;

use victory_formats::texture;

use crate::object::{
    self, E_INVALIDARG, E_OUTOFMEMORY, HEAP, HRESULT, Iid, Object, RESOURCE, S_OK, Table, This,
    guid,
};

/// The interfaces every device child also answers for.
pub(crate) const PAGEABLE_IIDS: [Iid; 3] = [
    guid(
        0x63ee58fb,
        0x1268,
        0x4835,
        [0x86, 0xda, 0xf0, 0x08, 0xce, 0x62, 0xf0, 0xd6],
    ),
    guid(
        0x905db94b,
        0xa00c,
        0x4140,
        [0x9d, 0xf5, 0x2b, 0x64, 0xca, 0x9e, 0xa3, 0x57],
    ),
    guid(
        0xc4fec28f,
        0x7966,
        0x4e95,
        [0x9f, 0x94, 0xf4, 0x31, 0xcb, 0x56, 0xc3, 0xb8],
    ),
];
const HEAP_IIDS: [Iid; 4] = [
    guid(
        0x6b3b2502,
        0x6e51,
        0x45b3,
        [0x90, 0xee, 0x98, 0x84, 0x26, 0x5e, 0x8d, 0xf3],
    ),
    PAGEABLE_IIDS[0],
    PAGEABLE_IIDS[1],
    PAGEABLE_IIDS[2],
];
const RESOURCE_IIDS: [Iid; 4] = [
    guid(
        0x696442be,
        0xa72e,
        0x4059,
        [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
    ),
    PAGEABLE_IIDS[0],
    PAGEABLE_IIDS[1],
    PAGEABLE_IIDS[2],
];

const KIB_64: u64 = 64 << 10;
const MIB_4: u64 = 4 << 20;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct HeapProperties {
    kind: u32,
    cpu_pages: u32,
    pool: u32,
    creation_nodes: u32,
    visible_nodes: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct HeapDesc {
    size: u64,
    properties: HeapProperties,
    alignment: u64,
    flags: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct ResourceDesc {
    dimension: u32,
    alignment: u64,
    width: u64,
    height: u32,
    depth_or_array_size: u16,
    mip_levels: u16,
    format: u32,
    sample_count: u32,
    sample_quality: u32,
    layout: u32,
    flags: u32,
}

#[cfg(windows)]
impl ResourceDesc {
<<<<<<< HEAD
    /// Width, height, format and levels (`crate::texstore`).
    pub(crate) fn shape(&self) -> [u32; 4] {
        [self.width as u32, self.height, self.format, u32::from(self.mip_levels)]
    }

    /// The texture of this one's levels from `base` on.
    #[allow(clippy::wrong_self_convention)]
    fn from_level(&self, base: u32) -> ResourceDesc {
=======
    /// The texture of this one's levels from `base` on.
    fn levels_from(&self, base: u32) -> ResourceDesc {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        let mut d = *self;
        if base > 0 {
            d.width = (d.width >> base).max(1);
            d.height = (d.height >> base).max(1);
            d.mip_levels -= base as u16;
        }
        d
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AllocationInfo {
    size: u64,
    alignment: u64,
}

const _: () = assert!(size_of::<HeapProperties>() == 20);
const _: () = assert!(size_of::<HeapDesc>() == 48);
<<<<<<< HEAD
=======
// normal_placed (descriptor.rs) clears the padding words on either side of these spans.
const _: () = assert!(std::mem::offset_of!(ResourceDesc, alignment) == 8);
const _: () = assert!(std::mem::offset_of!(ResourceDesc, flags) == 48);
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
const _: () = assert!(size_of::<ResourceDesc>() == 56);

const BUFFER: u32 = 1;
const TEXTURE_3D: u32 = 4;

/// Bytes per element and the element's width in texels (4 for block
/// compression), by DXGI format number. `None` for 1-bit and video
/// formats. The console adds 116/117 (10-bit float color), 118-120 (16-bit
/// depth with 8-bit stencil, two planes: 3 bytes per texel), 189 (signed
/// 10-bit color), 190 (two 4-bit channels) and 191 (24/8 color).
pub(crate) fn element(format: u32) -> Option<(u64, u64)> {
    Some(match format {
        1..=4 => (16, 1),
        5..=8 => (12, 1),
        9..=22 => (8, 1),
        23..=47 | 67 | 87..=93 | 116 | 117 | 189 | 191 => (4, 1),
        118..=120 => (3, 1),
        48..=59 | 68 | 69 | 85 | 86 | 115 => (2, 1),
        60..=65 | 190 => (1, 1),
        70..=72 | 79..=81 => (8, 4),
        73..=78 | 82..=84 | 94..=99 => (16, 4),
        _ => return None,
    })
}

/// A texture's layout in console memory, as the console's layout library
/// gives it (`victory-hle`'s `xg` serves the same): the description's
/// layout field is `0x100 | swizzle mode`, 1 linear, 0 the library's pick.
pub(crate) fn texture_layout(desc: &ResourceDesc) -> Option<texture::Texture> {
    use texture::{Dimension, Swizzle, TextureDesc};
    const TEXTURE_1D: u32 = 2;
    const TEXTURE_2D: u32 = 3;
    const RENDER_TARGET: u32 = 1;
    const DEPTH: u32 = 2;
    let dimension = match desc.dimension {
        TEXTURE_1D => Dimension::Tex1d,
        TEXTURE_2D => Dimension::Tex2d,
        TEXTURE_3D => Dimension::Tex3d,
        _ => return None,
    };
    let swizzle = match desc.layout {
        0 if dimension == Dimension::Tex1d => Swizzle::LINEAR,
        0 if desc.flags & DEPTH != 0 => Swizzle::SW_64KB_Z_X,
        0 if desc.flags & RENDER_TARGET != 0 => Swizzle::SW_64KB_R_X,
        0 => Swizzle::SW_4KB_S,
        1 => Swizzle::LINEAR,
<<<<<<< HEAD
        // 64 KiB undefined swizzle: a reserved (tiled) resource, whose
        // default mode is 64 KiB display.
        2 => Swizzle::SW_64KB_D,
        l => Swizzle(texture::layout_mode(l)?),
=======
        l if l & !0xff == 0x100 => Swizzle(l & 0xff),
        _ => return None,
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    };
    texture::Texture::new(&TextureDesc {
        dimension,
        width: u32::try_from(desc.width).ok()?,
        height: desc.height,
        depth_or_array: u32::from(desc.depth_or_array_size),
        mips: u32::from(desc.mip_levels),
        format: desc.format,
        samples: desc.sample_count.max(1),
        swizzle,
    })
    .ok()
}

/// Bytes and alignment a resource takes: buffers their width (64 KiB
/// aligned), textures their console layout (formats it does not know:
/// every mip of every array slice and sample, packed, 64 KiB aligned),
/// rounded up to the alignment.
fn footprint(desc: &ResourceDesc) -> Option<AllocationInfo> {
    if desc.dimension != BUFFER
        && let Some(t) = texture_layout(desc)
    {
        // As the console: the layout's own alignment unless more is asked
        // (4 KiB for 4 KiB modes, where PC says 64 KiB).
        // The title keeps these sizes in its texture tables, and its streaming
        // asserts when they disagree with the streamed layout.
        let alignment = desc.alignment.max(t.alignment);
        if !alignment.is_power_of_two() {
            return None;
        }
        return Some(AllocationInfo {
            size: t.size.checked_next_multiple_of(alignment)?,
            alignment,
        });
    }
    let bytes = if desc.dimension == BUFFER {
        desc.width
    } else {
        let (element, block) = element(desc.format)?;
        let (depth, slices) = if desc.dimension == TEXTURE_3D {
            (u64::from(desc.depth_or_array_size), 1)
        } else {
            (1, u64::from(desc.depth_or_array_size))
        };
        let height = u64::from(desc.height);
        let mips = mip_count(desc);
        let mut chain = 0u64;
        for mip in 0..mips.min(64) {
            let w = (desc.width >> mip).max(1).div_ceil(block);
            let h = (height >> mip).max(1).div_ceil(block);
            let d = (depth >> mip).max(1);
            chain = chain.checked_add(w.checked_mul(h)?.checked_mul(d)?.checked_mul(element)?)?;
        }
        chain
            .checked_mul(slices)?
            .checked_mul(u64::from(desc.sample_count.max(1)))?
    };
    if bytes == 0 {
        return None;
    }
    let minimum = if desc.sample_count > 1 { MIB_4 } else { KIB_64 };
    let alignment = desc.alignment.max(minimum);
    if !alignment.is_power_of_two() {
        return None;
    }
    Some(AllocationInfo {
        size: bytes.checked_next_multiple_of(KIB_64)?,
        alignment,
    })
}

/// A format as the host has it. The console's 16-bit depth with stencil
/// (and its typeless views) has no PC format: the 24-bit ones stand in.
pub(crate) fn pc_format(format: u32) -> u32 {
    match format {
        118 => 45,
        119 => 46,
        120 => 47,
        other => other,
    }
}

/// The format of a texture the host GPU renders to or writes as unordered
/// access, for the title's `format`. The console's GPU does both with the
/// 16-bit colour formats B5G5R5A1 (86) and B4G4R4A4 (115), and
/// the title has full-screen targets in both; a host that refuses either use
/// (NVIDIA) refused the whole texture, so every pass that wrote it drew
/// nothing. There 8-bit RGBA stands in: the same channels in the same
/// order, every 4-bit level exact and every 5-bit level within 1/510.
/// The title also renders to R9G9B9E5 (67), which no PC GPU does: 16-bit
/// float RGBA stands in, with at least R9G9B9E5's precision and range.
/// The title's pipelines and views of such targets name the stand-in too
/// ([`view_format`], the host view checks).
/// shortcut: copies between such a target and a texture the title fills
/// itself in the 16-bit format are skipped ([`stands_in`]); convert them
/// if a pass turns out to need one.
pub(crate) fn target_format(format: u32) -> u32 {
    const STAND_INS: [(u32, u32); 3] = [(86, 28), (115, 28), (67, 10)];
    let Some(i) = STAND_INS.iter().position(|&(f, _)| f == format) else {
        return format;
    };
    #[cfg(windows)]
    {
        use windows::Win32::Graphics::Direct3D12::*;
        static REFUSED: std::sync::OnceLock<[bool; 3]> = std::sync::OnceLock::new();
        let refused = REFUSED.get_or_init(|| {
            STAND_INS.map(|(f, to)| {
                let Some(host) = crate::host::host() else {
                    return false;
                };
                let mut support = D3D12_FEATURE_DATA_FORMAT_SUPPORT {
                    Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT(f as i32),
                    ..Default::default()
                };
                // SAFETY: a plain query into our own structure.
                let asked = unsafe {
                    host.device.CheckFeatureSupport(
                        D3D12_FEATURE_FORMAT_SUPPORT,
                        (&raw mut support).cast(),
                        size_of_val(&support) as u32,
                    )
                };
                let both = D3D12_FORMAT_SUPPORT1_RENDER_TARGET.0
                    | D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW.0;
                let refused = asked.is_err() || support.Support1.0 & both != both;
                if refused {
                    tracing::info!(format = f, stand_in = to, "the host does not render to this format: a stand-in is used");
                }
                refused
            })
        });
        if refused[i] {
            return STAND_INS[i].1;
        }
    }
    format
}

/// Whether the host copy of the title texture `this` is in a stand-in
/// format ([`target_format`]): its texels are not laid out as the title's.
#[cfg(windows)]
pub(crate) fn stands_in(this: This) -> bool {
    if this.is_null() {
        return false;
    }
    let own = pc_format(resource(this).desc.format);
    target_format(own) != own
        && host_resource(this)
            // SAFETY: a live resource.
            .is_some_and(|host| unsafe { host.GetDesc() }.Format.0 as u32 == target_format(own))
}

/// Depth textures the title also asks unordered access for (the console
/// allows both; the host copy loses the unordered access): how many were
/// made, and how often such a texture was bound as the depth target,
/// cleared as depth, and asked for an unordered access view the host could
/// not give. Measured to decide what such textures need (a colour twin, or
/// to be colour textures altogether).
pub(crate) static DEPTH_UNORDERED: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Whether the title asked for both depth and unordered access for `this`.
#[cfg(windows)]
pub(crate) fn depth_and_unordered(this: This) -> bool {
    !this.is_null() && resource(this).desc.flags & 6 == 6
}

/// The colour twin of a depth texture the title also writes as unordered
/// access. The console allows both on one texture; the host gives a depth
/// texture no unordered access, so shaders write a colour texture of the
/// same size and format family instead, and one is copied into the other
/// when a side is used after the other was written
/// (`HostList::twin_use`).
/// shortcut: whole textures are copied, not the mips and slices written.
/// A depth texture with a stencil plane gets a twin for each plane (
/// the title's tiled lighting writes each pixel's material class into
/// the depth plane and masks into the stencil plane, then draws each class
/// with the depth test "equal"): the stencil plane's is copied through a
/// buffer, the depth plane's is drawn into the plane by a pass of ours
/// (`HostList::pass_plane`). Unordered access views of a multisampled
/// texture stay null.
#[cfg(windows)]
pub(crate) struct Twin {
    /// The colour texture and the state it is in, as a host copy's.
    pub(crate) colour: std::sync::Arc<HostTexture>,
    /// Which side lacks what the other was written last, after the lists
    /// submitted so far: bit 0 the depth texture, bit 1 the twin.
    pub(crate) behind: std::sync::atomic::AtomicU32,
    /// For a depth texture with a stencil plane, `colour` is the twin of
    /// that plane (8 bits a texel) and this the buffer the two are copied
    /// through: no colour format shares a family with a depth-stencil
    /// format, but the host copies between a buffer and one plane.
    pub(crate) through: Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource>,
    /// For a depth texture with a stencil plane: the twin of its depth
    /// plane, 16 bits a texel for the console's 16-bit depth-stencil
    /// formats and a 32-bit float otherwise. No host colour format holds
    /// the bits of a 24-bit depth plane, so the two are not copied: a pass
    /// draws the twin into the plane.
    pub(crate) plane: Option<std::sync::Arc<HostTexture>>,
}

#[cfg(windows)]
impl Drop for Twin {
    fn drop(&mut self) {
        TWINS[0].fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Colour twins alive, depth textures with unordered access left without
/// one, and the copies recorded into depth textures and into twins since
/// the last frame-rate line.
#[cfg(windows)]
pub(crate) static TWINS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Depth planes drawn from their twins by the pass since the last
/// frame-rate line; and since the start, how often a depth plane's twin
/// lacked what was written to the plane (not given to it), and how often a
/// depth plane was used in the list that had written its twin, before the
/// pass (which runs when the list closes).
#[cfg(windows)]
pub(crate) static PLANES: [std::sync::atomic::AtomicU64; 3] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// The colour twin of title texture `this`, if it has one.
#[cfg(windows)]
pub(crate) fn twin(this: This) -> Option<std::sync::Arc<Twin>> {
    if this.is_null() {
        return None;
    }
<<<<<<< HEAD
    // (The host copy's count is not touched: asked for every texture a draw
    // reads, from every translating thread, and most have no twin.)
    hosted_with(this, true, |(_, twin)| twin.clone()).flatten()
=======
    hosted(this, true).and_then(|made| made.1)
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// The twin's texture, for the unordered access views of `this`.
#[cfg(windows)]
pub(crate) fn twin_resource<'a>(
    this: This,
) -> Option<&'a windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    if this.is_null() {
        return None;
    }
<<<<<<< HEAD
    // SAFETY: as in `host_resource`: the twin lives as long as the host
    // copy, which a depth texture keeps until the title releases it.
    hosted_with(this, true, |(_, twin)| twin.as_ref().map(|t| unsafe { &*std::ptr::from_ref(&t.colour.texture) })).flatten()
=======
    let (_, twin) = hosted(this, true)?;
    // SAFETY: as in `host_resource`: the twin lives as long as the host
    // copy, which a depth texture keeps until the title releases it.
    twin.map(|t| unsafe { &*std::ptr::from_ref(&t.colour.texture) })
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// The texture of the twin of the depth plane of `this`, a depth texture
/// with a stencil plane, for the unordered access views of that plane.
#[cfg(windows)]
pub(crate) fn twin_plane_resource<'a>(
    this: This,
) -> Option<&'a windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    if this.is_null() {
        return None;
    }
    let (_, twin) = hosted(this, true)?;
    let twin = twin?;
    // SAFETY: as in `twin_resource`.
    twin.plane
        .as_ref()
        .map(|p| unsafe { &*std::ptr::from_ref(&p.texture) })
}

/// The colour twin for a texture described by `desc` whose host copy is
/// `depth`, if the title asks for depth and unordered access both and the
/// host can copy between the two: the same size, mips and slices in the
/// depth format's typeless family (R16 for 16-bit depth, R32 for 32-bit),
/// or R8 for the stencil plane of a format that has one, with unordered
/// access only. A format with a stencil plane gets a twin for its depth
/// plane too, R16 for the console's 16-bit depth-stencil formats and R32
/// otherwise. `VICTORY_DEPTH_TWINS=0` makes none (such views stay null),
/// `VICTORY_DEPTH_TWINS=stencil` only those of formats with a stencil
/// plane, `VICTORY_DEPTH_TWINS=nodepth` none for the depth planes of such
/// formats.
#[cfg(windows)]
fn twin_texture(
    desc: &ResourceDesc,
    depth: &windows::Win32::Graphics::Direct3D12::ID3D12Resource,
) -> Option<std::sync::Arc<Twin>> {
    use std::sync::atomic::Ordering::Relaxed;
    use windows::Win32::Graphics::Direct3D12::*;
    const DEPTH_AND_UNORDERED: u32 = 6;
    const UNORDERED: u32 = 4;
    const UNORDERED_ACCESS: u32 = 0x8;
    // R32 and R16 typeless: the families of the depth formats of one plane.
    const ONE_PLANE: [u32; 2] = [39, 53];
    if desc.dimension == BUFFER || desc.flags & DEPTH_AND_UNORDERED != DEPTH_AND_UNORDERED {
        return None;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("VICTORY_DEPTH_TWINS").is_none_or(|v| v != "0")) {
        return None;
    }
    // R32G8X24 and R24G8 typeless: depth with a stencil plane, whose twin
    // is R8 typeless.
    const WITH_STENCIL: [u32; 2] = [19, 44];
    const R8_TYPELESS: u32 = 60;
    let typeless = family(pc_format(desc.format));
    let stencil = WITH_STENCIL.contains(&typeless);
    static STENCIL_ONLY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let stencil_only = *STENCIL_ONLY
        .get_or_init(|| std::env::var_os("VICTORY_DEPTH_TWINS").is_some_and(|v| v == "stencil"));
    if !stencil && stencil_only {
        return None;
    }
    if !(stencil || ONE_PLANE.contains(&typeless)) || desc.sample_count > 1 {
        TWINS[1].fetch_add(1, Relaxed);
        return None;
    }
    let host = crate::host::host()?;
    let mut d = *desc;
    d.layout = 0;
    d.alignment = 0;
    d.flags = UNORDERED;
    d.format = if stencil { R8_TYPELESS } else { typeless };
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_DEFAULT,
        ..Default::default()
    };
    let mut texture: Option<ID3D12Resource> = None;
    // SAFETY: the description has the host layout, as in `host_texture`;
    // the out pointer is ours.
    let made = unsafe {
        host.device.CreateCommittedResource(
            &heap,
            crate::host::not_resident(),
            (&raw const d).cast(),
            D3D12_RESOURCE_STATES(UNORDERED_ACCESS as i32),
            None,
            &mut texture,
        )
    };
    if let Err(e) = made {
        tracing::warn!(error = %e, desc = ?d, "no colour twin for a depth texture");
    }
    let Some(texture) = texture else {
        TWINS[1].fetch_add(1, Relaxed);
        return None;
    };
<<<<<<< HEAD
    let _ = crate::host::resident(&host.device, &texture);
    crate::host::name(&texture, || {
        format!("depth twin {}x{} f{}", d.width, d.height, d.format)
    });
    static TWIN_SLOT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    if crate::ledger::on() {
        crate::ledger::note(&texture, crate::ledger::slot_in(&TWIN_SLOT, "depth twins", true), host_bytes(&texture), || {
            format!("depth twin {}x{}x{} f{}", d.width, d.height, d.depth_or_array_size, d.format)
        });
    }
=======
    let _ = crate::host::resident(&host.device, &texture, crate::host::Site::Twin);
    crate::host::name(&texture, || {
        format!("depth twin {}x{} f{}", d.width, d.height, d.format)
    });
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    // The buffer a stencil plane and its twin are copied through: as big
    // as the plane's mips and slices laid out for a copy (they follow the
    // depth plane's in the texture's subresources).
    let through = if stencil {
        // SAFETY: a live texture.
        let of = unsafe { depth.GetDesc() };
        let planes = u32::from(of.MipLevels) * u32::from(of.DepthOrArraySize);
        let mut bytes = 0;
        // SAFETY: a plain query; the out pointer is ours.
        unsafe {
            host.device.GetCopyableFootprints(
                &of,
                planes,
                planes,
                0,
                None,
                None,
                None,
                Some(&mut bytes),
            );
        }
        let Some(buffer) = host.uav_buffer(bytes) else {
            TWINS[1].fetch_add(1, Relaxed);
            return None;
        };
        Some(buffer)
    } else {
        None
    };
    // The twin of the depth plane of a format with a stencil plane: R16
    // typeless (53) for the console's 16-bit depth-stencil formats (118 to
    // 120), whose shaders write 16-bit steps, R32 typeless (39) otherwise.
    static NO_PLANE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let no_plane = *NO_PLANE
        .get_or_init(|| std::env::var_os("VICTORY_DEPTH_TWINS").is_some_and(|v| v == "nodepth"));
    let plane = if stencil && !no_plane {
        d.format = if (118..=120).contains(&desc.format) {
            53
        } else {
            39
        };
        let mut texture: Option<ID3D12Resource> = None;
        // SAFETY: as for the first twin.
        let made = unsafe {
            host.device.CreateCommittedResource(
                &heap,
                crate::host::not_resident(),
                (&raw const d).cast(),
                D3D12_RESOURCE_STATES(UNORDERED_ACCESS as i32),
                None,
                &mut texture,
            )
        };
        if let Err(e) = made {
            tracing::warn!(error = %e, desc = ?d, "no twin for a depth plane");
        }
        texture.map(|texture| {
<<<<<<< HEAD
            let _ = crate::host::resident(&host.device, &texture);
            crate::host::name(&texture, || {
                format!("depth plane twin {}x{} f{}", d.width, d.height, d.format)
            });
            if crate::ledger::on() {
                crate::ledger::note(&texture, crate::ledger::slot_in(&TWIN_SLOT, "depth twins", true), host_bytes(&texture), || {
                    format!("depth plane twin {}x{}x{} f{}", d.width, d.height, d.depth_or_array_size, d.format)
                });
            }
=======
            let _ = crate::host::resident(&host.device, &texture, crate::host::Site::Twin);
            crate::host::name(&texture, || {
                format!("depth plane twin {}x{} f{}", d.width, d.height, d.format)
            });
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
            std::sync::Arc::new(HostTexture::new(texture, UNORDERED_ACCESS))
        })
    } else {
        None
    };
    TWINS[0].fetch_add(1, Relaxed);
    Some(std::sync::Arc::new(Twin {
        colour: std::sync::Arc::new(HostTexture::new(texture, UNORDERED_ACCESS)),
        behind: std::sync::atomic::AtomicU32::new(0),
        through,
        plane,
    }))
}

/// The typeless format of a format's family (itself if it has none).
pub(crate) fn family(format: u32) -> u32 {
    const FAMILIES: [(u32, u32); 22] = [
        (1, 4),
        (5, 8),
        (9, 14),
        (15, 18),
        (19, 22),
        (23, 25),
        (27, 32),
        (33, 38),
        (39, 43),
        (44, 47),
        (48, 52),
        (53, 59),
        (60, 64),
        (70, 72),
        (73, 75),
        (76, 78),
        (79, 81),
        (82, 84),
        (90, 91),
        (92, 93),
        (94, 96),
        (97, 99),
    ];
    match format {
        87 => 90,
        88 => 92,
        f => FAMILIES
            .iter()
            .find(|&&(first, last)| (first..=last).contains(&f))
            .map_or(f, |&(first, _)| first),
    }
}

/// sRGB formats and their linear twins.
pub(crate) const SRGB: [(u32, u32); 3] = [(29, 28), (91, 87), (93, 88)];

<<<<<<< HEAD
=======
/// Views made in another format than their typed host texture's, since the
/// start ([`note_cast`]).
pub(crate) static CAST_VIEWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Notes a `kind` of view ("render target", "shader resource", ...) whose
/// title format `view` is not its typed host texture's `own`: D3D12 has
/// such a view read or write in the texture's format (shader views are
/// given it, `descriptor::host::fits`) or leaves it to the driver (render
/// targets), so an sRGB view of UNORM memory loses its conversion - linear
/// light stored in 8 bits without it keeps few steps in the dark. Each pair
/// is said once, with what the host allows of format casts.
/// shortcut: instrumentation for the posterised colours on NVIDIA
/// (2026-11-26); typeless host textures and the same format pass silently.
#[cfg(windows)]
pub(crate) fn note_cast(kind: &'static str, own: u32, view: u32) {
    if view == 0 || view == own || target_format(view) == own {
        return;
    }
    let typeless = family(own) == own && family(own + 1) == own;
    if typeless {
        return;
    }
    CAST_VIEWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    static SEEN: std::sync::Mutex<std::collections::BTreeSet<(&'static str, u32, u32)>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if seen.len() < 128 && seen.insert((kind, own, view)) {
        let (fully_typed, relaxed) = casting_support();
        tracing::info!(
            kind,
            texture_format = own,
            view_format = view,
            same_family = family(own) == family(view),
            srgb_pair = SRGB.iter().any(|&(s, l)| (s == view && l == own) || (s == own && l == view)),
            host_casts_fully_typed = fully_typed,
            host_relaxed_casts = relaxed,
            "a view in another format than its typed host texture"
        );
    }
}

/// Whether the host may view a typed texture in another format of its
/// family (`CastingFullyTypedFormatSupported`), and in castable formats
/// named at creation (`RelaxedFormatCastingSupported`).
#[cfg(windows)]
pub(crate) fn casting_support() -> (bool, bool) {
    use windows::Win32::Graphics::Direct3D12::*;
    static SUPPORT: std::sync::OnceLock<(bool, bool)> = std::sync::OnceLock::new();
    *SUPPORT.get_or_init(|| {
        let Some(host) = crate::host::host() else {
            return (false, false);
        };
        let mut o3 = D3D12_FEATURE_DATA_D3D12_OPTIONS3::default();
        let mut o12 = D3D12_FEATURE_DATA_D3D12_OPTIONS12::default();
        // SAFETY: feature structures of their sizes.
        let (a, b) = unsafe {
            (
                host.device.CheckFeatureSupport(
                    D3D12_FEATURE_D3D12_OPTIONS3,
                    (&raw mut o3).cast(),
                    size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS3>() as u32,
                ),
                host.device.CheckFeatureSupport(
                    D3D12_FEATURE_D3D12_OPTIONS12,
                    (&raw mut o12).cast(),
                    size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS12>() as u32,
                ),
            )
        };
        let support = (
            a.is_ok() && o3.CastingFullyTypedFormatSupported.as_bool(),
            b.is_ok() && o12.RelaxedFormatCastingSupported.as_bool(),
        );
        tracing::info!(fully_typed = support.0, relaxed = support.1, "host format casting");
        support
    })
}

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// The format a view of a title texture must name when its host copy is
/// typeless (see [`DEPTH_FORMATS`], [`SRGB`]): the title's own; `None` if
/// the host copy is typed.
pub(crate) fn view_format(this: This) -> Option<u32> {
    // First: a view of no resource (a typed null view) has none.
    let host = host_resource(this)?;
    let own = pc_format(resource(this).desc.format);
    // SAFETY: a live resource.
    let format = unsafe { host.GetDesc() }.Format.0 as u32;
    // A stand-in target is typed.
    (format != own && format != target_format(own)).then_some(own)
}

/// Depth formats with their typeless family: depth textures that shaders
/// read are made typeless on the host, which only allows views of
/// typeless depth resources.
pub(crate) const DEPTH_FORMATS: [(u32, u32); 4] = [(20, 19), (40, 39), (45, 44), (55, 53)];

/// Mip levels, the full chain for 0.
fn mip_count(desc: &ResourceDesc) -> u32 {
    let depth = if desc.dimension == TEXTURE_3D {
        u64::from(desc.depth_or_array_size)
    } else {
        1
    };
    match desc.mip_levels {
        0 => {
            64 - desc
                .width
                .max(u64::from(desc.height))
                .max(depth)
                .max(1)
                .leading_zeros()
        }
        n => u32::from(n),
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlacedFootprint {
    pub(crate) offset: u64,
    format: u32,
    width: u32,
    height: u32,
    depth: u32,
    row_pitch: u32,
}

impl PlacedFootprint {
    /// The bytes it spans in a buffer: every row pitched but the last.
    pub(crate) fn bytes(&self) -> Option<u64> {
        let (element, block) = element(self.format)?;
        let lines = u64::from(self.height).div_ceil(block) * u64::from(self.depth);
        let last = u64::from(self.width).div_ceil(block) * element;
        Some(u64::from(self.row_pitch) * lines.saturating_sub(1) + last)
    }

    /// For a read back through a host buffer: this footprint at offset 0
    /// with its rows pitched as the host wants them (multiples of 256
    /// bytes), then the bytes that buffer needs, the bytes of a row, the
    /// rows, and the title's own pitch.
    pub(crate) fn host_rows(&self) -> Option<(PlacedFootprint, [u64; 4])> {
        let (element, block) = element(self.format)?;
        let lines = (u64::from(self.height).div_ceil(block) * u64::from(self.depth)).max(1);
        let row = u64::from(self.width).div_ceil(block) * element;
        let pitch = row.max(1).next_multiple_of(256);
        let host = PlacedFootprint {
            offset: 0,
            row_pitch: u32::try_from(pitch).ok()?,
            ..*self
        };
        Some((host, [pitch * lines, row, lines, u64::from(self.row_pitch)]))
    }
}
const _: () = assert!(size_of::<PlacedFootprint>() == 32);

const NO_FOOTPRINT: PlacedFootprint = PlacedFootprint {
    offset: u64::MAX,
    format: 0,
    width: 0,
    height: 0,
    depth: 0,
    row_pitch: 0,
};

/// One subresource's upload footprint (offset 0), row count and unpadded row size.
fn subresource(desc: &ResourceDesc, index: u32) -> Option<(PlacedFootprint, u32, u64)> {
    const PITCH: u64 = 256;
    if desc.dimension == BUFFER {
        let footprint = PlacedFootprint {
            offset: 0,
            format: 0,
            width: u32::try_from(desc.width).ok()?,
            height: 1,
            depth: 1,
            row_pitch: u32::try_from(desc.width.next_multiple_of(PITCH)).ok()?,
        };
        return (index == 0).then_some((footprint, 1, desc.width));
    }
    let mips = mip_count(desc);
    let slices = if desc.dimension == TEXTURE_3D {
        1
    } else {
        u32::from(desc.depth_or_array_size).max(1)
    };
    let mip = index % mips;
    let plane = index / mips / slices;
    let depth_stencil = matches!(desc.format, 19..=22 | 44..=47);
    // Each plane contains all the mip levels and array slices. Depth and
    // stencil copies use separate formats and 512-byte row alignment.
    let (format, pitch_alignment) = match (depth_stencil, plane) {
        (true, 0) => (39, 512), // DXGI_FORMAT_R32_TYPELESS
        (true, 1) => (60, 512), // DXGI_FORMAT_R8_TYPELESS
        (false, 0) => (desc.format, PITCH),
        _ => return None,
    };
    let (element, block) = element(format)?;
    let width = (desc.width >> mip).max(1).next_multiple_of(block);
    let height = (u64::from(desc.height) >> mip)
        .max(1)
        .next_multiple_of(block);
    let depth = if desc.dimension == TEXTURE_3D {
        (u32::from(desc.depth_or_array_size) >> mip).max(1)
    } else {
        1
    };
    let row_size = width / block * element;
    let footprint = PlacedFootprint {
        offset: 0,
        format,
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
        depth,
        row_pitch: u32::try_from(row_size.next_multiple_of(pitch_alignment)).ok()?,
    };
    Some((footprint, u32::try_from(height / block).ok()?, row_size))
}

/// Places subresources at 512-byte boundaries in an upload buffer.
/// Row pitch is aligned to 512 bytes for depth/stencil planes and 256 bytes
/// otherwise. Unknown sizes give the documented all-ones values.
pub(crate) extern "system" fn copyable_footprints(
    _: This,
    desc: *const ResourceDesc,
    first: u32,
    count: u32,
    base: u64,
    layouts: *mut PlacedFootprint,
    rows: *mut u32,
    row_sizes: *mut u64,
    total: *mut u64,
) {
    const PLACEMENT: u64 = 512;
    // SAFETY: the title passes a description (null is tolerated).
    let desc = unsafe { desc.as_ref() };
    let mut end = base;
    let mut known = desc.is_some();
    for i in 0..count {
        let one = desc.and_then(|d| subresource(d, first + i));
        let (layout, row_count, row_size) = match one {
            Some((mut footprint, row_count, row_size)) => {
                footprint.offset = end.next_multiple_of(PLACEMENT);
                let pitch = u64::from(footprint.row_pitch);
                let lines = u64::from(row_count) * u64::from(footprint.depth);
                end = footprint.offset + pitch * lines.saturating_sub(1) + row_size;
                (footprint, row_count, row_size)
            }
            None => {
                known = false;
                (NO_FOOTPRINT, u32::MAX, u64::MAX)
            }
        };
        let i = i as usize;
        // SAFETY: each output is null or holds `count` entries.
        unsafe {
            if !layouts.is_null() {
                layouts.add(i).write(layout);
            }
            if !rows.is_null() {
                rows.add(i).write(row_count);
            }
            if !row_sizes.is_null() {
                row_sizes.add(i).write(row_size);
            }
        }
    }
    if !known {
        tracing::warn!(?desc, "no footprint for this resource");
    }
    if !total.is_null() {
        // SAFETY: checked non-null.
        unsafe { total.write(if known { end - base } else { u64::MAX }) };
    }
}

/// Device method: the footprint of resources placed one after another.
/// Returns a 16-byte value, through a hidden first argument. Invalid input
/// gives the documented size `u64::MAX`.
pub(crate) extern "system" fn allocation_info(
    out: *mut AllocationInfo,
    _: This,
    _visible: u32,
    count: u32,
    descs: *const ResourceDesc,
) -> *mut AllocationInfo {
    let descs = if descs.is_null() {
        &[][..]
    } else {
        // SAFETY: the title passes `count` descriptions.
        unsafe { std::slice::from_raw_parts(descs, count as usize) }
    };
    // SAFETY: the caller passes room for the value.
    unsafe { out.write(place(descs.iter(), |_, _| ())) };
    out
}

/// The newer description: the plain one, then a sampler feedback mip
/// region (width, height, depth).
#[repr(C)]
pub(crate) struct ResourceDesc1 {
    desc: ResourceDesc,
    mip_region: [u32; 3],
}
const _: () = assert!(size_of::<ResourceDesc1>() == 72);

/// Where one resource goes in [`allocation_info2`]'s placement.
#[repr(C)]
pub(crate) struct AllocationInfo1 {
    offset: u64,
    alignment: u64,
    size: u64,
}

/// Device method 0x360 (`ID3D12Device8`): [`allocation_info`] for newer
/// descriptions, also telling where each resource goes.
pub(crate) extern "system" fn allocation_info2(
    out: *mut AllocationInfo,
    _: This,
    _visible: u32,
    count: u32,
    descs: *const ResourceDesc1,
    each: *mut AllocationInfo1,
) -> *mut AllocationInfo {
    let descs = if descs.is_null() {
        &[][..]
    } else {
        // SAFETY: the title passes `count` descriptions.
        unsafe { std::slice::from_raw_parts(descs, count as usize) }
    };
    let total = place(descs.iter().map(|d| &d.desc), |i, info| {
        if !each.is_null() {
            // SAFETY: the title passes room for `count` entries.
            unsafe { each.add(i).write(info) };
        }
    });
    // SAFETY: the caller passes room for the value.
    unsafe { out.write(total) };
    out
}

/// Resources placed one after another: the whole footprint, telling `each`
/// where every resource goes. Unknown sizes give the documented `u64::MAX`.
fn place<'a>(
    descs: impl Iterator<Item = &'a ResourceDesc>,
    mut each: impl FnMut(usize, AllocationInfo1),
) -> AllocationInfo {
    let mut total = AllocationInfo {
        size: 0,
        alignment: KIB_64,
    };
    for (i, desc) in descs.enumerate() {
        let Some(one) = footprint(desc) else {
            tracing::warn!(?desc, "no size for this resource");
            each(
                i,
                AllocationInfo1 {
                    offset: u64::MAX,
                    alignment: 0,
                    size: u64::MAX,
                },
            );
            return AllocationInfo {
                size: u64::MAX,
                alignment: 0,
            };
        };
        tracing::debug!(?desc, ?one, "allocation info");
        let offset = total.size.next_multiple_of(one.alignment);
        each(
            i,
            AllocationInfo1 {
                offset,
                alignment: one.alignment,
                size: one.size,
            },
        );
        total.size = offset + one.size;
        total.alignment = total.alignment.max(one.alignment);
    }
    total
}

/// Zeroed host memory standing in for GPU memory.
pub(crate) struct Memory {
    ptr: NonNull<u8>,
    layout: Layout,
    /// Set when the memory came from the title's allocator, with these
    /// allocation attributes (it goes back there).
    attributes: Option<u64>,
}

pub type AllocRoutine = extern "system" fn(usize, u64) -> *mut c_void;
pub type FreeRoutine = extern "system" fn(*mut c_void, u64);
static ALLOCATOR: std::sync::OnceLock<(AllocRoutine, FreeRoutine)> = std::sync::OnceLock::new();

/// Committed resources get their memory from the title's general
/// allocator, as on the console, where titles hook it to place graphics
/// memory themselves (the title places its back buffers in a
/// block of its own and checks they fill it). The runtime names it before
/// the device exists.
pub fn use_allocator(alloc: AllocRoutine, free: FreeRoutine) {
    let _ = ALLOCATOR.set((alloc, free));
}

/// Maps the physical pages behind one range of title memory at another,
/// `(to, from, len)` (`from` 0 unmaps); false on failure.
pub type PageMapper = fn(u64, u64, u64) -> bool;
static PAGE_MAPPER: std::sync::OnceLock<PageMapper> = std::sync::OnceLock::new();

/// The runtime's page mapper, for the queues' page-mapping copies (memory
/// is the runtime's, as on the console).
pub fn use_page_mapper(mapper: PageMapper) {
    let _ = PAGE_MAPPER.set(mapper);
}

/// As a [`PageMapper`], many at once: `(to, from, len)` each, in order.
pub type ManyPageMapper = fn(&[(u64, u64, u64)]) -> bool;

static MANY_PAGE_MAPPER: std::sync::OnceLock<ManyPageMapper> = std::sync::OnceLock::new();

/// The runtime's mapper of many pages at once.
pub fn use_many_page_mapper(mapper: ManyPageMapper) {
    let _ = MANY_PAGE_MAPPER.set(mapper);
}

pub(crate) fn many_page_mapper() -> Option<ManyPageMapper> {
    MANY_PAGE_MAPPER.get().copied()
}

pub(crate) fn page_mapper() -> Option<PageMapper> {
    PAGE_MAPPER.get().copied()
}

/// Allocation attributes for resource memory: allocator id, page size
/// (bits 14-15: 2 MiB pages from 2 MiB up, else 64 KiB), alignment as log2
/// (bits 24-28) and memory type (bits 29-32: write-combined for GPU-only
/// heaps, cacheable for the CPU-visible ones).
/// shortcut: the console runtime's own choice of page size and memory type
/// is not known; this is the plausible one.
fn resource_attributes(info: AllocationInfo, heap_kind: u32) -> u64 {
    const GRAPHICS_ALLOCATOR: u64 = 128 << 16;
    const DEFAULT_HEAP: u32 = 1;
    let pages: u64 = if info.size >= 2 << 20 { 2 } else { 1 };
    let memory: u64 = if heap_kind == DEFAULT_HEAP { 1 } else { 3 };
    let alignment = u64::from(info.alignment.max(1).trailing_zeros());
    GRAPHICS_ALLOCATOR | pages << 14 | alignment << 24 | memory << 29
}

impl Memory {
    /// A committed resource's memory: from the title's allocator if the
    /// runtime named one, else our own; zeroed either way.
    fn for_resource(info: AllocationInfo, heap_kind: u32) -> Result<Memory, HRESULT> {
        let Some(&(alloc, _)) = ALLOCATOR.get() else {
            return Memory::new(info);
        };
        let layout = Layout::from_size_align(info.size as usize, info.alignment as usize)
            .map_err(|_| E_INVALIDARG)?;
        let attributes = resource_attributes(info, heap_kind);
        let ptr =
            NonNull::new(alloc(layout.size(), attributes).cast::<u8>()).ok_or(E_OUTOFMEMORY)?;
        // SAFETY: the allocator handed out `size` bytes.
        unsafe { ptr.as_ptr().write_bytes(0, layout.size()) };
        Ok(Memory {
            ptr,
            layout,
            attributes: Some(attributes),
        })
    }

    /// `size` zeroed bytes aligned to `alignment` (a power of two).
    pub(crate) fn zeroed(size: u64, alignment: u64) -> Result<Memory, HRESULT> {
        Memory::new(AllocationInfo { size, alignment })
    }

    pub(crate) fn address(&self) -> u64 {
        self.ptr.as_ptr() as u64
    }

    fn new(info: AllocationInfo) -> Result<Memory, HRESULT> {
        let layout = usize::try_from(info.size)
            .ok()
            .zip(usize::try_from(info.alignment).ok())
            .filter(|&(size, _)| size > 0)
            .and_then(|(size, align)| Layout::from_size_align(size, align).ok())
            .ok_or(E_INVALIDARG)?;
        // SAFETY: the size is non-zero.
        let ptr = NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or(E_OUTOFMEMORY)?;
        // The big ones are named in the log: the memory line counts our own
        // allocations by size, and these are the title's memory given out
        // of ours (a heap it made through the device, a descriptor heap).
        if info.size >= 32 << 20 {
            tracing::info!(mb = info.size >> 20, at = ?ptr, "memory for the title from our allocator (a heap or a descriptor heap)");
        }
        Ok(Memory {
            ptr,
            layout,
            attributes: None,
        })
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        match (self.attributes, ALLOCATOR.get()) {
            (Some(attributes), Some(&(_, free))) => free(self.ptr.as_ptr().cast(), attributes),
            // SAFETY: allocated in `new` with this layout.
            _ => unsafe { dealloc(self.ptr.as_ptr(), self.layout) },
        }
    }
}

#[repr(C)]
struct Heap {
    object: Object,
    desc: HeapDesc,
    memory: Memory,
}

pub(crate) extern "system" fn create_heap(
    _: This,
    desc: *const HeapDesc,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    // SAFETY: the title passes a description (null is tolerated).
    let Some(&desc) = (unsafe { desc.as_ref() }) else {
        return E_INVALIDARG;
    };
    tracing::debug!(
        size = desc.size,
        kind = desc.properties.kind,
        flags = format_args!("{:#x}", desc.flags),
        "heap"
    );
    if desc.alignment != 0 && !desc.alignment.is_power_of_two() {
        return E_INVALIDARG;
    }
    let info = AllocationInfo {
        size: desc.size,
        alignment: desc.alignment.max(KIB_64),
    };
    let memory = match Memory::new(info) {
        Ok(memory) => memory,
        Err(hr) => return hr,
    };
    let heap = Box::new(Heap {
        object: Object::new(&HEAP_FUNCTIONS),
        desc,
        memory,
    });
    object::hand_out(HEAP, heap, iid, &HEAP_IIDS, out)
}

extern "system" fn heap_query(this: This, iid: *const Iid, out: *mut This) -> HRESULT {
    object::answer(HEAP, iid, object::is(iid, &HEAP_IIDS).then_some(this), out)
}
extern "system" fn heap_release(this: This) -> u32 {
    object::release_boxed::<Heap>(this)
}
extern "system" fn heap_desc(this: This, out: *mut HeapDesc) {
    if !out.is_null() {
        // SAFETY: `this` is a heap; the title passes room for a description.
        unsafe { out.write((*this.cast::<Heap>()).desc) };
    }
}

/// A resource's memory: its own, or a range of a heap it holds a reference
/// to.
enum Backing {
    Committed(Memory),
    Placed {
        heap: This,
        offset: u64,
    },
    /// Memory the title mapped itself, at this address.
    Address(*mut u8),
}

impl Drop for Backing {
    fn drop(&mut self) {
        if let Backing::Placed { heap, .. } = *self {
            heap_release(heap);
        }
    }
}

#[repr(C)]
struct Resource {
    object: Object,
    desc: ResourceDesc,
    heap: HeapProperties,
    heap_flags: u32,
    backing: Backing,
    /// Textures also live on the host GPU (decision 0007); buffers do not
    /// yet. With, for a depth texture the title also writes as unordered
    /// access, the colour texture shaders write instead ([`Twin`]).
    #[cfg(windows)]
    host: Hosted,
}

/// A title texture's host copy and the state it is in. The title's barriers
/// name console states (looser than the host's), so we transition from this
/// one. Lists that use the texture hold it until they are reset: the title
/// may release a resource whose commands it recorded but not yet submitted
/// (console memory outlives the object; a host texture must outlive the
/// lists that name it).
#[cfg(windows)]
pub(crate) struct HostTexture {
    pub(crate) texture: windows::Win32::Graphics::Direct3D12::ID3D12Resource,
    pub(crate) state: std::sync::atomic::AtomicU32,
    /// The bytes the host gives it.
    bytes: u64,
    /// Whether its contents come from title memory ([`fills`]): counted in
    /// [`KINDS`] while it lives.
    filled: bool,
    /// Made without memory of its own (`crate::tiles`): the tiles its
    /// levels have been given. Its `bytes` are 0: what it holds of the card
    /// is counted there.
    pub(crate) tiled: Option<crate::tiles::Tiled>,
    /// The title's level its level 0 is ([`held_only`]): larger levels have
    /// no place in it.
    pub(crate) base: u32,
    /// Tells host copies apart that one texture had one after the other.
    pub(crate) serial: u64,
    /// Made in place of one with fewer levels: the slots that show that one
    /// are made again once this one was filled whole.
    pub(crate) grown: std::sync::atomic::AtomicBool,
    /// What the last submitted upload put in it.
    pub(crate) holds: std::sync::Arc<Holds>,
<<<<<<< HEAD
    /// The same of its later levels alone ([`HeldLevels`]).
    pub(crate) levels: std::sync::Arc<HeldLevels>,
    /// Who makes its first upload (`crate::texture::ahead`).
    pub(crate) ahead: std::sync::atomic::AtomicU8,
    /// Made whole from the store (`crate::texstore`): its levels below the
    /// first one title memory holds, until a list copies them; then how
    /// many levels the copy put in (its views show them).
    pub(crate) prefill: std::sync::Mutex<Option<(u32, std::sync::Arc<Vec<u8>>)>>,
    pub(crate) prefilled: std::sync::atomic::AtomicU32,
    /// The host copy with fewer levels this one was made in place of, while
    /// that one is alive and this one is not uploaded whole: the levels both
    /// have and the title has not written since are copied from it on the
    /// card (`VICTORY_KEEP_LEVELS`, `crate::texture` `card_offer`).
    pub(crate) before: std::sync::Mutex<Option<std::sync::Weak<HostTexture>>>,
    /// What its last upload brought was read from title memory after this
    /// asking was numbered (`crate::watch::next_asking`; 0: not known, or not
    /// the whole texture), and is there once this submission has run
    /// ([`there_now`]).
    read_at: std::sync::atomic::AtomicU64,
    after: std::sync::atomic::AtomicU64,
    /// The texture's flags (asked once: the runtime takes 100 ns to say, and
    /// every texture of every draw is asked about).
    flags: u32,
    /// The subresources lists' copies and resolves write on the host:
    /// uploads from title memory leave them as they are.
    pub(crate) gpu_written: crate::texture::GpuWritten,
    /// Pool block index cached once at creation (`None` for committed/reserved
    /// textures), avoiding 100k+ global `WHERE` mutex lookups during sweeps.
    block: Option<usize>,
    /// Set when `let_go_idle` hands this copy to `host::retire` so `Drop`
    /// decrements [`RETIRED_TEXTURE_BYTES`].
    retired_counted: std::sync::atomic::AtomicBool,
=======
    /// Who makes its first upload (`crate::texture::ahead`).
    pub(crate) ahead: std::sync::atomic::AtomicU8,
    /// The texture's flags (asked once: the runtime takes 100 ns to say, and
    /// every texture of every draw is asked about).
    flags: u32,
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// What a host copy was filled with last: the first level of it and the
/// hash of the title memory it was read from.
#[cfg(windows)]
pub(crate) type Holds = std::sync::Mutex<Option<(u32, crate::texture::Digest)>>;

<<<<<<< HEAD
/// Of what a host copy was filled with last ([`Holds`], told by its digest
/// here): the digest of as many bytes from the start as the levels from a
/// later one on take, for each such number of bytes. The smaller levels lie
/// first, and a texture the title moves may have only those at its new place.
#[cfg(windows)]
pub(crate) type HeldLevels = std::sync::Mutex<Option<(crate::texture::Digest, Vec<(usize, crate::texture::Digest)>)>>;

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// [`HostTexture::serial`] of the last one made.
#[cfg(windows)]
static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// What a title texture has on the host: its host copy and, for a depth
/// texture shaders also write, the colour twin.
#[cfg(windows)]
type Made = (std::sync::Arc<HostTexture>, Option<std::sync::Arc<Twin>>);

/// A title texture's host side. The host copy is made when something first
/// uses the texture, not when the title creates it: the title
/// had created 3,871 textures (9.2 GB on the host) before its world's first
/// frame, of which a frame's lists name some hundreds (run 23), on a card
/// with 12 GB. A title texture is memory the title has either way; its host
/// copy is the card's.
#[cfg(windows)]
struct Hosted {
    /// The host copy (and twin) once made. Taken out again only by
    /// [`let_go_idle`] and when the title releases the resource.
    made: std::sync::Mutex<Option<Made>>,
    /// The state and clear value the title created the texture with.
    state: u32,
    clear: Option<[u32; 5]>,
    /// When the host copy was last asked for (`crate::host::moment`),
    /// written under `made`'s lock.
    used: std::sync::atomic::AtomicU64,
    /// The host refused to make it: not tried again.
    refused: std::sync::atomic::AtomicBool,
    /// Its host copy was let go as idle once.
    gone: std::sync::atomic::AtomicBool,
    /// A texture of [`PLACED_TEXTURES`].
    placed: std::sync::atomic::AtomicBool,
    /// The lowest level a view asked for since it had no host copy
    /// ([`want_level`]; `u32::MAX`: none said).
    wanted: std::sync::atomic::AtomicU32,
    /// The next host copy takes the place of one with fewer levels.
    grown: std::sync::atomic::AtomicBool,
<<<<<<< HEAD
    /// That one, for the next host copy to take the levels both have from
    /// on the card (`crate::texture` `card_offer`); not held: it goes as
    /// any copy replaced does.
    replaced: std::sync::Mutex<Option<std::sync::Weak<HostTexture>>>,
=======
    /// When [`slot_evict`] last let its host copy go with its slots
    /// (`crate::host::moment`; 0: not since it came back), and when a copy
    /// made after that came back: not taken so again for [`PROTECT_MS`].
    slot_evicted: std::sync::atomic::AtomicU64,
    slot_returned: std::sync::atomic::AtomicU64,
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// Whether a texture the title places in memory is read, kept and uploaded
/// from the first level its views show on (`VICTORY_HELD_LEVELS=0`: whole,
/// as before). Such a title describes every level of a texture and views it
/// from the first one it holds; the memory of the larger ones is the next
/// texture's, or nothing. Of two recorded world frames the levels some slot
/// shows are 1.2 and 1.6 GB of the 6.3 and 6.7 GB of such host copies, and
/// most of what was found "changed" and uploaded again was other textures'
/// bytes.
#[cfg(windows)]
pub(crate) fn held_only() -> bool {
<<<<<<< HEAD
    !crate::tiles::wanted()
=======
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("VICTORY_HELD_LEVELS").is_none_or(|v| v != "0") && !crate::tiles::wanted()
    })
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// The first level a placed texture's view shows: of views of one 2D
/// texture (the others show whole textures). After victory-amd 4436f8f1.
pub(crate) fn first_mip(view: &[u32]) -> u32 {
    const TEXTURE_2D_VIEW: u32 = 4;
    match *view {
        [_, TEXTURE_2D_VIEW, _, _, first, ..] => first.min(15),
        _ => 0,
    }
}

/// The level from which on a texture of layout `layout` is read for a view
/// that starts at `first`: the smallest levels share a block and are read
/// together; 0 where the larger ones lie between the smaller ones.
pub(crate) fn read_from(layout: &victory_formats::texture::Layout, first: u32) -> u32 {
    if layout.slices != 1 || layout.mips.is_empty() {
        return 0;
    }
    let first = first.min(layout.first_tail_mip).min(layout.mips.len() as u32 - 1);
    if layout.bytes_from(first) < layout.size { first } else { 0 }
}

<<<<<<< HEAD
/// The share of the card's local VRAM budget in use, in percent (cached for
/// a tenth of a second via [`crate::host::now_ms`]).
#[cfg(windows)]
fn video_memory_percent() -> u64 {
    use std::sync::atomic::Ordering::Relaxed;
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tenth = crate::host::now_ms() / 100 + 1;
    let last = LAST.load(Relaxed);
    if last >> 8 == tenth {
        return last & 0xff;
    }
    let pct = crate::host::host()
        .and_then(|h| h.video_memory())
        .and_then(|[budget, used, ..]| (budget > 0).then(|| ((u128::from(used) * 100) / u128::from(budget)).min(255) as u64))
        .unwrap_or(0);
    LAST.store((tenth << 8) | pct, Relaxed);
    pct
}

/// How many of a streamed placed 2D texture's largest mips to skip so no side
/// passes `VICTORY_TEXTURE_MAX` (0: uncapped; unset: 1024, then 512 from 92 %
/// of the VRAM budget and 256 from 97 %, after `VIctory-vitesse` 7ada43b6).
/// Keeps 16 GB cards from filling VRAM and stalling thousands of textures.
#[cfg(windows)]
fn over_cap(desc: &ResourceDesc) -> u32 {
    static SET: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let set = *SET.get_or_init(|| {
        std::env::var("VICTORY_TEXTURE_MAX")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
    });
    if set == Some(0) {
        return 0;
    }
    let max = set.unwrap_or_else(|| pressure_side_now(video_memory_percent()));
    let mut skip = 0u32;
    while (desc.width >> skip) > max || (u64::from(desc.height) >> skip) > max {
        if skip + 1 >= u32::from(desc.mip_levels) {
            break;
        }
        skip += 1;
    }
    skip
}

/// [`pressure_side`] at `percent` of the budget in use with the lines as
/// they are set: the policy's (`crate::vram::target_percent`), moved
/// halfway to the room's with `VICTORY_LEVELS_MIDWAY` ([`midway`]).
#[cfg(windows)]
fn pressure_side_now(percent: u64) -> u64 {
    static MIDWAY: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    let set = *MIDWAY.get_or_init(|| std::env::var_os("VICTORY_LEVELS_MIDWAY").map(|v| v != "0"));
    let on = set.unwrap_or_else(crate::vram::gap_on);
    let stop = crate::vram::room_percent();
    let line = crate::vram::on().then(crate::vram::target_percent);
    pressure_side(percent, line.map(|line| midway(line, stop, on)), stop)
}

/// Where the 512-texel step of [`pressure_side`] begins: at the policy's
/// `line`, or with `on` halfway from it to `stop`, the line new textures
/// stop at (`VICTORY_LEVELS_MIDWAY`, `1` or `0`; unset, on with the gap of
/// [`crate::vram::gap_on`] and off without it).
///
/// The sweep holds what is in use at its line, not under it: after the
/// budget fell to 11,810 MB in play-20261128-105108-fast-softpages every one
/// of the policy's looks for the remaining three and a half minutes was over
/// the line, at 85 to 88 % of the budget, so with the step at the line every
/// copy made in that time got at most 512 texels a side, a quarter of the
/// texels of one at 1,024, and kept them until it was let go (only a new
/// view of the title's, `want_level`, makes it again). Halfway (87 % at 85
/// and 90, 89 % at 85 and 93) the step falls where the room new textures
/// take is short. It spends up to four times the memory on a copy made
/// between the two lines, which the sweep takes back from idle copies. With
/// the gap the card stands between the two lines by design, so there the
/// step at the drain's line would hold every new copy to 512 texels for
/// good, and the room the gap opens would go unused.
#[cfg(any(windows, test))]
fn midway(line: u64, stop: u64, on: bool) -> u64 {
    if on && stop > line { line + (stop - line) / 2 } else { line }
}

/// Since the start: host copies made with fewer levels than their view
/// shows because of the card's pressure ([`over_cap`]), by the largest side
/// they got: 1,024, 512, 256 (or another, set by `VICTORY_TEXTURE_MAX`).
#[cfg(windows)]
pub(crate) static PRESSED: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Counts a copy of `desc` made from level `base` for views from `first`
/// in [`PRESSED`], if the card's pressure took levels from it.
#[cfg(windows)]
fn note_pressed(desc: &ResourceDesc, first: u32, base: u32) {
    if base <= first || over_cap(desc) <= first {
        return;
    }
    // (`VICTORY_TEXTURE_MAX` set: the fourth count.)
    static SET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let slot = if *SET.get_or_init(|| std::env::var_os("VICTORY_TEXTURE_MAX").is_some()) {
        3
    } else {
        match pressure_side_now(video_memory_percent()) {
            1024 => 0,
            512 => 1,
            256 => 2,
            _ => 3,
        }
    };
    PRESSED[slot].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The largest side a new host copy of a streamed placed texture gets at
/// `percent` of the card's budget in use ([`over_cap`]).
///
/// Under `VICTORY_VRAM_POLICY` (`line`: its [`crate::vram::target_percent`])
/// fewer levels come before refusing: 1,024 under the policy's line, 512
/// from it, 256 from the line where new textures stop
/// ([`crate::vram::room_percent`]), so a texture made then is a sixteenth of one made at
/// 1,024 and is made rather than held back black (`draw.rs`
/// `small_on_full_card`). The title rewrites a texture's view as it streams
/// its levels in, and the copy is made again with them then
/// ([`want_level`]), once the card has room. Without the policy, the steps
/// of before: 512 from 92 %, 256 from 97 %.
#[cfg(any(windows, test))]
fn pressure_side(percent: u64, line: Option<u64>, stop: u64) -> u64 {
    match line {
        Some(line) if percent >= stop.max(line) => 256,
        Some(line) if percent >= line => 512,
        Some(_) => 1024,
        None if percent >= 97 => 256,
        None if percent >= 92 => 512,
        None => 1024,
    }
}

/// The bytes the host copy of the placed texture described by `desc` (the
/// title's words) would take if made now for a view from level `first` (with
/// the levels [`base_level`] leaves it now): for the texture pass to tell a
/// texture it can make on a full card at a few levels. `None`: not a texture
/// the title fills, or no layout known.
#[cfg(windows)]
pub(crate) fn copy_bytes_now(desc: &[u32; 14], first: u32) -> Option<u64> {
    // SAFETY: 56 bytes in the description's layout.
    let d = unsafe { desc.as_ptr().cast::<ResourceDesc>().read_unaligned() };
    if !fills(&d) {
        return None;
    }
    let base = if held_only() { base_level(&d, first) } else { 0 };
    footprint(&d.from_level(base)).map(|f| f.size)
}

/// The level a host copy begins at for views that start at `first`: one the
/// host can have as a texture's level 0 ([`read_from`], [`over_cap`];
/// block-compressed formats in whole blocks).
#[cfg(windows)]
fn base_level(desc: &ResourceDesc, first: u32) -> u32 {
    base_from(desc, first.max(over_cap(desc)))
}

/// [`base_level`] whatever the card's pressure.
#[cfg(windows)]
fn base_from(desc: &ResourceDesc, first: u32) -> u32 {
=======
/// The level a host copy begins at for views that start at `first`: one the
/// host can have as a texture's level 0 ([`read_from`]; block-compressed
/// formats in whole blocks).
#[cfg(windows)]
fn base_level(desc: &ResourceDesc, first: u32) -> u32 {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    const TEXTURE_2D: u32 = 3;
    if first == 0
        || !fills(desc)
        || desc.dimension != TEXTURE_2D
        || desc.depth_or_array_size != 1
        || desc.mip_levels <= 1
        || desc.sample_count > 1
    {
        return 0;
    }
    let Some(t) = texture_layout(desc).filter(|t| t.planes.len() == 1) else {
        return 0;
    };
    let layout = &t.planes[0].layout;
    if layout.desc.swizzle.xor() {
        return 0;
    }
    let block = u64::from(layout.desc.block.max(1));
    let mut base = read_from(layout, first).min(u32::from(desc.mip_levels) - 1);
    let whole = |side: u64| side != 0 && side.is_multiple_of(block);
    while base > 0 && !(whole(desc.width >> base) && whole(u64::from(desc.height) >> base)) {
        base -= 1;
    }
    base
}

/// The bytes of title memory a placed texture with the resource description
/// `desc` is read from for a view that starts at level `first`; `None` as
/// [`placed_bytes`]. Remembered: asked for every slot that is looked at.
#[cfg(windows)]
pub(crate) fn placed_bytes_from(desc: &[u32; 14], first: u32) -> Option<u64> {
    if first == 0 || !held_only() {
        return placed_bytes(desc);
    }
    type Known = std::collections::HashMap<([u32; 14], u32), Option<u64>>;
    thread_local! {
        static KNOWN: std::cell::RefCell<Known> = std::cell::RefCell::default();
    }
    KNOWN.with(|known| {
        *known.borrow_mut().entry((*desc, first)).or_insert_with(|| {
            let whole = placed_bytes(desc)?;
            // SAFETY: 56 bytes in the description's layout.
            let d = unsafe { desc.as_ptr().cast::<ResourceDesc>().read_unaligned() };
            let Some(t) = texture_layout(&d).filter(|t| t.planes.len() == 1) else {
                return Some(whole);
            };
            let layout = &t.planes[0].layout;
            Some(layout.bytes_from(read_from(layout, first)).min(whole))
        })
    })
}

/// Host copies replaced by ones with more levels, for as long as a thread
/// that asked for one may still be about to record its use
/// ([`host_resource`]): when, and the copy.
#[cfg(windows)]
static REPLACED: std::sync::Mutex<Vec<(u64, Made)>> = std::sync::Mutex::new(Vec::new());

<<<<<<< HEAD
/// The larger levels of placed texture `r`, first viewed from level
/// `first`, if the store has them (`crate::texstore`): the level the title's
/// memory is read from, and the levels below it as the host lays them out.
#[cfg(windows)]
fn stored_levels(r: &Resource, first: u32) -> Option<(u32, std::sync::Arc<Vec<u8>>)> {
    if !crate::texstore::on() || r.desc.depth_or_array_size != 1 || r.desc.sample_count > 1 {
        return None;
    }
    let t = texture_layout(&r.desc).filter(|t| t.planes.len() == 1)?;
    let layout = &t.planes[0].layout;
    if layout.desc.swizzle.xor() {
        return None;
    }
    let level = read_from(layout, first);
    let len = crate::texstore::key_levels(layout, u32::from(r.desc.mip_levels))
        .into_iter()
        .find(|&(k, _)| k == level)?
        .1 as usize;
    let mut smaller = vec![0u8; len];
    if crate::host::read_there(r.data().cast_const(), &mut smaller) != len {
        return None;
    }
    crate::texstore::find(r.desc.shape(), level, &smaller).map(|bytes| (level, bytes))
}

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// Since the start: host copies made with a first level other than the
/// title's, and their bytes; host copies replaced by one with more levels;
/// bytes of title memory such copies' textures take whole.
#[cfg(windows)]
pub(crate) static HELD: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

<<<<<<< HEAD
/// Whether title texture `this` has a host copy now that holds the levels a
/// view from level `first` shows: making its slot takes none of the card's
/// memory (as [`want_level`] judges it: no copy with more levels is due).
/// Not a use of the texture.
#[cfg(windows)]
pub(crate) fn copy_covers(this: This, first: u32) -> bool {
    if this.is_null() {
        return false;
    }
    let r = resource(this);
    if r.desc.dimension == BUFFER {
        return false;
    }
    let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
    made.as_ref().is_some_and(|(host, _)| !held_only() || host.base == 0 || host.base <= base_level(&r.desc, first))
}

/// What [`there_now`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum There {
    /// The copy holds what the view shows, on the card.
    Yes = 0,
    /// There is no copy with those levels.
    NoCopy = 1,
    /// Its upload has not run yet, or what it was filled from is not known.
    Filling = 2,
    /// Its title memory changed since, or nothing tells whether it did.
    Changed = 3,
}

/// [`there_now`] by what is known of a copy: filled from what was read after
/// the asking `read_at` (0: not known), by a submission that has run or not,
/// its title memory unchanged since or not.
#[cfg(any(windows, test))]
fn there(covers: bool, read_at: u64, ran: bool, unchanged: impl FnOnce(u64) -> bool) -> There {
    if !covers {
        There::NoCopy
    } else if read_at == 0 || !ran {
        There::Filling
    } else if !unchanged(read_at) {
        There::Changed
    } else {
        There::Yes
    }
}

/// Whether the texture placed at `address` (its description's words `desc`)
/// has a host copy that holds what a view from level `first` shows, as title
/// memory has it now, with its upload run: a slot written with such a view
/// can show it at once (`descriptor::host`, `VICTORY_SHOW_KNOWN`). Says so
/// only of memory the runtime's table of streamed pages shows, whose every
/// change is stamped (`crate::soft::unchanged_since`). A use of the texture
/// if so.
#[cfg(windows)]
pub(crate) fn there_now(address: u64, desc: &[u32; 14], first: u32) -> There {
    use std::sync::atomic::Ordering::{Relaxed, SeqCst};
    let Some(this) = placed_known(address, desc) else {
        return There::NoCopy;
    };
    let r = resource(this);
    if !fills(&r.desc) || !held_only() {
        return There::NoCopy;
    }
    // (Not waited for: whoever makes it now shows it later, as before.)
    let Ok(made) = r.host.made.try_lock() else {
        return There::Filling;
    };
    let Some((host, _)) = made.as_ref() else {
        return There::NoCopy;
    };
    let covers = host.tiled.is_none() && (host.base == 0 || host.base <= base_level(&r.desc, first));
    let held = host.holds.lock().unwrap_or_else(|e| e.into_inner()).map(|(from, _)| from);
    // (A copy in place of one with fewer levels is not whole until its
    // `grown` is taken; one filled from a later level than the view's is
    // without the ones before it.)
    let whole = !host.grown.load(Relaxed) && held.is_some_and(|from| from <= first.max(host.base));
    let read_at = if whole { host.read_at.load(SeqCst) } else { 0 };
    let ran = host.after.load(SeqCst) <= crate::host::submissions().1;
    let bytes = held.and_then(|from| placed_bytes_from(&r.desc.words(), from));
    let found = there(covers, read_at, ran, |asked| {
        bytes.is_some_and(|bytes| crate::soft::unchanged_since(address as usize, bytes as usize, asked))
    });
    if found == There::Yes && (crate::texture::host_wrote(this as usize) || alias_of(this).is_some()) {
        return There::NoCopy;
    }
    if found == There::Yes {
        let now = crate::host::moment();
        if r.host.used.load(Relaxed) != now {
            r.host.used.store(now, Relaxed);
        }
    }
    found
}

/// Counted (`crate::late`): why [`there_now`] found no copy of what a slot
/// was written with.
#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn no_copy_why(address: u64, desc: &[u32; 14], first: u32) {
    use crate::late::Missing;
    use std::sync::atomic::Ordering::Relaxed;
    if !crate::late::on() {
        return;
    }
    let mut had = false;
    let why = match placed_known(address, desc) {
        None => Missing::Unnamed,
        Some(this) => {
            let r = resource(this);
            let other = !fills(&r.desc) || !held_only() || crate::texture::host_wrote(this as usize) || alias_of(this).is_some();
            let needed = base_level(&r.desc, first);
            match r.host.made.try_lock().ok().as_deref() {
                None => Missing::Other,
                Some(_) if other => Missing::Other,
                Some(Some((host, _))) if host.tiled.is_none() && host.base > needed => Missing::Fewer,
                Some(Some(_)) => Missing::Other,
                Some(None) => {
                    let gone = crate::late::let_go_ago(this as usize, needed);
                    // (The sweep's letting go leaves the last levels' mark.)
                    let again = r.host.grown.load(Relaxed) && r.host.wanted.load(Relaxed) != u32::MAX;
                    had = !again && gone.is_some_and(|(_, had)| had);
                    Missing::None { again, gone: gone.map(|(ms, _)| ms) }
                }
            }
        }
    };
    crate::late::missing(why, had, address, first, placed_bytes_from(desc, first).unwrap_or(0));
}

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// A view of the placed texture `this` that starts at level `first` is made
/// or brought up to date: a host copy without that level is replaced by one
/// with it (made and filled at the next use; the slots that show the old
/// one go on showing it until that is done).
#[cfg(windows)]
pub(crate) fn want_level(this: This, first: u32) {
    use std::sync::atomic::Ordering::Relaxed;
    if this.is_null() || !held_only() {
        return;
    }
    let r = resource(this);
    if r.desc.dimension == BUFFER || !r.host.placed.load(Relaxed) {
        return;
    }
<<<<<<< HEAD
    if r.desc.mip_levels > 1 {
        crate::texlate::viewed(this as usize, first);
    }
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    let mut made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
    let Some((host, _)) = made.as_ref() else {
        r.host.wanted.fetch_min(first, Relaxed);
        return;
    };
    if host.base == 0 || host.base <= base_level(&r.desc, first) {
        return;
    }
<<<<<<< HEAD
    // The texture of a view a copy went into holds what title memory does
    // not: made again from title memory it would lose that
    // (`VICTORY_PLACED_COPIED`, [`placed_twins`]). It is made whole before
    // it is first copied into (`crate::texture::twin_copy`), so this keeps
    // a whole one.
    if placed_copied() && crate::texture::host_wrote(this as usize) {
        return;
    }
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    r.host.wanted.store(first, Relaxed);
    // Under the lock, as in `let_go_idle`.
    crate::texture::unstage(this);
    r.host.grown.store(true, Relaxed);
    HELD[2].fetch_add(1, Relaxed);
    if let Some(old) = made.take() {
<<<<<<< HEAD
        *r.host.replaced.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::sync::Arc::downgrade(&old.0));
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        REPLACED.lock().unwrap_or_else(|e| e.into_inner()).push((crate::host::moment(), old));
    }
}

/// Counts for the memory line: host copies of textures the title fills
/// alive and their bytes; such copies let go as idle since the start and
/// their bytes; made again after that and their bytes; and host copies made
/// since the start.
#[cfg(windows)]
pub(crate) static KINDS: [std::sync::atomic::AtomicU64; 7] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 7];

/// Every title texture alive (not buffers), by address: for the sweep and
/// the memory line. A texture leaves the table before it is freed.
#[cfg(windows)]
static TEXTURES: std::sync::Mutex<std::collections::BTreeSet<usize>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

<<<<<<< HEAD
/// Threads that wait for [`TEXTURES`] ([`in_parts`] lets them have it first).
#[cfg(windows)]
static TEXTURES_WANTED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[cfg(windows)]
fn textures() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<usize>> {
    use std::sync::atomic::Ordering::Relaxed;
    if let Ok(all) = TEXTURES.try_lock() {
        return all;
    }
    let began = std::time::Instant::now();
    let all = held_counted(&TEXTURES, &TEXTURES_WANTED);
    let us = began.elapsed().as_micros() as u64;
    TEXTURES_WAITED[0].fetch_add(1, Relaxed);
    TEXTURES_WAITED[1].fetch_add(us, Relaxed);
    TEXTURES_WAITED[2].fetch_max(us, Relaxed);
    all
}

/// `table` locked, this thread counted in `wanted` while it waits for it.
#[cfg(windows)]
fn held_counted<'a, T>(table: &'a std::sync::Mutex<T>, wanted: &std::sync::atomic::AtomicU32) -> std::sync::MutexGuard<'a, T> {
    use std::sync::atomic::Ordering::SeqCst;
    match table.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            wanted.fetch_add(1, SeqCst);
            let held = table.lock().unwrap_or_else(|e| e.into_inner());
            wanted.fetch_sub(1, SeqCst);
            held
        }
    }
}

/// Whether a walk over the table of textures lets it go between parts
/// (`VICTORY_TABLE_PARTS`, on; `0`: held for the whole walk, as before).
///
/// A texture leaves the table before it is freed, so a walk that looks at
/// textures holds the table's lock; and every texture made, placed or freed
/// waits for that. The sweep's walk, once a second, held it for 34 ms at the
/// median and 119 at the most (profile of play-20261128-170540: all its
/// choosing and sorting, not only the 8 ms its line counts), the memory line's
/// walk of diagnostics builds up to 113 ms every five seconds. In the 375 s of
/// that run the title's threads waited 5.2 s for it, its main thread for up to
/// 78 ms at a time, and the threads that translate lists 23.8 s, three quarters
/// of it during a sweep.
#[cfg(windows)]
const fn table_parts() -> bool {
    true
}

/// How long a part of a walk holds the table, and how many it looks at.
#[cfg(windows)]
const PART_FOR: std::time::Duration = std::time::Duration::from_micros(100);
#[cfg(windows)]
const PART_OF: usize = 64;

/// Calls `f` with each member of `table` from `from` on, at most `most`, until
/// it says no, in order, the table held while it does: let go and taken again
/// every [`PART_OF`] of them or [`PART_FOR`], behind the threads that wait for
/// it meanwhile (`wanted`). What joins the table behind the place the walk is
/// at is not seen by it; what leaves it is seen before or not at all. Not
/// `parts`: held throughout.
#[cfg(windows)]
fn in_parts(
    table: &std::sync::Mutex<std::collections::BTreeSet<usize>>,
    wanted: &std::sync::atomic::AtomicU32,
    parts: bool,
    from: usize,
    most: usize,
    mut f: impl FnMut(usize) -> bool,
) {
    let mut next = std::ops::Bound::Included(from);
    let mut left = most;
    loop {
        let all = held_counted(table, wanted);
        let began = std::time::Instant::now();
        let mut looked = 0;
        let mut more = false;
        for &at in all.range((next, std::ops::Bound::Unbounded)) {
            if left == 0 || !f(at) {
                return;
            }
            left -= 1;
            looked += 1;
            next = std::ops::Bound::Excluded(at);
            if parts && (looked >= PART_OF || (looked & 15 == 0 && began.elapsed() >= PART_FOR)) {
                more = true;
                break;
            }
        }
        drop(all);
        if !more {
            return;
        }
        let_in(wanted);
    }
}

/// [`in_parts`] for those of `members` that are still in the table.
#[cfg(windows)]
fn in_parts_of<T>(
    table: &std::sync::Mutex<std::collections::BTreeSet<usize>>,
    wanted: &std::sync::atomic::AtomicU32,
    parts: bool,
    members: &[T],
    at: impl Fn(&T) -> usize,
    mut f: impl FnMut(&T) -> bool,
) {
    for part in members.chunks(if parts { PART_OF / 8 } else { members.len().max(1) }) {
        let all = held_counted(table, wanted);
        for member in part {
            if all.contains(&at(member)) && !f(member) {
                return;
            }
        }
        drop(all);
        if parts {
            let_in(wanted);
        }
    }
}

/// Between two parts: those that wait for the table have it first (they were
/// woken when it was let go; a thread that takes it again at once would keep
/// it from them), within a bound.
#[cfg(windows)]
fn let_in(wanted: &std::sync::atomic::AtomicU32) {
    let began = std::time::Instant::now();
    while wanted.load(std::sync::atomic::Ordering::SeqCst) > 0 && began.elapsed() < std::time::Duration::from_millis(1) {
        std::thread::yield_now();
    }
}

/// Every texture alive, as [`in_parts`] goes over them.
#[cfg(windows)]
fn each_texture(f: impl FnMut(usize) -> bool) {
    in_parts(&TEXTURES, &TEXTURES_WANTED, table_parts(), 0, usize::MAX, f);
}

/// Since the start: how often [`textures`] was waited for (a thread that made
/// or released a texture while the sweep looked, or the sweep itself), the
/// microseconds, the longest.
#[cfg(windows)]
pub(crate) static TEXTURES_WAITED: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

=======
#[cfg(windows)]
fn textures() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<usize>> {
    TEXTURES.lock().unwrap_or_else(|e| e.into_inner())
}

/// A title texture held alive by an owned reference ([`alias_of`]); the
/// reference is let go when this is dropped. Fork PR #1336 (CwWwWwW,
/// f8fab6fb), as carried in CuteBooty/victory-8gb.
#[cfg(windows)]
pub(crate) struct Held(This);

#[cfg(windows)]
impl Held {
    /// The texture the handle keeps alive.
    pub(crate) fn get(&self) -> This {
        self.0
    }
}

#[cfg(windows)]
impl Drop for Held {
    fn drop(&mut self) {
        crate::object::release_boxed::<Resource>(self.0);
    }
}

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// The title textures the host renders to or writes (targets, depth,
/// unordered access), by the address of their memory: what a view the
/// title places in that memory in another format shows ([`alias_of`]). A
/// texture leaves the table before it is freed.
#[cfg(windows)]
static TARGETS_AT: std::sync::Mutex<std::collections::BTreeMap<u64, usize>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// For `this`, a texture made for a view the title placed in memory
/// ([`texture_at`]): the title texture the host writes that lies in the
/// same memory, if there is one of the same size, levels and layers with
/// texels of the same width. The console reads such a texture through the
/// view as it is
/// (the title packs light as R9G9B9E5 into R32_UINT textures
/// with compute shaders, which cannot write R9G9B9E5, and samples them
/// through R9G9B9E5 views placed at the textures' addresses: the sky, the
/// sky and light probes, the bounced light the lighting pass adds). On the
/// host the two are two textures and what the shaders wrote exists in one
/// of them only: the other was filled from title memory, which nothing
/// writes, so everything read through such a view was black.
/// Textures of several levels or layers count too (the screen probes'
/// light atlas has four levels, the camera's sky light cache six layers,
/// the cloud and sky tables are volumes): only textures of one level and
/// one layer were found at first, and the programs behind the others read
/// the title's unwritten memory - the sky light cache's second stage wrote
/// all zeros from a first stage that held light (run 88).
/// `VICTORY_ALIAS_COPY=0`: none is found, as before; `=1`: only textures
/// of one level and one layer, as at first.
<<<<<<< HEAD
#[cfg(windows)]
pub(crate) fn alias_of(this: This) -> Option<This> {
=======
///
/// The texture is pinned under the table's lock and handed back held: once
/// the lock is let go the title can drop its last reference, and the
/// caller's alias copy still needs it (use-after-free, or a copy from the
/// next texture at the same address). One already being released is not
/// returned. Fork PR #1336 (CwWwWwW, f8fab6fb).
#[cfg(windows)]
pub(crate) fn alias_of(this: This) -> Option<Held> {
    alias_with(this, |other| crate::object::add_ref_alive(other).then(|| Held(other))).flatten()
}

/// Whether [`alias_of`] would find a texture for `this`, for callers that
/// only ask: nothing is pinned, so none of them can end up dropping the
/// texture's last reference.
#[cfg(windows)]
pub(crate) fn is_aliased(this: This) -> bool {
    alias_with(this, |_| ()).is_some()
}

/// The lookup behind [`alias_of`]: `found` runs on the texture while the
/// table's lock is still held.
#[cfg(windows)]
fn alias_with<R>(this: This, found: impl FnOnce(This) -> R) -> Option<R> {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    use std::sync::atomic::Ordering::Relaxed;
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if this.is_null()
        || !*ON.get_or_init(|| std::env::var_os("VICTORY_ALIAS_COPY").is_none_or(|v| v != "0"))
    {
        return None;
    }
    static WHOLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let whole =
        *WHOLE.get_or_init(|| std::env::var_os("VICTORY_ALIAS_COPY").is_none_or(|v| v != "1"));
    let r = resource(this);
    // A level count of 0 asks for a full chain: not counted here.
    let one = |d: &ResourceDesc| {
        d.dimension != BUFFER
            && d.mip_levels >= 1
            && d.depth_or_array_size >= 1
            && (whole || (d.mip_levels == 1 && d.depth_or_array_size == 1))
            && d.sample_count <= 1
    };
    if !r.host.placed.load(Relaxed) || !fills(&r.desc) || !one(&r.desc) {
        return None;
    }
    // Under the table's lock: a texture leaves it before it is freed.
    let targets = TARGETS_AT.lock().unwrap_or_else(|e| e.into_inner());
    let other = *targets.get(&(r.data() as u64))? as This;
    let o = resource(other);
    const DEPTH: u32 = 0x2;
    let same = one(&o.desc)
        && o.desc.dimension == r.desc.dimension
        && o.desc.width == r.desc.width
        && o.desc.height == r.desc.height
        && o.desc.mip_levels == r.desc.mip_levels
        && o.desc.depth_or_array_size == r.desc.depth_or_array_size
        && o.desc.flags & DEPTH == 0
        && target_format(o.desc.format) == o.desc.format
        && element(o.desc.format).is_some_and(|e| e.1 == 1 && Some(e) == element(r.desc.format));
    if !same && r.desc.sample_count <= 1 {
        // What shaders wrote there is on the card in the other texture; this
        // one is filled from title memory, which they never reached. Each
        // kind of pair is said once.
        static SAID: std::sync::Mutex<std::collections::BTreeSet<[u32; 6]>> =
            std::sync::Mutex::new(std::collections::BTreeSet::new());
        let pair = [
            r.desc.width as u32,
            r.desc.height,
            r.desc.format,
            o.desc.width as u32,
            o.desc.height,
            o.desc.format,
        ];
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if said.len() < 64 && said.insert(pair) {
            tracing::warn!(
                view = ?this,
                texture = ?other,
                "a placed texture lies where a texture the host writes does, and is not like it (width, height, format of each): {pair:?}, levels {} and {}, layers {} and {}",
                r.desc.mip_levels, o.desc.mip_levels, r.desc.depth_or_array_size, o.desc.depth_or_array_size
            );
        }
    }
<<<<<<< HEAD
    same.then_some(other)
=======
    // (Still under `targets`: a texture leaves the table before it is freed.)
    same.then(|| found(other))
}

/// Says (once per kind of pair, at most 64 lines) that the texture the
/// title placed at `address` ([`texture_at`]), `this`, lies inside the
/// memory of a texture the host renders to or writes without starting
/// where that texture starts. [`alias_of`] finds only a view at the very
/// start; one placed further in (a level, a layer, a corner of an atlas) is
/// filled from title memory, which the host's writes never reach: what
/// lay there before (another texture's bytes) or zeros. Diagnostics for
/// textures that read as noise or black where the title rendered them.
#[cfg(windows)]
fn placed_inside_target(address: u64, this: This) {
    let hit = {
        let targets = TARGETS_AT.lock().unwrap_or_else(|e| e.into_inner());
        targets.range(..address).next_back().map(|(&start, &other)| (start, other))
    };
    let Some((start, other)) = hit else {
        return;
    };
    let (r, o) = (resource(this), resource(other as This));
    let Some(size) = footprint(&o.desc).map(|f| f.size) else {
        return;
    };
    if address >= start.saturating_add(size) {
        return;
    }
    static SAID: std::sync::Mutex<std::collections::BTreeSet<[u32; 8]>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    let pair = [
        r.desc.width as u32,
        r.desc.height,
        r.desc.format,
        u32::from(r.desc.mip_levels),
        o.desc.width as u32,
        o.desc.height,
        o.desc.format,
        u32::from(o.desc.mip_levels),
    ];
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if said.len() < 64 && said.insert(pair) {
        tracing::warn!(
            view = ?this,
            texture = ?other,
            offset = format_args!("{:#x}", address - start),
            target_bytes = size,
            target_flags = format_args!("{:#x}", o.desc.flags),
            "a placed texture lies inside the memory of a texture the host writes, not at its start: it is filled from title memory, which the host's writes never reach (width, height, format, levels of each): {pair:?}"
        );
    }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// Whether host copies are made on first use. On by default;
/// `VICTORY_LAZY_TEXTURES=0` makes each when the title creates its texture,
/// as before.
#[cfg(windows)]
fn lazy() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_LAZY_TEXTURES").is_none_or(|v| v != "0"))
}

/// Whether a texture described by `desc` takes its contents from title
/// memory: one the host neither renders to nor writes (no target, depth or
/// unordered access flag). Its host copy can be made again from that
/// memory; any other texture's contents exist on the host alone.
#[cfg(windows)]
fn fills(desc: &ResourceDesc) -> bool {
    const TARGET_DEPTH_UNORDERED: u32 = 0x7;
    desc.dimension != BUFFER && desc.flags & TARGET_DEPTH_UNORDERED == 0
}

/// Whether the title fills texture `this` itself ([`fills`]).
#[cfg(windows)]
pub(crate) fn title_fills(this: This) -> bool {
    !this.is_null() && fills(&resource(this).desc)
}

<<<<<<< HEAD
/// The bytes of title memory texture `this` takes whole (0 for a buffer).
#[cfg(windows)]
pub(crate) fn title_texture_bytes(this: This) -> u64 {
    if this.is_null() {
        return 0;
    }
    let r = resource(this);
    if r.desc.dimension == BUFFER { 0 } else { footprint(&r.desc).map_or(0, |f| f.size) }
=======
/// Whether a texture described by `desc` gets its host copy when a view of
/// it is written into a view heap, instead of on its first use: one the
/// host writes through unordered access alone (no target or depth flag)
/// whose texels take `most` bytes or fewer.
///
/// A host copy is made when a list names its texture. A target or a depth
/// texture is always named, by the list that binds it. A texture written
/// through unordered access may never be: the title's programs can take
/// both the view they write and the view they read from the view heap by an
/// index they read from a buffer, and then no list names it. The terrain's
/// virtual texture does: its page table (256x256 R16_UINT, six levels) is
/// written by `terrain_indirection_texture:CS_UpdateIndirection` and read
/// by the tessellated terrain's `PS_TexturedDeferred` that way. Its slot
/// waited for a whole run and read as nothing, so every lookup gave page 0:
/// one tile of the atlas repeated over the ground next to water, and
/// changed as the title drew that page again.
///
/// The size keeps this to tables. Of the 39 such textures nothing else had
/// made after 4,200 frames at a beach, 33 were under 1 MiB (1.9 MiB
/// together, the page table among them); the other six took 91 MiB.
#[cfg(windows)]
fn made_with_view(desc: &ResourceDesc, most: u64) -> bool {
    const TARGET_DEPTH_UNORDERED: u32 = 0x7;
    const UNORDERED: u32 = 0x4;
    if desc.dimension == BUFFER || desc.flags & TARGET_DEPTH_UNORDERED != UNORDERED {
        return false;
    }
    let Some((bytes, block)) = element(desc.format) else {
        return false;
    };
    let first = desc.width.div_ceil(block)
        * u64::from(desc.height).div_ceil(block)
        * bytes
        * u64::from(desc.depth_or_array_size.max(1))
        * u64::from(desc.sample_count.max(1));
    // (All levels are a third more than the first.)
    let all = if desc.mip_levels == 1 { first } else { first + first / 3 };
    all <= most
}

/// Whether texture `this` gets its host copy when a view of it is written
/// into a view heap ([`made_with_view`]). `VICTORY_UNORDERED_NOW_KB` is the
/// most its texels take, 1024 by default; 0: none does, as before.
#[cfg(windows)]
pub(crate) fn made_with_its_view(this: This) -> bool {
    static MOST: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let most = *MOST.get_or_init(|| {
        std::env::var("VICTORY_UNORDERED_NOW_KB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(1024)
            << 10
    });
    !this.is_null() && most > 0 && made_with_view(&resource(this).desc, most)
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// Whether `this` is a texture whose host copy is not made yet (and may
/// still be): a descriptor slot written with a view of it waits
/// (`crate::descriptor::make_waiting`).
#[cfg(windows)]
pub(crate) fn host_waits(this: This) -> bool {
    if this.is_null() || !lazy() {
        return false;
    }
    let r = resource(this);
    r.desc.dimension != BUFFER
        && !r.host.refused.load(std::sync::atomic::Ordering::Relaxed)
        && r.host.made.lock().unwrap_or_else(|e| e.into_inner()).is_none()
}

/// The host side of title texture `this`: made now if it is not there and
/// `make` says so. `None` for buffers and for textures the host refuses.
#[cfg(windows)]
fn hosted(this: This, make: bool) -> Option<Made> {
<<<<<<< HEAD
    hosted_with(this, make, Made::clone)
}

/// [`hosted`], with `f` given the host side under the resource's lock instead
/// of a new reference to it: callers that only look (its texture, its state)
/// took and let go of the shared count of the same few textures from every
/// translating thread at once (with the lock, a twentieth of their time in a
/// profile while driving).
#[cfg(windows)]
fn hosted_with<T>(this: This, make: bool, f: impl FnOnce(&Made) -> T) -> Option<T> {
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    use std::sync::atomic::Ordering::Relaxed;
    let r = resource(this);
    if r.desc.dimension == BUFFER {
        return None;
    }
    let mut made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
    if made.is_none() {
        if !make || r.host.refused.load(Relaxed) {
            return None;
        }
<<<<<<< HEAD
        let _made = crate::list::thin::timed(crate::list::thin::Cost::Texture);
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        let clear = r
            .host
            .clear
            .as_ref()
            .map_or(std::ptr::null(), |c| std::ptr::from_ref(c).cast::<c_void>());
        // Levels on demand (`crate::tiles`): a texture the title places in
        // memory and fills, of a megabyte or more, that does not hold all
        // its levels now, is made without memory and given it level by
        // level. It does not hold them all if its memory is not all
        // mapped, if the next texture starts inside its span, or if a
        // view of it starts below level 0. Every other texture, and this
        // one if the card will not have it so, is made as before.
        const TEXTURE_2D: u32 = 3;
        let mut tiled = None;
        let mut texture = None;
        let shape_fits = fills(&r.desc)
            && r.desc.dimension == TEXTURE_2D
            && r.desc.depth_or_array_size == 1
            && r.desc.mip_levels > 1
            && r.desc.sample_count <= 1;
        if shape_fits && r.host.placed.load(Relaxed) && crate::tiles::wanted() {
            let bytes = footprint(&r.desc).map_or(0, |f| f.size);
            let start = r.data() as u64;
            // What the upload can read: a console layout, no XOR mode
            // (`crate::texture` `staging`).
            let readable = texture_layout(&r.desc).is_some_and(|t| !t.planes[0].layout.desc.swizzle.xor());
            let partly = readable
                && bytes >= crate::tiles::floor()
                && (!crate::texture::committed(r.data().cast_const(), bytes as usize)
                    || crate::descriptor::host::next_start(start, start.saturating_add(bytes)).is_some()
                    || crate::descriptor::host::first_viewed(start).is_some_and(|first| first > 0));
            let reserved = if partly { host_texture_as(&r.desc, r.host.state, clear, true) } else { None };
            let cut = reserved
                .as_ref()
                .zip(crate::host::host())
                .and_then(|(t, host)| crate::tiles::Tiled::make(&host.device, t, u32::from(r.desc.mip_levels)));
            // (Both or neither: a reserved texture the card will not cut
            // into tiles is dropped here, and the old kind is made below.)
            if cut.is_some() {
                tiled = cut;
                texture = reserved;
            }
        }
        // The levels views show ([`held_only`]), those of the slots shaders
        // pick by index among them.
        let mut base = 0;
<<<<<<< HEAD
        let mut prefill = None;
        if texture.is_none() && shape_fits && r.host.placed.load(Relaxed) && held_only() && alias_of(this).is_none() {
            let wanted = r.host.wanted.load(Relaxed);
            let viewed = crate::descriptor::host::first_viewed(r.data() as u64).unwrap_or(u32::MAX);
            let first = wanted.min(viewed);
            base = base_level(&r.desc, if first == u32::MAX { 0 } else { first });
            // The store has its larger levels: made whole at once.
            if over_cap(&r.desc) == 0
                && base > 0
                && tiled.is_none()
                && let Some(found) = stored_levels(r, first)
            {
                base = 0;
                prefill = Some(found);
            }
            note_pressed(&r.desc, if first == u32::MAX { 0 } else { first }, base);
        }
        let texture = match texture {
            Some(texture) => Some(texture),
            None => host_texture(&r.desc.from_level(base), r.host.state, clear),
=======
        if shape_fits && r.host.placed.load(Relaxed) && held_only() && !is_aliased(this) {
            let wanted = r.host.wanted.load(Relaxed);
            let viewed = crate::descriptor::host::first_viewed(r.data() as u64).unwrap_or(u32::MAX);
            let first = wanted.min(viewed);
            if first != u32::MAX {
                base = base_level(&r.desc, first);
            }
        }
        let texture = match texture {
            Some(texture) => Some(texture),
            None => host_texture(&r.desc.levels_from(base), r.host.state, clear),
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        };
        let Some(texture) = texture else {
            r.host.refused.store(true, Relaxed);
            return None;
        };
        let twin = twin_texture(&r.desc, &texture);
        // One line per depth texture with unordered access: its address is
        // the one target dumps and the captured frame's list of commands
        // name.
        if r.desc.flags & 6 == 6 {
            tracing::info!(
                resource = ?this,
                desc = ?r.desc,
                twin = twin.is_some(),
                "depth texture with unordered access"
            );
        }
        let state = crate::host::legal_state(&texture, crate::host::texture_state(r.host.state));
        let mut host = match tiled {
            Some(tiled) => HostTexture::new_tiled(texture, state, tiled),
            None => HostTexture::new(texture, state),
        };
        host.base = base;
<<<<<<< HEAD
        *host.prefill.get_mut().unwrap_or_else(|e| e.into_inner()) = prefill;
        let grown = r.host.grown.swap(false, Relaxed);
        host.grown.store(grown, Relaxed);
        // (Taken either way: a copy made after one let go as idle has none.)
        let replaced = r.host.replaced.lock().unwrap_or_else(|e| e.into_inner()).take();
        if grown {
            *host.before.get_mut().unwrap_or_else(|e| e.into_inner()) = replaced;
        }
=======
        host.grown.store(r.host.grown.swap(false, Relaxed), Relaxed);
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        if base > 0 {
            HELD[0].fetch_add(1, Relaxed);
            HELD[1].fetch_add(host.bytes, Relaxed);
            HELD[3].fetch_add(footprint(&r.desc).map_or(0, |f| f.size), Relaxed);
        }
        host.filled = fills(&r.desc);
        if host.filled {
            KINDS[0].fetch_add(1, Relaxed);
            KINDS[1].fetch_add(host.bytes, Relaxed);
        }
        if r.host.gone.load(Relaxed) {
            KINDS[4].fetch_add(1, Relaxed);
            KINDS[5].fetch_add(host.bytes, Relaxed);
        }
        KINDS[6].fetch_add(1, Relaxed);
        *made = Some((std::sync::Arc::new(host), twin));
        // Slots the title wrote with views of it while it had no host copy
        // are made before the next submission runs.
        crate::descriptor::texture_made(this as usize);
<<<<<<< HEAD
=======
        // Let go by `slot_evict` (`VICTORY_SLOT_EVICT=1`) and back: counted,
        // and not taken so again for a while (memory stack by skornuta,
        // skornuta/victory-memory-stack 57fb136, GPL-3.0).
        let evicted = r.host.slot_evicted.swap(0, Relaxed);
        if evicted != 0 {
            let now = crate::host::moment();
            SLOT_EVICT[3].fetch_add(1, Relaxed);
            SLOT_EVICT[4].fetch_add(u64::from(!crate::host::long_ago(evicted, FAST_BACK_MS, 0)), Relaxed);
            SLOT_EVICT[5].fetch_add(now.wrapping_sub(evicted) & 0xffff_ffff, Relaxed);
            r.host.slot_returned.store(now.max(1), Relaxed);
        }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    }
    let now = crate::host::moment();
    if r.host.used.load(Relaxed) != now {
        r.host.used.store(now, Relaxed);
    }
<<<<<<< HEAD
    made.as_ref().map(f)
=======
    made.clone()
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// The host copy of title texture `this` if it is made, without making it
/// (for diagnostics, which must not count as a use).
#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn host_made<'a>(
    this: This,
) -> Option<&'a windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    if this.is_null() {
        return None;
    }
<<<<<<< HEAD
    // SAFETY: as in `host_resource`.
    hosted_with(this, false, |(host, _)| unsafe { &*std::ptr::from_ref(&host.texture) })
=======
    let (host, _) = hosted(this, false)?;
    // SAFETY: as in `host_resource`.
    Some(unsafe { &*std::ptr::from_ref(&host.texture) })
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// Unconditional host-texture floor for a given local VRAM budget (`None` when
/// the adapter does not report one): up to 2 GiB, capped at a quarter of the
/// reported budget so 4–6 GiB cards do not bypass the budget check early.
#[cfg(any(windows, test))]
fn texture_floor_bytes(vram_budget: Option<u64>) -> u64 {
    const MAX_FLOOR: u64 = 2 << 30;
    match vram_budget {
        Some(budget) => MAX_FLOOR.min(budget / 4),
        None => MAX_FLOOR,
    }
}

/// Whether more host copies of textures the title fills may be made for
/// shaders that pick textures by index (`draw.rs` `heap_textures`): always
/// up to [`texture_floor_bytes`] bytes of them, beyond that while the card's
<<<<<<< HEAD
/// memory in use by this process is under the share of the budget the system
/// gives it that [`crate::vram::room_percent`] says (`VICTORY_TEXTURE_BUDGET_MB`
=======
/// memory in use by this process is under nine tenths of the budget the system
/// gives it ([`room_percent`] says another share; `VICTORY_TEXTURE_BUDGET_MB`
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// sets a limit on those copies' bytes instead). Past the budget the system moves the card's memory into the PC's,
/// which ended runs 20 and 24.
#[cfg(windows)]
pub(crate) fn room(memory: Option<[u64; 4]>) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    const WITHOUT_BUDGET: u64 = 4 << 30;
    static LIMIT: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let limit = *LIMIT.get_or_init(|| {
        let mb = std::env::var("VICTORY_TEXTURE_BUDGET_MB").ok()?;
        mb.trim().parse::<u64>().ok().map(|mb| mb << 20)
    });
    // (With the tiles of the copies made level by level, whose own bytes
    // count as none: `crate::tiles`.)
    let filled = KINDS[1].load(Relaxed) + crate::tiles::given_total();
    if let Some(limit) = limit {
        return filled < limit;
    }
    let floor = texture_floor_bytes(memory.map(|[budget, ..]| budget));
    if filled < floor {
        return true;
    }
    match memory {
        // What is kept for card copies of title buffers not made yet
        // (`crate::shadow::card_room_kept`) and for the render targets a
        // world makes in its first frame ([`targets_room_kept`]) counts as
        // used.
<<<<<<< HEAD
        // (`VICTORY_VRAM_POLICY`: only the room new textures take without a
        // new block counts as free, not the holes of sparse blocks it
        // drains, `crate::vram`.)
        // (`VICTORY_ROOM_HOLES`: and the holes of sparse blocks while the
        // card is under 95 % of its budget, [`policy_free`].)
        Some([budget, used, ..]) => used < room_to(budget, used, true),
=======
        Some([budget, used, ..]) => {
            used.saturating_sub(crate::pool::texture_room()) + crate::shadow::card_room_kept() + targets_room_kept()
                < room_line(budget)
        }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        None => filled < WITHOUT_BUDGET,
    }
}

<<<<<<< HEAD
/// [`room`]'s measure with the card's `budget` and the `used` the system
/// counts: what may be in use for new textures to be made still
/// ([`crate::vram::admits_to`], by the room blocks have for new textures and
/// what is kept for card copies of buffers and render targets not made yet).
/// `count`: note the askings only the holes answered.
#[cfg(windows)]
fn room_to(budget: u64, used: u64, count: bool) -> u64 {
    use std::sync::atomic::Ordering::Relaxed;
    let kept = crate::shadow::card_room_kept() + targets_room_kept();
    let percent = crate::vram::room_percent();
    let free = if crate::vram::on() {
        let (usable, sparse) = crate::pool::room_parts();
        let free = policy_free(budget, used, kept, usable, sparse, room_holes());
        // How often only the holes said yes (for the line).
        if count && used >= crate::vram::admits_to(budget, percent, kept, usable) && used < crate::vram::admits_to(budget, percent, kept, free) {
            ROOM_BY_HOLES.fetch_add(1, Relaxed);
        }
        free
    } else {
        crate::pool::texture_room()
    };
    crate::vram::admits_to(budget, percent, kept, free)
}

/// The bytes new textures may still take before [`room`] says no (0 with
/// no budget known or past the line): what textures made small on a full
/// card may take back for their levels (`draw::regrow_small`).
#[cfg(windows)]
pub(crate) fn room_left(memory: Option<[u64; 4]>) -> u64 {
    match memory {
        Some([budget, used, ..]) if budget > 0 => {
            room_to(budget, used, false).saturating_sub(used)
        }
        _ => 0,
    }
}

/// Under `VICTORY_VRAM_POLICY`, the bytes [`room`] counts as free for new
/// textures: the room of blocks at least half full (`usable`), and with
/// `holes` the holes of the sparse blocks (`sparse`) too while what is in
/// use with what is `kept` stays under 95 % of the budget.
///
/// Without those holes the card had "no room" for good from two minutes
/// into session play-20261127-033951 (an RX 9070 XT, the budget down from
/// 15,419 to 11,900 MB): 10,650 MB in use against a line of 10,741, while
/// the blocks held 1,580 MB of holes in blocks under half full that new
/// textures are cut from all the same when no fuller block has room. New
/// textures were refused and held back for seconds at a time (12,361
/// passes made none), their slots null (black roads) and textures streamed
/// in at small levels kept them (flat palm trees): from slot written to
/// shown went from a mean of 0.6 s to 17.5 s for the slots that waited for
/// their memory, and from 0.3 s to 9.8 s from a small level to the whole
/// texture. A texture that fits a hole takes nothing more of the card; one
/// that does not makes a block, which the cap at 95 % bounds (the policy
/// lets idle textures go from its own line at 90 %).
#[cfg(any(windows, test))]
fn policy_free(budget: u64, used: u64, kept: u64, usable: u64, sparse: u64, holes: bool) -> u64 {
    if holes && u128::from(used.saturating_add(kept)) * 100 < u128::from(budget) * 95 {
        usable.saturating_add(sparse)
    } else {
        usable
    }
}

/// Whether [`room`] counts the holes of sparse blocks as free under the
/// policy ([`policy_free`]; `VICTORY_ROOM_HOLES=0`: only the usable room, as
/// since 1ab90188).
#[cfg(windows)]
pub(crate) fn room_holes() -> bool {
    crate::toggled!("VICTORY_ROOM_HOLES")
}

/// Askings of [`room`] that only the holes of sparse blocks answered yes
/// ([`policy_free`]), since the start.
#[cfg(windows)]
pub(crate) static ROOM_BY_HOLES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// The bytes of the card's memory the texture queue leaves free for
/// render targets and other host copies the host itself writes that are
/// not made yet: `VICTORY_CARD_ROOM_FOR_TARGETS_MB` (3,072; 0: none, as
/// before) less what such copies hold now.
///
/// Measured (runs 193, 197, 198): 652 MB of them before the world, 2,255
/// to 2,352 MB right after its first frame, 2,800 to 3,100 MB two minutes
/// on, none of them idle (run 198's census). They are made with no room
/// test, in the same frame as the card copies of title buffers (762 MB),
/// after the texture queue has filled the card to its line with textures
/// written while the world loaded (7.3 GB of them at the first world frame
/// of run 193, of which 2.3 GB were let go again within 13 seconds). The
/// card then stood at 99 to 100.5 % of its budget, buffer copies were
/// turned down for good (31 of 95 made: the frame 355 ms where 95 give
/// 238), and the queue was refused from the first world frame on. With
/// their room kept, the queue stops that much earlier while the world
/// loads and gets it back as the targets are made.
<<<<<<< HEAD
#[cfg(windows)]
pub(crate) fn targets_room_kept() -> u64 {
    use std::sync::atomic::Ordering::Relaxed;
=======
///
/// Once the world's targets are made (half of the reserve or more) and
/// have not grown by 64 MiB for `VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS`
/// (20,000; 0: kept for the run, as before), nothing is kept: at 1440p the
/// targets level off at 2.1-2.9 GB, and the rest of the 3,072 MB (990 MB
/// at the first world frame, 160-640 MB in play) stayed reserved for
/// targets that never came while thousands of textures waited for room
/// (2026-11-26 diag run 16:28, 10:59:54: 8,722 MB in use + 836 MB kept
/// for targets against a line of 9,527 MB). The reserve comes back when
/// the targets grow by 64 MiB again (a new scene's), for as long again.
#[cfg(windows)]
pub(crate) fn targets_room_kept() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    static MOST: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let most = *MOST.get_or_init(|| {
        std::env::var("VICTORY_CARD_ROOM_FOR_TARGETS_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map_or(3072 << 20, |mb| mb.min(8192) << 20)
    });
<<<<<<< HEAD
    // Every host texture's bytes less those of the copies the title fills.
    let targets = HOST_TEXTURES[1].load(Relaxed).saturating_sub(KINDS[1].load(Relaxed));
    if !crate::toggled!("VICTORY_TARGETS_ROOM_SETTLE") {
        return most.saturating_sub(targets);
    }
    // When the targets first reached half of what is kept for them, plus
    // one (0: they are under it).
    static SINCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = crate::host::now_ms();
    let since = if targets >= most / 2 {
        match SINCE.compare_exchange(0, now + 1, Relaxed, Relaxed) {
            Ok(_) => now + 1,
            Err(was) => was,
        }
    } else {
        SINCE.store(0, Relaxed);
        0
    };
    targets_kept(most, targets, since.checked_sub(1), now)
}

/// [`targets_room_kept`] with `most` kept for the targets, `targets` bytes
/// of them made, since `settled` (ms) at half of `most` or more, at `now`
/// (`VICTORY_TARGETS_ROOM_SETTLE`, on; `0`: what is left of `most` always,
/// as before).
///
/// The room is kept for the burst of a world's first frame: in
/// play-20261128-105108-fast-softpages the targets went from 476 to 2,169 MB
/// in the five seconds of frame 639, then grew by at most 249 MB in any five
/// seconds after (to 3,209 MB in four minutes). Kept whole, the 761 to 903
/// MB left of the 3,072 counted as used for minutes: with the budget cut to
/// 11,817 MB at that frame, 10,173 MB in use and 761 kept passed the line
/// new textures stop at (10,635) where 10,173 alone did not, and 11,337
/// textures were made small in the next ten seconds. Ten seconds after the
/// targets reach half of `most` the world is up, and what is kept is the
/// most they grew by in five seconds since, 256 MB; under half (a new
/// world) all of it again.
#[cfg(any(windows, test))]
fn targets_kept(most: u64, targets: u64, settled: Option<u64>, now: u64) -> u64 {
    const SETTLE_MS: u64 = 10_000;
    const SETTLED: u64 = 256 << 20;
    let left = most.saturating_sub(targets);
    match settled {
        Some(at) if now >= at + SETTLE_MS => left.min(SETTLED),
        _ => left,
    }
}

=======
    static SETTLE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let settle = *SETTLE.get_or_init(|| {
        std::env::var("VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(20_000)
    });
    // Every host texture's bytes less those of the copies the title fills.
    let targets = HOST_TEXTURES[1].load(Relaxed).saturating_sub(KINDS[1].load(Relaxed));
    // The targets' bytes at their last change of 64 MiB or more, and when
    // they last grew by that much.
    static GREW: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
    let now = crate::host::now_ms();
    let (last, since) = (GREW[0].load(Relaxed), GREW[1].load(Relaxed));
    let (last, since) = targets_seen(last, since, targets, now);
    GREW[0].store(last, Relaxed);
    GREW[1].store(since, Relaxed);
    targets_kept(most, targets, now.saturating_sub(since), settle)
}

/// [`targets_room_kept`]'s record of the targets' bytes (`last`) and of
/// when they last grew by 64 MiB (`since`, ms), with `targets` now: a fall
/// of 64 MiB lowers the record (so that growing back counts as growth), a
/// growth of 64 MiB raises it and restarts the clock.
#[cfg(any(windows, test))]
fn targets_seen(last: u64, since: u64, targets: u64, now: u64) -> (u64, u64) {
    const STEP: u64 = 64 << 20;
    if targets >= last.saturating_add(STEP) {
        (targets, now)
    } else if targets.saturating_add(STEP) <= last {
        (targets, since)
    } else {
        (last, since)
    }
}

/// What [`targets_room_kept`] keeps of `most`: what the targets do not
/// hold yet, or nothing once they hold half of it or more and have not
/// grown for `settle` ms (`still_ms`; `settle` 0: always kept).
#[cfg(any(windows, test))]
fn targets_kept(most: u64, targets: u64, still_ms: u64, settle: u64) -> u64 {
    if settle > 0 && targets >= most / 2 && still_ms >= settle {
        0
    } else {
        most.saturating_sub(targets)
    }
}

/// What [`room`] weighs now, in MB, for the log: the card's budget, its
/// use, the free part of the texture blocks, what is kept for card copies
/// of title buffers and for render targets, and the line. `None` without
/// the system's numbers, or under `VICTORY_TEXTURE_BUDGET_MB` (which
/// weighs the textures' own bytes instead).
#[cfg(windows)]
pub(crate) fn room_terms(memory: Option<[u64; 4]>) -> Option<[u64; 6]> {
    if std::env::var_os("VICTORY_TEXTURE_BUDGET_MB").is_some() {
        return None;
    }
    let [budget, used, ..] = memory?;
    Some(
        [
            budget,
            used,
            crate::pool::texture_room(),
            crate::shadow::card_room_kept(),
            targets_room_kept(),
            room_line(budget),
        ]
        .map(|bytes| bytes >> 20),
    )
}

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// [`room`] as it was at most a tenth of a second ago, for a question
/// asked of many textures a frame ([`room`] asks the system each time).
#[cfg(windows)]
pub(crate) fn room_lately() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    // The tenth of a second of the last asking, counted from 1, and its
    // answer in the lowest bit.
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tenth = crate::host::now_ms() / 100 + 1;
    let last = LAST.load(Relaxed);
    if last >> 1 == tenth {
        return last & 1 != 0;
    }
    let room = room(crate::host::host().and_then(|h| h.video_memory()));
    LAST.store((tenth << 1) | u64::from(room), Relaxed);
    room
}

<<<<<<< HEAD
=======
/// The share of the card's budget, in percent, up to which host copies of
/// textures picked by index are made ([`room`]): 90 unless
/// `VICTORY_TEXTURE_ROOM_PERCENT` says another (50 to 97). At 90 about a
/// tenth of the budget, 1,020 MB of 10,200, stays unused while thousands of
/// textures wait (runs 170-174); the card copies of title buffers from
/// 1 MiB up take 449 MB more of the card than before (941 against 492),
/// and 94 gives the textures about that much back.
///
/// Unless that switch is set the line is [`line_for`] the budget instead.
#[cfg(windows)]
pub(crate) fn room_percent() -> u64 {
    static PERCENT: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *PERCENT.get_or_init(|| {
        std::env::var("VICTORY_TEXTURE_ROOM_PERCENT")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map_or(90, |percent| percent.clamp(50, 97))
    })
}

/// The line [`room`] weighs the card's use against, in bytes of a budget
/// of `budget`: `VICTORY_TEXTURE_ROOM_PERCENT`'s share of it if set, else
/// [`line_for`] it.
#[cfg(windows)]
pub(crate) fn room_line(budget: u64) -> u64 {
    static SET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SET.get_or_init(|| std::env::var_os("VICTORY_TEXTURE_ROOM_PERCENT").is_some()) {
        budget / 100 * room_percent()
    } else {
        line_for(budget)
    }
}

/// The budget less what is left free for the host's own needs that are
/// made with no room test (render target bursts, buffer copies, upload
/// buffers): 768 MiB or a twentieth of the budget, whichever is more; never
/// under 90 % of it. A flat 90 % left 1,060 MB of a 10,600 MB budget unused
/// while new textures waited (2026-11-26 16:52 run: "no room" at 9,526 to
/// 9,881 MB weighed against 9,519 to 9,583); this gives about 290 MB of it
/// to textures there, and keeps 90 % on cards of 7.5 GB or less.
#[cfg(any(windows, test))]
fn line_for(budget: u64) -> u64 {
    budget.saturating_sub((768u64 << 20).max(budget / 20)).max(budget / 100 * 90)
}

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// For the card accounting line ([`card_accounting`]): the title texture
/// made for a view of memory at `address` with the resource description
/// `desc`, if there is one ([`texture_at`] makes it; this does not).
#[cfg(windows)]
pub(crate) fn placed_known(address: u64, desc: &[u32; 14]) -> Option<This> {
    // Without the filler words and with them: whichever `texture_at` keeps.
    let mut key = *desc;
    key[1] = 0;
    key[13] = 0;
<<<<<<< HEAD
    let map = PLACED_TEXTURES[placed_shard(address)].lock().unwrap_or_else(|e| e.into_inner());
=======
    let map = PLACED_TEXTURES.lock().unwrap_or_else(|e| e.into_inner());
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    map.get(&(address, key)).or_else(|| map.get(&(address, *desc))).map(|&r| r as This)
}

/// For the card accounting line: whether title texture `this` has a host
/// copy now (2), had one that was let go and not made again (1), or never
/// had one (0); the bytes (its host copy's on the card, or without one
/// what its console layout takes in title memory); and where its title
/// memory is. `None` for buffers. Not a use of the texture.
#[cfg(windows)]
pub(crate) fn copy_state(this: This) -> Option<(u8, u64, u64)> {
    use std::sync::atomic::Ordering::Relaxed;
    if this.is_null() {
        return None;
    }
    let r = resource(this);
    if r.desc.dimension == BUFFER {
        return None;
    }
    let memory = r.data() as u64;
    let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
    Some(match made.as_ref() {
        Some((host, _)) => (2, host.bytes, memory),
        None => (u8::from(r.host.gone.load(Relaxed)), footprint(&r.desc).map_or(0, |f| f.size), memory),
    })
}

/// One line of where the card's memory is and what the queue of textures
/// picked by index would need (`VICTORY_CARD_ACCOUNTING=1`; `draw.rs`
/// `card_accounting` says when, and hands over the queue's side: `room`
/// as the pass found it, `due` its counts, `never` and `gone` the memory
/// of the due textures without a host copy). The line holds
/// - the host copies of textures the title fills that are alive: how
///   many, their bytes, and the bytes of the levels whose title memory is
///   not mapped (a host copy is made with every level of the description;
///   a texture streaming in has its small levels only). A copy's bytes
///   are shared out to its levels by their texels, so that part is an
///   estimate;
/// - the due slots: how many, and their textures by what they have on
///   the card (a host copy alive: no card memory needed; never one; one
///   that was let go), with the bytes the last two would need and how
///   much of their memory is mapped now;
/// - the host copies let go, made again and made since the line before.
///
/// The textures are noted under the table's lock (their memory, their
/// description, their copy's bytes: about a millisecond for 18,000) and
/// the kernel is asked about their memory on a thread of its own, after
/// the lock is given back: one question for a texture that is all there
/// (up to 256 pages each; 18,000 textures of 5.5 GB are 1.4 million
/// pages, some 20,000 questions), one per level and array slice more for
/// one that is not. Not measured: a tenth to half a second is expected,
/// and the line says what it took. No line is begun while one is walking.
#[cfg(windows)]
pub(crate) fn card_accounting(room: bool, due: [u64; 5], never: Vec<(u64, u64)>, gone: Vec<(u64, u64)>) {
    use std::sync::atomic::Ordering::Relaxed;
    static WALKING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    // Host copies let go and their bytes, made again and their bytes, and
    // made in all, at the line before.
    static BEFORE: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];
    if WALKING.swap(true, Relaxed) {
        return;
    }
    let began = std::time::Instant::now();
    // (The last: made level by level, its bytes are those of its tiles.)
    let mut copies: Vec<(usize, ResourceDesc, u64, bool)> = Vec::new();
    // Textures the title fills without a host copy: never one, one let go.
    let mut without = [0u64; 2];
<<<<<<< HEAD
    each_texture(|at| {
        // SAFETY: as in `let_go_idle`.
        let r = unsafe { &*(at as *const Resource) };
        if !fills(&r.desc) {
            return true;
        }
        let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
        match made.as_ref() {
            Some((host, _)) => copies.push(match &host.tiled {
                Some(tiled) => (r.data() as usize, r.desc, tiled.given_bytes(), true),
                None => (r.data() as usize, r.desc, host.bytes, false),
            }),
            None => without[usize::from(r.host.gone.load(Relaxed))] += 1,
        }
        true
    });
=======
    {
        let all = textures();
        for &at in all.iter() {
            // SAFETY: as in `let_go_idle`.
            let r = unsafe { &*(at as *const Resource) };
            if !fills(&r.desc) {
                continue;
            }
            let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
            match made.as_ref() {
                Some((host, _)) => copies.push(match &host.tiled {
                    Some(tiled) => (r.data() as usize, r.desc, tiled.given_bytes(), true),
                    None => (r.data() as usize, r.desc, host.bytes, false),
                }),
                None => without[usize::from(r.host.gone.load(Relaxed))] += 1,
            }
        }
    }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    let kinds = KINDS.each_ref().map(|k| k.load(Relaxed));
    let mut since = [0u64; 5];
    for ((slot, now), before) in since.iter_mut().zip([kinds[2], kinds[3], kinds[4], kinds[5], kinds[6]]).zip(&BEFORE) {
        *slot = now.saturating_sub(before.swap(now, Relaxed));
    }
    let video = crate::host::host().and_then(|h| h.video_memory());
    let noted_us = began.elapsed().as_micros() as u64;
    let walk = move || {
        fn texels(m: &texture::Mip) -> u64 {
            u64::from(m.width) * u64::from(m.height) * u64::from(m.depth)
        }
        let began = std::time::Instant::now();
        // Copies; their bytes; the bytes of levels not mapped; copies with
        // a level not mapped; with the largest level not mapped; with no
        // level mapped; copies without a console layout (not asked).
        let mut c = [0u64; 7];
        // Of the copies: made level by level, and the bytes of their tiles.
        let mut on_demand = [0u64; 2];
        for &(memory, desc, bytes, by_level) in &copies {
            c[0] += 1;
            c[1] += bytes;
            if by_level {
                on_demand[0] += 1;
                on_demand[1] += bytes;
                continue;
            }
            let Some(layout) = texture_layout(&desc).map(|t| t.planes[0].layout.clone()) else {
                c[6] += 1;
                continue;
            };
            if layout.size == 0 || crate::texture::committed(memory as *const u8, layout.size as usize) {
                continue;
            }
            c[3] += 1;
            // Every slice holds the whole chain: the levels of the tail in
            // its first block, the others after it from the smallest up
            // (`victory_formats::texture::Layout`).
            let mips = &layout.mips;
            let tail = (layout.first_tail_mip as usize).min(mips.len());
            let there = |from: u64, to: u64| {
                (0..u64::from(layout.slices)).all(|slice| {
                    let at = memory as u64 + slice * layout.slice_size + from;
                    crate::texture::committed(at as *const u8, (to - from) as usize)
                })
            };
            let all: u64 = mips.iter().map(texels).sum::<u64>().max(1);
            let (mut missing, mut any) = (0u64, false);
            for (level, m) in mips.iter().enumerate().take(tail) {
                let end = if level == 0 { layout.slice_size } else { mips[level - 1].offset };
                if end <= m.offset {
                    continue;
                }
                if there(m.offset, end) {
                    any = true;
                } else {
                    missing += texels(m);
                    c[4] += u64::from(level == 0);
                }
            }
            if tail < mips.len() {
                if there(0, layout.alignment.min(layout.slice_size).max(1)) {
                    any = true;
                } else {
                    missing += mips[tail..].iter().map(texels).sum::<u64>();
                }
            }
            c[2] += (u128::from(bytes) * u128::from(missing) / u128::from(all)) as u64;
            c[5] += u64::from(!any);
        }
        // Of the due textures without a host copy: how many; the bytes of
        // their memory; with all of it mapped, and those bytes; with part
        // of it mapped, and the bytes that are; with none of it mapped.
        let mapped = |list: &[(u64, u64)]| {
            let mut n = [0u64; 7];
            for &(at, len) in list {
                n[0] += 1;
                n[1] += len;
                let there = crate::texture::mapped_bytes(at as *const u8, len as usize);
                if len > 0 && there >= len {
                    n[2] += 1;
                    n[3] += len;
                } else if there > 0 {
                    n[4] += 1;
                    n[5] += there;
                } else {
                    n[6] += 1;
                }
            }
            n
        };
        let (never, gone) = (mapped(&never), mapped(&gone));
        let [budget_mb, used_mb] = video.map_or([0, 0], |v| [v[0] >> 20, v[1] >> 20]);
        let [copies_n, copies_mb, unmapped_mb, partly, largest, nothing, unknown] =
            [c[0], c[1] >> 20, c[2] >> 20, c[3], c[4], c[5], c[6]];
        let [without_never, without_gone] = without;
        let [due_slots, due_uploaded, due_other, alive_n, alive_mb] = [due[0], due[1], due[2], due[3], due[4] >> 20];
        let [never_n, never_mb, never_whole, never_whole_mb, never_part, never_part_mb, never_none] =
            [never[0], never[1] >> 20, never[2], never[3] >> 20, never[4], never[5] >> 20, never[6]];
        let [gone_n, gone_mb, gone_whole, gone_whole_mb, gone_part, gone_part_mb, gone_none] =
            [gone[0], gone[1] >> 20, gone[2], gone[3] >> 20, gone[4], gone[5] >> 20, gone[6]];
        let [let_go, let_go_mb, again, again_mb, made] = [since[0], since[1] >> 20, since[2], since[3] >> 20, since[4]];
        let walk_ms = began.elapsed().as_millis() as u64;
        let [by_level_n, by_level_mb] = [on_demand[0], on_demand[1] >> 20];
        tracing::info!(
            "card accounting: room {room}, the card {used_mb} MB in use of a budget of {budget_mb} MB; host copies of textures the title \
             fills: {copies_n} alive {copies_mb} MB, of which {unmapped_mb} MB are levels whose title memory is not mapped ({partly} copies \
             with such a level, {largest} of them the largest level, {nothing} with no level mapped; {unknown} without a console layout, not \
             asked); title textures without a host copy: {without_never} never had one, {without_gone} had one let go; due slots: \
             {due_slots} ({due_uploaded} uploaded before, {due_other} of nothing the title fills), their textures: {alive_n} with a host \
             copy alive ({alive_mb} MB, no card memory needed); {never_n} that never had one ({never_mb} MB of title memory: {never_whole} \
             all mapped {never_whole_mb} MB, {never_part} in part {never_part_mb} MB mapped, {never_none} not mapped); {gone_n} whose host \
             copy was let go ({gone_mb} MB: {gone_whole} all mapped {gone_whole_mb} MB, {gone_part} in part {gone_part_mb} MB mapped, \
             {gone_none} not mapped); since the line before: {let_go} host copies let go {let_go_mb} MB, {again} made again {again_mb} MB, \
             {made} made in all; noting took {noted_us} us on the frame's thread, the walk {walk_ms} ms on its own; of the host \
             copies {by_level_n} are made level by level and hold {by_level_mb} MB of tiles (in the MB alive, not in the levels not mapped)"
        );
        WALKING.store(false, Relaxed);
    };
    if std::thread::Builder::new().name("card accounting".into()).spawn(walk).is_err() {
        WALKING.store(false, Relaxed);
    }
}

<<<<<<< HEAD
/// What keeps a texture in a block of textures where it is, for the census
/// of sparse blocks ([`block_census`]).
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pinned {
    /// A descriptor slot or a list not yet reset holds it, or the host
    /// copied into it: the sweep never lets it go.
    Held,
    /// Nothing holds it, but it was used within a second and four frames.
    Lately,
    /// Nothing holds it and it has been idle longer: the sweep may let it go.
    Idle,
}

/// The census of the blocks of textures under half full: `textures` are
/// (block, bytes, what keeps it), `live` each block's live bytes, `size` a
/// block's. Blocks under half full; their live bytes held, used lately and
/// idle; of those blocks, the ones nothing holds a texture of (each could be
/// emptied by letting go of what it holds: they come back in fuller blocks)
/// and their holes.
#[cfg(any(windows, test))]
fn census_of(textures: &[(usize, u64, Pinned)], live: &[u64], size: u64) -> [u64; 6] {
    let sparse = |b: usize| live.get(b).is_some_and(|&l| l > 0 && l < size / 2);
    let mut held = vec![false; live.len()];
    let mut c = [0u64; 6];
    c[0] = (0..live.len()).filter(|&b| sparse(b)).count() as u64;
    for &(block, bytes, pinned) in textures {
        if !sparse(block) {
            continue;
        }
        match pinned {
            Pinned::Held => {
                c[1] += bytes;
                held[block] = true;
            }
            Pinned::Lately => c[2] += bytes,
            Pinned::Idle => c[3] += bytes,
        }
    }
    for (b, &l) in live.iter().enumerate() {
        if sparse(b) && !held[b] {
            c[4] += 1;
            c[5] += size - l;
        }
    }
    c
}

/// The last census of the sparse blocks of textures ([`census_of`]), and
/// the milliseconds its walk took: for the policy's line (`crate::vram`).
#[cfg(windows)]
pub(crate) static BLOCK_CENSUS: [std::sync::atomic::AtomicU64; 7] = [const { std::sync::atomic::AtomicU64::new(0) }; 7];

/// Every five seconds, on the sweep's thread (`VICTORY_VRAM_LEDGER`, on):
/// what keeps the textures of the blocks under half full in them. In session
/// play-20261127-165235 those blocks held 2,300 MB of holes, and the drain
/// over the policy's line gave no block back in five minutes: whether their
/// textures are held by slots (only moving them would empty the blocks) or
/// merely used lately is what this tells.
/// Bytes of evicted host textures currently sitting in `host::retire` waiting
/// for in-flight GPU work to finish before dropping. Subtracted alongside
/// `pool.pending` in `vram::plan` so consecutive sweeps do not panic-evict
/// 10x the overshoot before prior retirements land.
#[cfg(windows)]
static RETIRED_TEXTURE_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(windows)]
fn block_census() {
    use std::sync::atomic::Ordering::Relaxed;
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = crate::host::now_ms();
    let last = LAST.load(Relaxed);
    if !crate::ledger::on() || now < last + 15_000 || LAST.compare_exchange(last, now, Relaxed, Relaxed).is_err() {
        return;
    }
    let began = std::time::Instant::now();
    let live = crate::pool::live_by_block();
    let size = crate::pool::block_bytes();
    let mut seen: Vec<(usize, u64, Pinned)> = Vec::new();
    each_texture(|at| {
        // SAFETY: as in `let_go_idle`.
        let r = unsafe { &*(at as *const Resource) };
        if !fills(&r.desc) {
            return true;
        }
        let Ok(made) = r.host.made.try_lock() else { return true };
        let Some((host, _)) = made.as_ref() else { return true };
        let Some(block) = host.block else { return true };
        if !live.get(block).is_some_and(|&l| l > 0 && l < size / 2) {
            return true;
        }
        let pinned = if std::sync::Arc::strong_count(host) > 1
            || crate::host::references(&host.texture) > 1
            || crate::texture::host_wrote(at)
        {
            Pinned::Held
        } else if crate::host::long_ago(r.host.used.load(Relaxed), 1000, 4) {
            Pinned::Idle
        } else {
            Pinned::Lately
        };
        seen.push((block, host.bytes, pinned));
        true
    });
    let c = census_of(&seen, &live, size);
    for (slot, v) in BLOCK_CENSUS.iter().zip(c.into_iter().chain([began.elapsed().as_millis() as u64])) {
        slot.store(v, Relaxed);
    }
}

/// Moves the copies of whole sparse blocks into fuller ones
/// (`crate::vram::repack_order`, `VICTORY_POOL_REPACK`), at most a block's
/// bytes every half second: each such copy is replaced as one with more
/// levels is ([`want_level`]), and its slots are made due
/// (`descriptor::host::remapped`) so the texture pass makes the new one,
/// fills it (from the old one on the card where title memory holds what it
/// was filled from) and shows it once that has run. Copies the slots of a
/// draw read through a table are made anew by that draw's list.
#[cfg(windows)]
fn repack_sparse(budget: u64, used: u64, sparse_holes: u64, block: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = crate::host::now_ms();
    let last = LAST.load(Relaxed);
    if !crate::vram::repack_on()
        || block == 0
        || now < last + 500
        || u128::from(used) * 100 < u128::from(budget) * 80
        || sparse_holes < 4 * block
        || LAST.compare_exchange(last, now, Relaxed, Relaxed).is_err()
    {
        return;
    }
    let live = crate::pool::live_by_block();
    let mut copies: Vec<crate::vram::Movable> = Vec::new();
    each_texture(|at| {
        // SAFETY: as in `let_go_idle` (the table's lock is held).
        let r = unsafe { &*(at as *const Resource) };
        if !fills(&r.desc) {
            return true;
        }
        let Ok(made) = r.host.made.try_lock() else { return true };
        let Some((host, _)) = made.as_ref() else { return true };
        let Some(b) = host.block else { return true };
        if !live.get(b).is_some_and(|&l| l > 0 && l < block / 2) {
            return true;
        }
        let movable = r.host.placed.load(Relaxed)
            && host.tiled.is_none()
            && !crate::texture::host_wrote(at)
            && host.prefill.lock().is_ok_and(|p| p.is_none());
        copies.push(crate::vram::Movable { at, block: b, bytes: host.bytes, movable });
        true
    });
    let (chosen, emptied) = crate::vram::repack_order(&copies, &live, block, budget, used, sparse_holes, block);
    let mut moved = 0u64;
    let mut due: Vec<(u64, u64)> = Vec::new();
    // (Those still there: the table was let go since, `table_parts`.)
    in_parts_of(&TEXTURES, &TEXTURES_WANTED, table_parts(), &chosen, |&at| at, |&at| {
        // SAFETY: as above.
        let r = unsafe { &*(at as *const Resource) };
        // (Not one whose memory is another target's: its copy comes from
        // that target, `alias_of`.)
        if alias_of(at as This).is_some() {
            return true;
        }
        let mut made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
        let Some(old) = made.take() else { return true };
        moved += old.0.bytes;
        // Under the lock, as in `want_level`.
        crate::texture::unstage(at as This);
        r.host.grown.store(true, Relaxed);
        *r.host.replaced.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::sync::Arc::downgrade(&old.0));
        REPLACED.lock().unwrap_or_else(|e| e.into_inner()).push((crate::host::moment(), old));
        drop(made);
        due.push((r.data() as u64, footprint(&r.desc).map_or(1, |f| f.size)));
        crate::vram::REPACKED[0].fetch_add(1, Relaxed);
        true
    });
    crate::vram::REPACKED[1].fetch_add(moved, Relaxed);
    crate::vram::REPACKED[2].fetch_add(emptied, Relaxed);
    for (at, len) in due {
        crate::descriptor::host::remapped(at as usize, len as usize);
    }
}

impl ResourceDesc {
    /// The description's words, as a view the title placed has them
    /// ([`placed_bytes_from`]).
    #[cfg(windows)]
    fn words(&self) -> [u32; 14] {
        // SAFETY: 56 bytes of plain data (the assertion above), read as words.
        unsafe { std::ptr::from_ref(self).cast::<[u32; 14]>().read_unaligned() }
    }
}

/// What the title has of the memory host copy `host` of placed texture `r`
/// was filled from ([`crate::vram::backing`]): the levels the copy holds.
/// [`Backing::Held`](crate::vram::Backing) for textures that are not placed.
#[cfg(windows)]
fn title_backing(r: &Resource, host: &HostTexture) -> crate::vram::Backing {
    use std::sync::atomic::Ordering::Relaxed;
    if !r.host.placed.load(Relaxed) || host.tiled.is_some() {
        return crate::vram::Backing::Held;
    }
    let Some(bytes) = placed_bytes_from(&r.desc.words(), host.base) else {
        return crate::vram::Backing::Held;
    };
    let at = r.data();
    let mapped = crate::texture::mapped_bytes(at.cast_const(), bytes as usize);
    let (_, changed) = crate::soft::texture_pages(at as usize, bytes as usize);
    crate::vram::backing(bytes, mapped, changed, r.host.used.load(Relaxed) >> 32)
}

/// Tests: the host copy `this` has now, by its address, if it has one.
#[cfg(all(test, windows))]
pub(crate) fn host_copy_if_made(this: This) -> Option<usize> {
    use windows::core::Interface;
    let made = resource(this).host.made.lock().unwrap_or_else(|e| e.into_inner());
    made.as_ref().map(|(host, _)| host.texture.as_raw() as usize)
}

/// The levels of `host`, the copy of placed texture `r`, that the title let
/// go of: the first level it still views in a slot shaders pick by index,
/// if that is later than the copy's first and the memory of the copy's first
/// level is not all mapped any more; and the bytes a copy without them
/// takes. `None`: none, or not such a copy.
///
/// Both signs: a view of later levels alone is not the title letting go of
/// the larger ones (a slot elsewhere may view them), nor is memory unmapped
/// for a moment while the title moves it.
#[cfg(windows)]
fn title_excess(r: &Resource, host: &HostTexture) -> Option<(u32, u64)> {
    let first = crate::descriptor::host::first_viewed(r.data() as u64).filter(|&first| first > host.base)?;
    let base = base_from(&r.desc, first);
    if base <= host.base {
        return None;
    }
    let bytes = placed_bytes_from(&r.desc.words(), host.base)?;
    let mapped = crate::texture::mapped_bytes(r.data().cast_const(), bytes as usize);
    let rest = placed_bytes_from(&r.desc.words(), base)?;
    if mapped >= bytes || mapped < rest {
        return None;
    }
    footprint(&r.desc.from_level(base)).map(|f| (base, f.size))
}

/// Over the policy's line, makes copies that slots hold again without the
/// levels the title let go of ([`title_excess`], `crate::vram::shrink_order`):
/// at most `most` bytes given back and a block's bytes made each half second,
/// replaced as a copy with more levels is ([`want_level`]), and the slots
/// show the old one until the new one has been filled (a slot's descriptor
/// and what it keeps are not touched here: the slot is only looked at again,
/// [`crate::descriptor::host::remapped`]). The textures are looked at in
/// turns, for two milliseconds a look (on the sweep's thread), in parts
/// ([`look_at`]); and a copy is made again only when two
/// looks a second or more apart find the same ([`crate::vram::settled`]): a
/// texture the title moves has its old place unmapped in part for a frame or
/// two while a slot may still name it, and one let go for a moment comes back.
#[cfg(windows)]
pub(crate) fn shrink_held(most: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    static SEEN: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<usize, (u32, u64)>>> =
        std::sync::LazyLock::new(Default::default);
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static FROM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let now = crate::host::now_ms();
    let last = LAST.load(Relaxed);
    if now < last + 500 || LAST.compare_exchange(last, now, Relaxed, Relaxed).is_err() {
        return;
    }
    let mut found: Vec<(crate::vram::Excess, u32)> = Vec::new();
    look_at(&FROM, 2_000, |at| {
        // SAFETY: as in `let_go_idle` (the table's lock is held).
        let r = unsafe { &*(at as *const Resource) };
        if r.host.used.load(Relaxed) == 0 || !fills(&r.desc) || !r.host.placed.load(Relaxed) {
            return;
        }
        let Ok(made) = r.host.made.try_lock() else { return };
        let Some((host, _)) = made.as_ref() else { return };
        // (Too small to be worth it, made level by level, or not from title
        // memory alone.)
        if host.bytes < 64 << 10
            || host.tiled.is_some()
            || crate::texture::host_wrote(at)
            || host.prefill.lock().is_ok_and(|p| p.is_some())
            || host.prefilled.load(Relaxed) > 0
        {
            return;
        }
        if let Some((base, without)) = title_excess(r, host) {
            found.push((crate::vram::Excess { at, bytes: host.bytes, without }, base));
        }
    });
    let copies: Vec<crate::vram::Excess> = {
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        crate::vram::settled(&mut seen, &found, now)
    };
    let mut due: Vec<(u64, u64)> = Vec::new();
    let chosen = crate::vram::shrink_order(&copies, most, crate::pool::block_bytes());
    // (Those still there: the table was let go since.)
    in_parts_of(&TEXTURES, &TEXTURES_WANTED, table_parts(), &chosen, |&at| at, |&at| {
        // SAFETY: as above.
        let r = unsafe { &*(at as *const Resource) };
        if alias_of(at as This).is_some() {
            return true;
        }
        let mut made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
        let Some((base, without)) = made.as_ref().and_then(|(host, _)| title_excess(r, host)) else { return true };
        let Some(old) = made.take() else { return true };
        crate::vram::SHRUNK[0].fetch_add(1, Relaxed);
        crate::vram::SHRUNK[1].fetch_add(old.0.bytes.saturating_sub(without), Relaxed);
        // Under the lock, as in `want_level`.
        crate::texture::unstage(at as This);
        r.host.wanted.store(base, Relaxed);
        r.host.grown.store(true, Relaxed);
        *r.host.replaced.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::sync::Arc::downgrade(&old.0));
        REPLACED.lock().unwrap_or_else(|e| e.into_inner()).push((crate::host::moment(), old));
        drop(made);
        due.push((r.data() as u64, footprint(&r.desc).map_or(1, |f| f.size)));
        true
    });
    for (at, len) in due {
        crate::descriptor::host::remapped(at as usize, len as usize);
    }
}

/// Runs `each` on the textures of the table from `from` on, in parts
/// ([`in_parts`]), until all have been looked at or `us` microseconds have
/// passed: where the next call begins is left in `from`. True: all have been,
/// the next call begins anew. (An address is followed only while the table is
/// held that it was found in: a texture leaves it before it is freed.)
#[cfg(windows)]
fn look_at(from: &std::sync::atomic::AtomicUsize, us: u128, mut each: impl FnMut(usize)) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    let began = std::time::Instant::now();
    let (mut n, mut next) = (0u64, 0);
    in_parts(&TEXTURES, &TEXTURES_WANTED, table_parts(), from.load(Relaxed), usize::MAX, |at| {
        n += 1;
        if n % 16 == 0 && began.elapsed().as_micros() > us {
            next = at;
            return false;
        }
        each(at);
        true
    });
    from.store(next, Relaxed);
    next == 0
}

/// Diagnostics: what the host copies of placed textures hold that the title
/// does not have any more, by what it is and whether a slot or a list holds
/// the copy (`VICTORY_VRAM_TITLE_CENSUS=1`; off): the
/// worth of following the title's frees (`crate::vram::title_frees`). The
/// textures are looked at in turns, for two milliseconds a sweep; a line
/// is said each time all have been.
#[cfg(all(windows, feature = "diagnostics"))]
fn title_census() {
    use crate::vram::Backing;
    use std::sync::atomic::Ordering::Relaxed;
    #[derive(Default)]
    struct Census {
        began: u64,
        /// Copies and their bytes; of them held by a slot or a list.
        all: [u64; 4],
        /// By [`Backing`]: copies, bytes, bytes of those held.
        backing: [[u64; 3]; 4],
        /// Levels above what the title views and has mapped: copies, bytes of
        /// those levels, bytes of those of copies held.
        excess: [u64; 3],
        /// Levels above what any slot views, mapped or not: the same.
        unviewed: [u64; 3],
        /// Copies no slot shaders pick by index views, and their bytes.
        nowhere: [u64; 2],
    }
    static CENSUS: std::sync::Mutex<Option<Census>> = std::sync::Mutex::new(None);
    static FROM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = crate::ab::pick("VICTORY_VRAM_TITLE_CENSUS")
        .unwrap_or_else(|| *ON.get_or_init(|| crate::switch::on("VICTORY_VRAM_TITLE_CENSUS")));
    if !on {
        return;
    }
    let mut guard = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    let c = guard.get_or_insert_with(|| Census { began: crate::host::now_ms(), ..Census::default() });
    let whole = look_at(&FROM, 2_000, |at| {
        // SAFETY: as in `let_go_idle` (the table's lock is held).
        let r = unsafe { &*(at as *const Resource) };
        if r.host.used.load(Relaxed) == 0 || !fills(&r.desc) || !r.host.placed.load(Relaxed) {
            return;
        }
        let Ok(made) = r.host.made.try_lock() else { return };
        let Some((host, _)) = made.as_ref() else { return };
        let held = std::sync::Arc::strong_count(host) > 1 || crate::host::references(&host.texture) > 1;
        let of_held = |bytes: u64| if held { bytes } else { 0 };
        for (sum, add) in c.all.iter_mut().zip([1, host.bytes, u64::from(held), of_held(host.bytes)]) {
            *sum += add;
        }
        let backing = title_backing(r, host);
        for (sum, add) in c.backing[backing as usize].iter_mut().zip([1, host.bytes, of_held(host.bytes)]) {
            *sum += add;
        }
        match crate::descriptor::host::first_viewed(r.data() as u64) {
            None => {
                c.nowhere[0] += 1;
                c.nowhere[1] += host.bytes;
            }
            Some(first) if first > host.base => {
                let without = footprint(&r.desc.from_level(base_from(&r.desc, first))).map_or(host.bytes, |f| f.size);
                let over = host.bytes.saturating_sub(without);
                if over > 0 {
                    for (sum, add) in c.unviewed.iter_mut().zip([1, over, of_held(over)]) {
                        *sum += add;
                    }
                }
                if let Some((_, without)) = title_excess(r, host).filter(|_| backing != Backing::Gone) {
                    let over = host.bytes.saturating_sub(without);
                    for (sum, add) in c.excess.iter_mut().zip([1, over, of_held(over)]) {
                        *sum += add;
                    }
                }
            }
            Some(_) => {}
        }
    });
    if !whole {
        return;
    }
    let Some(c) = guard.take() else { return };
    let mb = |b: u64| b >> 20;
    let part = |b: Backing| {
        let [n, bytes, held] = c.backing[b as usize];
        format!("{n} {} MB ({} MB of it held by a slot or a list)", mb(bytes), mb(held))
    };
    let shrunk = crate::vram::SHRUNK.each_ref().map(|s| s.load(Relaxed));
    let let_go = crate::vram::LET_GO_AS.each_ref().map(|s| s.each_ref().map(|v| v.load(Relaxed)));
    tracing::info!(
        "copies of placed textures against what the title has (VICTORY_VRAM_TITLE_CENSUS; looked at over {} s): {} copies {} MB, {} of them {} MB held by a slot or a list;          their memory not mapped any more: {}; mapped, changed since last used: {}; the largest levels not mapped: {}; all there: {};          levels above what slots view and the title has mapped: in {} copies {} MB ({} MB of it in copies held); above what slots view, mapped or not: in {} copies {} MB ({} MB held);          viewed by no slot shaders pick by index: {} copies {} MB;          let go since the start (VICTORY_VRAM_TITLE_FREES={}): gone {} {} MB, changed {} {} MB, partly there {} {} MB, all there {} {} MB; made again without the levels the title let go of: {} copies, {} MB given back",
        crate::host::now_ms().saturating_sub(c.began) / 1000,
        c.all[0],
        mb(c.all[1]),
        c.all[2],
        mb(c.all[3]),
        part(Backing::Gone),
        part(Backing::Changed),
        part(Backing::Partly),
        part(Backing::Held),
        c.excess[0],
        mb(c.excess[1]),
        mb(c.excess[2]),
        c.unviewed[0],
        mb(c.unviewed[1]),
        mb(c.unviewed[2]),
        c.nowhere[0],
        mb(c.nowhere[1]),
        u8::from(crate::vram::title_frees()),
        let_go[0][0],
        mb(let_go[0][1]),
        let_go[1][0],
        mb(let_go[1][1]),
        let_go[2][0],
        mb(let_go[2][1]),
        let_go[3][0],
        mb(let_go[3][1]),
        shrunk[0],
        mb(shrunk[1]),
    );
}

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// Lets go of the host copies of textures the title fills that nothing
/// names any more: placed textures were never released (one host texture
/// per address and description ever viewed: 18,639 of them, 2.5 GB, after
/// nine minutes of run 24), nor those of texture objects before the title
/// released them. A host copy goes when
/// - the title fills the texture ([`fills`]) and the host never copied
///   into it: its contents are in title memory;
/// - only the resource holds it: no list not yet reset names it (a list
///   holds the copies of the textures it uses, `HostList::transition`);
/// - only the host copy holds the host texture: no descriptor slot views
///   it (a slot keeps what it views, `HostHeap::kept`), so no shader can
///   read it through a slot made earlier, by a table or by an index;
/// - nothing asked for it for `IDLE_MS` and `IDLE_FRAMES` frames.
///
/// The next use makes the host copy anew and uploads the title's memory
/// again (its staging state goes with it). The title resource stays: its
/// address is what views and lists name.
/// shortcut: [`host_resource`] hands out the host texture without holding
/// it; a thread that asked for it and has not yet recorded its use (which
/// makes the list or the slot hold it) is protected by that idle time alone.
/// Every caller uses it at once, within the title's call.
/// Called before a submission starts, by the thread that submits.
/// `VICTORY_TEXTURE_SWEEP=0` lets nothing go.
#[cfg(windows)]
pub(crate) fn let_go_idle() {
    use std::sync::atomic::Ordering::Relaxed;
    const IDLE_FRAMES: u64 = 4;
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("VICTORY_TEXTURE_SWEEP").is_none_or(|v| v != "0")) {
        return;
    }
    // Copies replaced by ones with more levels, as any let go.
    {
        let mut replaced = REPLACED.lock().unwrap_or_else(|e| e.into_inner());
        let (gone, keep): (Vec<_>, Vec<_>) =
            replaced.drain(..).partition(|(at, _)| crate::host::long_ago(*at, 1000, IDLE_FRAMES));
        *replaced = keep;
        drop(replaced);
        for (_, made) in gone {
            crate::host::retire(made);
        }
    }
<<<<<<< HEAD
    block_census();
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    let memory = crate::host::host().and_then(|h| h.video_memory());
    static KEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let keep = *KEEP
        .get_or_init(|| !matches!(std::env::var("VICTORY_TEXTURE_KEEP").as_deref(), Ok("0") | Ok("1")));
<<<<<<< HEAD
    // (`VICTORY_VRAM_POLICY`: by the line under the budget as it is now,
    // `crate::vram::plan`; over it in `crate::vram::drain_order`.)
    // (`VICTORY_POOL_EVACUATE=1`: under the line, sparse blocks emptied of
    // what nothing holds, `crate::vram::evacuation`.)
    let (idle_ms, most, drain, empties_only) = match memory {
        Some([budget, used, ..]) if keep && crate::vram::on() => {
            let pool = crate::pool::usage();
            let kept = crate::shadow::card_room_kept() + targets_room_kept();
            let percent = crate::vram::target_percent();
            let pending = pool.pending.saturating_add(RETIRED_TEXTURE_BYTES.load(Relaxed));
            let mut plan = crate::vram::plan(budget, used, pool.usable, kept, pending, percent);
            if !plan.drain
                && crate::vram::evacuate_on()
                && let Some(evacuate) = crate::vram::evacuation(budget, used, pool.sparse_holes, pool.block, percent)
            {
                plan = evacuate;
            }
            // (`VICTORY_POOL_REPACK`: the copies of sparse blocks that a slot
            // or a list holds are moved into fuller ones, `repack_sparse`.)
            repack_sparse(budget, used, pool.sparse_holes, pool.block);
            // (`VICTORY_EVICT_FOR_ROOM`: and what textures held back for want
            // of room asked for, `crate::vram::urgent`.)
            let wanted = crate::vram::take_wanted();
            if wanted > 0 {
                crate::vram::URGENT[0].fetch_add(1, Relaxed);
                crate::vram::URGENT[1].fetch_add(wanted, Relaxed);
                plan = crate::vram::urgent(plan, wanted);
            }
            (plan.idle_ms, plan.most, plan.drain, plan.empties_only)
        }
=======
    let (idle_ms, most) = match memory {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        Some([budget, used, ..]) if keep => {
            let used = used.saturating_sub(crate::pool::texture_room())
                + crate::shadow::card_room_kept()
                + targets_room_kept();
<<<<<<< HEAD
            let (idle_ms, most) = crate::host::vram_keep(budget, used);
            (idle_ms, most, false, false)
        }
        _ => (crate::host::vram_idle_ms(memory), u64::MAX, false, false),
    };
    // Under the commit lines (`crate::commit`): the card's memory counts
    // against the PC's commit too, so whatever room the card has, every
    // copy idle for 30 s goes (under the low line) or for 3 s (under the
    // floor), instead of ten minutes' keeping. (Over the policy's line its
    // own order stands.)
    let (idle_ms, most) = if crate::commit::low() && !drain {
        (crate::commit::card_idle_ms(idle_ms), u64::MAX)
    } else {
        (idle_ms, most)
    };
    // For the trail (`crate::host::trail`): how many went, their bytes,
    // and the first one; `given`: what they gave back as the limit counts.
    let (mut went, mut bytes, mut given, mut first) = (0u64, 0u64, 0u64, None);
    // (A walk that is not in parts holds the table for all of it; what is
    // chosen and sorted between the two walks holds nothing.)
    let parts = table_parts();
    // With a limit, the longest idle first; over the policy's line, in its
    // order, with what each gives back.
    let title = drain && crate::vram::title_frees();
    #[cfg(feature = "diagnostics")]
    title_census();
    if title && !empties_only {
        shrink_held(most);
    }
    let mut by_age: Vec<(usize, Option<u64>)> = Vec::new();
    let mut as_backed: std::collections::HashMap<usize, crate::vram::Backing> = std::collections::HashMap::new();
    if most != u64::MAX && most > 0 {
        let mut idle: Vec<crate::vram::Candidate> = Vec::new();
        // Those to ask about, of `idle`.
        let mut ask_of: Vec<(usize, usize)> = Vec::new();
        let now = crate::host::moment() & 0xffff_ffff;
        in_parts(&TEXTURES, &TEXTURES_WANTED, parts, 0, usize::MAX, |at| {
=======
            crate::host::vram_keep_below(budget, used, room_line(budget))
        }
        _ => (crate::host::vram_idle_ms(memory), u64::MAX),
    };
    // For the trail (`crate::host::trail`): how many went, their bytes,
    // and the first one.
    let (mut went, mut bytes, mut first) = (0u64, 0u64, None);
    let all = textures();
    // With a limit, the longest idle first.
    let mut by_age: Vec<(u64, usize)> = Vec::new();
    if most != u64::MAX {
        for &at in all.iter() {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
            // SAFETY: as below.
            let r = unsafe { &*(at as *const Resource) };
            let used = r.host.used.load(Relaxed);
            if used != 0 && fills(&r.desc) && crate::host::long_ago(used, idle_ms, IDLE_FRAMES) {
<<<<<<< HEAD
                let (block, bytes, backing) = if drain {
                    match r.host.made.try_lock().ok().as_deref().and_then(Option::as_ref) {
                        // (Evacuating, one a slot or a list holds is no
                        // candidate: its block would not empty.)
                        Some((host, _))
                            if empties_only
                                && (std::sync::Arc::strong_count(host) > 1
                                    || crate::host::references(&host.texture) > 1
                                    || crate::texture::host_wrote(at)) =>
                        {
                            return true;
                        }
                        // (One a slot or a list holds is not let go: not
                        // asked about. It stays a candidate, as before.)
                        Some((host, _)) => {
                            let ask = title
                                && !empties_only
                                && std::sync::Arc::strong_count(host) == 1
                                && crate::host::references(&host.texture) == 1;
                            if ask {
                                ask_of.push((idle.len(), at));
                            }
                            (host.block, host.bytes, crate::vram::Backing::Held)
                        }
                        None => return true,
                    }
                } else {
                    (None, 0, crate::vram::Backing::Held)
                };
                let unused = now.saturating_sub(used & 0xffff_ffff);
                idle.push(crate::vram::Candidate { at, block, bytes, idle: unused, backing });
            }
            true
        });
        // What the title has of each is asked for at most so long (the sweep
        // runs on the submitting thread); those past it count as held.
        const ASK_US: u128 = 3_000;
        let asking = std::time::Instant::now();
        let mut backed: Vec<(usize, crate::vram::Backing)> = Vec::new();
        in_parts_of(&TEXTURES, &TEXTURES_WANTED, parts, &ask_of, |&(_, at)| at, |&(i, at)| {
            // SAFETY: as below.
            let r = unsafe { &*(at as *const Resource) };
            if let Some((host, _)) = r.host.made.try_lock().ok().as_deref().and_then(Option::as_ref) {
                backed.push((i, title_backing(r, host)));
            }
            backed.len() % 16 != 15 || asking.elapsed().as_micros() < ASK_US
        });
        for (i, backing) in backed {
            idle[i].backing = backing;
        }
        if drain {
            let live = crate::pool::live_by_block();
            as_backed = idle.iter().filter(|_| title).map(|c| (c.at, c.backing)).collect();
            by_age = crate::vram::drain_order(&idle, &live, crate::pool::block_bytes(), empties_only, title)
                .into_iter()
                .map(|(at, gives)| (at, Some(gives)))
                .collect();
        } else {
            idle.sort_unstable_by_key(|c| (std::cmp::Reverse(c.idle), c.at));
            by_age = idle.into_iter().map(|c| (c.at, None)).collect();
        }
=======
                by_age.push((used & 0xffff_ffff, at));
            }
        }
        by_age.sort_unstable();
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    }
    // Without one, while textures are kept for minutes, a part of them at
    // each look, the next one at the next: a play has over 100,000
    // (`VICTORY_TEXTURE_SWEEP=whole`: all each time, as before).
    const PART: usize = 8192;
    static FROM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static WHOLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let whole = *WHOLE.get_or_init(|| std::env::var_os("VICTORY_TEXTURE_SWEEP").is_some_and(|v| v == "whole"));
    let part = if most != u64::MAX {
        0
    } else if whole || idle_ms < 60_000 {
        usize::MAX
    } else {
        PART
    };
    let from = if part == PART { FROM.load(Relaxed) } else { 0 };
    let mut looked = 0;
    let began = std::time::Instant::now();
<<<<<<< HEAD
    let max_evict_per_tick: u64 = if drain { 4096 } else { 1024 };
    let max_sweep_us: u128 = if drain { 10_000 } else { 4_000 };
    let mut look = |at: usize, gives: Option<u64>| {
        if given >= most || went >= max_evict_per_tick || (went > 0 && looked & 31 == 0 && began.elapsed().as_micros() >= max_sweep_us) {
            return false;
=======
    for at in all.range(from..).take(part).copied().chain(by_age.iter().map(|&(_, at)| at)) {
        if bytes >= most {
            break;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
        looked += 1;
        if part == PART {
            FROM.store(if looked == PART { at + 1 } else { 0 }, Relaxed);
        }
        // SAFETY: a texture leaves the table before it is freed, under the
        // lock held here (`Drop for Resource`).
        let r = unsafe { &*(at as *const Resource) };
        // (Without its lock first: most were used lately or have none.)
        let used = r.host.used.load(Relaxed);
        if used == 0 || !fills(&r.desc) || !crate::host::long_ago(used, idle_ms, IDLE_FRAMES) || crate::texture::host_wrote(at) {
<<<<<<< HEAD
            return true;
=======
            continue;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
        let gone = {
            let mut made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
            let idle = made.as_ref().is_some_and(|(host, _)| {
                crate::host::long_ago(r.host.used.load(Relaxed), idle_ms, IDLE_FRAMES)
                    && std::sync::Arc::strong_count(host) == 1
                    && crate::host::references(&host.texture) == 1
            });
            if idle {
                // Under the lock: the next use must not find the staging
                // state of the texture let go (it says "uploaded").
                crate::texture::unstage(at as This);
                r.host.wanted.store(u32::MAX, Relaxed);
<<<<<<< HEAD
=======
                // Not used since: the looks pass it by (`used == 0`) until
                // a use makes its copy again. Kept, it stayed idle and every
                // look over the line sorted and locked it, finding nothing
                // to let go: a look cost 3 ms after a minute and 14 ms after
                // 30 (issue #12). The next use stamps it under this lock.
                r.host.used.store(0, Relaxed);
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
                made.take()
            } else {
                None
            }
        };
        if let Some((host, _)) = gone {
            r.host.gone.store(true, Relaxed);
<<<<<<< HEAD
            #[cfg(feature = "diagnostics")]
            crate::late::let_go(at, host.base);
            KINDS[2].fetch_add(1, Relaxed);
            KINDS[3].fetch_add(host.bytes, Relaxed);
            if let Some(&backing) = as_backed.get(&at) {
                crate::vram::LET_GO_AS[backing as usize][0].fetch_add(1, Relaxed);
                crate::vram::LET_GO_AS[backing as usize][1].fetch_add(host.bytes, Relaxed);
            }
            went += 1;
            bytes += host.bytes;
            given += gives.unwrap_or(host.bytes);
            if first.is_none() {
                first = Some(at);
            }
            if !host.retired_counted.swap(true, Relaxed) {
                RETIRED_TEXTURE_BYTES.fetch_add(host.bytes, Relaxed);
            }
            crate::host::retire(host);
        }
        true
    };
    if part > 0 {
        in_parts(&TEXTURES, &TEXTURES_WANTED, parts, from, part, |at| look(at, None));
    }
    in_parts_of(&TEXTURES, &TEXTURES_WANTED, parts, &by_age, |c| c.0, |&(at, gives)| look(at, gives));
    SWEPT_US[0].fetch_add(1, Relaxed);
    SWEPT_US[1].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    SWEPT_US[2].fetch_max(began.elapsed().as_micros() as u64, Relaxed);
    if went > 0 && empties_only {
        crate::vram::EVACUATED[0].fetch_add(went, Relaxed);
        crate::vram::EVACUATED[1].fetch_add(bytes, Relaxed);
    }
    if went > 0 {
        crate::vram::let_go(went, bytes, drain && !empties_only);
=======
            KINDS[2].fetch_add(1, Relaxed);
            KINDS[3].fetch_add(host.bytes, Relaxed);
            went += 1;
            bytes += host.bytes;
            if first.is_none() {
                first = Some(at);
            }
            crate::host::retire(host);
        }
    }
    // The table of textures is let go first: `slot_evict` takes it itself,
    // and a lock taken twice by one thread waits for ever (upstream's patch
    // 07: the hang of every run with `VICTORY_SLOT_EVICT=1` as soon as the
    // card passed its line).
    drop(all);
    SWEPT_US[0].fetch_add(1, Relaxed);
    SWEPT_US[1].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    SWEPT_US[2].fetch_max(began.elapsed().as_micros() as u64, Relaxed);
    // Memory stack by skornuta (skornuta/victory-memory-stack 57fb136,
    // GPL-3.0): `VICTORY_SLOT_EVICT=1`; without it, nothing.
    slot_evict(memory, idle_ms, IDLE_FRAMES);
    if went > 0 {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        crate::host::trail(|| {
            format!(
                "sweep: {went} host copies of textures the title fills let go ({} KiB), each held by its title texture alone (no list, no slot); the first: title texture {:#x}",
                bytes >> 10,
                first.unwrap_or(0)
            )
        });
    }
}

<<<<<<< HEAD
=======
// Slot eviction: memory stack by skornuta (skornuta/victory-memory-stack 57fb136, GPL-3.0),
// patches 06 and 07 and the slot eviction of their base.

/// Counts of [`slot_evict`]: textures let go though slots showed them,
/// their bytes, slots put back to waiting, textures made again since, of
/// them those back within [`FAST_BACK_MS`] (bad victims), the summed
/// tenths of a second they were away, and attempts given up because a draw
/// used the texture meanwhile.
#[cfg(windows)]
pub(crate) static SLOT_EVICT: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];

/// [`slot_evict`] as of its last pass that looked at textures: whether it
/// is evicting (between its two lines, on the way down); of the
/// idle-looking textures (the last, their count), those it kept because a
/// draw's table showed one of their slots within the idle time, and those
/// it may not take because a slot shaders pick by index (or a dynamic one,
/// or one no table showed lately) shows them.
#[cfg(windows)]
pub(crate) static SLOT_STATE: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// A texture back within this time was a bad victim; one that came back
/// is not a victim again for [`PROTECT_MS`].
#[cfg(windows)]
const FAST_BACK_MS: u64 = 2_000;
#[cfg(windows)]
const PROTECT_MS: u64 = 60_000;

/// `VICTORY_SLOT_EVICT=1` (off by default): under pressure, idle host
/// copies of textures the title fills are let go although title slots a
/// draw reads through a table show them. Two lines: eviction starts above
/// `VICTORY_SLOT_EVICT_PERCENT` of the card's budget (85, 50 to 97) and
/// goes on, at most `VICTORY_SLOT_EVICT_MB` (256, 16 to 2048) a sweep,
/// until the card is under `VICTORY_SLOT_EVICT_LOW_PERCENT` (the high one
/// less 10, 40 to the high one less 1). The high one, the low one and the
/// cap in bytes.
#[cfg(windows)]
fn slot_evict_settings() -> Option<(u64, u64, u64)> {
    static S: std::sync::OnceLock<Option<(u64, u64, u64)>> = std::sync::OnceLock::new();
    *S.get_or_init(|| {
        let num = |k: &str| std::env::var(k).ok().and_then(|v| v.trim().parse::<u64>().ok());
        (std::env::var("VICTORY_SLOT_EVICT").is_ok_and(|v| v == "1")).then(|| {
            let high = num("VICTORY_SLOT_EVICT_PERCENT").unwrap_or(85).clamp(50, 97);
            let low = num("VICTORY_SLOT_EVICT_LOW_PERCENT").unwrap_or(high.saturating_sub(10)).clamp(40, high - 1);
            (high, low, num("VICTORY_SLOT_EVICT_MB").unwrap_or(256).clamp(16, 2048) << 20)
        })
    })
}

/// How many bytes over `percent` of `budget` the card's `used` is.
#[cfg_attr(not(windows), allow(dead_code))]
fn excess(budget: u64, used: u64, percent: u64) -> u64 {
    used.saturating_sub(budget / 100 * percent)
}

/// What a [`slot_evict`] pass does, with the card's `used` bytes of
/// `budget`: whether eviction is on from here (`evicting`: it was on after
/// the last pass) and how many bytes to let go now. It starts once the card
/// is over `high` percent, then lets go of the excess over `low` percent,
/// at most `cap` a pass, until it is under `low`, and stops: the card does
/// not sit on one line, freeing and making copies again every second.
#[cfg_attr(not(windows), allow(dead_code))]
fn slot_plan(evicting: bool, budget: u64, used: u64, high: u64, low: u64, cap: u64) -> (bool, u64) {
    if !evicting && used <= budget / 100 * high {
        return (false, 0);
    }
    match excess(budget, used, low) {
        0 => (false, 0),
        need => (true, need.min(cap)),
    }
}

/// The latest frame of `ring` (frame, milliseconds, oldest first) at or
/// before `at_ms`; `None` if the ring does not reach back that far.
#[cfg_attr(not(windows), allow(dead_code))]
fn frame_at(ring: &std::collections::VecDeque<(u64, u64)>, at_ms: u64) -> Option<u64> {
    ring.iter().rev().find(|&&(_, ms)| ms <= at_ms).map(|&(frame, _)| frame)
}

/// The addresses of the oldest of `copies` (address, last use, bytes),
/// sorted, whose bytes first cover `need`.
#[cfg_attr(not(windows), allow(dead_code))]
fn oldest_covering(mut copies: Vec<(usize, u64, u64)>, need: u64) -> Vec<usize> {
    copies.sort_by_key(|&(_, used, _)| used);
    let mut sum = 0u64;
    let mut out: Vec<usize> = copies
        .into_iter()
        .take_while(|&(_, _, bytes)| {
            let more = sum < need;
            sum += bytes;
            more
        })
        .map(|(at, ..)| at)
        .collect();
    out.sort_unstable();
    out
}

/// With [`slot_evict_settings`], under pressure: lets go of idle host
/// copies of textures the title fills that only title slots hold, the ones
/// a draw reads through a table (`crate::descriptor::evictable_slots`).
/// The sweep ([`let_go_idle`]) takes only copies nothing but their title
/// texture holds, and a texture drawn through a table always has a slot
/// that shows it.
///
/// The slots go back to waiting first (null views: nothing reads the
/// resource through them any more; `crate::descriptor::evict_slots`), then
/// the copy is taken under its lock if still idle and held by no list,
/// and retired behind the running submissions; else the slots are made
/// again before the next submission. A list holds a copy by `Arc`
/// (`strong_count`): such a texture is never taken. A draw that reads the
/// texture through a table makes the copy again from title memory, and its
/// slot after the list ([`hosted`], `HostHeap::mirror_after`). A texture
/// any of whose slots a draw's table showed after "idle time ago" is kept:
/// a texture drawn through a table every frame never asks for its host
/// copy again, so its last use says nothing of that, and only its slots'
/// table stamps do. That frame is read from a ring of (frame, time) points
/// kept at most one a second, two minutes of them. A texture that came
/// back is not taken again for [`PROTECT_MS`].
///
/// shortcut: as the sweep's, a thread that took a view of the copy and has
/// not yet recorded its use is protected by the idle time alone.
/// Called by the sweep with the table of textures let go; holds it itself.
#[cfg(windows)]
fn slot_evict(video: Option<[u64; 4]>, idle_ms: u64, frames: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    let (Some((high, low, cap)), Some([budget, used, ..])) = (slot_evict_settings(), video) else {
        return;
    };
    static RING: std::sync::Mutex<std::collections::VecDeque<(u64, u64)>> =
        std::sync::Mutex::new(std::collections::VecDeque::new());
    let now_ms = crate::host::now_ms();
    let frame = crate::frame::current();
    let cutoff = {
        let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
        // (At most a point a second: the sweep runs at every submission.)
        if ring.back().is_none_or(|&(_, ms)| now_ms >= ms + 1000) {
            ring.push_back((frame, now_ms));
        }
        while ring.len() > 120 {
            ring.pop_front();
        }
        frame_at(&ring, now_ms.saturating_sub(idle_ms))
    };
    static EVICTING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let (on, need) = slot_plan(EVICTING.load(Relaxed), budget, used, high, low, cap);
    EVICTING.store(on, Relaxed);
    SLOT_STATE[0].store(u64::from(on), Relaxed);
    if need == 0 {
        return;
    }
    // Not yet a frame `idle_ms` back: nothing is known idle by its slots.
    let Some(cutoff) = cutoff else {
        return;
    };
    // Held to the end: a texture leaves the table before it is freed, under
    // this lock (`Drop for Resource`).
    let all = textures();
    let mut copies = Vec::new();
    let mut raws = std::collections::HashMap::new();
    for &at in all.iter() {
        // SAFETY: as in `let_go_idle`.
        let r = unsafe { &*(at as *const Resource) };
        if !fills(&r.desc) || crate::texture::host_wrote(at) {
            continue;
        }
        let back = r.host.slot_returned.load(Relaxed);
        if back != 0 && !crate::host::long_ago(back, PROTECT_MS, 0) {
            continue;
        }
        let stamp = r.host.used.load(Relaxed);
        if stamp == 0 || !crate::host::long_ago(stamp, idle_ms, frames) {
            continue;
        }
        let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((host, _)) = made.as_ref()
            && std::sync::Arc::strong_count(host) == 1
        {
            copies.push((at, stamp & 0xffff_ffff, host.bytes));
            raws.insert(windows::core::Interface::as_raw(&host.texture) as usize, at);
        }
    }
    if copies.is_empty() {
        return;
    }
    let (slots, kept, blocked) = crate::descriptor::evictable_slots(&raws, frame, cutoff);
    SLOT_STATE[3].store(raws.len() as u64, Relaxed);
    SLOT_STATE[2].store(blocked, Relaxed);
    SLOT_STATE[1].store(kept, Relaxed);
    copies.retain(|&(at, ..)| slots.contains_key(&at));
    let (mut n, mut bytes) = (0u64, 0u64);
    for at in oldest_covering(copies, need) {
        // SAFETY: as above (the table is held).
        let r = unsafe { &*(at as *const Resource) };
        let reset = crate::descriptor::evict_slots(at, &slots[&at]);
        SLOT_EVICT[2].fetch_add(reset, Relaxed);
        let gone = {
            let mut made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
            let idle = made.as_ref().is_some_and(|(host, _)| {
                crate::host::long_ago(r.host.used.load(Relaxed), idle_ms, frames) && std::sync::Arc::strong_count(host) == 1
            });
            if idle {
                // As the sweep lets a copy go (`let_go_idle`).
                crate::texture::unstage(at as This);
                r.host.wanted.store(u32::MAX, Relaxed);
                r.host.used.store(0, Relaxed);
                r.host.slot_evicted.store(crate::host::moment().max(1), Relaxed);
                made.take()
            } else {
                None
            }
        };
        match gone {
            Some((host, _)) => {
                r.host.gone.store(true, Relaxed);
                KINDS[2].fetch_add(1, Relaxed);
                KINDS[3].fetch_add(host.bytes, Relaxed);
                SLOT_EVICT[0].fetch_add(1, Relaxed);
                SLOT_EVICT[1].fetch_add(host.bytes, Relaxed);
                n += 1;
                bytes += host.bytes;
                crate::host::retire(host);
            }
            None => {
                // Used meanwhile: its slots are made again before the next
                // submission.
                SLOT_EVICT[6].fetch_add(1, Relaxed);
                crate::descriptor::texture_made(at);
            }
        }
    }
    drop(all);
    if n > 0 {
        crate::host::trail(|| format!("sweep: {n} host copies let go with their slots under pressure ({} KiB)", bytes >> 10));
    }
}

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// Since the start: looks of [`let_go_idle`], their microseconds, and the
/// longest one's.
#[cfg(windows)]
pub(crate) static SWEPT_US: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// For the memory line: the host copies the sweep never lets go
/// ([`let_go_idle`] takes only copies of textures the title fills that the
/// host never copied into), by what would say they are dead weight. A
/// count and the bytes (twins included) of: the copies the host renders to
/// or writes; of them, those whose title memory is not mapped now (its
/// first page); those nothing has used for 30 seconds and 60 frames and
/// that no list and no slot holds; those that are both; the copies of
/// textures the title fills that the host copied into; and, of the first,
/// the placed ones. Render-target copies grew from 2,319 MB at the world's
/// first frame to 3,075 MB 150 s later in run 197 and never shrank, while
/// 26,517 copies of filled textures were let go to stay under the card's
/// line.
#[cfg(all(windows, feature = "diagnostics"))]
<<<<<<< HEAD
pub(crate) fn targets_census() -> [u64; 14] {
    use std::sync::atomic::Ordering::Relaxed;
    let mut c = [0u64; 14];
    each_texture(|at| {
=======
pub(crate) fn targets_census() -> [u64; 12] {
    use std::sync::atomic::Ordering::Relaxed;
    let mut c = [0u64; 12];
    let all = textures();
    for &at in all.iter() {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        // SAFETY: as in `let_go_idle`.
        let r = unsafe { &*(at as *const Resource) };
        let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
        let Some((host, twin)) = made.as_ref() else {
<<<<<<< HEAD
            return true;
        };
        let copied_into = host.filled && crate::texture::host_wrote(at);
        if host.filled && !copied_into {
            return true;
=======
            continue;
        };
        let copied_into = host.filled && crate::texture::host_wrote(at);
        if host.filled && !copied_into {
            continue;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
        let bytes = host.bytes + twin.as_ref().map_or(0, |t| t.colour.bytes);
        let mut add = |i: usize| {
            c[i] += 1;
            c[i + 1] += bytes;
        };
        if copied_into {
            add(8);
<<<<<<< HEAD
            return true;
=======
            continue;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
        add(0);
        let placed = r.host.placed.load(Relaxed);
        // Its first page: what is there of a texture starts there.
        let unmapped = placed && !crate::texture::committed(r.data().cast_const(), 1);
        let idle = crate::host::long_ago(r.host.used.load(Relaxed), 30_000, 60)
            && std::sync::Arc::strong_count(host) == 1
            && crate::host::references(&host.texture) == 1;
        if unmapped {
            add(2);
        }
        if idle {
            add(4);
        }
        if unmapped && idle {
            add(6);
        }
        if placed {
            add(10);
        }
<<<<<<< HEAD
        // Unused for half a minute, whatever holds it (a slot the title does
        // not write again keeps what it views for good).
        if crate::host::long_ago(r.host.used.load(Relaxed), 30_000, 60) {
            add(12);
        }
        true
    });
=======
    }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    c
}

/// For the memory line: title textures with a host copy the host renders
/// to or writes and those copies' bytes (twins included); title textures
/// without a host copy and the bytes of title memory they are; host copies
/// of textures the title fills and their bytes; of all title textures,
/// the placed ones with a host copy; the bytes of the twins alone (the
/// layer's own: the console has no second texture for a depth texture
/// shaders write); and, of the host copies of placed textures the title
/// fills, the bytes of those whose title memory is not mapped any more and
/// of those a descriptor slot still shows (the card holds a texture the
/// title has given up for as long as a slot shows it). The last two are
/// estimates from every 16th such texture: asking Windows about the memory
/// of all 16,000 takes too long.
#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn census() -> [u64; 10] {
    const EVERY: u64 = 16;
    let mut count = [0u64; 10];
    let mut placed_filled = 0u64;
<<<<<<< HEAD
    each_texture(|at| {
=======
    let all = textures();
    for &at in all.iter() {
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        // SAFETY: as in `let_go_idle`.
        let r = unsafe { &*(at as *const Resource) };
        let made = r.host.made.lock().unwrap_or_else(|e| e.into_inner());
        match made.as_ref() {
            Some((host, twin)) => {
                let kind = if host.filled { 4 } else { 0 };
                count[kind] += 1;
                count[kind + 1] += host.bytes + twin.as_ref().map_or(0, |t| t.colour.bytes);
                count[7] += twin.as_ref().map_or(0, |t| t.colour.bytes);
                let placed = r.host.placed.load(std::sync::atomic::Ordering::Relaxed);
                if placed {
                    count[6] += 1;
                }
                if placed && host.filled {
                    placed_filled += 1;
                    // Its first page: a texture's smallest mips lie there,
                    // and are mapped first and unmapped last.
                    if placed_filled.is_multiple_of(EVERY) && !crate::texture::committed(r.data().cast_const(), 1) {
                        count[8] += host.bytes * EVERY;
                        if crate::host::references(&host.texture) > 1 {
                            count[9] += host.bytes * EVERY;
                        }
                    }
                }
            }
            None => {
                count[2] += 1;
                count[3] += footprint(&r.desc).map_or(0, |f| f.size);
            }
        }
<<<<<<< HEAD
        true
    });
=======
    }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    count
}

/// Host textures alive (the title's and the twins) and the bytes the host
/// gives them, for the memory line.
#[cfg(windows)]
pub(crate) static HOST_TEXTURES: [std::sync::atomic::AtomicU64; 2] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// The bytes the host allocates for `texture`.
#[cfg(windows)]
fn host_bytes(texture: &windows::Win32::Graphics::Direct3D12::ID3D12Resource) -> u64 {
    let Some(host) = crate::host::host() else {
        return 0;
    };
    // SAFETY: plain queries on a live resource and device.
    unsafe {
        let desc = texture.GetDesc();
        host.device.GetResourceAllocationInfo(0, &[desc]).SizeInBytes
    }
}

#[cfg(windows)]
impl HostTexture {
    pub(crate) fn flags(&self) -> u32 {
        self.flags
    }

<<<<<<< HEAD
    /// The bytes the host gives it (0 for one made level by level).
    pub(crate) fn host_bytes(&self) -> u64 {
        self.bytes
    }

    /// An upload of what was read after the asking `read_at` (0: not told)
    /// is in it once submission `after` has run (0: now).
    pub(crate) fn filled_by(&self, read_at: u64, after: u64) {
        use std::sync::atomic::Ordering::SeqCst;
        // (Not told of while the two are changed.)
        self.read_at.store(0, SeqCst);
        self.after.store(after, SeqCst);
        self.read_at.store(read_at, SeqCst);
    }

    /// What it holds was found to be what title memory holds, read after the
    /// asking `asked`.
    pub(crate) fn read_again(&self, asked: u64) {
        use std::sync::atomic::Ordering::SeqCst;
        // (Only if its fill told of itself: one that did not was not whole.)
        let _ = self.read_at.fetch_update(SeqCst, SeqCst, |was| (was != 0 && was < asked).then_some(asked));
    }

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    fn new(texture: windows::Win32::Graphics::Direct3D12::ID3D12Resource, state: u32) -> HostTexture {
        use std::sync::atomic::Ordering::Relaxed;
        let bytes = host_bytes(&texture);
        // SAFETY: a live texture.
<<<<<<< HEAD
        let desc = unsafe { texture.GetDesc() };
        let flags = desc.Flags.0 as u32;
        let block = crate::pool::block_of(&texture);
=======
        let flags = unsafe { texture.GetDesc() }.Flags.0 as u32;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        HOST_TEXTURES[0].fetch_add(1, Relaxed);
        HOST_TEXTURES[1].fetch_add(bytes, Relaxed);
        HostTexture {
            texture,
            state: std::sync::atomic::AtomicU32::new(state),
            bytes,
            filled: false,
            tiled: None,
            base: 0,
            serial: SERIAL.fetch_add(1, Relaxed) + 1,
            grown: Default::default(),
            holds: Default::default(),
<<<<<<< HEAD
            levels: Default::default(),
            ahead: crate::texture::ahead::fresh(),
            prefill: Default::default(),
            prefilled: Default::default(),
            before: Default::default(),
            read_at: Default::default(),
            after: Default::default(),
            flags,
            gpu_written: crate::texture::GpuWritten::of(&desc),
            block,
            retired_counted: std::sync::atomic::AtomicBool::new(false),
=======
            ahead: crate::texture::ahead::fresh(),
            flags,
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
    }

    /// A texture made without memory of its own (`crate::tiles`): counted
    /// as a host texture of no bytes.
    fn new_tiled(
        texture: windows::Win32::Graphics::Direct3D12::ID3D12Resource,
        state: u32,
        tiled: crate::tiles::Tiled,
    ) -> HostTexture {
        HOST_TEXTURES[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // SAFETY: a live texture.
<<<<<<< HEAD
        let desc = unsafe { texture.GetDesc() };
        let flags = desc.Flags.0 as u32;
=======
        let flags = unsafe { texture.GetDesc() }.Flags.0 as u32;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        HostTexture {
            texture,
            state: std::sync::atomic::AtomicU32::new(state),
            bytes: 0,
            filled: false,
            tiled: Some(tiled),
            base: 0,
            serial: SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1,
            grown: Default::default(),
            holds: Default::default(),
<<<<<<< HEAD
            levels: Default::default(),
            ahead: crate::texture::ahead::fresh(),
            prefill: Default::default(),
            prefilled: Default::default(),
            before: Default::default(),
            read_at: Default::default(),
            after: Default::default(),
            flags,
            gpu_written: crate::texture::GpuWritten::of(&desc),
            block: None,
            retired_counted: std::sync::atomic::AtomicBool::new(false),
=======
            ahead: crate::texture::ahead::fresh(),
            flags,
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
    }
}

#[cfg(windows)]
impl Drop for HostTexture {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering::Relaxed;
<<<<<<< HEAD
        if self.retired_counted.load(Relaxed) {
            RETIRED_TEXTURE_BYTES.fetch_sub(self.bytes, Relaxed);
        }
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        HOST_TEXTURES[0].fetch_sub(1, Relaxed);
        HOST_TEXTURES[1].fetch_sub(self.bytes, Relaxed);
        if self.filled {
            KINDS[0].fetch_sub(1, Relaxed);
            KINDS[1].fetch_sub(self.bytes, Relaxed);
        }
    }
}

/// How many textures placed in title memory have a resource of ours
/// (never released), for the memory line.
#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn placed_textures() -> u64 {
<<<<<<< HEAD
    PLACED_TEXTURES.iter().map(|shard| shard.lock().unwrap_or_else(|e| e.into_inner()).len() as u64).sum()
=======
    PLACED_TEXTURES.lock().unwrap_or_else(|e| e.into_inner()).len() as u64
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// Moves the host texture to `wanted` (a host texture state); the host
/// resource and the state it leaves, if that is a change.
#[cfg(windows)]
pub(crate) fn host_transition(this: This, wanted: u32) -> Option<(*mut c_void, u32)> {
    use windows::core::Interface;
<<<<<<< HEAD
    hosted_with(this, true, |(host, _)| {
        let before = host.state.swap(wanted, std::sync::atomic::Ordering::Relaxed);
        (before != wanted).then(|| (host.texture.as_raw(), before))
    })
    .flatten()
=======
    let (host, _) = hosted(this, true)?;
    let before = host
        .state
        .swap(wanted, std::sync::atomic::Ordering::Relaxed);
    (before != wanted).then(|| (host.texture.as_raw(), before))
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// The host GPU's copy of a title resource, if it has one: made now if
/// this is the texture's first use ([`Hosted`]). Asking is a use; what must
/// not count as one asks `host_made`.
#[cfg(windows)]
pub(crate) fn host_resource<'a>(
    this: This,
) -> Option<&'a windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    if this.is_null() {
        return None;
    }
<<<<<<< HEAD
=======
    let (host, _) = hosted(this, true)?;
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    // SAFETY: the resource holds the host copy until the title releases it
    // (lists and slots that name the texture hold it past that), or until
    // `let_go_idle` takes it: only from a texture the title fills, that no
    // list and no slot holds and that nothing asked for in seconds (the
    // asking just made is noted under the same lock).
<<<<<<< HEAD
    hosted_with(this, true, |(host, _)| unsafe { &*std::ptr::from_ref(&host.texture) })
=======
    Some(unsafe { &*std::ptr::from_ref(&host.texture) })
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// Whether `this` is a valid title resource created by this runtime.
#[cfg(windows)]
pub(crate) fn is_resource(this: This) -> bool {
    let mut table = [0; size_of::<usize>()];
    crate::host::read_into(this.cast(), &mut table)
        && usize::from_ne_bytes(table) == RESOURCE_FUNCTIONS.0.as_ptr() as usize
}

/// A title texture's host copy, shared, for a list to hold.
#[cfg(windows)]
pub(crate) fn host_copy(this: This) -> Option<std::sync::Arc<HostTexture>> {
<<<<<<< HEAD
    // (Its twin's count is not touched: `hosted` took and let go of it.)
    host_copy_with(this, std::sync::Arc::clone)
}

/// [`host_copy`], with `f` given the copy under the resource's lock instead
/// of a new reference to it ([`hosted_with`]).
#[cfg(windows)]
pub(crate) fn host_copy_with<T>(this: This, f: impl FnOnce(&std::sync::Arc<HostTexture>) -> T) -> Option<T> {
    if this.is_null() {
        return None;
    }
    hosted_with(this, true, |(host, _)| f(host))
=======
    if this.is_null() {
        return None;
    }
    hosted(this, true).map(|made| made.0)
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// A title texture's host copy if it is made; not made here.
#[cfg(windows)]
pub(crate) fn made_copy(this: This) -> Option<std::sync::Arc<HostTexture>> {
    if this.is_null() {
        return None;
    }
    hosted(this, false).map(|made| made.0)
}

/// A host texture like the title's: same description, in GPU memory,
/// without the console's layout and flags.
#[cfg(windows)]
fn host_texture(
    desc: &ResourceDesc,
    state: u32,
    clear: *const c_void,
) -> Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    host_texture_as(desc, state, clear, false)
}

<<<<<<< HEAD
=======
/// Host copies of textures the title fills, made while the card has no room
/// for them, go into the PC's memory, which the card reads over the bus
/// (`VICTORY_TEXTURES_IN_PC=0`: they wait for room, as before). From
/// foxhound 0.2.0-pre.5 (readmet3xt-lab): with the card at its line, faces
/// and surfaces stayed black while thousands of textures waited; read from
/// the PC's memory they are slower to sample, not black. A texture tries the
/// free space in card blocks first (`crate::pool::holes_first`).
#[cfg(windows)]
pub(crate) fn textures_in_pc() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_TEXTURES_IN_PC").map_or(true, |v| v.trim() != "0"))
}

/// Whether a texture may be made in the PC's memory now ([`textures_in_pc`]):
/// `memory` as [`crate::host::Host::video_memory`] gives it.
#[cfg(windows)]
pub(crate) fn pc_room(memory: Option<[u64; 4]>) -> bool {
    textures_in_pc() && pc_room_for(memory, crate::residency::pressured(), crate::residency::critical_commit())
}

/// [`pc_room`]: while the PC's memory shared with the card is under three
/// quarters of the system's budget for it (foxhound's rule), and, for the
/// commit of `--low-memory` PCs (ours), never while the PC is short of
/// memory (`crate::residency::pressured`: 3 GB free or 4 GB of commit left)
/// nor while the commit is critical. foxhound's rule alone would let 11 GB
/// of textures into a 32 GB PC's memory; its own 97f379e names a session
/// with 43 GB made there. On a 32 GB PC the pressure starts about a minute
/// into the world, so the PC's memory takes textures while the world loads,
/// which is when the card was found full (2026-11-30 log: "no room" only
/// between 04:17:13 and 04:18:00), and they wait as before afterwards.
#[cfg(any(windows, test))]
fn pc_room_for(memory: Option<[u64; 4]>, pressured: bool, critical: bool) -> bool {
    !pressured && !critical && memory.is_some_and(|[_, _, budget, used]| budget > 0 && used < budget / 4 * 3)
}

/// [`InPc`]'s modes: as usual; free space of card blocks only (else made on
/// the card as usual, `crate::pool::place_in_holes` having said there is a
/// place); free space of card blocks, else the PC's memory.
#[cfg(windows)]
const IN_PC_NOT: u8 = 0;
#[cfg(windows)]
const IN_PC_HOLES: u8 = 1;
#[cfg(windows)]
const IN_PC_MEMORY: u8 = 2;

#[cfg(windows)]
thread_local! {
    static IN_PC: std::cell::Cell<u8> = const { std::cell::Cell::new(IN_PC_NOT) };
}

/// Textures made in the PC's memory ([`InPc`]) since the start: count, bytes.
#[cfg(windows)]
pub(crate) static IN_PC_MADE: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// While it lives, the host textures this thread makes for textures the title
/// fills go into free space of card blocks ([`InPc::holes`]: whatever the PC's
/// memory pressure, as they add nothing to any memory in use), and with
/// [`InPc::memory`] into the PC's memory when the blocks have no place
/// ([`textures_in_pc`], [`pc_room`]).
#[cfg(windows)]
pub(crate) struct InPc(u8);

#[cfg(windows)]
impl InPc {
    pub(crate) fn holes() -> Self {
        Self(IN_PC.replace(IN_PC_HOLES))
    }

    pub(crate) fn memory() -> Self {
        Self(IN_PC.replace(IN_PC_MEMORY))
    }
}

#[cfg(windows)]
impl Drop for InPc {
    fn drop(&mut self) {
        IN_PC.set(self.0);
    }
}

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// [`host_texture`]; `reserved`: without memory of its own, to be given
/// tiles level by level (`crate::tiles`).
#[cfg(windows)]
fn host_texture_as(
    desc: &ResourceDesc,
    state: u32,
    clear: *const c_void,
    reserved: bool,
) -> Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    use windows::Win32::Graphics::Direct3D12::*;
    const PC_FLAGS: u32 = 0xf; // render target, depth, UAV, no shader access
    if desc.dimension == BUFFER {
        return None;
    }
    let host = crate::host::host()?;
    let mut d = *desc;
    d.layout = 0;
    d.alignment = 0;
    d.flags &= PC_FLAGS;
    // PC refuses depth targets that are also unordered-access (the console
    // allows both; the title's shadow maps ask for it).
    // The host copy loses the unordered access: shaders write a colour
    // twin instead ([`Twin`]).
    const DEPTH: u32 = 2;
    const UNORDERED: u32 = 4;
    if d.flags & DEPTH != 0 {
        if d.flags & UNORDERED != 0 {
            DEPTH_UNORDERED[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        d.flags &= !UNORDERED;
    }
    d.format = pc_format(d.format);
    const TARGET: u32 = 1;
    if d.flags & (TARGET | UNORDERED) != 0 {
        d.format = target_format(d.format);
    }
    const DENY_SHADER_RESOURCE: u32 = 8;
    if d.flags & DENY_SHADER_RESOURCE == 0
        && let Some(&(_, typeless)) = DEPTH_FORMATS.iter().find(|&&(f, _)| f == d.format)
    {
        d.format = typeless;
    }
    // The host has no sRGB unordered access: such textures are typeless,
    // their unordered access views plain UNORM.
    if d.flags & UNORDERED != 0 && SRGB.iter().any(|&(srgb, _)| srgb == d.format) {
        d.format = family(d.format);
    }
    // The clear value names the format too: format, then color or depth
    // and stencil (5 words).
    let clear_value = (!clear.is_null()).then(|| {
        // SAFETY: the title passes a whole clear value.
        let mut value = unsafe { clear.cast::<[u32; 5]>().read_unaligned() };
        value[0] = pc_format(value[0]);
        if d.flags & (TARGET | UNORDERED) != 0 {
            value[0] = target_format(value[0]);
        }
        value
    });
<<<<<<< HEAD
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_DEFAULT,
        ..Default::default()
    };
    // A texture the title fills, whose every subresource is uploaded before
    // anything reads it: cut from a block (what the piece held before shows
    // in no texel).
    if fills(desc)
=======
    // For want of room on the card ([`InPc`]): a texture the title fills that
    // only shaders read, with no memory given level by level, goes into free
    // space of card blocks, else (with [`InPc::memory`]) into the PC's memory.
    let mode = IN_PC.get();
    let fit = mode != IN_PC_NOT && !reserved && fills(desc) && clear_value.is_none() && d.flags & PC_FLAGS == 0;
    let pc = fit && mode == IN_PC_MEMORY;
    let heap = if pc {
        D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        }
    } else {
        D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        }
    };
    // A texture the title fills, whose every subresource is uploaded before
    // anything reads it: cut from a block (what the piece held before shows
    // in no texel). For want of room, only from free space in blocks made
    // already (`crate::pool::texture_in_holes`), which adds nothing to the
    // card's memory in use.
    if (!fit || crate::pool::holes_first())
        && fills(desc)
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        && d.sample_count <= 1
        && clear_value.is_none()
        && texture_layout(desc).is_some_and(|t| !t.planes[0].layout.desc.swizzle.xor())
        // SAFETY: the description has the host layout, as below.
        && let Some(t) = unsafe {
<<<<<<< HEAD
            crate::pool::texture(
                &host.device,
                (&raw const d).cast(),
                D3D12_RESOURCE_STATES(crate::host::legal_for(d.flags, crate::host::texture_state(state)) as i32),
            )
=======
            let state = D3D12_RESOURCE_STATES(crate::host::legal_for(d.flags, crate::host::texture_state(state)) as i32);
            if fit {
                crate::pool::texture_in_holes(&host.device, (&raw const d).cast(), state)
            } else {
                crate::pool::texture(&host.device, (&raw const d).cast(), state)
            }
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        }
    {
        crate::host::name(&t, || {
            format!("texture {}x{} f{} flags {:#x} (in a block)", d.width, d.height, d.format, d.flags)
        });
        return Some(t);
    }
    let mut texture: Option<ID3D12Resource> = None;
    let made = if reserved {
        // The card's own layout of 64 KiB tiles, which a reserved texture
        // must have.
        d.layout = D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE.0 as u32;
        // SAFETY: as below; a texture the title fills has no clear value.
        unsafe {
            host.device.CreateReservedResource(
                (&raw const d).cast(),
                D3D12_RESOURCE_STATES(
                    crate::host::legal_for(d.flags, crate::host::texture_state(state)) as i32,
                ),
                None,
                &mut texture,
            )
        }
    } else {
        // SAFETY: the description has the host layout (checked size, same
        // fields); the out pointer is ours.
        unsafe {
            host.device.CreateCommittedResource(
                &heap,
                crate::host::not_resident(),
                (&raw const d).cast(),
                D3D12_RESOURCE_STATES(
                    crate::host::legal_for(d.flags, crate::host::texture_state(state)) as i32,
                ),
                // The same layout: format, then color or depth and stencil.
                clear_value.as_ref().map(|v| std::ptr::from_ref(v).cast()),
                &mut texture,
            )
        }
    };
    if let Err(e) = &made {
        crate::residency::allocation_error(e);
        tracing::warn!(error = %e, desc = ?d, reserved, "no host texture");
    }
    if !reserved
        && made.is_ok()
        && let Some(t) = &texture
<<<<<<< HEAD
        && let Err(e) = crate::host::resident(&host.device, t).and_then(|()| crate::host::mapped(&host.device))
=======
        && let Err(e) = crate::host::resident(&host.device, t, crate::host::Site::Texture).and_then(|()| crate::host::mapped(&host.device))
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    {
        tracing::warn!(error = %e, desc = ?d, "a host texture is not resident");
        texture = None;
    }
    if let Some(t) = &texture {
<<<<<<< HEAD
        crate::host::name(t, || {
            format!("texture {}x{} f{} flags {:#x}", d.width, d.height, d.format, d.flags)
        });
        // Targets, depth and what shaders write: the last the system moves
        // out of the card's memory (`VICTORY_VRAM_PRIORITY`).
        if !reserved && d.flags & (TARGET | DEPTH | UNORDERED) != 0 {
            crate::vram::keep_first(&host.device, t);
        }
        // (`VICTORY_VRAM_LEDGER`: by what the host does with it.)
        if !reserved && crate::ledger::on() {
            static SLOTS: [std::sync::OnceLock<usize>; 4] = [const { std::sync::OnceLock::new() }; 4];
            const NAMES: [&str; 4] = [
                "render targets (own memory)",
                "depth (own memory)",
                "textures shaders write (own memory)",
                "textures the title fills (own memory)",
            ];
            let kind = if d.flags & DEPTH != 0 {
                1
            } else if d.flags & TARGET != 0 {
                0
            } else if d.flags & UNORDERED != 0 {
                2
            } else {
                3
            };
            crate::ledger::note(t, crate::ledger::slot_in(&SLOTS[kind], NAMES[kind], true), host_bytes(t), || {
                format!("{} {}x{}x{} f{} levels {}", NAMES[kind], d.width, d.height, d.depth_or_array_size, d.format, d.mip_levels)
            });
        }
=======
        if pc {
            use std::sync::atomic::Ordering::Relaxed;
            // SAFETY: a plain query of the texture's size.
            let bytes = unsafe { host.device.GetResourceAllocationInfo(0, &[t.GetDesc()]) }.SizeInBytes;
            let n = IN_PC_MADE[0].fetch_add(1, Relaxed) + 1;
            IN_PC_MADE[1].fetch_add(bytes, Relaxed);
            if n == 1 || n.is_multiple_of(1000) {
                tracing::info!(
                    so_far = n,
                    mb = IN_PC_MADE[1].load(Relaxed) >> 20,
                    in_card_blocks = crate::pool::HOLES_USED[0].load(Relaxed),
                    "textures made in the PC's memory, the card having no room and its blocks no free space (VICTORY_TEXTURES_IN_PC=0: they wait)"
                );
            }
        }
        crate::host::name(t, || {
            format!("texture {}x{} f{} flags {:#x}{}", d.width, d.height, d.format, d.flags, if pc { " (PC memory)" } else { "" })
        });
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    }
    texture
}

/// The host copy of title texture `this` if it is made and was made
/// without memory of its own (`crate::tiles`); it is not made here.
#[cfg(windows)]
pub(crate) fn host_tiled(this: This) -> Option<OnDemand> {
    if this.is_null() || !crate::tiles::wanted() {
        return None;
    }
    hosted(this, false).map(|(host, _)| host).filter(|host| host.tiled.is_some()).map(OnDemand)
}

/// The first level a view of title texture `this` may show, if its host
/// copy is made level by level and some level is held and has memory
/// (`crate::tiles::Tiled::first_shown`).
#[cfg(windows)]
pub(crate) fn first_shown(this: This) -> Option<u32> {
    host_tiled(this)?.tiled()?.first_shown()
}

/// A host copy made without memory of its own (`crate::tiles`), as a
/// submission-time step of a list holds it.
#[cfg(windows)]
#[derive(Clone)]
pub(crate) struct OnDemand(std::sync::Arc<HostTexture>);

// SAFETY: the host texture is named only in queue calls, which any thread
// may make; what it has been given is behind a lock of its own.
#[cfg(windows)]
unsafe impl Send for OnDemand {}
// SAFETY: as above.
#[cfg(windows)]
unsafe impl Sync for OnDemand {}

#[cfg(windows)]
impl OnDemand {
    pub(crate) fn tiled(&self) -> Option<&crate::tiles::Tiled> {
        self.0.tiled.as_ref()
    }

    /// [`crate::tiles::Tiled::uploaded`]; `memory`: where the texture's
    /// title memory starts (its slots are made again if the first level
    /// they may show changed).
    /// Held levels get tiles only while the card has room ([`room`]).
    /// Returns whether a level is still without its tiles: the caller
    /// records the upload again later.
    pub(crate) fn uploaded(&self, held: u32, memory: u64) -> bool {
        let Some(tiled) = &self.0.tiled else {
            return false;
        };
        let (changed, waiting) = tiled.uploaded(&self.0.texture, held, room(crate::host::host().and_then(|h| h.video_memory())));
        if changed {
            crate::descriptor::host::levels_changed(memory);
        }
        if waiting {
            crate::tiles::STATS[9].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        waiting
    }

    /// [`crate::tiles::Tiled::card_wrote`]; `memory` as above.
    pub(crate) fn card_wrote(&self, levels: u32, memory: u64) {
        if let Some(tiled) = &self.0.tiled
            && tiled.card_wrote(&self.0.texture, levels)
        {
            crate::descriptor::host::levels_changed(memory);
        }
    }
}

/// A texture's console memory and description; `None` for buffers.
pub(crate) fn texture_memory(this: This) -> Option<(*const u8, ResourceDesc)> {
    if this.is_null() {
        return None;
    }
    let r = resource(this);
    (r.desc.dimension != BUFFER).then(|| (r.data().cast_const(), r.desc))
}

<<<<<<< HEAD
/// The format and the shader view dimension (`D3D12_SRV_DIMENSION`
/// numbering) of a view with no description of texture `this`: the whole
/// resource. `None` for a buffer.
#[cfg(windows)]
pub(crate) fn default_view_kind(this: This) -> Option<(u32, u32)> {
    let (_, d) = texture_memory(this)?;
    Some((d.format, default_view_dimension(d.dimension, d.depth_or_array_size, d.sample_count)?))
}

/// [`default_view_kind`]'s dimension of a resource of `dimension` (1D 2, 2D
/// 3, 3D 4), `layers` deep, of `samples`.
fn default_view_dimension(dimension: u32, layers: u16, samples: u32) -> Option<u32> {
    const TEXTURE_1D: u32 = 2;
    const TEXTURE_2D: u32 = 3;
    const TEXTURE_3D: u32 = 4;
    Some(match dimension {
        TEXTURE_1D if layers > 1 => 3,
        TEXTURE_1D => 2,
        TEXTURE_2D if samples > 1 && layers > 1 => 7,
        TEXTURE_2D if samples > 1 => 6,
        TEXTURE_2D if layers > 1 => 5,
        TEXTURE_2D => 4,
        TEXTURE_3D => 8,
        _ => return None,
    })
}

#[cfg(test)]
#[test]
fn a_view_with_no_description_shows_the_whole_texture() {
    assert_eq!(default_view_dimension(3, 1, 1), Some(4));
    assert_eq!(default_view_dimension(3, 6, 1), Some(5));
    assert_eq!(default_view_dimension(3, 1, 4), Some(6));
    assert_eq!(default_view_dimension(2, 1, 1), Some(2));
    assert_eq!(default_view_dimension(4, 1, 1), Some(8));
    assert_eq!(default_view_dimension(1, 1, 1), None);
=======
/// Whether resource `this` lies in memory the title mapped itself (made at
/// an address): the only resource memory that can be unmapped while the
/// resource lives. A committed resource's memory and a heap's are ours,
/// allocated and zeroed whole when they were made.
pub(crate) fn at_title_address(this: This) -> bool {
    !this.is_null() && matches!(resource(this).backing, Backing::Address(_))
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
}

/// A buffer's host memory and size; `None` for textures.
pub(crate) fn buffer_bytes(this: This) -> Option<(*mut u8, u64)> {
    if this.is_null() {
        return None;
    }
    let r = resource(this);
    (r.desc.dimension == BUFFER).then(|| (r.data(), r.desc.width))
}

impl Resource {
    fn data(&self) -> *mut u8 {
        match self.backing {
            Backing::Committed(ref memory) => memory.ptr.as_ptr(),
            // SAFETY: placement checked the range lies inside the heap.
            Backing::Placed { heap, offset } => unsafe {
                (*heap.cast::<Heap>())
                    .memory
                    .ptr
                    .as_ptr()
                    .add(offset as usize)
            },
            Backing::Address(at) => at,
        }
    }
}

fn resource<'a>(this: This) -> &'a Resource {
    // SAFETY: called from resource methods only.
    unsafe { &*this.cast::<Resource>() }
}

// The creation methods' own arguments, passed on.
#[allow(clippy::too_many_arguments)]
fn hand_out_resource(
    desc: ResourceDesc,
    heap: HeapProperties,
    heap_flags: u32,
    backing: Backing,
    state: u32,
    clear: *const c_void,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    #[cfg(not(windows))]
    let _ = (state, clear);
    let resource = Box::new(Resource {
        object: Object::new(&RESOURCE_FUNCTIONS),
        desc,
        heap,
        heap_flags,
        backing,
        #[cfg(windows)]
        host: Hosted {
            made: std::sync::Mutex::new(None),
            state,
            // SAFETY: the title passes a whole clear value (the format,
            // then color or depth and stencil: 5 words) or null.
            clear: (!clear.is_null()).then(|| unsafe { clear.cast::<[u32; 5]>().read_unaligned() }),
            used: std::sync::atomic::AtomicU64::new(0),
            refused: std::sync::atomic::AtomicBool::new(false),
            gone: std::sync::atomic::AtomicBool::new(false),
            placed: std::sync::atomic::AtomicBool::new(false),
            wanted: std::sync::atomic::AtomicU32::new(u32::MAX),
            grown: std::sync::atomic::AtomicBool::new(false),
<<<<<<< HEAD
            replaced: std::sync::Mutex::new(None),
=======
            slot_evicted: std::sync::atomic::AtomicU64::new(0),
            slot_returned: std::sync::atomic::AtomicU64::new(0),
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        },
    });
    // The host copy waits for the texture's first use ([`Hosted`]).
    #[cfg(windows)]
    if desc.dimension != BUFFER {
        let at = std::ptr::from_ref::<Resource>(&resource) as usize;
        textures().insert(at);
        crate::texback::replaced(resource.data() as usize);
        if !fills(&desc) {
            TARGETS_AT
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(resource.data() as u64, at);
        }
        if !lazy() {
            let _ = hosted(at as This, true);
        }
    }
    #[cfg(windows)]
    if desc.dimension == BUFFER {
        let at = std::ptr::from_ref::<Resource>(&resource) as usize;
        crate::shadow::register(at, resource.data() as u64, desc.width);
    }
    object::hand_out(RESOURCE, resource, iid, &RESOURCE_IIDS, out)
}

#[cfg(windows)]
impl Drop for Resource {
    fn drop(&mut self) {
        // Out of the table of textures first: the sweep looks at the ones
        // in it, under its lock.
        if self.desc.dimension != BUFFER {
            let address = std::ptr::from_ref::<Resource>(self) as usize;
            crate::texback::released(address);
<<<<<<< HEAD
            crate::texlate::gone(address);
            #[cfg(feature = "diagnostics")]
            crate::late::texture_gone(address);
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
            textures().remove(&address);
            if !fills(&self.desc) {
                let mut targets = TARGETS_AT.lock().unwrap_or_else(|e| e.into_inner());
                let at = self.data() as u64;
                if targets.get(&at) == Some(&(std::ptr::from_ref::<Resource>(self) as usize)) {
                    targets.remove(&at);
                }
            }
        }
        let made = self
            .host
            .made
            .get_mut()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        #[cfg(feature = "diagnostics")]
        if made
            .as_ref()
            .is_some_and(|(h, _)| std::sync::Arc::strong_count(h) > 1)
        {
            // Before lists held their textures, this freed a texture that
            // lists not yet run still named (a GPU page fault).
            static OUTLIVED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = OUTLIVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            if n.is_power_of_two() {
                tracing::info!(
                    n,
                    desc = ?self.desc,
                    "a title texture was released while a list not yet reset names its host copy"
                );
            }
        }
        // A running submission may still read the host copy (and a depth
        // texture's colour twin).
        if let Some((host, twin)) = made {
<<<<<<< HEAD
            if !host.retired_counted.swap(true, std::sync::atomic::Ordering::Relaxed) {
                RETIRED_TEXTURE_BYTES.fetch_add(host.bytes, std::sync::atomic::Ordering::Relaxed);
            }
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
            crate::host::retire(host);
            if let Some(twin) = twin {
                crate::host::retire(twin);
            }
        }
        crate::texture::forget(std::ptr::from_ref::<Resource>(self) as usize);
        crate::descriptor::forget(std::ptr::from_ref::<Resource>(self) as usize);
        if self.desc.dimension == BUFFER {
            crate::shadow::unregister(
                std::ptr::from_ref::<Resource>(self) as usize,
                self.data() as u64,
            );
        }
    }
}

pub(crate) extern "system" fn create_committed(
    _: This,
    heap: *const HeapProperties,
    heap_flags: u32,
    desc: *const ResourceDesc,
    state: u32,
    clear: *const c_void,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    // SAFETY: the title passes both descriptions (null is tolerated).
    let (Some(&heap), Some(&desc)) = (unsafe { (heap.as_ref(), desc.as_ref()) }) else {
        return E_INVALIDARG;
    };
    let Some(info) = footprint(&desc) else {
        tracing::warn!(?desc, "no size for this resource");
        return E_INVALIDARG;
    };
    tracing::debug!(
        dimension = desc.dimension,
        size = info.size,
        heap = heap.kind,
        "committed resource"
    );
    let memory = match Memory::for_resource(info, heap.kind) {
        Ok(memory) => memory,
        Err(hr) => return hr,
    };
    hand_out_resource(
        desc,
        heap,
        heap_flags,
        Backing::Committed(memory),
        state,
        clear,
        iid,
        out,
    )
}

/// Device method 0x3f8, inferred from the title's calls
/// (title+0x193e1b4: its back buffers, heap flag "allow display"): the
/// committed resource creation of the enhanced-barrier interfaces,
/// `(heap, heap flags, desc1, initial layout, clear value, protected
/// session, castable format count, castable formats, iid, out)`. The host
/// copy starts in the common state, as layouts are not tracked.
#[allow(clippy::too_many_arguments)] // the method's own arguments
pub(crate) extern "system" fn create_committed3(
    this: This,
    heap: *const HeapProperties,
    heap_flags: u32,
    desc: *const ResourceDesc,
    _layout: u32,
    clear: *const c_void,
    _protected: This,
    _castable_count: u32,
    _castable: *const u32,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    const COMMON: u32 = 0;
    create_committed(this, heap, heap_flags, desc, COMMON, clear, iid, out)
}

/// Registered page pools (64 KiB pages the title maps into tiled
/// resources by page index): first address and page count; a handle is an
/// index plus one, a removed pool leaves `None`.
static PAGE_POOLS: std::sync::Mutex<Vec<Option<(u64, u32)>>> = std::sync::Mutex::new(Vec::new());

fn page_pools() -> std::sync::MutexGuard<'static, Vec<Option<(u64, u32)>>> {
    PAGE_POOLS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method 0x250: `(address, page count, handle out)`.
pub(crate) extern "system" fn register_page_pool(
    _: This,
    address: u64,
    pages: u32,
    out: *mut usize,
) -> HRESULT {
    if out.is_null() || pages == 0 || !address.is_multiple_of(KIB_64) {
        return E_INVALIDARG;
    }
    tracing::debug!(address = format_args!("{address:#x}"), pages, "page pool");
    let mut pools = page_pools();
    pools.push(Some((address, pages)));
    // SAFETY: checked non-null; the title passes room for a handle.
    unsafe { out.write(pools.len()) };
    S_OK
}

/// Device method 0x258.
pub(crate) extern "system" fn unregister_page_pool(_: This, handle: usize) -> HRESULT {
    match page_pools().get_mut(handle.wrapping_sub(1)) {
        Some(pool @ Some(_)) => {
            *pool = None;
            S_OK
        }
        _ => E_INVALIDARG,
    }
}

/// Device method 0x428, one of the `ID3D12Device9` to `ID3D12Device11`
/// additions. From the title's call: a resource at a virtual
/// address the title mapped itself, `(address, desc1, initial barrier
/// layout, clear value, iid, out)`, as `CreatePlacedResourceX` with
/// enhanced barriers. GPU addresses are CPU addresses, so the resource is
/// a view of that memory. `D3D12_RESOURCE_DESC1` starts like the plain
/// description; its sampler feedback region is not needed.
pub(crate) extern "system" fn create_at_address(
    _: This,
    address: u64,
    desc: *const ResourceDesc,
    layout: u32,
    clear: *const c_void,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    // SAFETY: the title passes a description (null is tolerated).
    let Some(&desc) = (unsafe { desc.as_ref() }) else {
        return E_INVALIDARG;
    };
    if address == 0 {
        return E_INVALIDARG;
    }
    tracing::debug!(
        address = format_args!("{address:#x}"),
        dimension = desc.dimension,
        width = desc.width,
        layout,
        "resource at an address"
    );
    const COMMON: u32 = 0;
    const DEFAULT: HeapProperties = HeapProperties {
        kind: 1,
        cpu_pages: 0,
        pool: 0,
        creation_nodes: 1,
        visible_nodes: 1,
    };
    hand_out_resource(
        desc,
        DEFAULT,
        0,
        Backing::Address(address as *mut u8),
        COMMON,
        clear,
        iid,
        out,
    )
}

/// Textures the title placed in its own memory and views without a
/// resource object (device 0x230, the title's streamed and
/// interface textures), by address and description: a resource at that
/// address, made the first time a draw reads one.
/// The resource is kept for the run (views and lists name its address);
/// its host texture is let go when nothing names it any more
/// ([`let_go_idle`]) and made again on the next use.
<<<<<<< HEAD
///
/// In shards by address, each under a lock of its own
/// (`VICTORY_PLACED_SHARDS`, on; `0`: all in the first, one lock as before):
/// every view of a placed texture a translating thread had not asked about
/// before (`texture_at`'s own memory of them is per thread) went by that one
/// lock, and the resource of a texture seen for the first time is made under
/// it: in an area being driven into, waiting there was a fortieth of the
/// translating threads' wall time (profile of play-20261127-152416, the
/// spike of 21:28:49-54). All the descriptions at one address are in one
/// shard.
#[cfg(windows)]
static PLACED_TEXTURES: [std::sync::Mutex<std::collections::BTreeMap<(u64, [u32; 14]), usize>>; PLACED_SHARDS] =
    [const { std::sync::Mutex::new(std::collections::BTreeMap::new()) }; PLACED_SHARDS];

#[cfg(windows)]
const PLACED_SHARDS: usize = 32;

/// The shard of [`PLACED_TEXTURES`] (and of [`PLACED_RAW`]) for `address`.
#[cfg(windows)]
fn placed_shard(address: u64) -> usize {
    if crate::toggled!("VICTORY_PLACED_SHARDS") {
        (address.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - PLACED_SHARDS.trailing_zeros())) as usize
    } else {
        0
    }
}

/// The placed textures asked for with filler words set, as asked
/// (address and description): for [`PLACED_TWINS`]. In shards as
/// [`PLACED_TEXTURES`].
#[cfg(windows)]
static PLACED_RAW: [std::sync::Mutex<std::collections::BTreeSet<(u64, [u32; 14])>>; PLACED_SHARDS] =
    [const { std::sync::Mutex::new(std::collections::BTreeSet::new()) }; PLACED_SHARDS];

/// Placed textures asked for a second time with other filler words in
/// their description: each was a second resource and host copy before the
/// filler was left out of the key ([`texture_at`]).
#[cfg(windows)]
static PLACED_TWINS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// See [`PLACED_TWINS`].
#[cfg(windows)]
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
=======
#[cfg(windows)]
static PLACED_TEXTURES: std::sync::Mutex<std::collections::BTreeMap<(u64, [u32; 14]), usize>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// The placed textures asked for with filler words set, as asked
/// (address and description): for [`PLACED_TWINS`]. Diagnostics builds
/// only: nothing outside `copystat` (itself diagnostics-only) consumes
/// [`placed_filler_twins`], so a build without that feature carries
/// neither this set nor its own mutex, nor the per-call tracking in
/// [`texture_at`] that would otherwise take it on every placed-texture
/// lookup, hit or not.
#[cfg(all(windows, feature = "diagnostics"))]
static PLACED_RAW: std::sync::Mutex<std::collections::BTreeSet<(u64, [u32; 14])>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Placed textures asked for a second time with other filler words in
/// their description: each was a second resource and host copy before the
/// filler was left out of the key ([`texture_at`]). Diagnostics builds
/// only; see [`PLACED_RAW`].
#[cfg(all(windows, feature = "diagnostics"))]
static PLACED_TWINS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// See [`PLACED_TWINS`].
#[cfg(all(windows, feature = "diagnostics"))]
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
pub(crate) fn placed_filler_twins() -> u64 {
    PLACED_TWINS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Width, height and format of texture `this` (`None` for a buffer), for
/// `crate::texback`'s kinds.
#[cfg(windows)]
pub(crate) fn texture_kind(this: This) -> Option<(u64, u32, u32)> {
    if this.is_null() {
        return None;
    }
    let r = resource(this);
    const TEXTURE_2D: u32 = 3;
    (r.desc.dimension == TEXTURE_2D && r.desc.sample_count <= 1)
        .then_some((r.desc.width, r.desc.height, r.desc.format))
}

/// Texture `this`'s console layout (one plane), where it lies in title
/// memory and the bytes that layout takes, for `crate::texback`; `None` for
/// a buffer or a texture with planes.
#[cfg(windows)]
pub(crate) fn title_texture(this: This) -> Option<(victory_formats::texture::Layout, usize, usize)> {
    if this.is_null() {
        return None;
    }
    let r = resource(this);
    if r.desc.dimension == BUFFER {
        return None;
    }
    let t = texture_layout(&r.desc)?;
    let [plane] = &t.planes[..] else {
        return None;
    };
    Some((plane.layout.clone(), r.data() as usize, t.size as usize))
}

/// The bytes of title memory a texture with the resource description
/// `desc` (as words) takes where the title placed it; `None` for a buffer
/// and for a description without a size.
#[cfg(windows)]
pub(crate) fn placed_bytes(desc: &[u32; 14]) -> Option<u64> {
    // SAFETY: 56 bytes in the description's layout.
    let d = unsafe { desc.as_ptr().cast::<ResourceDesc>().read_unaligned() };
    if d.dimension == BUFFER {
        return None;
    }
    footprint(&d).map(|f| f.size)
}

/// The resource [`texture_at`] made for a texture placed at `address` with
/// the description `desc`, if it has made one: never made here (for the
/// frame listing, which must not count as a use).
#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn texture_at_made(address: u64, desc: &[u32; 14]) -> Option<This> {
    let mut key = *desc;
    key[1] = 0;
    key[13] = 0;
<<<<<<< HEAD
    let map = PLACED_TEXTURES[placed_shard(address)].lock().unwrap_or_else(|e| e.into_inner());
=======
    let map = PLACED_TEXTURES.lock().unwrap_or_else(|e| e.into_inner());
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    let found = map.get(&(address, key)).or_else(|| map.get(&(address, *desc)))?;
    Some(*found as This)
}

<<<<<<< HEAD
/// Whether a copy into a title texture also goes into the textures of the
/// views placed over it before (`VICTORY_PLACED_COPIED=1`; off by default).
#[cfg(windows)]
pub(crate) fn placed_copied() -> bool {
    #[cfg(test)]
    match PLACED_COPIED_IN_TEST.load(std::sync::atomic::Ordering::Relaxed) {
        1 => return false,
        2 => return true,
        _ => {}
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_PLACED_COPIED"))
}

/// A test's choice for [`placed_copied`]: 0 the switch, 1 off, 2 on.
#[cfg(all(windows, test))]
pub(crate) static PLACED_COPIED_IN_TEST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The levels of a view's texture with description words `view` if it is
/// laid out as the texture with words `written` at the same address, so
/// that a copy into a level of that one is a copy into the same level of
/// this one: the same dimension, width, height and layers, elements or
/// blocks of the same size, and no more levels. `None` if not.
#[cfg(any(windows, test))]
fn twin_levels(view: &[u32; 14], written: &[u32; 14]) -> Option<u32> {
    let block = |f: u32| element(pc_format(f));
    let levels = view[7] >> 16;
    (view[0] == written[0]
        && (view[4], view[5], view[6]) == (written[4], written[5], written[6])
        && view[7] & 0xFFFF == written[7] & 0xFFFF
        && (1..=written[7] >> 16).contains(&levels)
        && block(view[8]).is_some()
        && block(view[8]) == block(written[8]))
    .then_some(levels)
}

/// The textures [`texture_at`] made for views placed where title texture
/// `this` lies, laid out alike ([`twin_levels`]), each with its levels:
/// what a copy into `this` is made into as well ([`placed_copied`]; none
/// without the switch).
#[cfg(windows)]
pub(crate) fn placed_twins(this: This) -> Vec<(This, u32)> {
    if this.is_null() || !placed_copied() {
        return Vec::new();
    }
    let Some((at, d)) = texture_memory(this) else {
        return Vec::new();
    };
    // SAFETY: 56 bytes in the description's layout.
    let words = unsafe { std::ptr::from_ref(&d).cast::<[u32; 14]>().read_unaligned() };
    let address = at as u64;
    let map = PLACED_TEXTURES[placed_shard(address)].lock().unwrap_or_else(|e| e.into_inner());
    map.range((address, [0; 14])..=(address, [u32::MAX; 14]))
        .filter(|&(_, &r)| r != this as usize)
        .filter_map(|((_, k), &r)| twin_levels(k, &words).map(|levels| (r as This, levels)))
        .collect()
}

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
/// From which level on the title texture's host copy was filled, and from
/// which bytes (diagnostics).
#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn texture_held(resource: This) -> Option<(u32, crate::texture::Digest)> {
    *made_copy(resource)?.holds.lock().unwrap_or_else(|e| e.into_inner())
}

/// The resource for a texture placed at `address` with the resource
/// description `desc` (as words), made on first use.
#[cfg(windows)]
pub(crate) fn texture_at(address: u64, desc: &[u32; 14]) -> Option<This> {
<<<<<<< HEAD
    // Asked by this thread before: the resource is kept for the run, so the
    // answer stays. Every table entry of a placed texture a draw reads comes
    // here, from every translating thread, through the one lock of the map
    // and the one of the filler's (`VICTORY_PLACED_QUICK`, on; `0`: always
    // through them): 2 % of their time in a profile while driving, most of
    // it waiting for each other.
    type Asked = Option<(u64, [u32; 14], usize)>;
    thread_local! {
        static ASKED: std::cell::RefCell<Vec<Asked>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    const ASKED_MOST: usize = 512;
    let quick = crate::toggled!("VICTORY_PLACED_QUICK");
    let at = {
        let mut h = address.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for w in desc {
            h = (h ^ u64::from(*w)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        (h >> 32) as usize % ASKED_MOST
    };
    if quick
        && let Some(found) = ASKED.with(|a| a.borrow().get(at).copied().flatten().filter(|e| e.0 == address && e.1 == *desc))
    {
        return Some(found.2 as This);
    }
    let found = texture_at_locked(address, desc)?;
    if quick {
        ASKED.with(|a| {
            let mut a = a.borrow_mut();
            if a.is_empty() {
                a.resize(ASKED_MOST, None);
            }
            a[at] = Some((address, *desc, found as usize));
        });
    }
    Some(found)
}

/// [`texture_at`] through the maps.
#[cfg(windows)]
fn texture_at_locked(address: u64, desc: &[u32; 14]) -> Option<This> {
=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    // Words 1 and 13 of the description are the filler of its layout
    // (after the dimension, and at the end): the title leaves there what
    // its stack held, and two views of one texture that differed only in
    // them each got a resource and a host copy of their own, on a card
    // that fills at world entry. They are not part of what a texture is.
    // `VICTORY_PLACED_FILLER=1`: kept in the key, as before.
    static KEPT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
<<<<<<< HEAD
=======
    // Only the diagnostics-only filler-twins tracking below reads `raw`;
    // the functional cache key is `key` alone.
    #[cfg(feature = "diagnostics")]
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    let raw = *desc;
    let mut key = *desc;
    if !*KEPT.get_or_init(|| std::env::var_os("VICTORY_PLACED_FILLER").is_some_and(|v| v == "1")) {
        key[1] = 0;
        key[13] = 0;
    }
    let desc = &key;
<<<<<<< HEAD
    let shard = placed_shard(address);
    let mut map = crate::list::thin::locked(&PLACED_TEXTURES[shard], crate::list::thin::Cost::Placed);
    // How many resources the filler alone would have added (a count for
    // the log: `placed_filler_twins`).
    if raw != key {
        let mut seen = PLACED_RAW[shard].lock().unwrap_or_else(|e| e.into_inner());
=======
    let mut map = PLACED_TEXTURES.lock().unwrap_or_else(|e| e.into_inner());
    // How many resources the filler alone would have added (a count for
    // the log: `placed_filler_twins`). Diagnostics builds only: without
    // that feature this whole block -- its mutex, its set, and its O(seen
    // so far at this address) scan on every new raw description -- does
    // not exist, not just "does nothing"; see `PLACED_RAW`.
    #[cfg(feature = "diagnostics")]
    if raw != key {
        let mut seen = PLACED_RAW.lock().unwrap_or_else(|e| e.into_inner());
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
        if seen.insert((address, raw)) {
            let others = seen.range((address, [0; 14])..=(address, [u32::MAX; 14])).filter(|(_, r)| {
                let mut blank = *r;
                blank[1] = 0;
                blank[13] = 0;
                blank == key
            });
            if others.count() > 1 {
                PLACED_TWINS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
    if let Some(&r) = map.get(&(address, *desc)) {
        return Some(r as This);
    }
    // SAFETY: 56 bytes in the description's layout.
    let d = unsafe { desc.as_ptr().cast::<ResourceDesc>().read_unaligned() };
    if d.dimension == BUFFER {
        return None;
    }
    let mut out = std::ptr::null();
    let made = create_at_address(
        std::ptr::null(),
        address,
        &d,
        0,
        std::ptr::null(),
        &RESOURCE_IIDS[0],
        &mut out,
    );
    if made != S_OK {
        return None;
    }
    map.insert((address, *desc), out as usize);
    crate::texture::placed_in_host_written(address, desc);
<<<<<<< HEAD
=======
    placed_inside_target(address, out);
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    resource(out)
        .host
        .placed
        .store(true, std::sync::atomic::Ordering::Relaxed);
    Some(out)
}

pub(crate) extern "system" fn create_placed(
    _: This,
    heap: This,
    offset: u64,
    desc: *const ResourceDesc,
    state: u32,
    clear: *const c_void,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    // SAFETY: the title passes a description (null is tolerated).
    let Some(&desc) = (unsafe { desc.as_ref() }) else {
        return E_INVALIDARG;
    };
    if heap.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: the title passes one of our heaps.
    let h = unsafe { &*heap.cast::<Heap>() };
    let fits = footprint(&desc).is_some_and(|info| {
        offset.is_multiple_of(info.alignment)
            && offset
                .checked_add(info.size)
                .is_some_and(|end| end <= h.desc.size)
    });
    if !fits {
        tracing::warn!(
            ?desc,
            offset,
            heap = h.desc.size,
            "placed resource does not fit"
        );
        return E_INVALIDARG;
    }
    object::add_ref(heap);
    let backing = Backing::Placed { heap, offset };
    hand_out_resource(
        desc,
        h.desc.properties,
        h.desc.flags,
        backing,
        state,
        clear,
        iid,
        out,
    )
}

extern "system" fn resource_query(this: This, iid: *const Iid, out: *mut This) -> HRESULT {
    object::answer(
        RESOURCE,
        iid,
        object::is(iid, &RESOURCE_IIDS).then_some(this),
        out,
    )
}
extern "system" fn resource_release(this: This) -> u32 {
    object::release_boxed::<Resource>(this)
}
/// Memory is always mapped (subresources are not told apart yet); a null
/// `out` only asks for residency.
extern "system" fn map(this: This, _sub: u32, _read: *const c_void, out: *mut *mut u8) -> HRESULT {
    if !out.is_null() {
        // SAFETY: checked non-null; the title passes room for a pointer.
        unsafe { out.write(resource(this).data()) };
    }
    S_OK
}
extern "system" fn unmap(_: This, _sub: u32, _written: *const c_void) {}
extern "system" fn resource_desc(this: This, out: *mut ResourceDesc) {
    if !out.is_null() {
        // SAFETY: checked non-null; the title passes room for a description.
        unsafe { out.write(resource(this).desc) };
    }
}
/// Device method `GetCustomHeapProperties`, returning its struct through a
/// hidden first argument: what a standard heap type is as a custom heap.
/// Memory is unified and cache-coherent (as the architecture query says),
/// so every type is in pool L0, default heaps are not CPU-visible and the
/// others are write-back.
pub(crate) extern "system" fn custom_heap_properties(
    out: *mut HeapProperties,
    _: This,
    nodes: u32,
    kind: u32,
) -> *mut HeapProperties {
    const CUSTOM: u32 = 4;
    const NOT_AVAILABLE: u32 = 1;
    const WRITE_BACK: u32 = 3;
    const L0: u32 = 1;
    let nodes = nodes.max(1);
    let cpu_pages = match kind {
        1 => NOT_AVAILABLE,
        2 | 3 => WRITE_BACK,
        _ => 0,
    };
    let properties = HeapProperties {
        kind: CUSTOM,
        cpu_pages,
        pool: if cpu_pages == 0 { 0 } else { L0 },
        creation_nodes: nodes,
        visible_nodes: nodes,
    };
    // SAFETY: the title passes room for the result (null is tolerated).
    if let Some(out) = unsafe { out.as_mut() } {
        *out = properties;
    }
    out
}

extern "system" fn gpu_address(this: This) -> u64 {
    let r = resource(this);
    let at = r.data() as u64;
    // The console's GPU addresses fit in 40 bits; its ray-tracing builder
    // refuses others (diagnostics: which memory breaks that).
    #[cfg(feature = "diagnostics")]
    if at >> 40 != 0 {
        static ONCE: [std::sync::Once; 2] = [std::sync::Once::new(), std::sync::Once::new()];
        let backing = match r.backing {
            Backing::Committed(ref m) => format!("committed, attributes {:?}", m.attributes),
            Backing::Placed { offset, .. } => format!("placed in a heap at {offset:#x}"),
            Backing::Address(_) => "at a title address".into(),
        };
        ONCE[usize::from(r.desc.dimension == BUFFER)].call_once(|| {
            tracing::warn!(address = format_args!("{at:#x}"), backing, desc = ?r.desc, "a GPU address above 40 bits")
        });
    }
    at
}
extern "system" fn heap_properties(
    this: This,
    properties: *mut HeapProperties,
    flags: *mut u32,
) -> HRESULT {
    let r = resource(this);
    // SAFETY: either pointer may be null; otherwise the title passes room.
    unsafe {
        if let Some(p) = properties.as_mut() {
            *p = r.heap;
        }
        if let Some(f) = flags.as_mut() {
            *f = r.heap_flags;
        }
    }
    S_OK
}

/// IUnknown 3, object 4, device child 1, heap 1.
static HEAP_FUNCTIONS: Table<24> = {
    let mut f = object::d3d12_object(object::missing_table::<HEAP, 24>());
    f[0] = heap_query as *const ();
    f[2] = heap_release as *const ();
    f[7] = object::parent_device as *const (); // 0x38
    f[8] = heap_desc as *const (); // 0x40
    Table(f)
};

/// IUnknown 3, object 4, device child 1, resource 10 (7 as on PC, then 3
/// console ones).
static RESOURCE_FUNCTIONS: Table<32> = {
    let mut f = object::d3d12_object(object::missing_table::<RESOURCE, 32>());
    f[0] = resource_query as *const ();
    f[2] = resource_release as *const ();
    f[7] = object::parent_device as *const (); // 0x38
    f[8] = map as *const (); // 0x40
    f[9] = unmap as *const (); // 0x48
    f[10] = resource_desc as *const (); // 0x50
    f[11] = gpu_address as *const (); // 0x58
    f[14] = heap_properties as *const (); // 0x70
    Table(f)
};

#[cfg(test)]
pub(crate) fn test_buffer(width: u64) -> This {
    let heap = HeapProperties {
        kind: 1,
        cpu_pages: 0,
        pool: 0,
        creation_nodes: 0,
        visible_nodes: 0,
    };
    let desc = ResourceDesc {
        dimension: BUFFER,
        alignment: 0,
        width,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 0,
        sample_count: 1,
        sample_quality: 0,
        layout: 1,
        flags: 0,
    };
    let mut out = std::ptr::null();
    let hr = create_committed(
        std::ptr::null(),
        &heap,
        0,
        &desc,
        0,
        std::ptr::null(),
        &RESOURCE_IIDS[0],
        &mut out,
    );
    assert_eq!(hr, S_OK);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
<<<<<<< HEAD
    use crate::object::slot;

    type Table = std::sync::Mutex<std::collections::BTreeSet<usize>>;

    #[cfg(windows)]
    #[test]
    fn a_walk_in_parts_sees_what_a_walk_sees() {
        use std::sync::atomic::AtomicU32;
        let wanted = AtomicU32::new(0);
        let table: Table = std::sync::Mutex::new((0..1000).map(|n| n * 8).collect());
        let walk = |parts: bool, from: usize, most: usize, stop: usize| {
            let mut seen = Vec::new();
            in_parts(&table, &wanted, parts, from, most, |at| {
                if at == stop {
                    return false;
                }
                seen.push(at);
                true
            });
            seen
        };
        for (from, most, stop) in [(0, usize::MAX, 1), (9, 300, 1), (0, 0, 1), (0, 64, 1), (8, usize::MAX, 4000), (8000, 5, 1)] {
            assert_eq!(walk(true, from, most, stop), walk(false, from, most, stop), "from {from}, {most}, until {stop}");
        }
        assert_eq!(walk(true, 0, usize::MAX, 1).len(), 1000);
        let members: Vec<usize> = (0..100).map(|n| n * 4).collect();
        for parts in [false, true] {
            let mut seen = Vec::new();
            in_parts_of(&table, &wanted, parts, &members, |&at| at, |&at| {
                seen.push(at);
                at < 160
            });
            assert_eq!(seen, (0..=20).map(|n| n * 8).collect::<Vec<_>>(), "those in the table, until it says no");
        }
        in_parts_of(&table, &wanted, false, &[0usize; 0], |&at| at, |_| panic!("none"));
        // A walk may take what it looks at out of the way of the next part.
        let empty: Table = Default::default();
        in_parts(&empty, &wanted, true, 0, usize::MAX, |_| panic!("none"));
        assert_eq!(wanted.into_inner(), 0);
    }

    /// Members that leave the table and are freed, and ones that join it,
    /// beside walks of both kinds: none is looked at once it has left, and
    /// what stayed all the while is looked at by every walk. (With the walk
    /// of `snapshot`, which holds nothing while it looks, this finds freed
    /// ones: `no_freed_texture_is_found_without_the_table`.) Returns how many
    /// freed ones were looked at, and how many walks there were.
    #[cfg(windows)]
    fn walks_beside_frees(snapshot: bool, ms: u64) -> (usize, usize) {
        use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::*};
        const N: usize = 4096;
        // What a member is now: 1 alive, 2 freed.
        let state: Vec<AtomicU32> = (0..N).map(|_| AtomicU32::new(1)).collect();
        let table: Table = std::sync::Mutex::new((0..N).collect());
        let wanted = AtomicU32::new(0);
        let (stop, dead, walks) = (AtomicBool::new(false), AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|s| {
            for t in 0..4usize {
                let (state, table, wanted, stop) = (&state, &table, &wanted, &stop);
                s.spawn(move || {
                    let mut x = t as u64 + 1;
                    while !stop.load(Relaxed) {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        // (The multiples of 16 stay.)
                        let at = (x as usize % N) & !3 | t;
                        if at % 16 == 0 {
                            continue;
                        }
                        // Out of the table, then freed; then another there.
                        held_counted(table, wanted).remove(&at);
                        state[at].store(2, SeqCst);
                        for _ in 0..x % 64 {
                            std::hint::spin_loop();
                        }
                        state[at].store(1, SeqCst);
                        held_counted(table, wanted).insert(at);
                    }
                });
            }
            let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
            while std::time::Instant::now() < until {
                let mut stayed = 0;
                let mut look = |at: usize| {
                    for _ in 0..20 {
                        std::hint::spin_loop();
                    }
                    if state[at].load(SeqCst) != 1 {
                        dead.fetch_add(1, SeqCst);
                    }
                    stayed += usize::from(at % 16 == 0);
                    true
                };
                if snapshot {
                    let all: Vec<usize> = held_counted(&table, &wanted).iter().copied().collect();
                    all.into_iter().for_each(|at| {
                        look(at);
                    });
                } else if walks.load(Relaxed) % 2 == 0 {
                    in_parts(&table, &wanted, true, 0, usize::MAX, look);
                } else {
                    let chosen: Vec<(usize, u8)> = (0..N).map(|at| (at, 0)).collect();
                    in_parts_of(&table, &wanted, true, &chosen, |c| c.0, |c| look(c.0));
                }
                assert_eq!(stayed, N / 16, "what stays is looked at by every walk");
                walks.fetch_add(1, Relaxed);
            }
            stop.store(true, SeqCst);
        });
        (dead.into_inner(), walks.into_inner())
    }

    #[cfg(windows)]
    #[test]
    fn a_walk_in_parts_looks_at_no_freed_texture() {
        let (dead, walks) = walks_beside_frees(false, 400);
        assert_eq!(dead, 0, "of {walks} walks");
        assert!(walks > 1);
    }

    #[cfg(windows)]
    #[test]
    fn no_freed_texture_is_found_without_the_table() {
        // The negative control: the same walks and frees, the table not held
        // while a member is looked at. (Many runs' worth, so that it does not
        // depend on one.)
        assert!((0..10).any(|_| walks_beside_frees(true, 200).0 > 0), "the stress finds what it is for");
    }

    /// A thread that wants the table while a long walk is on gets it between
    /// two parts, however short the time the walk lets it go for; with the
    /// walk not in parts it waits for the end.
    #[cfg(windows)]
    #[test]
    fn those_that_wait_have_the_table_between_the_parts() {
        use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
        use std::time::{Duration, Instant};
        let longest = |parts: bool| {
            let table: Table = std::sync::Mutex::new((0..2000).collect());
            let wanted = AtomicU32::new(0);
            let (begun, over) = (AtomicBool::new(false), AtomicBool::new(false));
            std::thread::scope(|s| {
                let waiter = s.spawn(|| {
                    while !begun.load(Acquire) {
                        std::hint::spin_loop();
                    }
                    let (mut longest, mut times) = (Duration::ZERO, 0);
                    while !over.load(Acquire) {
                        let began = Instant::now();
                        drop(held_counted(&table, &wanted));
                        longest = longest.max(began.elapsed());
                        times += 1;
                        std::thread::sleep(Duration::from_micros(200));
                    }
                    (longest, times)
                });
                in_parts(&table, &wanted, parts, 0, usize::MAX, |_| {
                    begun.store(true, Release);
                    let until = Instant::now() + Duration::from_micros(50);
                    while Instant::now() < until {
                        std::hint::spin_loop();
                    }
                    true
                });
                over.store(true, Release);
                waiter.join().unwrap()
            })
        };
        // 2,000 of 50 us: 100 ms held.
        let (whole, _) = longest(false);
        assert!(whole >= Duration::from_millis(60), "waited for the whole walk: {whole:?}");
        // (The least of some runs: the machine may be busy with others.)
        let (least, times) = (0..5).map(|_| longest(true)).min().expect("runs");
        assert!(least < Duration::from_millis(30), "waited for a part: {least:?}");
        assert!(times > 5, "{times} times during the walk");
    }

    #[test]
    fn new_copies_take_fewer_levels_from_the_policys_line() {
        // The policy at 85, new textures stop at 90.
        assert_eq!(pressure_side(70, Some(85), 90), 1024);
        assert_eq!(pressure_side(84, Some(85), 90), 1024);
        assert_eq!(pressure_side(85, Some(85), 90), 512);
        assert_eq!(pressure_side(89, Some(85), 90), 512);
        assert_eq!(pressure_side(90, Some(85), 90), 256);
        assert_eq!(pressure_side(120, Some(85), 90), 256);
        // A line above the stop: from the line straight to 256.
        assert_eq!(pressure_side(93, Some(95), 90), 1024);
        assert_eq!(pressure_side(95, Some(95), 90), 256);
        // Without the policy, the steps of before.
        assert_eq!(pressure_side(91, None, 90), 1024);
        assert_eq!(pressure_side(92, None, 90), 512);
        assert_eq!(pressure_side(97, None, 90), 256);
    }

    #[test]
    fn the_512_step_moves_halfway_to_the_room_line_when_asked() {
        // Off: at the policy's line, as before.
        assert_eq!(midway(85, 90, false), 85);
        assert_eq!(pressure_side(86, Some(midway(85, 90, false)), 90), 512);
        // On: from 87 %, where play-20261128-105108-fast-softpages stood at
        // 85 to 88 % for minutes.
        assert_eq!(midway(85, 90, true), 87);
        assert_eq!(pressure_side(86, Some(midway(85, 90, true)), 90), 1024);
        assert_eq!(pressure_side(87, Some(midway(85, 90, true)), 90), 512);
        assert_eq!(pressure_side(90, Some(midway(85, 90, true)), 90), 256);
        // A line at or above the stop is left where it is.
        assert_eq!(midway(95, 90, true), 95);
    }

    #[test]
    fn the_targets_room_settles_once_the_world_is_up() {
        const MB: u64 = 1 << 20;
        let most = 3_072 * MB;
        // Under half of it: what is left, however long.
        assert_eq!(targets_kept(most, 476 * MB, None, 60_000), most - 476 * MB);
        // Past half (frame 639's 2,169 MB): all of what is left for ten
        // seconds, then at most 256 MB.
        assert_eq!(targets_kept(most, 2_169 * MB, Some(26_000), 30_000), most - 2_169 * MB);
        assert_eq!(targets_kept(most, 2_311 * MB, Some(26_000), 36_000), 256 * MB);
        // Less left than that: what is left.
        assert_eq!(targets_kept(most, 2_905 * MB, Some(26_000), 120_000), 167 * MB);
        assert_eq!(targets_kept(most, 3_209 * MB, Some(26_000), 240_000), 0);
=======

    /// A mipped BC texture in the PC's memory that the card reads
    /// ([`textures_in_pc`]): the runtime takes the heap (custom, no CPU
    /// access, the PC's pool) for a texture of the card's own layout (from
    /// foxhound 0.2.0-pre.5).
    #[cfg(windows)]
    #[test]
    fn a_texture_can_be_made_in_the_pcs_memory() {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_BC7_UNORM, DXGI_SAMPLE_DESC};
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: plain creation calls with out pointers of ours.
        if unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.is_err() {
            eprintln!("no D3D12 device; not run");
            return;
        }
        let device = device.expect("device");
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: 2048,
            Height: 2048,
            DepthOrArraySize: 1,
            MipLevels: 12,
            Format: DXGI_FORMAT_BC7_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            ..Default::default()
        };
        let mut texture: Option<ID3D12Resource> = None;
        // SAFETY: as above.
        let made = unsafe {
            device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut texture)
        };
        assert!(made.is_ok(), "{made:?}");
        let texture = texture.expect("texture");
        // The steps of a state prelude for its first upload: to the copy
        // destination and back, with and without the aliasing barrier that
        // textures cut from a block get.
        let record = |aliasing: bool| -> windows::core::Result<()> {
            // SAFETY: a list of our own, recorded and closed, never run.
            unsafe {
                let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                let list: ID3D12GraphicsCommandList =
                    device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
                if aliasing {
                    list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                        Type: D3D12_RESOURCE_BARRIER_TYPE_ALIASING,
                        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                        Anonymous: D3D12_RESOURCE_BARRIER_0 {
                            Aliasing: std::mem::ManuallyDrop::new(D3D12_RESOURCE_ALIASING_BARRIER {
                                pResourceBefore: std::mem::ManuallyDrop::new(None),
                                pResourceAfter: std::mem::transmute_copy(&texture),
                            }),
                        },
                    }]);
                }
                let transition = |before, after| D3D12_RESOURCE_BARRIER {
                    Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
                    Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                    Anonymous: D3D12_RESOURCE_BARRIER_0 {
                        Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                            pResource: std::mem::transmute_copy(&texture),
                            Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                            StateBefore: before,
                            StateAfter: after,
                        }),
                    },
                };
                list.ResourceBarrier(&[transition(D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST)]);
                list.ResourceBarrier(&[transition(D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)]);
                list.Close()
            }
        };
        assert!(record(false).is_ok(), "{:?}", record(false));
        // (the runtime refuses an aliasing barrier on a texture of its own
        // allocation, which is why the prelude gives one only to textures in
        // the card's memory, cut from blocks: run pre5-test6)
        assert!(record(true).is_err());
    }

    /// Textures go into the PC's memory only while the shared memory is under
    /// three quarters of its budget (foxhound's rule), and never while the PC
    /// is short of memory or the commit is critical (ours, for `--low-memory`).
    #[test]
    fn pc_memory_takes_textures_only_with_room_and_no_pressure() {
        let gb = 1u64 << 30;
        let shared = |used: u64| Some([13 * gb, 13 * gb, 16 * gb, used]);
        assert!(pc_room_for(shared(4 * gb), false, false));
        assert!(!pc_room_for(shared(12 * gb), false, false), "at three quarters");
        assert!(!pc_room_for(shared(4 * gb), true, false), "the PC short of memory");
        assert!(!pc_room_for(shared(4 * gb), false, true), "the commit critical");
        assert!(!pc_room_for(Some([13 * gb, 13 * gb, 0, 0]), false, false), "no shared budget");
        assert!(!pc_room_for(None, false, false));
    }
    use crate::object::slot;

    // Slot eviction's tests: memory stack by skornuta (skornuta/victory-memory-stack 57fb136,
    // GPL-3.0).

    /// Between the lines nothing starts; over the high one eviction starts
    /// and takes the excess over the low one, a capped step at a time, until
    /// the card is under the low one.
    #[test]
    fn slot_eviction_starts_high_and_stops_low() {
        let (budget, high, low, cap) = (1000, 85, 75, 50);
        // Idle between the lines: nothing.
        assert_eq!(slot_plan(false, budget, 800, high, low, cap), (false, 0));
        assert_eq!(slot_plan(false, budget, 850, high, low, cap), (false, 0));
        // Over the high line: on, down toward the low one, capped.
        assert_eq!(slot_plan(false, budget, 900, high, low, cap), (true, 50));
        assert_eq!(slot_plan(false, budget, 860, high, low, cap), (true, 50));
        // On, between the lines: it goes on (the line it stops at is the low one).
        assert_eq!(slot_plan(true, budget, 800, high, low, cap), (true, 50));
        assert_eq!(slot_plan(true, budget, 770, high, low, cap), (true, 20));
        // Under the low line: off, and it stays off until the high one again.
        assert_eq!(slot_plan(true, budget, 750, high, low, cap), (false, 0));
        assert_eq!(slot_plan(false, budget, 840, high, low, cap), (false, 0));
    }

    #[test]
    fn the_frame_ring_says_the_frame_at_a_time_back() {
        let ring: std::collections::VecDeque<(u64, u64)> = [(100, 1_000), (114, 2_000), (130, 3_000)].into();
        assert_eq!(frame_at(&ring, 2_500), Some(114));
        assert_eq!(frame_at(&ring, 3_000), Some(130));
        assert_eq!(frame_at(&ring, 999), None, "the ring does not reach back that far");
    }

    /// The oldest copies go first, until their bytes cover the need; the
    /// answer is sorted by address.
    #[test]
    fn the_oldest_copies_covering_the_need_go() {
        let copies = vec![(0x300, 30, 10), (0x100, 10, 10), (0x200, 20, 10), (0x400, 40, 10)];
        assert_eq!(oldest_covering(copies.clone(), 15), vec![0x100, 0x200]);
        assert_eq!(oldest_covering(copies.clone(), 10), vec![0x100]);
        assert_eq!(oldest_covering(copies.clone(), 0), Vec::<usize>::new());
        assert_eq!(oldest_covering(copies, 1000), vec![0x100, 0x200, 0x300, 0x400]);
    }

    /// A slot's table stamp is the frame plus one in 31 bits: "seen since
    /// the cutoff" holds for a frame after it, also across the wrap, and
    /// never for a slot never seen.
    #[test]
    fn a_slot_seen_by_a_table_after_the_cutoff_is_seen_since() {
        use crate::descriptor::host::seen_since;
        let stamp = |frame: u64| (frame as u32).wrapping_add(1) & 0x7fff_ffff;
        assert!(seen_since(stamp(1_000), 900, 1_010));
        assert!(!seen_since(stamp(900), 900, 1_010), "at the cutoff is not after it");
        assert!(!seen_since(stamp(800), 900, 1_010));
        assert!(!seen_since(0, 900, 1_010), "never seen");
        // The read bit set: the same.
        assert!(seen_since(stamp(1_000) | 1 << 31, 900, 1_010));
        // Across the 31-bit wrap.
        let top = (1u64 << 31) - 3;
        assert!(seen_since(stamp(top + 5), top, top + 10));
        assert!(!seen_since(stamp(top - 1), top, top + 10));
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    }

    #[test]
    fn a8_unorm_is_not_in_the_r8_typeless_family() {
        // DXGI_FORMAT values: 60 R8_TYPELESS, 61 R8_UNORM, 62 R8_UINT,
        // 63 R8_SNORM, 64 R8_SINT, 65 A8_UNORM. The R8 typeless family is
        // 60..=64; A8_UNORM has no typeless family and cannot be cast to R8,
        // so it must stand alone rather than fold into R8_TYPELESS.
        assert_eq!(family(60), 60);
        for f in 61..=64 {
            assert_eq!(family(f), 60);
        }
        assert_eq!(family(65), 65);
        // Boundaries: 59 belongs to the preceding family, 66 is unmapped.
        assert_eq!(family(59), 53);
        assert_eq!(family(66), 66);
    }

    type Release = extern "system" fn(This) -> u32;
    type Map = extern "system" fn(This, u32, *const c_void, *mut *mut u8) -> HRESULT;
    type Address = extern "system" fn(This) -> u64;

    const PROPERTIES: HeapProperties = HeapProperties {
        kind: 1,
        cpu_pages: 0,
        pool: 0,
        creation_nodes: 0,
        visible_nodes: 0,
    };

    fn buffer(width: u64) -> ResourceDesc {
        ResourceDesc {
            dimension: BUFFER,
            alignment: 0,
            width,
            height: 1,
            depth_or_array_size: 1,
            mip_levels: 1,
            format: 0,
            sample_count: 1,
            sample_quality: 0,
            layout: 1,
            flags: 0,
        }
    }

<<<<<<< HEAD
=======
    /// The terrain's page table (unordered access alone, 175 KiB with its
    /// levels) is made with its view; a target, a depth texture, a texture
    /// the title fills, a buffer and a big unordered-access texture wait
    /// for their first use, and a limit of 0 leaves all to wait.
    #[test]
    fn small_unordered_textures_are_made_with_their_views() {
        const MIB: u64 = 1 << 20;
        let with = |d: ResourceDesc, flags: u32| ResourceDesc { flags, ..d };
        let page_table = with(texture(256, 256, 57, 6), 0x4);
        assert!(made_with_view(&page_table, MIB));
        assert!(!made_with_view(&page_table, 0));
        // 256 x 256 x 2 bytes and a third: over 170 KiB, under 175.
        assert!(!made_with_view(&page_table, 170 << 10));
        assert!(made_with_view(&page_table, 175 << 10));
        // Named by the lists that bind them: target, depth, target with unordered access.
        for flags in [0x1, 0x2, 0x5] {
            assert!(!made_with_view(&with(texture(256, 256, 57, 6), flags), MIB), "flags {flags:#x}");
        }
        // Filled by the title: the texture pass makes it.
        assert!(!made_with_view(&texture(256, 256, 57, 6), MIB));
        assert!(!made_with_view(&with(buffer(4096), 0x4), MIB));
        // A full-screen half-float texture (28.8 MiB at 2560x1440) waits.
        assert!(!made_with_view(&with(texture(2560, 1440, 10, 1), 0x4), MIB));
        // Block-compressed: by blocks (1024x1024 BC1 is 512 KiB).
        assert!(made_with_view(&with(texture(1024, 1024, 71, 1), 0x4), 512 << 10));
        assert!(!made_with_view(&with(texture(1024, 1024, 71, 1), 0x4), (512 << 10) - 1));
    }

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    fn texture(width: u64, height: u32, format: u32, mips: u16) -> ResourceDesc {
        ResourceDesc {
            dimension: 3,
            width,
            height,
            format,
            mip_levels: mips,
            layout: 0,
            ..buffer(0)
        }
    }

    fn heap(size: u64) -> This {
        let desc = HeapDesc {
            size,
            properties: PROPERTIES,
            alignment: 0,
            flags: 0,
        };
        let mut heap = std::ptr::null();
        assert_eq!(
            create_heap(std::ptr::null(), &desc, &HEAP_IIDS[0], &mut heap),
            S_OK
        );
        heap
    }

<<<<<<< HEAD
=======
    /// Only a resource made at an address the title mapped can lose its
    /// memory while it lives (`crate::texture::staged` asks only of those).
    #[test]
    fn only_resources_at_a_title_address_may_lose_their_memory() {
        let null = std::ptr::null();
        let committed = test_buffer(256);
        assert!(!at_title_address(committed));
        let heap = heap(KIB_64);
        let mut placed = null;
        assert_eq!(create_placed(null, heap, 0, &texture(64, 64, 28, 1), 0, null.cast(), &RESOURCE_IIDS[0], &mut placed), S_OK);
        assert!(!at_title_address(placed));
        let title = vec![0u8; KIB_64 as usize];
        let mut at = null;
        assert_eq!(
            create_at_address(null, title.as_ptr() as u64, &texture(64, 64, 28, 1), 0, null.cast(), &RESOURCE_IIDS[0], &mut at),
            S_OK
        );
        assert!(at_title_address(at));
        assert!(!at_title_address(null));
        for r in [committed, placed, at, heap] {
            slot::<Release>(r, 0x10)(r);
        }
    }

>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    #[test]
    fn heaps_are_zeroed_aligned_memory() {
        let heap = heap(1 << 20);
        // SAFETY: a heap we just made.
        let memory = unsafe { &(*heap.cast::<Heap>()).memory };
        assert_eq!(memory.ptr.as_ptr() as u64 % KIB_64, 0);
        let mut back = std::mem::MaybeUninit::<HeapDesc>::uninit();
        slot::<extern "system" fn(This, *mut HeapDesc)>(heap, 0x40)(heap, back.as_mut_ptr());
        // SAFETY: written above.
        assert_eq!(unsafe { back.assume_init() }.size, 1 << 20);
        assert_eq!(slot::<Release>(heap, 0x10)(heap), 0);

        let bad = HeapDesc {
            size: 1 << 20,
            properties: PROPERTIES,
            alignment: 3,
            flags: 0,
        };
        let mut out = std::ptr::null();
        assert_eq!(
            create_heap(std::ptr::null(), &bad, &HEAP_IIDS[0], &mut out),
            E_INVALIDARG
        );
    }

    #[test]
    fn device_setup_heap_properties_and_resources_at_addresses() {
        let device = crate::device::device();
        // GetCustomHeapProperties (0xd0): the struct comes back through the
        // hidden first argument, which is also returned.
        type Custom =
            extern "system" fn(*mut HeapProperties, This, u32, u32) -> *mut HeapProperties;
        let mut p = PROPERTIES;
        let back = slot::<Custom>(device, 0xd0)(&mut p, device, 1, 2);
        assert_eq!(back, &raw mut p);
        assert_eq!(
            (
                p.kind,
                p.cpu_pages,
                p.pool,
                p.creation_nodes,
                p.visible_nodes
            ),
            (4, 3, 1, 1, 1),
            "upload: custom, write-back, L0"
        );
        slot::<Custom>(device, 0xd0)(&mut p, device, 1, 1);
        assert_eq!(p.cpu_pages, 1, "default: not CPU-visible");

        // 0x428: a buffer over memory the title owns, as the title asks.
        type At = extern "system" fn(
            This,
            u64,
            *const ResourceDesc,
            u32,
            *const c_void,
            *const Iid,
            *mut This,
        ) -> HRESULT;
        let memory = vec![0u8; 0x1_0000];
        let address = memory.as_ptr() as u64;
        let mut r = std::ptr::null();
        let create = slot::<At>(device, 0x428);
        let desc = buffer(0x1_0000);
        let null = std::ptr::null();
        assert_eq!(
            create(
                device,
                address,
                &desc,
                u32::MAX,
                null,
                &RESOURCE_IIDS[0],
                &mut r
            ),
            0
        );
        assert_eq!(slot::<Address>(r, 0x58)(r), address);
        assert_eq!(slot::<Release>(r, 0x10)(r), 0);
        // The title's memory is still there after the release.
        assert_eq!(memory[0xffff], 0);
        assert_ne!(
            create(device, 0, &desc, u32::MAX, null, &RESOURCE_IIDS[0], &mut r),
            0
        );
    }

    #[test]
    fn sizes_cover_every_mip() {
        let size = |d: &ResourceDesc| footprint(d).map(|i| i.size);
        assert_eq!(size(&buffer(256)), Some(KIB_64));
        // Textures take their console layout and its alignment (4 KiB
        // standard swizzle when the description leaves it to the library):
        // 512x512 BC7 with 10 mips is 0x56000 bytes, 4 KiB aligned, as on
        // the console.
        let layout = |d: &ResourceDesc| texture_layout(d).unwrap().size;
        let rgba = texture(256, 256, 28, 0);
        assert_eq!(size(&rgba), Some(layout(&rgba).next_multiple_of(4096)));
        let bc7 = footprint(&texture(512, 512, 98, 10));
        let console = AllocationInfo {
            size: 0x56000,
            alignment: 0x1000,
        };
        assert_eq!(bc7, Some(console));
        assert!(layout(&rgba) >= 4 * (256 * 256 * 4) / 3, "every mip");
        // BC1 is 8 bytes per 4x4 block: 1024x1024, one mip = 512 KiB.
        assert_eq!(size(&texture(1024, 1024, 71, 1)), Some(512 << 10));
        assert_eq!(size(&texture(16, 16, 66, 1)), None, "1-bit format");
        // Linear layout (1) and an explicit mode (64 KiB display, 0x10a).
        let linear = ResourceDesc {
            layout: 1,
            ..texture(100, 60, 28, 1)
        };
        assert_eq!(
            texture_layout(&linear).unwrap().planes[0]
                .layout
                .desc
                .swizzle
                .0,
            0
        );
        let display = ResourceDesc {
            layout: 0x10a,
            ..texture(100, 60, 28, 1)
        };
        assert_eq!(
            texture_layout(&display).unwrap().planes[0]
                .layout
                .desc
                .swizzle
                .0,
            10
        );

        let mut info = AllocationInfo {
            size: 0,
            alignment: 0,
        };
        let descs = [buffer(100), texture(256, 256, 28, 0)];
        allocation_info(&mut info, std::ptr::null(), 0, 2, descs.as_ptr());
        assert_eq!(
            info,
            AllocationInfo {
                size: KIB_64 + size(&descs[1]).unwrap(),
                alignment: KIB_64
            }
        );
        allocation_info(&mut info, std::ptr::null(), 0, 1, &texture(1, 1, 999, 1));
        assert_eq!(info.size, u64::MAX);
    }

    #[test]
    fn upload_footprints_follow_the_pc_rules() {
        let null = std::ptr::null();
        let mut layouts = [NO_FOOTPRINT; 2];
        let (mut rows, mut sizes, mut total) = ([0; 2], [0; 2], 0);
        let mut footprints = |desc: &ResourceDesc, first, count| {
            let (l, r, s) = (layouts.as_mut_ptr(), rows.as_mut_ptr(), sizes.as_mut_ptr());
            copyable_footprints(null, desc, first, count, 0, l, r, s, &mut total);
            (layouts, rows, sizes, total)
        };
        // 100x60 RGBA8, 2 mips: 400-byte rows pitched to 512.
        let (l, r, s, t) = footprints(&texture(100, 60, 28, 2), 0, 2);
        assert_eq!((l[0].row_pitch, r[0], s[0]), (512, 60, 400));
        // Mip 1 (50x30, 200-byte rows) starts after 59 pitched rows and one
        // packed row, rounded up to 512.
        assert_eq!(l[1].offset, (512 * 59 + 400u64).next_multiple_of(512));
        assert_eq!((l[1].width, l[1].height, r[1]), (50, 30, 30));
        assert_eq!(t, l[1].offset + 256 * 29 + 200);
        // BC1: rows of 4x4 blocks, 8 bytes each.
        let (_, r, s, _) = footprints(&texture(64, 64, 71, 1), 0, 1);
        assert_eq!((r[0], s[0]), (16, 128));
        let (_, _, _, t) = footprints(&texture(64, 64, 71, 1), 1, 1);
        assert_eq!(t, u64::MAX, "no second subresource");
    }

    #[test]
    fn depth_stencil_footprints_follow_the_pc_plane_order() {
        // Native D3D12 reports the same layout for both depth/stencil families
        // and their view formats. Mips vary fastest, then array slices, then planes.
        let expected = [
            (512, 39, 16, 8),
            (4_608, 39, 8, 4),
            (6_656, 39, 16, 8),
            (10_752, 39, 8, 4),
            (12_800, 60, 16, 8),
            (16_896, 60, 8, 4),
            (18_944, 60, 16, 8),
            (23_040, 60, 8, 4),
        ];
        for format in (19..=22).chain(44..=47) {
            let desc = ResourceDesc {
                depth_or_array_size: 2,
                ..texture(16, 8, format, 2)
            };
            let mut layouts = [NO_FOOTPRINT; 8];
            let (mut rows, mut sizes, mut total) = ([0; 8], [0; 8], 0);
            copyable_footprints(
                std::ptr::null(),
                &desc,
                0,
                8,
                512,
                layouts.as_mut_ptr(),
                rows.as_mut_ptr(),
                sizes.as_mut_ptr(),
                &mut total,
            );

            assert_eq!(
                layouts.map(|l| (l.offset, l.format, l.width, l.height)),
                expected,
                "format {format}"
            );
            assert!(
                layouts.iter().all(|l| l.depth == 1 && l.row_pitch == 512),
                "format {format}"
            );
            assert_eq!(rows, [8, 4, 8, 4, 8, 4, 8, 4], "format {format}");
            assert_eq!(sizes, [64, 32, 64, 32, 16, 8, 16, 8], "format {format}");
            assert_eq!(total, 24_072, "format {format}");
            assert!(subresource(&desc, 8).is_none(), "format {format}");
        }
    }

    /// A 4x4 texture filled from a title buffer through our list and queue,
    /// then read back from the host GPU.
    #[cfg(windows)]
    #[test]
    fn buffer_data_reaches_the_host_texture() {
        use windows::Win32::Graphics::Direct3D12::*;
        let Some(host) = crate::host::host() else {
            return; // no host GPU here
        };
        let null = std::ptr::null();
        let iid = &RESOURCE_IIDS[0];
        const COPY_DEST: u32 = 0x400;
        let (mut image, mut source) = (null, null);
        let rgba = texture(4, 4, 28, 1);
        assert_eq!(
            create_committed(
                null,
                &PROPERTIES,
                0,
                &rgba,
                COPY_DEST,
                null.cast(),
                iid,
                &mut image
            ),
            S_OK
        );
        assert_eq!(
            create_committed(
                null,
                &PROPERTIES,
                0,
                &buffer(1024),
                0,
                null.cast(),
                iid,
                &mut source
            ),
            S_OK
        );
        let (data, _) = buffer_bytes(source).unwrap();
        // SAFETY: the buffer holds 1024 bytes.
        let bytes = unsafe { std::slice::from_raw_parts_mut(data, 1024) };
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }

        let queue_iid = guid(
            0x0ec870a6,
            0x5d7e,
            0x4c22,
            [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
        );
        let allocator_iid = guid(
            0x6102dee4,
            0xaf59,
            0x4b09,
            [0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24],
        );
        let list_iid = guid(
            0x5b160d0f,
            0xac1b,
            0x4185,
            [0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55],
        );
        let (mut queue, mut allocator, mut list) = (null, null, null);
        let queue_desc = [0u32; 4];
        assert_eq!(
            crate::queue::create(null, queue_desc.as_ptr().cast(), &queue_iid, &mut queue),
            S_OK
        );
        assert_eq!(
            crate::list::create_allocator(null, 0, &allocator_iid, &mut allocator),
            S_OK
        );
        assert_eq!(
            crate::list::create_list(null, 0, 0, allocator, null, &list_iid, &mut list),
            S_OK
        );

        #[repr(C)]
        struct Location {
            resource: This,
            kind: u32,
            footprint: PlacedFootprint,
        }
        let rows = PlacedFootprint {
            offset: 0,
            format: 28,
            width: 4,
            height: 4,
            depth: 1,
            row_pitch: 256,
        };
        let to = Location {
            resource: image,
            kind: 0,
            footprint: PlacedFootprint { offset: 0, ..rows },
        };
        let from = Location {
            resource: source,
            kind: 1,
            footprint: rows,
        };
        type Copy =
            extern "system" fn(This, *const Location, u32, u32, u32, *const Location, *const u8);
        slot::<Copy>(list, 0x80)(list, &to, 0, 0, 0, &from, null.cast());
        slot::<extern "system" fn(This) -> HRESULT>(list, 0x48)(list);
        slot::<extern "system" fn(This, u32, *const This)>(queue, 0x50)(queue, 1, &list);

        // Read the host texture back into a readback buffer.
        let readback_heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_READBACK,
            ..Default::default()
        };
        let readback_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 1024,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut readback: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a readback buffer.
        unsafe {
            host.device
                .CreateCommittedResource(
                    &readback_heap,
                    D3D12_HEAP_FLAG_NONE,
                    &readback_desc,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    None,
                    &mut readback,
                )
                .unwrap();
        }
        let readback = readback.unwrap();
        let host_image = host_resource(image).unwrap();
        let back = host.new_list().unwrap();
        let (_, before) = host_transition(image, 0x800).unwrap();
        // The upload list holds the texture until it is reset.
        assert!(std::sync::Arc::strong_count(&host_copy(image).unwrap()) > 2);
        use windows::core::Interface;
        let out_to = Location {
            resource: readback.as_raw().cast_const().cast(),
            kind: 1,
            footprint: rows,
        };
        let out_from = Location {
            resource: host_image.as_raw().cast_const().cast(),
            kind: 0,
            footprint: to.footprint,
        };
        // SAFETY: an open list, live resources, locations in the host layout.
        unsafe {
            back.list.ResourceBarrier(&[crate::host::transition(
                host_image,
                D3D12_RESOURCE_STATES(before as i32),
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            back.list.CopyTextureRegion(
                (&raw const out_to).cast(),
                0,
                0,
                0,
                (&raw const out_from).cast(),
                None,
            );
        }
        back.close();
        host.execute(&[&back]);
        let mut mapped = std::ptr::null_mut();
        // SAFETY: the copy finished (execute waits); the buffer is 1024 bytes.
        let read = unsafe {
            readback
                .Map(
                    0,
                    Some(&D3D12_RANGE {
                        Begin: 0,
                        End: 1024,
                    }),
                    Some(&mut mapped),
                )
                .unwrap();
            std::slice::from_raw_parts(mapped.cast::<u8>(), 1024)
        };
        for row in 0..4 {
            let at = row * 256;
            assert_eq!(read[at..at + 16], bytes[at..at + 16], "row {row}");
        }
    }

<<<<<<< HEAD
    /// An uploaded view must copy its first GPU writer, reuse the copy while
    /// the writer is unchanged, and refresh it when a different writer is sampled.
    #[cfg(all(windows, feature = "diagnostics"))]
    #[test]
    fn alias_after_title_upload_copies_the_gpu_atlas_and_tracks_its_source() {
        use std::sync::atomic::Ordering::Relaxed;
        use windows::Win32::Graphics::Direct3D12::*;

        let Some(host) = crate::host::host() else {
            eprintln!("skipping texture alias readback: no D3D12 device");
            return;
        };
        let null = std::ptr::null();
        let mut view = null;
        let source_desc = ResourceDesc {
            flags: 4,
            ..texture(4, 4, 42, 1)
        };
        let make_source = || {
            let mut source = null;
            assert_eq!(
                create_committed(
                    null,
                    &PROPERTIES,
                    0,
                    &source_desc,
                    0,
                    null.cast(),
                    &RESOURCE_IIDS[0],
                    &mut source,
                ),
                S_OK
            );
            source
        };
        let source = make_source();
        let next_source = make_source();
        assert_eq!(
            create_at_address(
                null,
                resource(source).data() as u64,
                &texture(4, 4, 67, 1),
                0,
                null.cast(),
                &RESOURCE_IIDS[0],
                &mut view,
            ),
            S_OK
        );
        resource(view).host.placed.store(true, Relaxed);
        assert_eq!(alias_of(view), Some(source));
        let sampled = host_resource(view).unwrap();
        let write_pattern = |list: &crate::host::HostList, target: This, value: u32| {
            let written = host_resource(target).unwrap();
            let (upload, data) = host.upload_buffer(1024).unwrap();
            // SAFETY: four rows of four texels fit in the mapped upload. The
            // list retains the upload until the GPU has consumed the copy.
            unsafe {
                for row in 0..4 {
                    for x in 0..4 {
                        data.add(row * 256 + x * 4)
                            .cast::<u32>()
                            .write_unaligned(value);
                    }
                }
                let dst = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(written),
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                        SubresourceIndex: 0,
                    },
                };
                let src = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&upload),
                    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                        PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                            Offset: 0,
                            Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                                Format: written.GetDesc().Format,
                                Width: 4,
                                Height: 4,
                                Depth: 1,
                                RowPitch: 256,
                            },
                        },
                    },
                };
                crate::list::ensure_state(list, target, D3D12_RESOURCE_STATE_COPY_DEST.0 as u32);
                list.list.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
            }
            list.keep(&upload);
        };
        let packed_light = 0x8c02_0100;
        let marker = 0x1234_5678;
        let next_light = 0x4a03_0201;
        let seed = host.new_list().unwrap();
        write_pattern(&seed, source, packed_light);
        write_pattern(&seed, next_source, next_light);
        seed.close();
        host.execute(&[&seed]);

        let list = host.new_list().unwrap();
        let read_view = || {
            crate::list::ensure_state(&list, view, D3D12_RESOURCE_STATE_COPY_SOURCE.0 as u32);
            crate::capture::read_back(&host.device, &list.list, sampled).unwrap()
        };
        crate::texture::upload(&list, view, sampled);
        assert!(crate::texture::alias(&list, view, source));
        let after_upload = read_view();
        // Only change the destination. An unnecessary second copy from the
        // same writer would overwrite this marker with the first pattern.
        write_pattern(&list, view, marker);
        assert!(crate::texture::alias(&list, view, source));
        let after_repeat = read_view();
        // The new writer has no earlier use on this list. Only its identity
        // can trigger the refresh, independently of any source transition.
        assert!(crate::texture::alias(&list, view, next_source));
        let after_switch = read_view();
        list.close();
        host.execute(&[&list]);
        let first_texel =
            |(readback, rows): (ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)| {
                let mut mapped = std::ptr::null_mut();
                // SAFETY: the completed copy contains at least one 32-bit texel.
                unsafe {
                    readback.Map(0, None, Some(&mut mapped)).unwrap();
                    let texel = mapped
                        .cast::<u8>()
                        .add(rows.Offset as usize)
                        .cast::<u32>()
                        .read_unaligned();
                    readback.Unmap(0, None);
                    texel
                }
            };
        resource_release(view);
        resource_release(next_source);
        resource_release(source);
        let [first, repeated, switched] =
            [after_upload, after_repeat, after_switch].map(first_texel);
        eprintln!("alias readbacks: {first:#010x}, {repeated:#010x}, {switched:#010x}");
        assert_eq!(first, packed_light, "the view kept the title upload");
        assert_eq!(repeated, marker, "the unchanged writer was copied again");
        assert_eq!(
            switched, next_light,
            "the new writer did not refresh the view"
        );
    }

=======
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    /// A 16-bit depth texture the title also asks unordered access for gets
    /// a colour twin, and the host copies one into the other, both ways: a
    /// pattern put into the twin is copied to the depth texture, the twin
    /// is overwritten with zeros, and the pattern comes back from the depth
    /// texture. A copy the host does not allow ends the test (with the
    /// debug layer's message under `VICTORY_D3D12_DEBUG=1` in a diagnostics
    /// build).
    #[cfg(windows)]
    #[test]
    fn a_depth_texture_and_its_twin_copy_into_each_other() {
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_SAMPLE_DESC};
        let Some(host) = crate::host::host() else {
            return; // no host GPU here
        };
        let null = std::ptr::null();
        const DEPTH_WRITE: u32 = 0x10;
        let desc = ResourceDesc {
            flags: 6,
            ..texture(4, 4, 55, 1)
        };
        let mut depth = null;
        assert_eq!(
            create_committed(
                null,
                &PROPERTIES,
                0,
                &desc,
                DEPTH_WRITE,
                null.cast(),
                &RESOURCE_IIDS[0],
                &mut depth
            ),
            S_OK
        );
        let host_depth = host_resource(depth).unwrap();
        let Some(twin) = twin_resource(depth) else {
            return; // twins are turned off
        };
        // SAFETY: live resources.
        let (d, t) = unsafe { (host_depth.GetDesc(), twin.GetDesc()) };
        // Both R16 typeless: one a depth texture, one with unordered access.
        assert_eq!((d.Format.0, d.Flags.0), (53, 2));
        assert_eq!((t.Format.0, t.Flags.0), (53, 4));

        // Four rows of four 16-bit texels, 256 bytes apart as copies place
        // them: the pattern, then as many zeros.
        let mut pattern = vec![0u8; 1024];
        for row in 0..4 {
            for b in 0..8 {
                pattern[row * 256 + b] = (1 + row * 8 + b) as u8;
            }
        }
        let (upload, data) = host.upload_buffer(2048).unwrap();
        // SAFETY: the buffer's mapping, 2048 bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(pattern.as_ptr(), data, 1024);
            std::ptr::write_bytes(data.add(1024), 0, 1024);
        }
        let readback_heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_READBACK,
            ..Default::default()
        };
        let readback_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 1024,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut readback: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a readback buffer.
        unsafe {
            host.device
                .CreateCommittedResource(
                    &readback_heap,
                    D3D12_HEAP_FLAG_NONE,
                    &readback_desc,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    None,
                    &mut readback,
                )
                .unwrap();
        }
        let readback = readback.unwrap();

        // A texture's one subresource; the four rows of a buffer at `offset`.
        let whole = |texture: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: a borrowed pointer the location never releases.
            pResource: unsafe { std::mem::transmute_copy(texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        let rows = |buffer: &ID3D12Resource, offset: u64| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as above.
            pResource: unsafe { std::mem::transmute_copy(buffer) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: offset,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT(53),
                        Width: 4,
                        Height: 4,
                        Depth: 1,
                        RowPitch: 256,
                    },
                },
            },
        };
        let (written, tested, source, dest) = (
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_DEPTH_WRITE,
            D3D12_RESOURCE_STATE_COPY_SOURCE,
            D3D12_RESOURCE_STATE_COPY_DEST,
        );
        let moved = crate::host::transition;
        let list = host.new_list().unwrap();
        // SAFETY: an open list and live resources; the two textures are one
        // size in one format family.
        unsafe {
            let l = &list.list;
            // The pattern into the twin, the twin into the depth texture.
            l.ResourceBarrier(&[moved(twin, written, dest), moved(host_depth, tested, dest)]);
            l.CopyTextureRegion(&whole(twin), 0, 0, 0, &rows(&upload, 0), None);
            l.ResourceBarrier(&[moved(twin, dest, source)]);
            l.CopyResource(host_depth, twin);
            // Zeros over the twin, then the depth texture back into it.
            l.ResourceBarrier(&[moved(twin, source, dest)]);
            l.CopyTextureRegion(&whole(twin), 0, 0, 0, &rows(&upload, 1024), None);
            l.ResourceBarrier(&[moved(host_depth, dest, source)]);
            l.CopyResource(twin, host_depth);
            // The twin read back; both textures to the states they had.
            l.ResourceBarrier(&[moved(twin, dest, source)]);
            l.CopyTextureRegion(&rows(&readback, 0), 0, 0, 0, &whole(twin), None);
            l.ResourceBarrier(&[
                moved(twin, source, written),
                moved(host_depth, source, tested),
            ]);
        }
        list.close();
        host.execute(&[&list]);
        let mut mapped = std::ptr::null_mut();
        // SAFETY: the copies finished (execute waits); the buffer is 1024 bytes.
        let read = unsafe {
            readback
                .Map(
                    0,
                    Some(&D3D12_RANGE {
                        Begin: 0,
                        End: 1024,
                    }),
                    Some(&mut mapped),
                )
                .unwrap();
            std::slice::from_raw_parts(mapped.cast::<u8>(), 1024)
        };
        for row in 0..4 {
            let at = row * 256;
            assert_eq!(read[at..at + 8], pattern[at..at + 8], "row {row}");
        }
    }

    /// A depth texture with a stencil plane that the title also asks
    /// unordered access for gets a twin of the stencil plane, and what
    /// shaders write there is in the stencil plane once the list is closed:
    /// a pattern put into the twin is read back from the plane.
    #[cfg(windows)]
    #[test]
    fn a_stencil_planes_twin_reaches_the_plane() {
        use std::sync::atomic::Ordering::Relaxed;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_SAMPLE_DESC};
        let Some(host) = crate::host::host() else {
            return; // no host GPU here
        };
        let null = std::ptr::null();
        const DEPTH_WRITE: u32 = 0x10;
        let desc = ResourceDesc {
            flags: 6,
            ..texture(4, 4, 45, 1)
        };
        let mut depth = null;
        assert_eq!(
            create_committed(
                null,
                &PROPERTIES,
                0,
                &desc,
                DEPTH_WRITE,
                null.cast(),
                &RESOURCE_IIDS[0],
                &mut depth
            ),
            S_OK
        );
        let host_depth = host_resource(depth).unwrap();
        let Some(twin) = twin_resource(depth) else {
            return; // twins are turned off
        };
        // SAFETY: live resources.
        let (d, t) = unsafe { (host_depth.GetDesc(), twin.GetDesc()) };
        // R24G8 typeless with depth, R8 typeless with unordered access.
        assert_eq!((d.Format.0, d.Flags.0), (44, 2));
        assert_eq!((t.Format.0, t.Flags.0), (60, 4));

        // Four rows of four texels, 256 bytes apart as copies place them.
        let mut pattern = vec![0u8; 1024];
        for row in 0..4 {
            for b in 0..4 {
                pattern[row * 256 + b] = (1 + row * 4 + b) as u8;
            }
        }
        let (upload, data) = host.upload_buffer(1024).unwrap();
        // SAFETY: the buffer's mapping, 1024 bytes.
        unsafe { std::ptr::copy_nonoverlapping(pattern.as_ptr(), data, 1024) };
        let readback_heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_READBACK,
            ..Default::default()
        };
        let readback_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            // Room for the rows as the host places them (512 bytes apart
            // for the stencil plane on NVIDIA, not 256).
            Width: 4096,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut readback: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a readback buffer.
        unsafe {
            host.device
                .CreateCommittedResource(
                    &readback_heap,
                    D3D12_HEAP_FLAG_NONE,
                    &readback_desc,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    None,
                    &mut readback,
                )
                .unwrap();
        }
        let readback = readback.unwrap();
        // How the host lays the stencil plane (subresource 1) out in a buffer.
        let mut plane = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        // SAFETY: a plain query writing one footprint.
        unsafe {
            host.device
                .GetCopyableFootprints(&d, 1, 1, 0, Some(&mut plane), None, None, None);
        }
        let pattern_rows = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
            Offset: 0,
            Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                Format: DXGI_FORMAT(60),
                Width: 4,
                Height: 4,
                Depth: 1,
                RowPitch: 256,
            },
        };

        // A subresource of a texture; rows of a buffer.
        let whole = |texture: &ID3D12Resource, index: u32| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: a borrowed pointer the location never releases.
            pResource: unsafe { std::mem::transmute_copy(texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: index,
            },
        };
        let rows = |buffer: &ID3D12Resource, placed: D3D12_PLACED_SUBRESOURCE_FOOTPRINT| {
            D3D12_TEXTURE_COPY_LOCATION {
                // SAFETY: as above.
                pResource: unsafe { std::mem::transmute_copy(buffer) },
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: placed,
                },
            }
        };
        let (written, source, dest) = (
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_COPY_SOURCE,
            D3D12_RESOURCE_STATE_COPY_DEST,
        );
        let moved = crate::host::transition;

        // The pattern into the twin, where a shader would write it.
        let fill = host.new_list().unwrap();
        // SAFETY: an open list and live resources.
        unsafe {
            let l = &fill.list;
            l.ResourceBarrier(&[moved(twin, written, dest)]);
            l.CopyTextureRegion(&whole(twin, 0), 0, 0, 0, &rows(&upload, pattern_rows), None);
            l.ResourceBarrier(&[moved(twin, dest, written)]);
        }
        fill.close();
        host.execute(&[&fill]);

        // A list in which a shader writes the twin: closing it copies the
        // twin into the stencil plane.
        let list = host.new_list().unwrap();
        assert!(list.twin_use(depth, true, true));
        list.twins_written();
        list.close();
        host.execute(&[&list]);

        // The stencil plane read back from the state the list left it in.
        let state = host_copy(depth).unwrap().state.load(Relaxed);
        let state = D3D12_RESOURCE_STATES(state as i32);
        let back = host.new_list().unwrap();
        // SAFETY: an open list and live resources; a whole subresource.
        unsafe {
            let l = &back.list;
            l.ResourceBarrier(&[moved(host_depth, state, source)]);
            let (to, from) = (rows(&readback, plane), whole(host_depth, 1));
            l.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            l.ResourceBarrier(&[moved(host_depth, source, state)]);
        }
        back.close();
        host.execute(&[&back]);
        let mut mapped = std::ptr::null_mut();
        // SAFETY: the copies finished (execute waits); the buffer is 4096 bytes.
        let read = unsafe {
            readback
                .Map(
                    0,
                    Some(&D3D12_RANGE {
                        Begin: 0,
                        End: 4096,
                    }),
                    Some(&mut mapped),
                )
                .unwrap();
            std::slice::from_raw_parts(mapped.cast::<u8>(), 4096)
        };
        let pitch = plane.Footprint.RowPitch as usize;
        for row in 0..4 {
            let (at, from) = (row * pitch, row * 256);
            assert_eq!(read[at..at + 4], pattern[from..from + 4], "row {row}");
        }
    }

    /// The depth plane of a depth-stencil texture is drawn from the plane's
    /// twin when the list that wrote the twin closes: class numbers are put
    /// into the twin of a texture in the console's 16-bit depth-stencil
    /// format, and draws with the depth test "equal" at the depth the
    /// title's lighting computes for a class (the number times the float
    /// nearest 1/65535) then cover the texels of that class and no other.
    #[cfg(windows)]
    #[test]
    fn a_depth_planes_twin_is_drawn_into_the_plane() {
        use std::sync::atomic::Ordering::Relaxed;
        use windows::Win32::Foundation::RECT;
        use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_SAMPLE_DESC};
        use windows::core::s;
        let Some(host) = crate::host::host() else {
            return; // no host GPU here
        };
        let null = std::ptr::null();
        const DEPTH_WRITE: u32 = 0x10;
        let desc = ResourceDesc {
            flags: 6,
            ..texture(4, 4, 118, 1)
        };
        let mut depth = null;
        assert_eq!(
            create_committed(
                null,
                &PROPERTIES,
                0,
                &desc,
                DEPTH_WRITE,
                null.cast(),
                &RESOURCE_IIDS[0],
                &mut depth
            ),
            S_OK
        );
        let host_depth = host_resource(depth).unwrap();
        let Some(plane) = twin_plane_resource(depth) else {
            return; // these twins are turned off
        };
        // SAFETY: live resources.
        let (d, t) = unsafe { (host_depth.GetDesc(), plane.GetDesc()) };
        // R24G8 typeless with depth, R16 typeless with unordered access.
        assert_eq!((d.Format.0, d.Flags.0), (44, 2));
        assert_eq!((t.Format.0, t.Flags.0), (53, 4));

        // Four rows of four class numbers (16 bits each), 256 bytes apart
        // as copies place them. 128 and 129 are the classes whose 24-bit
        // depth lies nearest a half step.
        const CLASSES: [u16; 16] = [
            8, 65, 128, 129, 65, 8, 129, 128, 0, 255, 65, 64, 129, 130, 8, 65,
        ];
        let mut pattern = vec![0u8; 1024];
        for (i, class) in CLASSES.into_iter().enumerate() {
            let at = i / 4 * 256 + i % 4 * 2;
            pattern[at..at + 2].copy_from_slice(&class.to_le_bytes());
        }
        let (upload, data) = host.upload_buffer(1024).unwrap();
        // SAFETY: the buffer's mapping, 1024 bytes.
        unsafe { std::ptr::copy_nonoverlapping(pattern.as_ptr(), data, 1024) };
        let buffer = |kind: D3D12_HEAP_TYPE, state: D3D12_RESOURCE_STATES| {
            let heap = D3D12_HEAP_PROPERTIES {
                Type: kind,
                ..Default::default()
            };
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: 1024,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                ..Default::default()
            };
            let mut made: Option<ID3D12Resource> = None;
            // SAFETY: plain creation of a buffer.
            unsafe {
                host.device
                    .CreateCommittedResource(
                        &heap,
                        D3D12_HEAP_FLAG_NONE,
                        &desc,
                        state,
                        None,
                        &mut made,
                    )
                    .unwrap();
            }
            made.unwrap()
        };
        let readback = buffer(D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST);
        // The colour target the draws cover: 4x4, 8 bits a texel.
        let target = {
            let heap = D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..Default::default()
            };
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: 4,
                Height: 4,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT(61),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                ..Default::default()
            };
            let mut made: Option<ID3D12Resource> = None;
            // SAFETY: plain creation of a texture.
            unsafe {
                host.device
                    .CreateCommittedResource(
                        &heap,
                        D3D12_HEAP_FLAG_NONE,
                        &desc,
                        D3D12_RESOURCE_STATE_RENDER_TARGET,
                        None,
                        &mut made,
                    )
                    .unwrap();
            }
            made.unwrap()
        };
        let rows_of = |format: i32| D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
            Offset: 0,
            Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                Format: DXGI_FORMAT(format),
                Width: 4,
                Height: 4,
                Depth: 1,
                RowPitch: 256,
            },
        };
        // A texture's one subresource; rows of a buffer.
        let whole = |texture: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: a borrowed pointer the location never releases.
            pResource: unsafe { std::mem::transmute_copy(texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        let rows = |buffer: &ID3D12Resource, placed: D3D12_PLACED_SUBRESOURCE_FOOTPRINT| {
            D3D12_TEXTURE_COPY_LOCATION {
                // SAFETY: as above.
                pResource: unsafe { std::mem::transmute_copy(buffer) },
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: placed,
                },
            }
        };
        let (written, source, dest, tested, drawn) = (
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_COPY_SOURCE,
            D3D12_RESOURCE_STATE_COPY_DEST,
            D3D12_RESOURCE_STATE_DEPTH_WRITE,
            D3D12_RESOURCE_STATE_RENDER_TARGET,
        );
        let moved = crate::host::transition;

        // The class numbers into the twin, where a shader would write them.
        let fill = host.new_list().unwrap();
        // SAFETY: an open list and live resources.
        unsafe {
            let l = &fill.list;
            l.ResourceBarrier(&[moved(plane, written, dest)]);
            l.CopyTextureRegion(&whole(plane), 0, 0, 0, &rows(&upload, rows_of(53)), None);
            l.ResourceBarrier(&[moved(plane, dest, written)]);
        }
        fill.close();
        host.execute(&[&fill]);

        // A list in which a shader writes the twins: closing it draws the
        // depth plane's twin into the plane.
        let list = host.new_list().unwrap();
        assert!(list.twin_use(depth, true, true));
        list.twins_written();
        list.close();
        host.execute(&[&list]);

        // The draws: a triangle over the target at the depth of a class,
        // as the title's lighting places its rectangles.
        const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants = 1, b0)"
cbuffer Drawn : register(b0) { uint number; };
[RootSignature(RS)]
float4 corner(uint i : SV_VertexID) : SV_Position {
    float z = float(number) * asfloat(0x37800080);
    return float4(float(i & 1) * 4.0 - 1.0, float(i >> 1) * 4.0 - 1.0, z, 1.0);
}
float4 lit() : SV_Target { return 1.0; }
"#;
        let vs = crate::host::compile(SOURCE, s!("corner"), s!("vs_5_1")).unwrap();
        let ps = crate::host::compile(SOURCE, s!("lit"), s!("ps_5_1")).unwrap();
        let code = |bytes: &[u8]| D3D12_SHADER_BYTECODE {
            pShaderBytecode: bytes.as_ptr().cast(),
            BytecodeLength: bytes.len(),
        };
        let mut blend = D3D12_BLEND_DESC::default();
        blend.RenderTarget[0].RenderTargetWriteMask = 0xf;
        let mut formats = [DXGI_FORMAT(0); 8];
        formats[0] = DXGI_FORMAT(61);
        // SAFETY: plain creation; the description points at live data.
        let (signature, pipeline) = unsafe {
            let signature: ID3D12RootSignature =
                host.device.CreateRootSignature(0, &vs[..]).unwrap();
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&signature),
                VS: code(&vs[..]),
                PS: code(&ps[..]),
                BlendState: blend,
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                // As the title's lighting: test "equal", nothing written.
                DepthStencilState: D3D12_DEPTH_STENCIL_DESC {
                    DepthEnable: true.into(),
                    DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ZERO,
                    DepthFunc: D3D12_COMPARISON_FUNC_EQUAL,
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                RTVFormats: formats,
                DSVFormat: DXGI_FORMAT(45),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                ..Default::default()
            };
            let pipeline: ID3D12PipelineState =
                host.device.CreateGraphicsPipelineState(&desc).unwrap();
            (signature, pipeline)
        };
        let state = host_copy(depth).unwrap().state.load(Relaxed);
        let state = D3D12_RESOURCE_STATES(state as i32);
        let colour = host.rtv(Some(&target), None);
        let depth_view = host.dsv(
            host_depth,
            Some(&D3D12_DEPTH_STENCIL_VIEW_DESC {
                Format: DXGI_FORMAT(45),
                ViewDimension: D3D12_DSV_DIMENSION_TEXTURE2D,
                ..Default::default()
            }),
        );
        let back = host.new_list().unwrap();
        // SAFETY: an open list and live resources and views.
        unsafe {
            let l = &back.list;
            if state != tested {
                l.ResourceBarrier(&[moved(host_depth, state, tested)]);
            }
            l.ClearRenderTargetView(colour, &[0.0; 4], None);
            l.SetGraphicsRootSignature(&signature);
            l.SetPipelineState(&pipeline);
            l.OMSetRenderTargets(1, Some(&colour), false, Some(&depth_view));
            l.RSSetViewports(&[D3D12_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: 4.0,
                Height: 4.0,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]);
            l.RSSetScissorRects(&[RECT {
                left: 0,
                top: 0,
                right: 4,
                bottom: 4,
            }]);
            l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(4));
            // Classes 65 and 129 are drawn; the others are not.
            for class in [65u32, 129] {
                l.SetGraphicsRoot32BitConstant(0, class, 0);
                l.DrawInstanced(3, 1, 0, 0);
            }
            l.ResourceBarrier(&[moved(&target, drawn, source)]);
            let (to, from) = (rows(&readback, rows_of(61)), whole(&target));
            l.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        }
        back.close();
        host.execute(&[&back]);
        let mut mapped = std::ptr::null_mut();
        // SAFETY: the copy finished (execute waits); the buffer is 1024 bytes.
        let read = unsafe {
            readback
                .Map(
                    0,
                    Some(&D3D12_RANGE {
                        Begin: 0,
                        End: 1024,
                    }),
                    Some(&mut mapped),
                )
                .unwrap();
            std::slice::from_raw_parts(mapped.cast::<u8>(), 1024)
        };
        for (i, class) in CLASSES.into_iter().enumerate() {
            let covered = read[i / 4 * 256 + i % 4] != 0;
            let drawn = matches!(class, 65 | 129);
            assert_eq!(covered, drawn, "texel {i}, class {class}");
        }
    }

    #[test]
    fn committed_and_placed_resources_map_at_their_gpu_address() {
        let null = std::ptr::null();
        let mut committed = null;
        let hr = create_committed(
            null,
            &PROPERTIES,
            0,
            &buffer(256),
            0,
            null.cast(),
            &RESOURCE_IIDS[0],
            &mut committed,
        );
        assert_eq!(hr, S_OK);
        let mut data = std::ptr::null_mut();
        assert_eq!(
            slot::<Map>(committed, 0x40)(committed, 0, null.cast(), &mut data),
            S_OK
        );
        assert_eq!(slot::<Address>(committed, 0x58)(committed), data as u64);
        // SAFETY: the buffer is at least 256 zeroed bytes.
        assert_eq!(unsafe { *data.add(255) }, 0);
        assert_eq!(slot::<Release>(committed, 0x10)(committed), 0);

        let heap = heap(4 * KIB_64);
        let place = |offset, desc: &ResourceDesc, out: &mut This| {
            create_placed(
                null,
                heap,
                offset,
                desc,
                0,
                null.cast(),
                &RESOURCE_IIDS[0],
                out,
            )
        };
        let mut placed = null;
        assert_eq!(place(KIB_64, &buffer(KIB_64), &mut placed), S_OK);
        // SAFETY: a heap we made.
        let base = unsafe { (*heap.cast::<Heap>()).memory.ptr.as_ptr() } as u64;
        assert_eq!(slot::<Address>(placed, 0x58)(placed), base + KIB_64);
        let mut other = null;
        assert_eq!(
            place(4 * KIB_64, &buffer(1), &mut other),
            E_INVALIDARG,
            "past the end"
        );
        assert_eq!(
            place(100, &buffer(1), &mut other),
            E_INVALIDARG,
            "misaligned"
        );
        // The resource keeps the heap alive.
        assert_eq!(slot::<Release>(heap, 0x10)(heap), 1);
        assert_eq!(slot::<Release>(placed, 0x10)(placed), 0);
    }

    #[test]
    fn texture_floor_scales_with_vram_budget() {
        const GIB: u64 = 1 << 30;
        assert_eq!(texture_floor_bytes(None), 2 * GIB);
        assert_eq!(texture_floor_bytes(Some(4 * GIB)), GIB);
        assert_eq!(texture_floor_bytes(Some(6 * GIB)), 6 * GIB / 4);
        assert_eq!(texture_floor_bytes(Some(8 * GIB)), 2 * GIB);
        assert_eq!(texture_floor_bytes(Some(12 * GIB)), 2 * GIB);
        assert_eq!(texture_floor_bytes(Some(24 * GIB)), 2 * GIB);
        assert_eq!(texture_floor_bytes(Some(32 * GIB)), 2 * GIB);
    }

<<<<<<< HEAD
    /// Under the policy the holes of sparse blocks count as room for new
    /// textures while the card is under 95 % of its budget, and not past it
    /// or when asked not to (session play-20261127-033951's numbers, MB).
    #[test]
    fn sparse_holes_are_room_under_95_percent() {
        const MB: u64 = 1 << 20;
        let (budget, usable, sparse, kept) = (11_935 * MB, 229 * MB, 1_580 * MB, 400 * MB);
        assert_eq!(policy_free(budget, 10_650 * MB, kept, usable, sparse, true), usable + sparse);
        assert_eq!(policy_free(budget, 10_650 * MB, kept, usable, sparse, false), usable);
        assert_eq!(policy_free(budget, 11_000 * MB, kept, usable, sparse, true), usable);
        // As `room` asks: no room by the usable room alone, room with the holes.
        let line = budget / 100 * 90;
        let room = |free: u64| (10_650 * MB).saturating_sub(free) + kept < line;
        assert!(!room(policy_free(budget, 10_650 * MB, kept, usable, sparse, false)));
        assert!(room(policy_free(budget, 10_650 * MB, kept, usable, sparse, true)));
    }

    /// A slot shows its texture at the write only if the card has it whole,
    /// its upload has run, and its memory is as it was read.
    #[test]
    fn a_texture_is_there_once_filled_and_while_its_memory_stays() {
        let still = |at: u64| move |asked: u64| asked >= at;
        assert_eq!(there(true, 10, true, still(10)), There::Yes);
        assert_eq!(there(false, 10, true, still(10)), There::NoCopy);
        // Not told what it was filled from; its upload not run; changed
        // since it was read.
        assert_eq!(there(true, 0, true, still(0)), There::Filling);
        assert_eq!(there(true, 10, false, still(10)), There::Filling);
        assert_eq!(there(true, 10, true, still(11)), There::Changed);
    }

    /// The census of sparse blocks: only blocks under half full count, a
    /// block with one texture held is not one the sweep could empty.
    #[test]
    fn the_census_tells_held_from_merely_used_in_sparse_blocks() {
        const MB: u64 = 1 << 20;
        let size = 64 * MB;
        // Block 0 sparse (10 MB: one held, one idle), block 1 sparse (6 MB,
        // used lately and idle), block 2 full (40 MB), block 3 empty.
        let live = [10 * MB, 6 * MB, 40 * MB, 0];
        let textures = [
            (0, 4 * MB, Pinned::Held),
            (0, 6 * MB, Pinned::Idle),
            (1, 2 * MB, Pinned::Lately),
            (1, 4 * MB, Pinned::Idle),
            (2, 40 * MB, Pinned::Held),
        ];
        let c = census_of(&textures, &live, size);
        assert_eq!(c, [2, 4 * MB, 2 * MB, 10 * MB, 1, 58 * MB]);
=======
    /// The texture queue's line: the budget less 768 MiB or 5 %, never under
    /// 90 % of it.
    #[test]
    fn room_line_follows_the_budget() {
        const MIB: u64 = 1 << 20;
        // 10,600 MB: 768 MiB free (92.8 %), not 1,060 MB.
        assert_eq!(line_for(10_600 * MIB), 9_832 * MIB);
        // 24 GB: 5 % free.
        assert_eq!(line_for(24_000 * MIB), 22_800 * MIB);
        // 6 GB: 90 % (768 MiB would be more than a tenth).
        assert_eq!(line_for(6_000 * MIB), 6_000 * MIB / 100 * 90);
        assert_eq!(line_for(0), 0);
    }

    /// The room kept for render targets goes once the world's targets are
    /// made and have stopped growing, and comes back when they grow again.
    #[test]
    fn room_for_targets_is_given_up_once_they_settle() {
        const MIB: u64 = 1 << 20;
        let most = 3072 * MIB;
        // Before the world: kept, however long.
        assert_eq!(targets_kept(most, 652 * MIB, 60_000, 20_000), 2420 * MIB);
        // The world's first frames: still growing.
        assert_eq!(targets_kept(most, 2083 * MIB, 5_000, 20_000), 989 * MIB);
        // Settled: nothing kept.
        assert_eq!(targets_kept(most, 2432 * MIB, 20_000, 20_000), 0);
        // `VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS=0`: kept as before.
        assert_eq!(targets_kept(most, 2432 * MIB, 600_000, 0), 640 * MIB);

        // Growth of 64 MiB restarts the clock; less does not.
        assert_eq!(targets_seen(2000 * MIB, 1_000, 2050 * MIB, 9_000), (2000 * MIB, 1_000));
        assert_eq!(targets_seen(2000 * MIB, 1_000, 2064 * MIB, 9_000), (2064 * MIB, 9_000));
        // A fall lowers the record without restarting it, so growing back
        // counts as growth.
        let (last, since) = targets_seen(2400 * MIB, 1_000, 1000 * MIB, 9_000);
        assert_eq!((last, since), (1000 * MIB, 1_000));
        assert_eq!(targets_seen(last, since, 2400 * MIB, 30_000), (2400 * MIB, 30_000));
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    }

    /// A placed texture viewed from a later level has a host copy of that
    /// and the smaller levels; a view from an earlier one gets another.
    #[cfg(windows)]
    #[test]
    fn a_placed_texture_is_kept_from_the_level_viewed() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};
        if crate::host::host().is_none() || !held_only() {
            return;
        }
        // 256x256 BC7, nine levels, 4 KiB blocks.
        let desc = [3u32, 0, 0, 0, 256, 0, 256, 0x9_0001, 98, 1, 0, 0x105, 0, 0];
        let whole = placed_bytes(&desc).unwrap();
        let part = placed_bytes_from(&desc, 2).unwrap();
        assert!(part * 8 < whole, "{part} of {whole}");
        assert_eq!(placed_bytes_from(&desc, 0), Some(whole));
        // SAFETY: memory of our own that stays.
        let at = unsafe { VirtualAlloc(std::ptr::null(), whole as usize, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
        let texture = texture_at(at as u64, &desc).unwrap();
        want_level(texture, 2);
        let copy = host_copy(texture).unwrap();
        // SAFETY: a live texture.
        let d = unsafe { copy.texture.GetDesc() };
        assert_eq!((copy.base, d.Width, d.Height, d.MipLevels), (2, 64, 64, 7));
        want_level(texture, 5);
        assert_eq!(host_copy(texture).unwrap().serial, copy.serial);
        want_level(texture, 0);
        let more = host_copy(texture).unwrap();
        // SAFETY: as above.
        let d = unsafe { more.texture.GetDesc() };
        assert_eq!((more.base, d.Width, d.MipLevels), (0, 256, 9));
        assert!(more.serial != copy.serial && more.grown.load(std::sync::atomic::Ordering::Relaxed));
    }

<<<<<<< HEAD
    /// A view's texture takes a copy into the texture under it only where
    /// the two are laid out alike: the same size and layers, blocks of the
    /// same size, and no more levels than the written one
    /// (`VICTORY_PLACED_COPIED`).
    #[test]
    fn a_view_is_a_twin_of_the_texture_under_it_where_they_are_laid_out_alike() {
        let words = |width: u32, height: u32, layers: u32, levels: u32, format: u32| {
            [3, 0, 0, 0, width, 0, height, levels << 16 | layers, format, 1, 0, 0, 0, 0]
        };
        let written = words(1024, 1024, 1, 11, 77);
        assert_eq!(twin_levels(&words(1024, 1024, 1, 9, 98), &written), Some(9));
        assert_eq!(twin_levels(&words(1024, 1024, 1, 11, 78), &written), Some(11), "the same format's sRGB");
        assert_eq!(twin_levels(&words(1024, 1024, 1, 12, 98), &written), None);
        assert_eq!(twin_levels(&words(1024, 1024, 1, 0, 98), &written), None);
        assert_eq!(twin_levels(&words(512, 512, 1, 9, 98), &written), None);
        assert_eq!(twin_levels(&words(1024, 1024, 6, 9, 98), &written), None);
        assert_eq!(twin_levels(&words(1024, 1024, 1, 9, 71), &written), None);
        assert_eq!(twin_levels(&words(1024, 1024, 1, 9, 28), &written), None);
        let mut volume = words(1024, 1024, 1, 9, 98);
        volume[0] = 4;
        assert_eq!(twin_levels(&volume, &written), None);
        assert_eq!(twin_levels(&words(8, 8, 1, 1, 200), &words(8, 8, 1, 1, 200)), None);
    }

    /// What the host GPU copied into a texture stays, level by level, when
    /// a list that asked for the texture's upload earlier is submitted
    /// after the copy's (`crate::texture::GpuWritten`).
    #[cfg(windows)]
    #[test]
    fn what_the_host_copied_in_is_kept_from_an_upload_asked_for_earlier() {
        use windows::Win32::Graphics::Direct3D12::*;
        let Some(host) = crate::host::host() else {
            return;
        };
        if !crate::texture::keep_gpu_written() {
            return;
        }
        let null = std::ptr::null();
        let iid = &RESOURCE_IIDS[0];
        const COPY_DEST: u32 = 0x400;
        const RGBA8: u32 = 28;
        const COPIED: u8 = 0xaa;
        let committed = |desc: &ResourceDesc| {
            let mut made = null;
            assert_eq!(
                create_committed(null, &PROPERTIES, 0, desc, COPY_DEST, null.cast(), iid, &mut made),
                S_OK
            );
            made
        };
        let (baked, streamed, read_into) = (
            committed(&texture(8, 8, RGBA8, 2)),
            committed(&texture(8, 8, RGBA8, 2)),
            committed(&texture(8, 8, RGBA8, 1)),
        );
        let source = committed(&buffer(2048));
        let (data, _) = buffer_bytes(source).unwrap();
        // SAFETY: the buffer holds 2048 bytes.
        unsafe { data.write_bytes(COPIED, 2048) };
        let fill = |image: This, value: u8| {
            let (memory, desc) = texture_memory(image).unwrap();
            let size = footprint(&desc).unwrap().size as usize;
            // SAFETY: the texture's own committed memory.
            unsafe { memory.cast_mut().write_bytes(value, size) };
        };

        let queue_iid = guid(0x0ec870a6, 0x5d7e, 0x4c22, [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed]);
        let allocator_iid = guid(0x6102dee4, 0xaf59, 0x4b09, [0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24]);
        let list_iid = guid(0x5b160d0f, 0xac1b, 0x4185, [0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55]);
        let mut queue = null;
        let queue_desc = [0u32; 4];
        assert_eq!(crate::queue::create(null, queue_desc.as_ptr().cast(), &queue_iid, &mut queue), S_OK);
        let new_list = || {
            let (mut allocator, mut list) = (null, null);
            assert_eq!(crate::list::create_allocator(null, 0, &allocator_iid, &mut allocator), S_OK);
            assert_eq!(crate::list::create_list(null, 0, 0, allocator, null, &list_iid, &mut list), S_OK);
            list
        };
        #[repr(C)]
        struct Location {
            resource: This,
            kind: u32,
            footprint: PlacedFootprint,
        }
        let rows = |side: u32| PlacedFootprint {
            offset: 0,
            format: RGBA8,
            width: side,
            height: side,
            depth: 1,
            row_pitch: 256,
        };
        let level = |resource: This, level: u64| Location {
            resource,
            kind: 0,
            footprint: PlacedFootprint { offset: level, ..rows(0) },
        };
        type Copy = extern "system" fn(This, *const Location, u32, u32, u32, *const Location, *const u8);
        let copy = |list: This, to: &Location, from: &Location| {
            slot::<Copy>(list, 0x80)(list, to, 0, 0, 0, from, null.cast());
        };
        let close = |list: This| {
            crate::list::thin::for_external(list).unwrap();
            slot::<extern "system" fn(This) -> HRESULT>(list, 0x48)(list);
        };
        let reads = |image: This| {
            let list = new_list();
            copy(list, &level(read_into, 0), &level(image, 0));
            close(list);
            list
        };
        let copies = |image: This, levels: &[u64]| {
            let list = new_list();
            for &l in levels {
                let from = Location { resource: source, kind: 1, footprint: rows(8 >> l) };
                copy(list, &level(image, l), &from);
            }
            close(list);
            list
        };
        let submit = |list: This| {
            slot::<extern "system" fn(This, u32, *const This)>(queue, 0x50)(queue, 1, &list);
            crate::queue::before_sync();
        };
        let held = |image: This, l: u32| -> u8 {
            use windows::core::Interface;
            let side = 8usize >> l;
            let bytes = 256 * (side - 1) + 4 * side;
            let readback = host.read_back_buffer(bytes as u64).unwrap();
            let host_image = host_resource(image).unwrap();
            let back = host.new_list().unwrap();
            let out_to = Location {
                resource: readback.as_raw().cast_const().cast(),
                kind: 1,
                footprint: rows(side as u32),
            };
            let out_from = level(host_image.as_raw().cast_const().cast(), u64::from(l));
            // SAFETY: open list, live resources, in-bounds readback.
            unsafe {
                if let Some((_, before)) = host_transition(image, 0x800) {
                    back.list.ResourceBarrier(&[crate::host::transition(
                        host_image,
                        D3D12_RESOURCE_STATES(before as i32),
                        D3D12_RESOURCE_STATE_COPY_SOURCE,
                    )]);
                }
                back.list
                    .CopyTextureRegion((&raw const out_to).cast(), 0, 0, 0, (&raw const out_from).cast(), None);
                back.close();
                host.execute(&[&back]);
                let mut mapped = std::ptr::null_mut();
                readback.Map(0, None, Some(&mut mapped)).unwrap();
                let read = std::slice::from_raw_parts(mapped.cast::<u8>(), bytes);
                let first = read[0];
                for row in 0..side {
                    assert!(
                        read[row * 256..][..4 * side].iter().all(|&b| b == first),
                        "level {l}, row {row}: one value"
                    );
                }
                readback.Unmap(0, None);
                first
            }
        };

        fill(baked, 0x11);
        let draws = reads(baked);
        let bake = copies(baked, &[0, 1]);
        submit(bake);
        fill(baked, 0x22);
        submit(draws);
        assert_eq!(
            (held(baked, 0), held(baked, 1)),
            (COPIED, COPIED),
            "the upload asked for before the bake landed over it"
        );

        fill(streamed, 0x11);
        let draws = reads(streamed);
        let small = copies(streamed, &[1]);
        submit(small);
        fill(streamed, 0x22);
        submit(draws);
        assert_eq!((held(streamed, 0), held(streamed, 1)), (0x22, COPIED));
        fill(streamed, 0x33);
        submit(reads(streamed));
        assert_eq!((held(streamed, 0), held(streamed, 1)), (0x33, COPIED));
=======
    /// Fork PR #1336 (CwWwWwW, f8fab6fb): the source a placed view aliases
    /// is held while the caller copies it: the title may let go of its own
    /// reference between the lookup and the copy (or a recording thread
    /// may), and the copy still needs it.
    #[cfg(all(windows, feature = "diagnostics"))]
    #[test]
    fn an_alias_source_is_held_after_the_title_releases_it() {
        use std::sync::atomic::Ordering::Relaxed;

        let Some(_host) = crate::host::host() else {
            return;
        };
        let null = std::ptr::null();
        let mut source = null;
        let mut view = null;
        let source_desc = ResourceDesc {
            flags: 4,
            ..texture(4, 4, 42, 1)
        };
        assert_eq!(
            create_committed(null, &PROPERTIES, 0, &source_desc, 0, null.cast(), &RESOURCE_IIDS[0], &mut source),
            S_OK
        );
        assert_eq!(
            create_at_address(null, resource(source).data() as u64, &texture(4, 4, 67, 1), 0, null.cast(), &RESOURCE_IIDS[0], &mut view),
            S_OK
        );
        resource(view).host.placed.store(true, Relaxed);
        assert!(is_aliased(view), "the lookup alone finds it too");
        let held = alias_of(view).expect("an alias source");
        assert_eq!(held.get(), source);
        // The title lets go: the pin, not the title's reference, keeps the
        // source (and the copy about to be made from it) alive.
        resource_release(source);
        assert!(host_resource(held.get()).is_some(), "a held source is still copyable");
        assert!(textures().contains(&(source as usize)), "the held source is not freed");
        drop(held);
        assert!(!textures().contains(&(source as usize)), "the last reference frees it");
        resource_release(view);
>>>>>>> 01879479d1053ef0b4979eb2f508dffca56b7b66
    }
}
