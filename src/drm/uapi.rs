//! x86_64 Linux DRM/KMS uAPI structures and constants.
//!
//! Field order, padding and sizes mirror `include/uapi/drm/drm.h` and
//! `include/uapi/drm/drm_mode.h` as compiled for x86_64 Linux. User pointers
//! are modeled as `u64`; the kernel dispatcher performs the actual
//! `copy_from_user`/`copy_to_user` and never dereferences these values here.
//!
//! Only the subset needed by a dumb-buffer scanout device is described:
//! version/auth/capabilities, resources, legacy and `ADDFB2` framebuffers,
//! dumb buffers, legacy page flip, vblank and lease request shapes.

/// Size of `drm_mode_modeinfo::name`, including the trailing NUL.
pub const DRM_DISPLAY_MODE_LEN: usize = 32;

/// `DRM_FORMAT_XRGB8888`: 32 bpp, little-endian X:R:G:B. The only supported FB format.
pub const DRM_FORMAT_XRGB8888: u32 = 0x3432_5258;

/// `DRM_FORMAT_ARGB8888`, accepted for cursor and alpha-capable scanout.
pub const DRM_FORMAT_ARGB8888: u32 = 0x3432_5241;
/// `DRM_FORMAT_MOD_LINEAR`: implicit linear layout modifier.
pub const DRM_FORMAT_MOD_LINEAR: u64 = 0;

/// `DRM_CAP_DUMB_BUFFER`: the device supports `CREATE_DUMB`/`MAP_DUMB`.
pub const DRM_CAP_DUMB_BUFFER: u64 = 0x1;
/// `DRM_CAP_VBLANK_HIGH_CRTC`.
pub const DRM_CAP_VBLANK_HIGH_CRTC: u64 = 0x2;
/// `DRM_CAP_DUMB_PREFERRED_DEPTH`.
pub const DRM_CAP_DUMB_PREFERRED_DEPTH: u64 = 0x3;
/// `DRM_CAP_DUMB_PREFER_SHADOW`.
pub const DRM_CAP_DUMB_PREFER_SHADOW: u64 = 0x4;
/// `DRM_CAP_PRIME` (dma-buf; unsupported in F4.1).
pub const DRM_CAP_PRIME: u64 = 0x5;
/// `DRM_CAP_TIMESTAMP_MONOTONIC` (no monotonic clock yet).
pub const DRM_CAP_TIMESTAMP_MONOTONIC: u64 = 0x6;
/// `DRM_CAP_ASYNC_PAGE_FLIP` (unsupported: flips are synchronous).
pub const DRM_CAP_ASYNC_PAGE_FLIP: u64 = 0x7;
/// `DRM_CAP_CURSOR_WIDTH` (no cursor plane).
pub const DRM_CAP_CURSOR_WIDTH: u64 = 0x8;
/// `DRM_CAP_CURSOR_HEIGHT` (no cursor plane).
pub const DRM_CAP_CURSOR_HEIGHT: u64 = 0x9;
/// `DRM_CAP_ADDFB2_MODIFIERS` (no modifiers).
pub const DRM_CAP_ADDFB2_MODIFIERS: u64 = 0x10;
/// `DRM_CAP_PAGE_FLIP_TARGET`.
pub const DRM_CAP_PAGE_FLIP_TARGET: u64 = 0x11;
/// `DRM_CAP_CRTC_IN_VBLANK_EVENT`.
pub const DRM_CAP_CRTC_IN_VBLANK_EVENT: u64 = 0x12;
/// `DRM_CAP_SYNCOBJ`.
pub const DRM_CAP_SYNCOBJ: u64 = 0x13;
/// `DRM_CAP_SYNCOBJ_TIMELINE`.
pub const DRM_CAP_SYNCOBJ_TIMELINE: u64 = 0x14;
/// `DRM_CAP_ATOMIC_ASYNC_PAGE_FLIP`.
pub const DRM_CAP_ATOMIC_ASYNC_PAGE_FLIP: u64 = 0x15;

/// `DRM_MODE_CONNECTED`.
pub const DRM_MODE_CONNECTED: u32 = 1;
/// `DRM_MODE_DISCONNECTED`.
pub const DRM_MODE_DISCONNECTED: u32 = 2;
/// `DRM_MODE_UNKNOWNCONNECTION`.
pub const DRM_MODE_UNKNOWNCONNECTION: u32 = 3;

