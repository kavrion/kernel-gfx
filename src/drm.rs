//! Minimal DRM/KMS uAPI vocabulary and device contract.
//!
//! This module owns the pure, host-testable half of F4.1: x86_64 ioctl
//! numbers, `repr(C)` argument structures, a device trait and a mock that
//! models one CRTC/encoder/connector with dumb-buffer scanout.
//!
//! The real `/dev/dri/card0` registration, `copy_from_user`, mmap and DMA
//! mapping live in `kernel`/`kernel-drivers`; nothing here dereferences a user
//! pointer or touches hardware.

pub mod ioctl;
pub mod mock;
pub mod uapi;

pub use ioctl::*;
pub use mock::{MockDrm, ScanoutInfo};
pub use uapi::*;

use core::fmt;

/// Driver name reported by `DRM_IOCTL_VERSION`.
pub const DRM_DRIVER_NAME: &str = "kavrion";
/// Driver date reported by `DRM_IOCTL_VERSION`.
pub const DRM_DRIVER_DATE: &str = "20261211";
/// Driver description reported by `DRM_IOCTL_VERSION`.
pub const DRM_DRIVER_DESC: &str = "Kavrion DRM/KMS dumb scanout";

/// Maximum dumb-buffer width accepted by the F4.1 device.
pub const DRM_MAX_DUMB_WIDTH: u32 = 4096;
/// Maximum dumb-buffer height accepted by the F4.1 device.
pub const DRM_MAX_DUMB_HEIGHT: u32 = 4096;
/// Dumb scanline pitch alignment in bytes.
pub const DRM_DUMB_PITCH_ALIGN: u32 = 64;
/// Maximum pitch for a 4096-pixel-wide 32 bpp buffer.
pub const DRM_MAX_DUMB_PITCH: u32 = 16384;
/// Total dumb-buffer budget per device (256 MiB, above the historical 64 MiB
/// limit so a 4K double-buffered compositor fits in dumb buffers).
pub const DRM_MAX_DUMB_BYTES: u64 = 256 * 1024 * 1024;
/// Maximum live dumb handles per file.
pub const DRM_MAX_DUMB_HANDLES: usize = 64;
/// Maximum live framebuffers per file.
pub const DRM_MAX_FRAMEBUFFERS: usize = 64;

/// CRTC id exposed by [`MockDrm`].
pub const MOCK_CRTC_ID: u32 = 1;
/// Encoder id exposed by [`MockDrm`].
pub const MOCK_ENCODER_ID: u32 = 1;
/// Connector id exposed by [`MockDrm`].
pub const MOCK_CONNECTOR_ID: u32 = 1;
/// Per-file auth magic exposed by [`MockDrm`].
pub const MOCK_MAGIC: u32 = 0x4b56_524e;

/// DRM errors with Linux `errno` values.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrmError {
    /// `ENOENT`: an id or handle does not exist.
    NotFound = 2,
    /// `ENOMEM`: a host allocation could not be represented.
    OutOfMemory = 12,
    /// `EBUSY`: the object is in scanout or still mapped.
    Busy = 16,
    /// `EINVAL`: malformed geometry, flags, format or mode.
    InvalidArgument = 22,
    /// `ENOTTY`: the ioctl or requested feature is not implemented.
    NotSupported = 25,
    /// `ENOSPC`: a device table or memory budget is exhausted.
    NoSpace = 28,
    /// `EACCES`: the caller is not the DRM master or the node rejects the request.
    AccessDenied = 13,
    /// `EOPNOTSUPP`: the operation is recognised but genuinely unsupported.
    OperationNotSupported = 95,
}

impl DrmError {
    /// Linux `errno` value returned to userland.
    pub const fn errno(self) -> i32 {
        self as i32
    }
}

impl fmt::Display for DrmError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NotFound => "not found",
            Self::OutOfMemory => "out of memory",
            Self::Busy => "busy",
            Self::InvalidArgument => "invalid argument",
            Self::NotSupported => "not supported",
            Self::NoSpace => "no space left",
            Self::AccessDenied => "permission denied",
            Self::OperationNotSupported => "operation not supported",
        };
        formatter.write_str(text)
    }
}

