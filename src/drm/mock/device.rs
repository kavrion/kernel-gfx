//! `DrmDevice` implementation for the mock device.

use alloc::vec;

use super::{DumbEntry, MMAP_OFFSET_BASE, MockDrm};
use crate::drm::*;

impl DrmDevice for MockDrm {
    fn version(&self) -> DriverVersion {
        DriverVersion::KAVRION
    }

    fn get_cap(&self, capability: u64) -> Result<u64, DrmError> {
        match capability {
            DRM_CAP_DUMB_BUFFER => Ok(1),
            DRM_CAP_DUMB_PREFERRED_DEPTH => Ok(24),
            DRM_CAP_VBLANK_HIGH_CRTC
            | DRM_CAP_DUMB_PREFER_SHADOW
            | DRM_CAP_PRIME
            | DRM_CAP_TIMESTAMP_MONOTONIC
            | DRM_CAP_ASYNC_PAGE_FLIP
            | DRM_CAP_CURSOR_WIDTH
            | DRM_CAP_CURSOR_HEIGHT
            | DRM_CAP_ADDFB2_MODIFIERS
            | DRM_CAP_PAGE_FLIP_TARGET
            | DRM_CAP_CRTC_IN_VBLANK_EVENT
            | DRM_CAP_SYNCOBJ
            | DRM_CAP_SYNCOBJ_TIMELINE
            | DRM_CAP_ATOMIC_ASYNC_PAGE_FLIP => Ok(0),
            _ => Err(DrmError::InvalidArgument),
        }
    }

    fn set_master(&mut self) -> Result<(), DrmError> {
        self.master = true;
        Ok(())
    }

    fn drop_master(&mut self) -> Result<(), DrmError> {
        self.master = false;
        Ok(())
    }

    fn get_magic(&self) -> u32 {
        MOCK_MAGIC
    }

    fn auth_magic(&mut self, _magic: u32) -> Result<(), DrmError> {
        Ok(())
    }

    fn dumb_limits(&self) -> DumbLimits {
        DumbLimits::KAVRION
    }

    fn get_resources(
        &self,
        fbs: &mut [u32],
        crtcs: &mut [u32],
        connectors: &mut [u32],
        encoders: &mut [u32],
    ) -> ResourceInfo {
        for (slot, fb) in fbs.iter_mut().zip(self.fbs.iter()) {
            *slot = fb.id;
        }
        if let Some(slot) = crtcs.first_mut() {
            *slot = MOCK_CRTC_ID;
        }
        if let Some(slot) = connectors.first_mut() {
            *slot = MOCK_CONNECTOR_ID;
        }
        if let Some(slot) = encoders.first_mut() {
            *slot = MOCK_ENCODER_ID;
        }
        ResourceInfo {
            count_fbs: self.fbs.len() as u32,
            count_crtcs: 1,
            count_connectors: 1,
            count_encoders: 1,
            min_width: 1,
            max_width: DRM_MAX_DUMB_WIDTH,
            min_height: 1,
            max_height: DRM_MAX_DUMB_HEIGHT,
        }
    }

    fn get_crtc(&self, crtc_id: u32) -> Result<CrtcState, DrmError> {
        if crtc_id != MOCK_CRTC_ID {
            return Err(DrmError::NotFound);
        }
        Ok(CrtcState {
            id: MOCK_CRTC_ID,
            fb_id: self.scanout.fb_id,
            x: self.scanout.x,
            y: self.scanout.y,
            mode: self.scanout.mode,
            connector_id: self.scanout.connector_id,
        })
    }

    fn get_encoder(&self, encoder_id: u32) -> Result<EncoderInfo, DrmError> {
        if encoder_id != MOCK_ENCODER_ID {
            return Err(DrmError::NotFound);
        }
        Ok(EncoderInfo {
            id: MOCK_ENCODER_ID,
            encoder_type: DRM_MODE_ENCODER_VIRTUAL,
            crtc_id: if self.scanout.enabled {
                MOCK_CRTC_ID
            } else {
                0
            },
            possible_crtcs: 1,
            possible_clones: 0,
        })
    }

    fn get_connector(
        &self,
        connector_id: u32,
        encoders: &mut [u32],
        modes: &mut [DrmModeModeInfo],
    ) -> Result<ConnectorInfo, DrmError> {
        if connector_id != MOCK_CONNECTOR_ID {
            return Err(DrmError::NotFound);
        }
        if let Some(slot) = encoders.first_mut() {
            *slot = MOCK_ENCODER_ID;
        }
        if let Some(slot) = modes.first_mut() {
            *slot = self.mode;
        }
        Ok(ConnectorInfo {
            id: MOCK_CONNECTOR_ID,
            encoder_id: MOCK_ENCODER_ID,
            connector_type: DRM_MODE_CONNECTOR_VIRTUAL,
            connector_type_id: 1,
            connection: DRM_MODE_CONNECTED,
            mm_width: 0,
            mm_height: 0,
            subpixel: 0,
            encoder_count: 1,
            mode_count: 1,
            props_count: 0,
        })
    }

