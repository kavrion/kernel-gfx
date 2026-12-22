use crate::drm::*;

use super::MockDrm;

fn fb2(width: u32, height: u32, pitch: u32, handle: u32) -> DrmModeFbCmd2 {
    DrmModeFbCmd2 {
        width,
        height,
        pixel_format: DRM_FORMAT_XRGB8888,
        handles: [handle, 0, 0, 0],
        pitches: [pitch, 0, 0, 0],
        ..DrmModeFbCmd2::default()
    }
}

fn legacy_fb(width: u32, height: u32, pitch: u32, handle: u32) -> DrmModeFbCmd {
    DrmModeFbCmd {
        fb_id: 0,
        width,
        height,
        pitch,
        bpp: 32,
        depth: 24,
        handle,
    }
}

fn create_fb(drm: &mut MockDrm, width: u32, height: u32) -> (u32, u32) {
    let dumb = drm
        .create_dumb(DumbBuffer::new(width, height, 32))
        .expect("dumb allocation");
    let fb = drm
        .add_fb2(fb2(width, height, dumb.pitch, dumb.handle))
        .expect("framebuffer allocation");
    (dumb.handle, fb)
}

fn enable_scanout(drm: &mut MockDrm) -> u32 {
    let mode = drm.mode();
    let (_, fb) = create_fb(drm, mode.width, mode.height);
    drm.set_crtc(&SetCrtcRequest::new(
        MOCK_CRTC_ID,
        fb,
        Some(mode),
        &[MOCK_CONNECTOR_ID],
    ))
    .expect("setcrtc");
    fb
}