/// High-level driver identity; the dispatcher copies it into [`DrmVersion`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverVersion {
    pub major: i32,
    pub minor: i32,
    pub patchlevel: i32,
    pub name: &'static str,
    pub date: &'static str,
    pub description: &'static str,
}

impl DriverVersion {
    /// Version reported by the F4.1 mock and the intended card0 layer.
    pub const KAVRION: Self = Self {
        major: 1,
        minor: 0,
        patchlevel: 0,
        name: DRM_DRIVER_NAME,
        date: DRM_DRIVER_DATE,
        description: DRM_DRIVER_DESC,
    };
}

impl Default for DriverVersion {
    fn default() -> Self {
        Self::KAVRION
    }
}

/// Dumb-buffer allocation limits exposed by a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DumbLimits {
    pub max_width: u32,
    pub max_height: u32,
    pub max_pitch: u32,
    pub pitch_alignment: u32,
    pub max_buffer_bytes: u64,
    pub max_handles: usize,
}

impl DumbLimits {
    /// Limits used by the F4.1 mock device.
    pub const KAVRION: Self = Self {
        max_width: DRM_MAX_DUMB_WIDTH,
        max_height: DRM_MAX_DUMB_HEIGHT,
        max_pitch: DRM_MAX_DUMB_PITCH,
        pitch_alignment: DRM_DUMB_PITCH_ALIGN,
        max_buffer_bytes: DRM_MAX_DUMB_BYTES,
        max_handles: DRM_MAX_DUMB_HANDLES,
    };
}

impl Default for DumbLimits {
    fn default() -> Self {
        Self::KAVRION
    }
}

/// A display mode.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KmsMode {
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
}

impl KmsMode {
    pub const fn new(width: u32, height: u32, refresh_hz: u32) -> Self {
        Self {
            width,
            height,
            refresh_hz,
        }
    }
}

impl From<DrmModeModeInfo> for KmsMode {
    fn from(mode: DrmModeModeInfo) -> Self {
        let (width, height, refresh_hz) = mode.geometry();
        Self {
            width,
            height,
            refresh_hz,
        }
    }
}

impl From<KmsMode> for DrmModeModeInfo {
    fn from(mode: KmsMode) -> Self {
        Self::new(mode.width, mode.height, mode.refresh_hz)
    }
}

/// Counts and limits returned by `GETRESOURCES`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceInfo {
    pub count_fbs: u32,
    pub count_crtcs: u32,
    pub count_connectors: u32,
    pub count_encoders: u32,
    pub min_width: u32,
    pub max_width: u32,
    pub min_height: u32,
    pub max_height: u32,
}

/// Current CRTC state returned by `GETCRTC`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CrtcState {
    pub id: u32,
    pub fb_id: u32,
    pub x: u32,
    pub y: u32,
    pub mode: Option<KmsMode>,
    pub connector_id: u32,
}

impl CrtcState {
    pub const fn is_enabled(&self) -> bool {
        self.fb_id != 0
    }
}

/// Encoder state returned by `GETENCODER`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncoderInfo {
    pub id: u32,
    pub encoder_type: u32,
    pub crtc_id: u32,
    pub possible_crtcs: u32,
    pub possible_clones: u32,
}

/// Connector state and array counts returned by `GETCONNECTOR`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConnectorInfo {
    pub id: u32,
    pub encoder_id: u32,
    pub connector_type: u32,
    pub connector_type_id: u32,
    pub connection: u32,
    pub mm_width: u32,
    pub mm_height: u32,
    pub subpixel: u32,
    pub encoder_count: u32,
    pub mode_count: u32,
    pub props_count: u32,
}

impl ConnectorInfo {
    pub const fn is_connected(&self) -> bool {
        self.connection == DRM_MODE_CONNECTED
    }
}