/// `DRM_MODE_CONNECTOR_Unknown` (simple-framebuffer/GOP fallback).
pub const DRM_MODE_CONNECTOR_UNKNOWN: u32 = 0;
/// `DRM_MODE_CONNECTOR_DisplayPort`.
pub const DRM_MODE_CONNECTOR_DISPLAYPORT: u32 = 10;
/// `DRM_MODE_CONNECTOR_HDMIA`.
pub const DRM_MODE_CONNECTOR_HDMIA: u32 = 11;
/// `DRM_MODE_CONNECTOR_eDP`.
pub const DRM_MODE_CONNECTOR_EDP: u32 = 14;
/// `DRM_MODE_CONNECTOR_VIRTUAL`.
pub const DRM_MODE_CONNECTOR_VIRTUAL: u32 = 15;
/// `DRM_MODE_ENCODER_VIRTUAL`.
pub const DRM_MODE_ENCODER_VIRTUAL: u32 = 5;

/// `DRM_MODE_TYPE_PREFERRED`.
pub const DRM_MODE_TYPE_PREFERRED: u32 = 1 << 3;
/// `DRM_MODE_TYPE_DRIVER`.
pub const DRM_MODE_TYPE_DRIVER: u32 = 1 << 6;

/// `DRM_MODE_PAGE_FLIP_EVENT` (not implemented: no flip events).
pub const DRM_MODE_PAGE_FLIP_EVENT: u32 = 0x01;
/// `DRM_MODE_PAGE_FLIP_ASYNC` (not implemented).
pub const DRM_MODE_PAGE_FLIP_ASYNC: u32 = 0x02;
/// `DRM_MODE_PAGE_FLIP_TARGET_ABSOLUTE` (not implemented).
pub const DRM_MODE_PAGE_FLIP_TARGET_ABSOLUTE: u32 = 0x04;
/// `DRM_MODE_PAGE_FLIP_TARGET_RELATIVE` (not implemented).
pub const DRM_MODE_PAGE_FLIP_TARGET_RELATIVE: u32 = 0x08;
/// `DRM_MODE_PAGE_FLIP_TARGET` mask.
pub const DRM_MODE_PAGE_FLIP_TARGET: u32 = 0x0c;
/// Bitmask of defined page-flip flags.
pub const DRM_MODE_PAGE_FLIP_FLAGS: u32 =
    DRM_MODE_PAGE_FLIP_EVENT | DRM_MODE_PAGE_FLIP_ASYNC | DRM_MODE_PAGE_FLIP_TARGET;

/// `DRM_VBLANK_ABSOLUTE`: wait for an absolute sequence number.
pub const DRM_VBLANK_ABSOLUTE: u32 = 0x0;
/// `DRM_VBLANK_RELATIVE`: wait for a number of vblanks.
pub const DRM_VBLANK_RELATIVE: u32 = 0x1;
/// `_DRM_VBLANK_EVENT`: ask for an event instead of blocking (stub rejects it).
pub const DRM_VBLANK_EVENT: u32 = 0x0400_0000;

/// `struct drm_version`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmVersion {
    pub version_major: i32,
    pub version_minor: i32,
    pub version_patchlevel: i32,
    pub name_len: u64,
    /// User pointer to the driver name buffer.
    pub name: u64,
    pub date_len: u64,
    /// User pointer to the driver date buffer.
    pub date: u64,
    pub desc_len: u64,
    /// User pointer to the driver description buffer.
    pub desc: u64,
}

/// `struct drm_unique`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmUnique {
    pub unique_len: u64,
    /// User pointer to the unique string buffer.
    pub unique: u64,
}

/// `struct drm_auth` (`GET_MAGIC`/`AUTH_MAGIC`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmAuth {
    pub magic: u32,
}

/// `struct drm_get_cap`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmGetCap {
    pub capability: u64,
    pub value: u64,
}

/// `struct drm_set_client_cap`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSetClientCap {
    pub capability: u64,
    pub value: u64,
}

/// `struct drm_set_version`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSetVersion {
    pub drm_di_major: i32,
    pub drm_di_minor: i32,
    pub drm_dd_major: i32,
    pub drm_dd_minor: i32,
}

/// `struct drm_gem_close` (declared for libdrm compatibility).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmGemClose {
    pub handle: u32,
    pub pad: u32,
}

/// `struct drm_gem_flink`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmGemFlink {
    pub handle: u32,
    pub name: u32,
}

/// `struct drm_gem_open`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmGemOpen {
    pub name: u32,
    pub handle: u32,
    pub size: u64,
}

/// `struct drm_mode_card_res` (`GETRESOURCES`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCardRes {
    pub fb_id_ptr: u64,
    pub crtc_id_ptr: u64,
    pub connector_id_ptr: u64,
    pub encoder_id_ptr: u64,
    pub count_fbs: u32,
    pub count_crtcs: u32,
    pub count_connectors: u32,
    pub count_encoders: u32,
    pub min_width: u32,
    pub max_width: u32,
    pub min_height: u32,
    pub max_height: u32,
}

