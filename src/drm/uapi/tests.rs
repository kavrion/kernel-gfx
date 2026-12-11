use core::mem::{offset_of, size_of};

use super::*;

#[test]
fn core_struct_sizes_match_x86_64_linux() {
    assert_eq!(size_of::<DrmVersion>(), 64);
    assert_eq!(size_of::<DrmUnique>(), 16);
    assert_eq!(size_of::<DrmAuth>(), 4);
    assert_eq!(size_of::<DrmGetCap>(), 16);
    assert_eq!(size_of::<DrmSetClientCap>(), 16);
    assert_eq!(size_of::<DrmSetVersion>(), 16);
    assert_eq!(size_of::<DrmGemClose>(), 8);
    assert_eq!(size_of::<DrmGemFlink>(), 8);
    assert_eq!(size_of::<DrmGemOpen>(), 16);
}

#[test]
fn version_offsets_match_kernel_size_t_layout() {
    assert_eq!(offset_of!(DrmVersion, version_major), 0);
    assert_eq!(offset_of!(DrmVersion, version_minor), 4);
    assert_eq!(offset_of!(DrmVersion, version_patchlevel), 8);
    assert_eq!(offset_of!(DrmVersion, name_len), 16);
    assert_eq!(offset_of!(DrmVersion, name), 24);
    assert_eq!(offset_of!(DrmVersion, date_len), 32);
    assert_eq!(offset_of!(DrmVersion, date), 40);
    assert_eq!(offset_of!(DrmVersion, desc_len), 48);
    assert_eq!(offset_of!(DrmVersion, desc), 56);
    assert_eq!(offset_of!(DrmUnique, unique_len), 0);
    assert_eq!(offset_of!(DrmUnique, unique), 8);
    assert_eq!(offset_of!(DrmGemOpen, size), 8);
}

#[test]
fn mode_struct_sizes_match_x86_64_linux() {
    assert_eq!(size_of::<DrmModeCardRes>(), 64);
    assert_eq!(size_of::<DrmModeModeInfo>(), 68);
    assert_eq!(size_of::<DrmModeCrtc>(), 104);
    assert_eq!(size_of::<DrmModeGetEncoder>(), 20);
    assert_eq!(size_of::<DrmModeGetConnector>(), 80);
    assert_eq!(size_of::<DrmModeFbCmd>(), 28);
    assert_eq!(size_of::<DrmModeFbCmd2>(), 104);
    assert_eq!(size_of::<DumbBuffer>(), 32);
    assert_eq!(size_of::<DrmModeMapDumb>(), 16);
    assert_eq!(size_of::<DrmModeDestroyDumb>(), 4);
    assert_eq!(size_of::<PageFlip>(), 24);
    assert_eq!(size_of::<DrmModeCrtcPageFlip>(), 24);
    assert_eq!(size_of::<DrmWaitVblankRequest>(), 16);
    assert_eq!(size_of::<DrmWaitVblankReply>(), 24);
}

#[test]
fn resources_offsets_match_uapi() {
    assert_eq!(offset_of!(DrmModeCardRes, fb_id_ptr), 0);
    assert_eq!(offset_of!(DrmModeCardRes, crtc_id_ptr), 8);
    assert_eq!(offset_of!(DrmModeCardRes, connector_id_ptr), 16);
    assert_eq!(offset_of!(DrmModeCardRes, encoder_id_ptr), 24);
    assert_eq!(offset_of!(DrmModeCardRes, count_fbs), 32);
    assert_eq!(offset_of!(DrmModeCardRes, count_crtcs), 36);
    assert_eq!(offset_of!(DrmModeCardRes, count_connectors), 40);
    assert_eq!(offset_of!(DrmModeCardRes, count_encoders), 44);
    assert_eq!(offset_of!(DrmModeCardRes, min_width), 48);
    assert_eq!(offset_of!(DrmModeCardRes, max_width), 52);
    assert_eq!(offset_of!(DrmModeCardRes, min_height), 56);
    assert_eq!(offset_of!(DrmModeCardRes, max_height), 60);
}

#[test]
fn mode_offsets_match_uapi() {
    assert_eq!(offset_of!(DrmModeModeInfo, clock), 0);
    assert_eq!(offset_of!(DrmModeModeInfo, hdisplay), 4);
    assert_eq!(offset_of!(DrmModeModeInfo, htotal), 10);
    assert_eq!(offset_of!(DrmModeModeInfo, vdisplay), 14);
    assert_eq!(offset_of!(DrmModeModeInfo, vtotal), 20);
    assert_eq!(offset_of!(DrmModeModeInfo, vrefresh), 24);
    assert_eq!(offset_of!(DrmModeModeInfo, flags), 28);
    assert_eq!(offset_of!(DrmModeModeInfo, type_), 32);
    assert_eq!(offset_of!(DrmModeModeInfo, name), 36);

    assert_eq!(offset_of!(DrmModeCrtc, set_connectors_ptr), 0);
    assert_eq!(offset_of!(DrmModeCrtc, count_connectors), 8);
    assert_eq!(offset_of!(DrmModeCrtc, crtc_id), 12);
    assert_eq!(offset_of!(DrmModeCrtc, fb_id), 16);
    assert_eq!(offset_of!(DrmModeCrtc, x), 20);
    assert_eq!(offset_of!(DrmModeCrtc, y), 24);
    assert_eq!(offset_of!(DrmModeCrtc, gamma_size), 28);
    assert_eq!(offset_of!(DrmModeCrtc, mode_valid), 32);
    assert_eq!(offset_of!(DrmModeCrtc, mode), 36);
}

