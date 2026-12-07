//! Minimal DRM/KMS uAPI structures and device contract.
//!
//! The actual ioctl entry points live in the kernel (F4); these types are the
//! shared vocabulary and are host-testable.

/// DRM errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrmError {
    NotSupported,
    InvalidArgument,
    OutOfMemory,
    Busy,
}

/// `struct drm_mode_create_dumb` request/response.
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

    pub const fn required_size(&self) -> u64 {
        (self.pitch as u64).saturating_mul(self.height as u64)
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

/// `struct drm_mode_page_flip` (simplified).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageFlip {
    pub crtc_id: u32,
    pub fb_id: u32,
    pub flags: u32,
    pub user_data: u64,
}

/// DRM device operations implemented by the driver.
pub trait DrmDevice {
    fn create_dumb(&mut self, request: DumbBuffer) -> Result<DumbBuffer, DrmError>;
    fn map_dumb(&mut self, handle: u32) -> Result<u64, DrmError>;
    fn page_flip(&mut self, flip: PageFlip) -> Result<(), DrmError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dumb_buffer_size() {
        let b = DumbBuffer::new(1920, 1080, 32);
        assert_eq!(core::mem::size_of::<DumbBuffer>(), 32);
        assert_eq!(b.required_size(), 0);
        let b = DumbBuffer {
            pitch: 1920 * 4,
            ..b
        };
        assert_eq!(b.required_size(), 1920 * 4 * 1080);
    }

    #[test]
    fn page_flip_layout() {
        assert_eq!(core::mem::size_of::<PageFlip>(), 24);
    }
}