/// `struct drm_mode_modeinfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeModeInfo {
    /// Pixel clock in kHz.
    pub clock: u32,
    pub hdisplay: u16,
    pub hsync_start: u16,
    pub hsync_end: u16,
    pub htotal: u16,
    pub hskew: u16,
    pub vdisplay: u16,
    pub vsync_start: u16,
    pub vsync_end: u16,
    pub vtotal: u16,
    pub vscan: u16,
    pub vrefresh: u32,
    pub flags: u32,
    /// `DRM_MODE_TYPE_*` bits.
    pub type_: u32,
    pub name: [u8; DRM_DISPLAY_MODE_LEN],
}

impl DrmModeModeInfo {
    /// Builds a plausible progressive mode for the mock device.
    ///
    /// The timings are internally consistent but are not a VESA CVT/GTF
    /// calculation. `width` and `height` must be small enough to fit `u16`.
    pub const fn new(width: u32, height: u32, refresh_hz: u32) -> Self {
        let htotal = width + 160;
        let hsync_start = width + 24;
        let hsync_end = width + 136;
        let vtotal = height + 30;
        let vsync_start = height + 3;
        let vsync_end = height + 6;
        Self {
            clock: htotal * vtotal * refresh_hz / 1000,
            hdisplay: width as u16,
            hsync_start: hsync_start as u16,
            hsync_end: hsync_end as u16,
            htotal: htotal as u16,
            hskew: 0,
            vdisplay: height as u16,
            vsync_start: vsync_start as u16,
            vsync_end: vsync_end as u16,
            vtotal: vtotal as u16,
            vscan: 0,
            vrefresh: refresh_hz,
            flags: 0,
            type_: DRM_MODE_TYPE_PREFERRED | DRM_MODE_TYPE_DRIVER,
            name: mode_name(width, height),
        }
    }

    /// Visible geometry as `(width, height, refresh_hz)`.
    pub const fn geometry(&self) -> (u32, u32, u32) {
        (self.hdisplay as u32, self.vdisplay as u32, self.vrefresh)
    }

    /// Mode name without the trailing NUL, as ASCII bytes.
    pub fn name_bytes(&self) -> &[u8] {
        let end = self
            .name
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(DRM_DISPLAY_MODE_LEN);
        &self.name[..end]
    }
}

/// Writes `value` in decimal at `pos`, returning the new position.
const fn write_decimal(
    mut buf: [u8; DRM_DISPLAY_MODE_LEN],
    mut pos: usize,
    mut value: u32,
) -> ([u8; DRM_DISPLAY_MODE_LEN], usize) {
    if value == 0 {
        buf[pos] = b'0';
        return (buf, pos + 1);
    }
    let mut digits = [0u8; 10];
    let mut len = 0;
    while value > 0 {
        digits[len] = b'0' + (value % 10) as u8;
        value /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        buf[pos] = digits[len];
        pos += 1;
    }
    (buf, pos)
}

/// Formats `"<width>x<height>"` into a fixed 32-byte mode name.
const fn mode_name(width: u32, height: u32) -> [u8; DRM_DISPLAY_MODE_LEN] {
    let (mut buf, pos) = write_decimal([0u8; DRM_DISPLAY_MODE_LEN], 0, width);
    buf[pos] = b'x';
    let (buf, _) = write_decimal(buf, pos + 1, height);
    buf
}

/// `struct drm_mode_crtc` (`GETCRTC`/`SETCRTC`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCrtc {
    pub set_connectors_ptr: u64,
    pub count_connectors: u32,
    pub crtc_id: u32,
    pub fb_id: u32,
    pub x: u32,
    pub y: u32,
    pub gamma_size: u32,
    pub mode_valid: u32,
    pub mode: DrmModeModeInfo,
}

/// `struct drm_mode_get_encoder`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetEncoder {
    pub encoder_id: u32,
    pub encoder_type: u32,
    pub crtc_id: u32,
    pub possible_crtcs: u32,
    pub possible_clones: u32,
}

/// `struct drm_mode_get_connector`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetConnector {
    pub encoders_ptr: u64,
    pub modes_ptr: u64,
    pub props_ptr: u64,
    pub prop_values_ptr: u64,
    pub count_modes: u32,
    pub count_props: u32,
    pub count_encoders: u32,
    pub encoder_id: u32,
    pub connector_id: u32,
    pub connector_type: u32,
    pub connector_type_id: u32,
    pub connection: u32,
    pub mm_width: u32,
    pub mm_height: u32,
    pub subpixel: u32,
    pub pad: u32,
}