#[test]
fn connector_and_encoder_offsets_match_uapi() {
    assert_eq!(offset_of!(DrmModeGetEncoder, encoder_id), 0);
    assert_eq!(offset_of!(DrmModeGetEncoder, encoder_type), 4);
    assert_eq!(offset_of!(DrmModeGetEncoder, crtc_id), 8);
    assert_eq!(offset_of!(DrmModeGetEncoder, possible_crtcs), 12);
    assert_eq!(offset_of!(DrmModeGetEncoder, possible_clones), 16);

    assert_eq!(offset_of!(DrmModeGetConnector, encoders_ptr), 0);
    assert_eq!(offset_of!(DrmModeGetConnector, modes_ptr), 8);
    assert_eq!(offset_of!(DrmModeGetConnector, props_ptr), 16);
    assert_eq!(offset_of!(DrmModeGetConnector, prop_values_ptr), 24);
    assert_eq!(offset_of!(DrmModeGetConnector, count_modes), 32);
    assert_eq!(offset_of!(DrmModeGetConnector, count_props), 36);
    assert_eq!(offset_of!(DrmModeGetConnector, count_encoders), 40);
    assert_eq!(offset_of!(DrmModeGetConnector, encoder_id), 44);
    assert_eq!(offset_of!(DrmModeGetConnector, connector_id), 48);
    assert_eq!(offset_of!(DrmModeGetConnector, connector_type), 52);
    assert_eq!(offset_of!(DrmModeGetConnector, connector_type_id), 56);
    assert_eq!(offset_of!(DrmModeGetConnector, connection), 60);
    assert_eq!(offset_of!(DrmModeGetConnector, mm_width), 64);
    assert_eq!(offset_of!(DrmModeGetConnector, mm_height), 68);
    assert_eq!(offset_of!(DrmModeGetConnector, subpixel), 72);
    assert_eq!(offset_of!(DrmModeGetConnector, pad), 76);
}

#[test]
fn framebuffer_and_dumb_offsets_match_uapi() {
    assert_eq!(offset_of!(DrmModeFbCmd, fb_id), 0);
    assert_eq!(offset_of!(DrmModeFbCmd, width), 4);
    assert_eq!(offset_of!(DrmModeFbCmd, height), 8);
    assert_eq!(offset_of!(DrmModeFbCmd, pitch), 12);
    assert_eq!(offset_of!(DrmModeFbCmd, bpp), 16);
    assert_eq!(offset_of!(DrmModeFbCmd, depth), 20);
    assert_eq!(offset_of!(DrmModeFbCmd, handle), 24);

    assert_eq!(offset_of!(DrmModeFbCmd2, fb_id), 0);
    assert_eq!(offset_of!(DrmModeFbCmd2, width), 4);
    assert_eq!(offset_of!(DrmModeFbCmd2, height), 8);
    assert_eq!(offset_of!(DrmModeFbCmd2, pixel_format), 12);
    assert_eq!(offset_of!(DrmModeFbCmd2, flags), 16);
    assert_eq!(offset_of!(DrmModeFbCmd2, handles), 20);
    assert_eq!(offset_of!(DrmModeFbCmd2, pitches), 36);
    assert_eq!(offset_of!(DrmModeFbCmd2, offsets), 52);
    assert_eq!(offset_of!(DrmModeFbCmd2, modifier), 72);

    assert_eq!(offset_of!(DumbBuffer, height), 0);
    assert_eq!(offset_of!(DumbBuffer, width), 4);
    assert_eq!(offset_of!(DumbBuffer, bpp), 8);
    assert_eq!(offset_of!(DumbBuffer, flags), 12);
    assert_eq!(offset_of!(DumbBuffer, handle), 16);
    assert_eq!(offset_of!(DumbBuffer, pitch), 20);
    assert_eq!(offset_of!(DumbBuffer, size), 24);

    assert_eq!(offset_of!(DrmModeMapDumb, handle), 0);
    assert_eq!(offset_of!(DrmModeMapDumb, pad), 4);
    assert_eq!(offset_of!(DrmModeMapDumb, offset), 8);
}