/// High-level `SETCRTC` request. `fb_id = 0` disables the CRTC.
#[derive(Clone, Copy, Debug)]
pub struct SetCrtcRequest<'a> {
    pub crtc_id: u32,
    pub fb_id: u32,
    pub x: u32,
    pub y: u32,
    pub mode: Option<KmsMode>,
    pub connectors: &'a [u32],
}

impl<'a> SetCrtcRequest<'a> {
    pub const fn new(
        crtc_id: u32,
        fb_id: u32,
        mode: Option<KmsMode>,
        connectors: &'a [u32],
    ) -> Self {
        Self {
            crtc_id,
            fb_id,
            x: 0,
            y: 0,
            mode,
            connectors,
        }
    }
}

/// DRM device operations implemented by drivers and by [`MockDrm`].
///
/// Array-taking methods copy up to the destination length and report total
/// counts, which lets the ioctl layer implement the usual two-call pattern.
/// Methods added in F4.1 have compatibility defaults that report
/// `ENOTTY`; a real device overrides the ones it supports.
pub trait DrmDevice {
    /// `DRM_IOCTL_VERSION`.
    fn version(&self) -> DriverVersion {
        DriverVersion::KAVRION
    }

    /// `DRM_IOCTL_GET_CAP`; `EINVAL` for an unknown capability id.
    fn get_cap(&self, _capability: u64) -> Result<u64, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_SET_MASTER`. Root/permission checks belong to the dispatcher.
    fn set_master(&mut self) -> Result<(), DrmError> {
        Ok(())
    }

    /// `DRM_IOCTL_DROP_MASTER`.
    fn drop_master(&mut self) -> Result<(), DrmError> {
        Ok(())
    }

    /// `DRM_IOCTL_GET_MAGIC`.
    fn get_magic(&self) -> u32 {
        0
    }

    /// `DRM_IOCTL_AUTH_MAGIC`; root-only clients do not need it.
    fn auth_magic(&mut self, _magic: u32) -> Result<(), DrmError> {
        Ok(())
    }

    /// Dumb-buffer limits; GETRESOURCES reports the dimensions.
    fn dumb_limits(&self) -> DumbLimits {
        DumbLimits::default()
    }

    /// `DRM_IOCTL_MODE_GETRESOURCES`.
    fn get_resources(
        &self,
        _fbs: &mut [u32],
        _crtcs: &mut [u32],
        _connectors: &mut [u32],
        _encoders: &mut [u32],
    ) -> ResourceInfo {
        ResourceInfo::default()
    }

    /// `DRM_IOCTL_MODE_GETCRTC`.
    fn get_crtc(&self, _crtc_id: u32) -> Result<CrtcState, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_GETENCODER`.
    fn get_encoder(&self, _encoder_id: u32) -> Result<EncoderInfo, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_GETCONNECTOR`.
    fn get_connector(
        &self,
        _connector_id: u32,
        _encoders: &mut [u32],
        _modes: &mut [DrmModeModeInfo],
    ) -> Result<ConnectorInfo, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_CREATE_DUMB`.
    fn create_dumb(&mut self, request: DumbBuffer) -> Result<DumbBuffer, DrmError>;

    /// `DRM_IOCTL_MODE_MAP_DUMB`; returns the mmap offset.
    fn map_dumb(&mut self, handle: u32) -> Result<u64, DrmError>;

    /// `DRM_IOCTL_MODE_DESTROY_DUMB`.
    fn destroy_dumb(&mut self, _handle: u32) -> Result<(), DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_ADDFB2`; returns the new framebuffer id.
    fn add_fb2(&mut self, _request: DrmModeFbCmd2) -> Result<u32, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_GETFB2`.
    fn get_fb2(&self, _fb_id: u32) -> Result<DrmModeFbCmd2, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_ADDFB` legacy path used by libdrm clients.
    fn add_fb(&mut self, _request: DrmModeFbCmd) -> Result<u32, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_GETFB` legacy path.
    fn get_fb(&self, _fb_id: u32) -> Result<DrmModeFbCmd, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_RMFB`; fails with `EBUSY` while the fb is in scanout.
    fn remove_fb(&mut self, _fb_id: u32) -> Result<(), DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_SETCRTC`.
    fn set_crtc(&mut self, _request: &SetCrtcRequest<'_>) -> Result<(), DrmError> {
        Err(DrmError::NotSupported)
    }