/// `struct drm_mode_fb_cmd` (legacy `GETFB`/`ADDFB`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeFbCmd {
    pub fb_id: u32,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bpp: u32,
    pub depth: u32,
    pub handle: u32,
}

/// `struct drm_mode_fb_cmd2` (`GETFB2`/`ADDFB2`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeFbCmd2 {
    pub fb_id: u32,
    pub width: u32,
    pub height: u32,
    pub pixel_format: u32,
    pub flags: u32,
    pub handles: [u32; 4],
    pub pitches: [u32; 4],
    pub offsets: [u32; 4],
    pub modifier: [u64; 4],
}

/// `struct drm_mode_create_dumb`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DumbBuffer {
    pub height: u32,
    pub width: u32,
    pub bpp: u32,
    pub flags: u32,
    pub handle: u32,
    pub pitch: u32,
    pub size: u64,
}

impl DumbBuffer {
    /// Builds a `CREATE_DUMB` request; `handle`, `pitch` and `size` are output fields.
    pub const fn new(width: u32, height: u32, bpp: u32) -> Self {
        Self {
            height,
            width,
            bpp,
            flags: 0,
            handle: 0,
            pitch: 0,
            size: 0,
        }
    }

    /// Bytes needed for `pitch * height` (0 until the kernel fills `pitch`).
    pub const fn required_size(&self) -> u64 {
        (self.pitch as u64).saturating_mul(self.height as u64)
    }
}

/// Alias matching the Linux uAPI type name.
pub type DrmModeCreateDumb = DumbBuffer;

/// `struct drm_mode_map_dumb`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeMapDumb {
    pub handle: u32,
    pub pad: u32,
    pub offset: u64,
}

/// `struct drm_mode_destroy_dumb`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeDestroyDumb {
    pub handle: u32,
}

/// High-level `PAGE_FLIP` request kept compatible with the original crate API.
///
/// The kernel struct has a `reserved` word at offset 12; here it is implicit
/// padding, so the layout and size (24 bytes) still match. Use
/// [`DrmModeCrtcPageFlip`] when the reserved field must be explicit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageFlip {
    pub crtc_id: u32,
    pub fb_id: u32,
    pub flags: u32,
    pub user_data: u64,
}

impl PageFlip {
    /// Builds a synchronous page-flip request (`flags = 0`).
    pub const fn new(crtc_id: u32, fb_id: u32, user_data: u64) -> Self {
        Self {
            crtc_id,
            fb_id,
            flags: 0,
            user_data,
        }
    }
}

/// `struct drm_mode_crtc_page_flip` with the reserved word explicit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCrtcPageFlip {
    pub crtc_id: u32,
    pub fb_id: u32,
    pub flags: u32,
    pub reserved: u32,
    pub user_data: u64,
}

impl From<PageFlip> for DrmModeCrtcPageFlip {
    fn from(flip: PageFlip) -> Self {
        Self {
            crtc_id: flip.crtc_id,
            fb_id: flip.fb_id,
            flags: flip.flags,
            reserved: 0,
            user_data: flip.user_data,
        }
    }
}

impl From<DrmModeCrtcPageFlip> for PageFlip {
    fn from(flip: DrmModeCrtcPageFlip) -> Self {
        Self {
            crtc_id: flip.crtc_id,
            fb_id: flip.fb_id,
            flags: flip.flags,
            user_data: flip.user_data,
        }
    }
}

/// `struct drm_wait_vblank_request` (16 bytes inside the 24-byte union).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmWaitVblankRequest {
    pub type_: u32,
    pub sequence: u32,
    /// `unsigned long signal`; a user signal cookie, not a pointer.
    pub signal: u64,
}

/// `struct drm_wait_vblank_reply` (the 24-byte union size).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmWaitVblankReply {
    pub type_: u32,
    pub sequence: u32,
    pub tval_sec: i64,
    pub tval_usec: i64,
}

/// `struct drm_mode_create_lease`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCreateLease {
    pub object_ids: u64,
    pub object_count: u32,
    pub flags: u32,
    pub lessee_id: u32,
    pub fd: u32,
}

/// `struct drm_mode_list_lessees`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeListLessees {
    pub count_lessees: u32,
    pub pad: u32,
    pub lessees_ptr: u64,
}

/// `struct drm_mode_get_lease`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetLease {
    pub count_objects: u32,
    pub pad: u32,
    pub objects_ptr: u64,
}

/// `struct drm_mode_revoke_lease`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeRevokeLease {
    pub lessee_id: u32,
}

mod extended;
pub use extended::*;

#[cfg(test)]
mod tests;