    fn create_dumb(&mut self, request: DumbBuffer) -> Result<DumbBuffer, DrmError> {
        if request.bpp != 32 || request.flags != 0 {
            return Err(DrmError::InvalidArgument);
        }
        if request.width == 0
            || request.height == 0
            || request.width > DRM_MAX_DUMB_WIDTH
            || request.height > DRM_MAX_DUMB_HEIGHT
        {
            return Err(DrmError::InvalidArgument);
        }
        if self.dumbs.len() >= DRM_MAX_DUMB_HANDLES {
            return Err(DrmError::NoSpace);
        }
        let pitch = dumb_pitch(request.width).ok_or(DrmError::InvalidArgument)?;
        if pitch > DRM_MAX_DUMB_PITCH {
            return Err(DrmError::InvalidArgument);
        }
        let size = u64::from(pitch) * u64::from(request.height);
        if size > DRM_MAX_DUMB_BYTES || self.total_bytes.saturating_add(size) > self.max_total_bytes
        {
            return Err(DrmError::NoSpace);
        }
        let handle = self.next_handle;
        self.next_handle = self.next_handle.checked_add(1).ok_or(DrmError::NoSpace)?;
        let length = usize::try_from(size).map_err(|_| DrmError::OutOfMemory)?;
        self.dumbs.push(DumbEntry {
            handle,
            width: request.width,
            height: request.height,
            pitch,
            size,
            bytes: vec![0u8; length],
            mappings: 0,
        });
        self.total_bytes += size;
        Ok(DumbBuffer {
            height: request.height,
            width: request.width,
            bpp: 32,
            flags: 0,
            handle,
            pitch,
            size,
        })
    }

    fn map_dumb(&mut self, handle: u32) -> Result<u64, DrmError> {
        let index = self.find_dumb_index(handle).ok_or(DrmError::NotFound)?;
        let dumb = &mut self.dumbs[index];
        dumb.mappings = dumb.mappings.saturating_add(1);
        let slot = u64::from(handle.saturating_sub(1));
        Ok(MMAP_OFFSET_BASE + slot * DRM_MAX_DUMB_BYTES)
    }

    fn destroy_dumb(&mut self, handle: u32) -> Result<(), DrmError> {
        let index = self.find_dumb_index(handle).ok_or(DrmError::NotFound)?;
        if self.dumbs[index].mappings != 0 || self.fbs.iter().any(|fb| fb.handle == handle) {
            return Err(DrmError::Busy);
        }
        let dumb = self.dumbs.remove(index);
        self.total_bytes = self.total_bytes.saturating_sub(dumb.size);
        Ok(())
    }

    fn add_fb2(&mut self, request: DrmModeFbCmd2) -> Result<u32, DrmError> {
        if request.fb_id != 0
            || request.flags != 0
            || !matches!(
                request.pixel_format,
                DRM_FORMAT_XRGB8888 | DRM_FORMAT_ARGB8888
            )
        {
            return Err(DrmError::InvalidArgument);
        }
        if request.handles[0] == 0
            || request.handles[1..].iter().any(|handle| *handle != 0)
            || request.pitches[1..].iter().any(|pitch| *pitch != 0)
            || request.offsets.iter().any(|offset| *offset != 0)
            || request.modifier.iter().any(|modifier| *modifier != 0)
        {
            return Err(DrmError::InvalidArgument);
        }
        let pitch = request.pitches[0];
        let handle = request.handles[0];
        self.validate_fb_geometry(request.width, request.height, pitch, handle)?;
        self.push_fb(
            request.width,
            request.height,
            pitch,
            request.pixel_format,
            handle,
        )
    }

    fn get_fb2(&self, fb_id: u32) -> Result<DrmModeFbCmd2, DrmError> {
        let index = self.find_fb_index(fb_id).ok_or(DrmError::NotFound)?;
        let fb = self.fbs[index];
        Ok(DrmModeFbCmd2 {
            fb_id: fb.id,
            width: fb.width,
            height: fb.height,
            pixel_format: fb.format,
            handles: [fb.handle, 0, 0, 0],
            pitches: [fb.pitch, 0, 0, 0],
            ..DrmModeFbCmd2::default()
        })
    }