    /// `DRM_IOCTL_MODE_PAGE_FLIP`, synchronous in F4.1.
    fn page_flip(&mut self, _flip: PageFlip) -> Result<(), DrmError>;

    /// `DRM_IOCTL_WAIT_VBLANK`; returns immediately with the current sequence.
    fn wait_vblank(
        &mut self,
        _request: DrmWaitVblankRequest,
    ) -> Result<DrmWaitVblankReply, DrmError> {
        Err(DrmError::NotSupported)
    }
}

/// Rounds `value` up to a multiple of `alignment`.
pub const fn align_up(value: u32, alignment: u32) -> Option<u32> {
    if alignment == 0 {
        return None;
    }
    let remainder = value % alignment;
    if remainder == 0 {
        Some(value)
    } else {
        value.checked_add(alignment - remainder)
    }
}

/// Pitch of a 32 bpp dumb buffer: `align_up(width * 4, 64)`.
pub const fn dumb_pitch(width: u32) -> Option<u32> {
    match width.checked_mul(4) {
        Some(row_bytes) => align_up(row_bytes, DRM_DUMB_PITCH_ALIGN),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_carry_linux_errno_values() {
        assert_eq!(DrmError::NotFound.errno(), 2);
        assert_eq!(DrmError::OutOfMemory.errno(), 12);
        assert_eq!(DrmError::Busy.errno(), 16);
        assert_eq!(DrmError::InvalidArgument.errno(), 22);
        assert_eq!(DrmError::NotSupported.errno(), 25);
        assert_eq!(DrmError::NoSpace.errno(), 28);
        assert_eq!(DrmError::AccessDenied.errno(), 13);
        assert_eq!(DrmError::OperationNotSupported.errno(), 95);
    }

    #[test]
    fn pitch_alignment_helpers() {
        assert_eq!(align_up(0, 64), Some(0));
        assert_eq!(align_up(1, 64), Some(64));
        assert_eq!(align_up(64, 64), Some(64));
        assert_eq!(align_up(65, 64), Some(128));
        assert_eq!(align_up(64, 0), None);
        assert_eq!(align_up(u32::MAX, 64), None);

        assert_eq!(dumb_pitch(1), Some(64));
        assert_eq!(dumb_pitch(16), Some(64));
        assert_eq!(dumb_pitch(17), Some(128));
        assert_eq!(dumb_pitch(1024), Some(4096));
        assert_eq!(dumb_pitch(4096), Some(DRM_MAX_DUMB_PITCH));
        assert_eq!(dumb_pitch(u32::MAX), None);
    }

    #[test]
    fn kms_mode_converts_from_mode_info() {
        let info = DrmModeModeInfo::new(1280, 720, 60);
        let mode = KmsMode::from(info);
        assert_eq!(mode, KmsMode::new(1280, 720, 60));
        let rebuilt = DrmModeModeInfo::from(mode);
        assert_eq!(rebuilt.geometry(), (1280, 720, 60));
        assert_eq!(rebuilt.name_bytes(), b"1280x720");
    }

    #[test]
    fn page_flip_constructor_defaults_flags_to_zero() {
        let flip = PageFlip::new(MOCK_CRTC_ID, 7, 0x42);
        assert_eq!(flip.crtc_id, MOCK_CRTC_ID);
        assert_eq!(flip.fb_id, 7);
        assert_eq!(flip.flags, 0);
        assert_eq!(flip.user_data, 0x42);
    }

    #[test]
    fn driver_and_dumb_limits_are_consistent() {
        let version = DriverVersion::default();
        assert_eq!(version, DriverVersion::KAVRION);
        assert!(!version.name.is_empty());
        let limits = DumbLimits::default();
        assert_eq!(limits.max_pitch, DRM_MAX_DUMB_WIDTH * 4);
        assert_eq!(limits.max_handles, DRM_MAX_DUMB_HANDLES);
    }
}