#[test]
fn dumb_allocation_aligns_pitch_and_enforces_dimension_limits() {
    let mut drm = MockDrm::new();
    assert_eq!(
        drm.create_dumb(DumbBuffer::new(0, 1, 32)),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(
        drm.create_dumb(DumbBuffer::new(1, 0, 32)),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(
        drm.create_dumb(DumbBuffer::new(1, 1, 16)),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(
        drm.create_dumb(DumbBuffer {
            flags: 1,
            ..DumbBuffer::new(1, 1, 32)
        }),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(
        drm.create_dumb(DumbBuffer::new(DRM_MAX_DUMB_WIDTH + 1, 1, 32)),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(
        drm.create_dumb(DumbBuffer::new(1, DRM_MAX_DUMB_HEIGHT + 1, 32)),
        Err(DrmError::InvalidArgument)
    );

    let dumb = drm.create_dumb(DumbBuffer::new(100, 2, 32)).unwrap();
    assert_eq!(dumb.pitch, 448);
    assert_eq!(dumb.size, 896);
    assert_eq!(dumb.required_size(), 896);
    assert_eq!(dumb.handle, 1);
    assert_eq!(drm.dumb_bytes(dumb.handle).unwrap().len(), 896);

    let max_width = drm.create_dumb(DumbBuffer::new(4096, 1, 32)).unwrap();
    assert_eq!(max_width.pitch, DRM_MAX_DUMB_PITCH);
    assert_eq!(max_width.size, u64::from(DRM_MAX_DUMB_PITCH));
    let max_height = drm.create_dumb(DumbBuffer::new(1, 4096, 32)).unwrap();
    assert_eq!(max_height.pitch, 64);
    assert_eq!(max_height.size, 64 * 4096);
}

#[test]
fn dumb_budget_and_handle_table_report_enospc() {
    let mut budget = MockDrm::with_budget(64);
    assert!(budget.create_dumb(DumbBuffer::new(1, 1, 32)).is_ok());
    assert_eq!(
        budget.create_dumb(DumbBuffer::new(1, 1, 32)),
        Err(DrmError::NoSpace)
    );

    let mut table = MockDrm::with_budget(u64::MAX);
    for _ in 0..DRM_MAX_DUMB_HANDLES {
        assert!(table.create_dumb(DumbBuffer::new(1, 1, 32)).is_ok());
    }
    assert_eq!(table.dumb_count(), DRM_MAX_DUMB_HANDLES);
    assert_eq!(
        table.create_dumb(DumbBuffer::new(1, 1, 32)),
        Err(DrmError::NoSpace)
    );
}

#[test]
fn map_unmap_lifecycle() {
    let mut drm = MockDrm::new();
    let dumb = drm.create_dumb(DumbBuffer::new(2, 2, 32)).unwrap();
    assert_eq!(drm.map_count(dumb.handle), Ok(0));
    assert_eq!(drm.unmap_dumb(dumb.handle), Err(DrmError::InvalidArgument));
    assert_eq!(drm.map_dumb(99), Err(DrmError::NotFound));

    let offset = drm.map_dumb(dumb.handle).unwrap();
    assert_eq!(offset % 4096, 0);
    assert_eq!(drm.map_dumb(dumb.handle).unwrap(), offset);
    assert_eq!(drm.map_count(dumb.handle), Ok(2));
    assert_eq!(drm.destroy_dumb(dumb.handle), Err(DrmError::Busy));

    drm.dumb_bytes_mut(dumb.handle).unwrap()[0] = 0xab;
    assert_eq!(drm.dumb_bytes(dumb.handle).unwrap()[0], 0xab);

    drm.unmap_dumb(dumb.handle).unwrap();
    drm.unmap_dumb(dumb.handle).unwrap();
    assert_eq!(drm.map_count(dumb.handle), Ok(0));
    assert_eq!(drm.unmap_dumb(dumb.handle), Err(DrmError::InvalidArgument));
    drm.destroy_dumb(dumb.handle).unwrap();
    assert_eq!(drm.destroy_dumb(dumb.handle), Err(DrmError::NotFound));
    assert!(drm.dumb_bytes(dumb.handle).is_none());
}

#[test]
fn framebuffer_add_get_and_remove() {
    let mut drm = MockDrm::new();
    let dumb = drm.create_dumb(DumbBuffer::new(640, 480, 32)).unwrap();
    let request = fb2(640, 480, dumb.pitch, dumb.handle);
    let fb_id = drm.add_fb2(request).unwrap();
    assert_eq!(fb_id, 1);

    let reply = drm.get_fb2(fb_id).unwrap();
    assert_eq!(reply.fb_id, fb_id);
    assert_eq!(reply.width, 640);
    assert_eq!(reply.height, 480);
    assert_eq!(reply.pixel_format, DRM_FORMAT_XRGB8888);
    assert_eq!(reply.handles[0], dumb.handle);
    assert_eq!(reply.pitches[0], dumb.pitch);

    let legacy_id = drm
        .add_fb(legacy_fb(640, 480, dumb.pitch, dumb.handle))
        .unwrap();
    assert_eq!(legacy_id, 2);
    let legacy = drm.get_fb(legacy_id).unwrap();
    assert_eq!(legacy.fb_id, legacy_id);
    assert_eq!(legacy.bpp, 32);
    assert_eq!(legacy.depth, 24);
    assert_eq!(legacy.handle, dumb.handle);

    let mut bad = request;
    bad.pixel_format = 0x3631_4752; // DRM_FORMAT_RGB565: unsupported format
    assert_eq!(drm.add_fb2(bad), Err(DrmError::InvalidArgument));
    bad.pixel_format = DRM_FORMAT_ARGB8888;
    let argb_id = drm.add_fb2(bad).unwrap();
    let mut bad = request;
    bad.pitches[0] += 64;
    assert_eq!(drm.add_fb2(bad), Err(DrmError::InvalidArgument));
    let mut bad = request;
    bad.offsets[1] = 4;
    assert_eq!(drm.add_fb2(bad), Err(DrmError::InvalidArgument));
    let mut bad = request;
    bad.modifier[0] = 1;
    assert_eq!(drm.add_fb2(bad), Err(DrmError::InvalidArgument));
    let mut bad = request;
    bad.fb_id = 7;
    assert_eq!(drm.add_fb2(bad), Err(DrmError::InvalidArgument));
    assert_eq!(
        drm.add_fb(legacy_fb(640, 480, dumb.pitch, 99)),
        Err(DrmError::NotFound)
    );

    assert_eq!(drm.get_fb2(99), Err(DrmError::NotFound));
    assert_eq!(drm.get_fb(99), Err(DrmError::NotFound));
    assert_eq!(drm.destroy_dumb(dumb.handle), Err(DrmError::Busy));
    drm.remove_fb(fb_id).unwrap();
    drm.remove_fb(legacy_id).unwrap();
    drm.remove_fb(argb_id).unwrap();
    assert_eq!(drm.remove_fb(fb_id), Err(DrmError::NotFound));
    assert_eq!(drm.destroy_dumb(dumb.handle), Ok(()));
    assert_eq!(drm.fb_count(), 0);
}

#[test]
fn setcrtc_validates_ids_mode_and_framebuffer_size() {
    let mut drm = MockDrm::new();
    let mode = drm.mode();
    let (small_handle, small_fb) = create_fb(&mut drm, 640, 480);
    let (_, good_fb) = create_fb(&mut drm, mode.width, mode.height);

    assert_eq!(
        drm.set_crtc(&SetCrtcRequest::new(
            99,
            good_fb,
            Some(mode),
            &[MOCK_CONNECTOR_ID]
        )),
        Err(DrmError::NotFound)
    );
    assert_eq!(
        drm.set_crtc(&SetCrtcRequest::new(
            MOCK_CRTC_ID,
            small_fb,
            Some(mode),
            &[MOCK_CONNECTOR_ID]
        )),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(
        drm.set_crtc(&SetCrtcRequest::new(
            MOCK_CRTC_ID,
            99,
            Some(mode),
            &[MOCK_CONNECTOR_ID]
        )),
        Err(DrmError::NotFound)
    );
    assert_eq!(
        drm.set_crtc(&SetCrtcRequest::new(
            MOCK_CRTC_ID,
            good_fb,
            Some(mode),
            &[99]
        )),
        Err(DrmError::NotFound)
    );
    assert_eq!(
        drm.set_crtc(&SetCrtcRequest::new(MOCK_CRTC_ID, good_fb, Some(mode), &[])),
        Err(DrmError::InvalidArgument)
    );
    let mut shifted = SetCrtcRequest::new(MOCK_CRTC_ID, good_fb, Some(mode), &[MOCK_CONNECTOR_ID]);
    shifted.x = 1;
    assert_eq!(drm.set_crtc(&shifted), Err(DrmError::InvalidArgument));

    drm.set_crtc(&SetCrtcRequest::new(
        MOCK_CRTC_ID,
        good_fb,
        Some(mode),
        &[MOCK_CONNECTOR_ID],
    ))
    .unwrap();
    assert!(drm.scanout().enabled);
    assert_eq!(drm.scanout().fb_id, good_fb);
    assert_eq!(drm.scanout().mode, Some(mode));
    assert_eq!(drm.get_crtc(MOCK_CRTC_ID).unwrap().fb_id, good_fb);
    assert_eq!(
        drm.get_encoder(MOCK_ENCODER_ID).unwrap().crtc_id,
        MOCK_CRTC_ID
    );
    assert!(drm.get_crtc(MOCK_CRTC_ID).unwrap().is_enabled());

    drm.set_crtc(&SetCrtcRequest::new(MOCK_CRTC_ID, 0, None, &[]))
        .unwrap();
    assert!(!drm.scanout().enabled);
    assert_eq!(drm.scanout().fb_id, 0);
    assert_eq!(drm.get_crtc(MOCK_CRTC_ID).unwrap().mode, None);
    assert_eq!(drm.get_encoder(MOCK_ENCODER_ID).unwrap().crtc_id, 0);
    assert_eq!(
        drm.set_crtc(&SetCrtcRequest::new(MOCK_CRTC_ID, 0, Some(mode), &[])),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(drm.get_crtc(99), Err(DrmError::NotFound));
    assert_eq!(drm.get_encoder(99), Err(DrmError::NotFound));
    assert!(drm.dumb_bytes(small_handle).is_some());
}

#[test]
fn page_flip_updates_scanout_and_fence() {
    let mut drm = MockDrm::new();
    let first_fb = enable_scanout(&mut drm);
    let mode = drm.mode();
    let (_, second_fb) = create_fb(&mut drm, mode.width, mode.height);
    assert_eq!(drm.page_flip_fence(), 0);
    assert_eq!(drm.vblank_sequence(), 0);

    drm.page_flip(PageFlip::new(MOCK_CRTC_ID, second_fb, 0x42))
        .unwrap();
    assert_eq!(drm.scanout().fb_id, second_fb);
    assert_eq!(drm.page_flip_fence(), 1);
    assert_eq!(drm.vblank_sequence(), 1);

    let mut event = PageFlip::new(MOCK_CRTC_ID, second_fb, 0);
    event.flags = DRM_MODE_PAGE_FLIP_EVENT;
    assert_eq!(drm.page_flip(event), Err(DrmError::NotSupported));
    let mut unknown_flag = PageFlip::new(MOCK_CRTC_ID, second_fb, 0);
    unknown_flag.flags = 0x40;
    assert_eq!(drm.page_flip(unknown_flag), Err(DrmError::InvalidArgument));
    assert_eq!(
        drm.page_flip(PageFlip::new(99, second_fb, 0)),
        Err(DrmError::NotFound)
    );
    assert_eq!(
        drm.page_flip(PageFlip::new(MOCK_CRTC_ID, 99, 0)),
        Err(DrmError::NotFound)
    );
    let (_, small_fb) = create_fb(&mut drm, 320, 200);
    assert_eq!(
        drm.page_flip(PageFlip::new(MOCK_CRTC_ID, small_fb, 0)),
        Err(DrmError::InvalidArgument)
    );
    assert_eq!(drm.remove_fb(second_fb), Err(DrmError::Busy));
    assert_eq!(drm.page_flip_fence(), 1);
    assert_eq!(drm.remove_fb(first_fb), Ok(()));
}

#[test]
fn page_flip_requires_an_enabled_crtc() {
    let mut drm = MockDrm::new();
    let mode = drm.mode();
    let (_, fb) = create_fb(&mut drm, mode.width, mode.height);
    assert_eq!(
        drm.page_flip(PageFlip::new(MOCK_CRTC_ID, fb, 0)),
        Err(DrmError::InvalidArgument)
    );
}

#[test]
fn getresources_supports_the_two_call_pattern() {
    let mut drm = MockDrm::new();
    let info = drm.get_resources(&mut [], &mut [], &mut [], &mut []);
    assert_eq!(info.count_fbs, 0);
    assert_eq!(info.count_crtcs, 1);
    assert_eq!(info.count_connectors, 1);
    assert_eq!(info.count_encoders, 1);
    assert_eq!(info.min_width, 1);
    assert_eq!(info.max_width, DRM_MAX_DUMB_WIDTH);
    assert_eq!(info.min_height, 1);
    assert_eq!(info.max_height, DRM_MAX_DUMB_HEIGHT);

    let mode = drm.mode();
    create_fb(&mut drm, mode.width, mode.height);
    create_fb(&mut drm, 320, 200);
    let mut fbs = [0u32; 4];
    let mut crtcs = [0u32; 1];
    let mut connectors = [0u32; 1];
    let mut encoders = [0u32; 1];
    let info = drm.get_resources(&mut fbs, &mut crtcs, &mut connectors, &mut encoders);
    assert_eq!(info.count_fbs, 2);
    assert_eq!(fbs[..2], [1, 2]);
    assert_eq!(crtcs[0], MOCK_CRTC_ID);
    assert_eq!(connectors[0], MOCK_CONNECTOR_ID);
    assert_eq!(encoders[0], MOCK_ENCODER_ID);

    let mut one = [0u32; 1];
    let info = drm.get_resources(&mut one, &mut [], &mut [], &mut []);
    assert_eq!(info.count_fbs, 2);
    assert_eq!(one[0], 1);
    let info = drm.get_resources(&mut [], &mut [], &mut [], &mut []);
    assert_eq!(info.count_fbs, 2);
}

#[test]
fn connector_reports_mode_and_encoder() {
    let drm = MockDrm::new();
    let empty = drm
        .get_connector(MOCK_CONNECTOR_ID, &mut [], &mut [])
        .unwrap();
    assert_eq!(empty.encoder_count, 1);
    assert_eq!(empty.mode_count, 1);
    assert_eq!(empty.props_count, 0);
    assert_eq!(empty.connector_type, DRM_MODE_CONNECTOR_VIRTUAL);
    assert!(empty.is_connected());

    let mut encoders = [0u32; 1];
    let mut modes = [DrmModeModeInfo::default(); 1];
    let info = drm
        .get_connector(MOCK_CONNECTOR_ID, &mut encoders, &mut modes)
        .unwrap();
    assert_eq!(info.encoder_id, MOCK_ENCODER_ID);
    assert_eq!(encoders[0], MOCK_ENCODER_ID);
    assert_eq!(modes[0].name_bytes(), b"1024x768");
    assert_eq!(modes[0].geometry(), (1024, 768, 60));
    assert_eq!(KmsMode::from(modes[0]), drm.mode());
    assert_ne!(modes[0].type_ & DRM_MODE_TYPE_PREFERRED, 0);
    assert_eq!(
        drm.get_connector(99, &mut encoders, &mut modes),
        Err(DrmError::NotFound)
    );
}

#[test]
fn version_caps_master_and_auth() {
    let mut drm = MockDrm::new();
    let version = drm.version();
    assert_eq!(version, DriverVersion::KAVRION);
    assert_eq!(version.name, "kavrion");
    assert_eq!(drm.get_cap(DRM_CAP_DUMB_BUFFER), Ok(1));
    assert_eq!(drm.get_cap(DRM_CAP_DUMB_PREFERRED_DEPTH), Ok(24));
    assert_eq!(drm.get_cap(DRM_CAP_DUMB_PREFER_SHADOW), Ok(0));
    assert_eq!(drm.get_cap(DRM_CAP_ASYNC_PAGE_FLIP), Ok(0));
    assert_eq!(drm.get_cap(0xdead), Err(DrmError::InvalidArgument));
    assert_eq!(drm.dumb_limits().max_width, DRM_MAX_DUMB_WIDTH);
    assert_eq!(drm.dumb_limits().pitch_alignment, DRM_DUMB_PITCH_ALIGN);

    assert!(!drm.is_master());
    drm.set_master().unwrap();
    assert!(drm.is_master());
    drm.drop_master().unwrap();
    assert!(!drm.is_master());
    assert_eq!(drm.get_magic(), MOCK_MAGIC);
    drm.auth_magic(MOCK_MAGIC).unwrap();
}

#[test]
fn wait_vblank_is_an_immediate_stub() {
    let mut drm = MockDrm::new();
    let reply = drm
        .wait_vblank(DrmWaitVblankRequest {
            type_: DRM_VBLANK_RELATIVE,
            sequence: 0,
            signal: 0,
        })
        .unwrap();
    assert_eq!(reply.type_, DRM_VBLANK_RELATIVE);
    assert_eq!(reply.sequence, 0);
    assert_eq!(reply.tval_sec, 0);

    enable_scanout(&mut drm);
    let reply = drm
        .wait_vblank(DrmWaitVblankRequest {
            type_: DRM_VBLANK_RELATIVE,
            sequence: 1,
            signal: 0,
        })
        .unwrap();
    assert_eq!(reply.sequence, 1);
    assert_eq!(
        drm.wait_vblank(DrmWaitVblankRequest {
            type_: DRM_VBLANK_RELATIVE | DRM_VBLANK_EVENT,
            sequence: 0,
            signal: 0,
        }),
        Err(DrmError::NotSupported)
    );
}

#[test]
fn unsupported_ioctls_are_not_advertised() {
    assert!(is_supported(DRM_IOCTL_VERSION));
    assert!(is_supported(DRM_IOCTL_MODE_ADDFB2));
    assert!(is_supported(DRM_IOCTL_MODE_GETFB2));
    assert!(is_supported(DRM_IOCTL_MODE_ATOMIC));
    assert!(is_supported(DRM_IOCTL_SET_CLIENT_CAP));
    assert!(!is_supported(DRM_IOCTL_MODE_CREATE_LEASE));
    assert!(!is_supported(DRM_IOCTL_PRIME_HANDLE_TO_FD));
    assert!(is_supported(DRM_IOCTL_SYNCOBJ_CREATE));
    assert!(!is_supported(DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD));
    assert_eq!(DrmError::NotSupported.errno(), 25);
}
