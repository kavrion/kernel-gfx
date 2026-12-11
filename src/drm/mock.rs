//! Host-testable mock DRM device with one CRTC/encoder/connector.
//!
//! The mock models the F4.1 dumb-buffer scanout contract: handles, framebuffer
//! ids, setcrtc validation, synchronous page flips and a vblank sequence. It
//! never allocates device memory outside the `alloc` heap used for the buffer
//! bytes, and it returns typed errors that the kernel layer maps to `errno`.

use alloc::vec::Vec;

use super::*;

mod device;

const DEFAULT_WIDTH: u32 = 1024;
const DEFAULT_HEIGHT: u32 = 768;
const DEFAULT_REFRESH_HZ: u32 = 60;
const MMAP_OFFSET_BASE: u64 = 0x1000_0000;

#[derive(Clone, Copy, Debug)]
struct FbEntry {
    id: u32,
    width: u32,
    height: u32,
    pitch: u32,
    format: u32,
    handle: u32,
}

#[derive(Debug)]
struct DumbEntry {
    handle: u32,
    width: u32,
    height: u32,
    pitch: u32,
    size: u64,
    bytes: Vec<u8>,
    mappings: u32,
}

/// Current scanout state of the single mock CRTC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanoutInfo {
    pub enabled: bool,
    pub crtc_id: u32,
    pub connector_id: u32,
    pub fb_id: u32,
    pub x: u32,
    pub y: u32,
    pub mode: Option<KmsMode>,
}

/// Mock DRM device with 1024x768@60, one CRTC, one encoder and one connector.
pub struct MockDrm {
    mode: DrmModeModeInfo,
    dumbs: Vec<DumbEntry>,
    fbs: Vec<FbEntry>,
    scanout: ScanoutInfo,
    next_handle: u32,
    next_fb: u32,
    total_bytes: u64,
    max_total_bytes: u64,
    page_flip_fence: u64,
    vblank_sequence: u64,
    master: bool,
}

impl Default for MockDrm {
    fn default() -> Self {
        Self::new()
    }
}

impl MockDrm {
    /// Creates a mock with the default 1024x768@60 mode and a 64 MiB budget.
    pub fn new() -> Self {
        Self::with_budget(DRM_MAX_DUMB_BYTES)
    }

    /// Creates a mock with a smaller dumb-buffer budget for tests.
    pub fn with_budget(max_total_bytes: u64) -> Self {
        Self {
            mode: DrmModeModeInfo::new(DEFAULT_WIDTH, DEFAULT_HEIGHT, DEFAULT_REFRESH_HZ),
            dumbs: Vec::new(),
            fbs: Vec::new(),
            scanout: ScanoutInfo::default(),
            next_handle: 1,
            next_fb: 1,
            total_bytes: 0,
            max_total_bytes,
            page_flip_fence: 0,
            vblank_sequence: 0,
            master: false,
        }
    }

    /// Connector mode as a high-level [`KmsMode`].
    pub fn mode(&self) -> KmsMode {
        self.mode.into()
    }

    /// Full connector mode info.
    pub const fn mode_info(&self) -> DrmModeModeInfo {
        self.mode
    }

    /// Current scanout snapshot.
    pub const fn scanout(&self) -> ScanoutInfo {
        self.scanout
    }

    /// Monotonic counter incremented by each successful synchronous flip.
    pub const fn page_flip_fence(&self) -> u64 {
        self.page_flip_fence
    }

    /// Vblank sequence counter (one tick per successful flip in the mock).
    pub const fn vblank_sequence(&self) -> u64 {
        self.vblank_sequence
    }

    /// Whether `SET_MASTER` has been called without a matching drop.
    pub const fn is_master(&self) -> bool {
        self.master
    }

    /// Live dumb-buffer count.
    pub fn dumb_count(&self) -> usize {
        self.dumbs.len()
    }

    /// Live framebuffer count.
    pub fn fb_count(&self) -> usize {
        self.fbs.len()
    }

    /// Configured total dumb-buffer budget.
    pub const fn max_total_bytes(&self) -> u64 {
        self.max_total_bytes
    }

    /// Bytes of the dumb buffer backing `handle`.
    pub fn dumb_bytes(&self, handle: u32) -> Option<&[u8]> {
        let index = self.find_dumb_index(handle)?;
        self.dumbs.get(index).map(|dumb| dumb.bytes.as_slice())
    }

    /// Mutable bytes of the dumb buffer backing `handle`.
    pub fn dumb_bytes_mut(&mut self, handle: u32) -> Option<&mut [u8]> {
        let index = self.find_dumb_index(handle)?;
        self.dumbs
            .get_mut(index)
            .map(|dumb| dumb.bytes.as_mut_slice())
    }

    /// Number of `MAP_DUMB` calls not yet balanced by [`Self::unmap_dumb`].
    pub fn map_count(&self, handle: u32) -> Result<u32, DrmError> {
        let index = self.find_dumb_index(handle).ok_or(DrmError::NotFound)?;
        Ok(self.dumbs[index].mappings)
    }

    /// Host-only `munmap` model: drops one mapping reference.
    ///
    /// The Linux uAPI has no unmap ioctl; userland calls `munmap` and the
    /// kernel VMA layer drops the device reference. This helper mirrors that
    /// state so tests can cover the map/unmap lifecycle.
    pub fn unmap_dumb(&mut self, handle: u32) -> Result<(), DrmError> {
        let index = self.find_dumb_index(handle).ok_or(DrmError::NotFound)?;
        let dumb = &mut self.dumbs[index];
        if dumb.mappings == 0 {
            return Err(DrmError::InvalidArgument);
        }
        dumb.mappings -= 1;
        Ok(())
    }

    fn find_dumb_index(&self, handle: u32) -> Option<usize> {
        self.dumbs.iter().position(|dumb| dumb.handle == handle)
    }

    fn find_fb_index(&self, fb_id: u32) -> Option<usize> {
        self.fbs.iter().position(|fb| fb.id == fb_id)
    }

    fn validate_fb_geometry(
        &self,
        width: u32,
        height: u32,
        pitch: u32,
        handle: u32,
    ) -> Result<(), DrmError> {
        if width == 0 || height == 0 || width > DRM_MAX_DUMB_WIDTH || height > DRM_MAX_DUMB_HEIGHT {
            return Err(DrmError::InvalidArgument);
        }
        let index = self.find_dumb_index(handle).ok_or(DrmError::NotFound)?;
        let dumb = &self.dumbs[index];
        if dumb.width != width || dumb.height != height || dumb.pitch != pitch {
            return Err(DrmError::InvalidArgument);
        }
        Ok(())
    }

    fn push_fb(
        &mut self,
        width: u32,
        height: u32,
        pitch: u32,
        format: u32,
        handle: u32,
    ) -> Result<u32, DrmError> {
        if self.fbs.len() >= DRM_MAX_FRAMEBUFFERS {
            return Err(DrmError::NoSpace);
        }
        let fb_id = self.next_fb;
        self.next_fb = self.next_fb.checked_add(1).ok_or(DrmError::NoSpace)?;
        self.fbs.push(FbEntry {
            id: fb_id,
            width,
            height,
            pitch,
            format,
            handle,
        });
        Ok(fb_id)
    }
}

#[cfg(test)]
mod tests;