#[test]
fn page_flip_vblank_and_lease_offsets_match_uapi() {
    assert_eq!(offset_of!(PageFlip, crtc_id), 0);
    assert_eq!(offset_of!(PageFlip, fb_id), 4);
    assert_eq!(offset_of!(PageFlip, flags), 8);
    assert_eq!(offset_of!(PageFlip, user_data), 16);
    assert_eq!(offset_of!(DrmModeCrtcPageFlip, crtc_id), 0);
    assert_eq!(offset_of!(DrmModeCrtcPageFlip, fb_id), 4);
    assert_eq!(offset_of!(DrmModeCrtcPageFlip, flags), 8);
    assert_eq!(offset_of!(DrmModeCrtcPageFlip, reserved), 12);
    assert_eq!(offset_of!(DrmModeCrtcPageFlip, user_data), 16);
    assert_eq!(
        DrmModeCrtcPageFlip::from(PageFlip::new(1, 2, 3)),
        DrmModeCrtcPageFlip {
            crtc_id: 1,
            fb_id: 2,
            flags: 0,
            reserved: 0,
            user_data: 3,
        }
    );

    assert_eq!(offset_of!(DrmWaitVblankRequest, type_), 0);
    assert_eq!(offset_of!(DrmWaitVblankRequest, sequence), 4);
    assert_eq!(offset_of!(DrmWaitVblankRequest, signal), 8);
    assert_eq!(offset_of!(DrmWaitVblankReply, type_), 0);
    assert_eq!(offset_of!(DrmWaitVblankReply, sequence), 4);
    assert_eq!(offset_of!(DrmWaitVblankReply, tval_sec), 8);
    assert_eq!(offset_of!(DrmWaitVblankReply, tval_usec), 16);

    assert_eq!(size_of::<DrmModeCreateLease>(), 24);
    assert_eq!(offset_of!(DrmModeCreateLease, object_ids), 0);
    assert_eq!(offset_of!(DrmModeCreateLease, object_count), 8);
    assert_eq!(offset_of!(DrmModeCreateLease, flags), 12);
    assert_eq!(offset_of!(DrmModeCreateLease, lessee_id), 16);
    assert_eq!(offset_of!(DrmModeCreateLease, fd), 20);
    assert_eq!(size_of::<DrmModeListLessees>(), 16);
    assert_eq!(size_of::<DrmModeGetLease>(), 16);
    assert_eq!(size_of::<DrmModeRevokeLease>(), 4);
}

#[test]
fn dumb_buffer_helpers() {
    let request = DumbBuffer::new(1920, 1080, 32);
    assert_eq!(request.required_size(), 0);
    let expected = 1920u64 * 4 * 1080;
    let reply = DumbBuffer {
        pitch: 1920 * 4,
        size: expected,
        ..request
    };
    assert_eq!(reply.required_size(), expected);
    assert_eq!(reply.size, reply.required_size());
}

#[test]
fn mode_info_builder_formats_name_and_timings() {
    let mode = DrmModeModeInfo::new(1024, 768, 60);
    assert_eq!(mode.geometry(), (1024, 768, 60));
    assert_eq!(mode.name_bytes(), b"1024x768");
    assert_eq!(mode.hdisplay, 1024);
    assert_eq!(mode.vdisplay, 768);
    assert_eq!(mode.htotal, 1184);
    assert_eq!(mode.vtotal, 798);
    assert_ne!(mode.clock, 0);
    assert_eq!(
        mode.type_ & DRM_MODE_TYPE_PREFERRED,
        DRM_MODE_TYPE_PREFERRED
    );
    assert_eq!(mode.type_ & DRM_MODE_TYPE_DRIVER, DRM_MODE_TYPE_DRIVER);
    assert_eq!(DrmModeModeInfo::default().name_bytes(), b"");
}

#[test]
fn uapi_constants_match_linux_headers() {
    assert_eq!(DRM_FORMAT_XRGB8888, 0x3432_5258);
    assert_eq!(DRM_FORMAT_ARGB8888, 0x3432_5241);
    assert_eq!(DRM_MODE_CONNECTOR_VIRTUAL, 15);
    assert_eq!(DRM_MODE_ENCODER_VIRTUAL, 5);
    assert_eq!(DRM_MODE_CONNECTED, 1);
    assert_eq!(DRM_MODE_PAGE_FLIP_EVENT, 0x01);
    assert_eq!(DRM_MODE_PAGE_FLIP_ASYNC, 0x02);
    assert_eq!(DRM_MODE_PAGE_FLIP_FLAGS, 0x0f);
    assert_eq!(DRM_CAP_DUMB_BUFFER, 0x1);
    assert_eq!(DRM_CAP_DUMB_PREFERRED_DEPTH, 0x3);
    assert_eq!(DRM_VBLANK_ABSOLUTE, 0x0);
    assert_eq!(DRM_VBLANK_RELATIVE, 0x1);
}