    fn add_fb(&mut self, request: DrmModeFbCmd) -> Result<u32, DrmError> {
        if request.fb_id != 0
            || request.bpp != 32
            || (request.depth != 24 && request.depth != 32)
            || request.handle == 0
        {
            return Err(DrmError::InvalidArgument);
        }
        self.validate_fb_geometry(request.width, request.height, request.pitch, request.handle)?;
        self.push_fb(
            request.width,
            request.height,
            request.pitch,
            DRM_FORMAT_XRGB8888,
            request.handle,
        )
    }

    fn get_fb(&self, fb_id: u32) -> Result<DrmModeFbCmd, DrmError> {
        let index = self.find_fb_index(fb_id).ok_or(DrmError::NotFound)?;
        let fb = self.fbs[index];
        Ok(DrmModeFbCmd {
            fb_id: fb.id,
            width: fb.width,
            height: fb.height,
            pitch: fb.pitch,
            bpp: 32,
            depth: 24,
            handle: fb.handle,
        })
    }

    fn remove_fb(&mut self, fb_id: u32) -> Result<(), DrmError> {
        let index = self.find_fb_index(fb_id).ok_or(DrmError::NotFound)?;
        if self.scanout.enabled && self.scanout.fb_id == fb_id {
            return Err(DrmError::Busy);
        }
        self.fbs.remove(index);
        Ok(())
    }

    fn set_crtc(&mut self, request: &SetCrtcRequest<'_>) -> Result<(), DrmError> {
        if request.crtc_id != MOCK_CRTC_ID {
            return Err(DrmError::NotFound);
        }
        if request.fb_id == 0 {
            if request.mode.is_some()
                || !request.connectors.is_empty()
                || request.x != 0
                || request.y != 0
            {
                return Err(DrmError::InvalidArgument);
            }
            self.scanout = ScanoutInfo::default();
            return Ok(());
        }
        let mode = request.mode.ok_or(DrmError::InvalidArgument)?;
        if request.connectors.len() != 1 {
            return Err(DrmError::InvalidArgument);
        }
        let connector_id = request.connectors[0];
        if connector_id != MOCK_CONNECTOR_ID {
            return Err(DrmError::NotFound);
        }
        if mode != KmsMode::from(self.mode) {
            return Err(DrmError::InvalidArgument);
        }
        if request.x != 0 || request.y != 0 {
            return Err(DrmError::InvalidArgument);
        }
        let index = self
            .find_fb_index(request.fb_id)
            .ok_or(DrmError::NotFound)?;
        let fb = self.fbs[index];
        if fb.width != mode.width || fb.height != mode.height {
            return Err(DrmError::InvalidArgument);
        }
        self.scanout = ScanoutInfo {
            enabled: true,
            crtc_id: MOCK_CRTC_ID,
            connector_id,
            fb_id: fb.id,
            x: 0,
            y: 0,
            mode: Some(mode),
        };
        Ok(())
    }

    fn page_flip(&mut self, flip: PageFlip) -> Result<(), DrmError> {
        if flip.crtc_id != MOCK_CRTC_ID {
            return Err(DrmError::NotFound);
        }
        if flip.flags & !DRM_MODE_PAGE_FLIP_FLAGS != 0 {
            return Err(DrmError::InvalidArgument);
        }
        if flip.flags != 0 {
            return Err(DrmError::NotSupported);
        }
        if !self.scanout.enabled {
            return Err(DrmError::InvalidArgument);
        }
        let mode = self.scanout.mode.ok_or(DrmError::InvalidArgument)?;
        let index = self.find_fb_index(flip.fb_id).ok_or(DrmError::NotFound)?;
        let fb = self.fbs[index];
        if fb.width != mode.width || fb.height != mode.height {
            return Err(DrmError::InvalidArgument);
        }
        self.scanout.fb_id = fb.id;
        self.page_flip_fence = self.page_flip_fence.saturating_add(1);
        self.vblank_sequence = self.vblank_sequence.saturating_add(1);
        Ok(())
    }

    fn wait_vblank(
        &mut self,
        request: DrmWaitVblankRequest,
    ) -> Result<DrmWaitVblankReply, DrmError> {
        if request.type_ != DRM_VBLANK_ABSOLUTE && request.type_ != DRM_VBLANK_RELATIVE {
            return Err(DrmError::NotSupported);
        }
        let sequence = if request.type_ == DRM_VBLANK_ABSOLUTE {
            self.vblank_sequence.max(u64::from(request.sequence))
        } else {
            self.vblank_sequence
                .saturating_add(u64::from(request.sequence))
        };
        Ok(DrmWaitVblankReply {
            type_: request.type_,
            sequence: sequence.min(u64::from(u32::MAX)) as u32,
            tval_sec: 0,
            tval_usec: 0,
        })
    }
}
