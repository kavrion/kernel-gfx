//! Extended DRM/KMS uAPI structures and constants.
//!
//! Kept separate from the core `drm.h` vocabulary so both files stay small and
//! easy to audit against the Linux headers.

use super::*;

/// `DRM_PRIME_CAP_IMPORT`: PRIME import bit in [`DRM_CAP_PRIME`].
pub const DRM_PRIME_CAP_IMPORT: u64 = 0x1;
/// `DRM_PRIME_CAP_EXPORT`: PRIME export bit in [`DRM_CAP_PRIME`].
pub const DRM_PRIME_CAP_EXPORT: u64 = 0x2;

/// `DRM_CLOEXEC`: close-on-exec requested for a PRIME dma-buf descriptor
/// (same value as `O_CLOEXEC` on x86_64 Linux).
pub const DRM_CLOEXEC: u32 = 0o2000000;
/// `DRM_RDWR`: request a read/write PRIME dma-buf (same value as `O_RDWR`).
pub const DRM_RDWR: u32 = 0o2;

/// `DRM_CRTC_SEQUENCE_RELATIVE`: `CRTC_QUEUE_SEQUENCE` sequence is relative.
pub const DRM_CRTC_SEQUENCE_RELATIVE: u32 = 0x1;
/// `DRM_CRTC_SEQUENCE_NEXT_ON_MISS`: use the next sequence on a miss.
pub const DRM_CRTC_SEQUENCE_NEXT_ON_MISS: u32 = 0x2;

/// `DRM_CLIENT_CAP_STEREO_3D`.
pub const DRM_CLIENT_CAP_STEREO_3D: u64 = 1;
/// `DRM_CLIENT_CAP_UNIVERSAL_PLANES`.
pub const DRM_CLIENT_CAP_UNIVERSAL_PLANES: u64 = 2;
/// `DRM_CLIENT_CAP_ATOMIC`.
pub const DRM_CLIENT_CAP_ATOMIC: u64 = 3;
/// `DRM_CLIENT_CAP_ASPECT_RATIO`.
pub const DRM_CLIENT_CAP_ASPECT_RATIO: u64 = 4;
/// `DRM_CLIENT_CAP_WRITEBACK_CONNECTORS`.
pub const DRM_CLIENT_CAP_WRITEBACK_CONNECTORS: u64 = 5;
/// `DRM_CLIENT_CAP_CURSOR_PLANE_HOTSPOT`.
pub const DRM_CLIENT_CAP_CURSOR_PLANE_HOTSPOT: u64 = 6;
/// `DRM_CLIENT_CAP_PLANE_COLOR_PIPELINE`.
pub const DRM_CLIENT_CAP_PLANE_COLOR_PIPELINE: u64 = 7;

/// Maximum client name length accepted by `SET_CLIENT_NAME`.
pub const DRM_CLIENT_NAME_MAX_LEN: usize = 64;

/// `DRM_MODE_DPMS_ON`.
pub const DRM_MODE_DPMS_ON: u32 = 0;
/// `DRM_MODE_DPMS_STANDBY`.
pub const DRM_MODE_DPMS_STANDBY: u32 = 1;
/// `DRM_MODE_DPMS_SUSPEND`.
pub const DRM_MODE_DPMS_SUSPEND: u32 = 2;
/// `DRM_MODE_DPMS_OFF`.
pub const DRM_MODE_DPMS_OFF: u32 = 3;

/// `DRM_PROP_NAME_LEN`.
pub const DRM_PROP_NAME_LEN: usize = 32;

/// `DRM_MODE_PROP_PENDING`.
pub const DRM_MODE_PROP_PENDING: u32 = 1 << 0;
/// `DRM_MODE_PROP_RANGE`.
pub const DRM_MODE_PROP_RANGE: u32 = 1 << 1;
/// `DRM_MODE_PROP_IMMUTABLE`.
pub const DRM_MODE_PROP_IMMUTABLE: u32 = 1 << 2;
/// `DRM_MODE_PROP_ENUM`.
pub const DRM_MODE_PROP_ENUM: u32 = 1 << 3;
/// `DRM_MODE_PROP_BLOB`.
pub const DRM_MODE_PROP_BLOB: u32 = 1 << 4;
/// `DRM_MODE_PROP_BITMASK`.
pub const DRM_MODE_PROP_BITMASK: u32 = 1 << 5;
/// `DRM_MODE_PROP_OBJECT`: extended object-reference property type.
pub const DRM_MODE_PROP_OBJECT: u32 = 1 << 6;
/// `DRM_MODE_PROP_SIGNED_RANGE`: extended signed-range property type.
pub const DRM_MODE_PROP_SIGNED_RANGE: u32 = 2 << 6;
/// `DRM_MODE_PROP_ATOMIC`.
pub const DRM_MODE_PROP_ATOMIC: u32 = 0x8000_0000;

/// `DRM_MODE_OBJECT_CRTC`.
pub const DRM_MODE_OBJECT_CRTC: u32 = 0xcccc_cccc;
/// `DRM_MODE_OBJECT_CONNECTOR`.
pub const DRM_MODE_OBJECT_CONNECTOR: u32 = 0xc0c0_c0c0;
/// `DRM_MODE_OBJECT_ENCODER`.
pub const DRM_MODE_OBJECT_ENCODER: u32 = 0xe0e0_e0e0;
/// `DRM_MODE_OBJECT_MODE`.
pub const DRM_MODE_OBJECT_MODE: u32 = 0xdede_dede;
/// `DRM_MODE_OBJECT_PROPERTY`.
pub const DRM_MODE_OBJECT_PROPERTY: u32 = 0xb0b0_b0b0;
/// `DRM_MODE_OBJECT_FB`.
pub const DRM_MODE_OBJECT_FB: u32 = 0xfbfb_fbfb;
/// `DRM_MODE_OBJECT_BLOB`.
pub const DRM_MODE_OBJECT_BLOB: u32 = 0xbbbb_bbbb;
/// `DRM_MODE_OBJECT_PLANE`.
pub const DRM_MODE_OBJECT_PLANE: u32 = 0xeeee_eeee;
/// `DRM_MODE_OBJECT_ANY`.
pub const DRM_MODE_OBJECT_ANY: u32 = 0;

/// `DRM_MODE_ATOMIC_TEST_ONLY`.
pub const DRM_MODE_ATOMIC_TEST_ONLY: u32 = 0x0100;
/// `DRM_MODE_ATOMIC_NONBLOCK`.
pub const DRM_MODE_ATOMIC_NONBLOCK: u32 = 0x0200;
/// `DRM_MODE_ATOMIC_ALLOW_MODESET`.
pub const DRM_MODE_ATOMIC_ALLOW_MODESET: u32 = 0x0400;
/// Bitmask of all defined `DRM_IOCTL_MODE_ATOMIC` flags.
pub const DRM_MODE_ATOMIC_FLAGS: u32 = DRM_MODE_PAGE_FLIP_EVENT
    | DRM_MODE_PAGE_FLIP_ASYNC
    | DRM_MODE_ATOMIC_TEST_ONLY
    | DRM_MODE_ATOMIC_NONBLOCK
    | DRM_MODE_ATOMIC_ALLOW_MODESET;

/// `DRM_MODE_FB_INTERLACED`: interlaced framebuffer (unsupported).
pub const DRM_MODE_FB_INTERLACED: u32 = 0x1;
/// `DRM_MODE_FB_MODIFIERS`: `modifier[]` in `drm_mode_fb_cmd2` is valid.
pub const DRM_MODE_FB_MODIFIERS: u32 = 0x2;

/// `DRM_MODE_FB_DIRTY_ANNOTATE_COPY`.
pub const DRM_MODE_FB_DIRTY_ANNOTATE_COPY: u32 = 0x01;
/// `DRM_MODE_FB_DIRTY_ANNOTATE_FILL`.
pub const DRM_MODE_FB_DIRTY_ANNOTATE_FILL: u32 = 0x02;
/// Bitmask of valid `DIRTYFB` flags.
pub const DRM_MODE_FB_DIRTY_FLAGS: u32 = 0x03;
/// `DRM_MODE_FB_DIRTY_MAX_CLIPS`.
pub const DRM_MODE_FB_DIRTY_MAX_CLIPS: u32 = 256;

/// `DRM_EVENT_VBLANK`.
pub const DRM_EVENT_VBLANK: u32 = 0x01;
/// `DRM_EVENT_FLIP_COMPLETE`.
pub const DRM_EVENT_FLIP_COMPLETE: u32 = 0x02;
/// `DRM_EVENT_CRTC_SEQUENCE`.
pub const DRM_EVENT_CRTC_SEQUENCE: u32 = 0x03;

/// Size of `struct drm_event_vblank` bytes on x86_64.
pub const DRM_EVENT_VBLANK_BYTES: usize = 32;

/// `struct drm_prime_handle` (`PRIME_HANDLE_TO_FD`/`PRIME_FD_TO_HANDLE`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmPrimeHandle {
    pub handle: u32,
    pub flags: u32,
    pub fd: i32,
}

/// `struct drm_set_client_name`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSetClientName {
    pub name_len: u64,
    pub name: u64,
}

/// `struct drm_mode_crtc_lut` (`MODE_GETGAMMA`/`MODE_SETGAMMA`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCrtcLut {
    pub crtc_id: u32,
    pub gamma_size: u32,
    pub red: u64,
    pub green: u64,
    pub blue: u64,
}

/// `struct drm_mode_fb_dirty_cmd`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeFbDirtyCmd {
    pub fb_id: u32,
    pub flags: u32,
    pub color: u32,
    pub num_clips: u32,
    pub clips_ptr: u64,
}

/// `struct drm_clip_rect`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmClipRect {
    pub x1: i16,
    pub y1: i16,
    pub x2: i16,
    pub y2: i16,
}

/// `struct drm_mode_property_enum`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModePropertyEnum {
    pub value: u64,
    pub name: [u8; DRM_PROP_NAME_LEN],
}

/// `struct drm_mode_get_property`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetProperty {
    pub values_ptr: u64,
    pub enum_blob_ptr: u64,
    pub prop_id: u32,
    pub flags: u32,
    pub name: [u8; DRM_PROP_NAME_LEN],
    pub count_values: u32,
    pub count_enum_blobs: u32,
}

/// `struct drm_mode_connector_set_property` (legacy `SETPROPERTY`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeConnectorSetProperty {
    pub value: u64,
    pub prop_id: u32,
    pub connector_id: u32,
}

/// `struct drm_mode_get_blob`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetBlob {
    pub blob_id: u32,
    pub length: u32,
    pub data: u64,
}

/// `struct drm_mode_create_blob`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCreateBlob {
    pub data: u64,
    pub length: u32,
    pub blob_id: u32,
}

/// `struct drm_mode_destroy_blob`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeDestroyBlob {
    pub blob_id: u32,
}

/// `struct drm_mode_get_plane_res`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetPlaneRes {
    pub plane_id_ptr: u64,
    pub count_planes: u32,
    pub pad: u32,
}

/// `struct drm_mode_get_plane`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeGetPlane {
    pub plane_id: u32,
    pub crtc_id: u32,
    pub fb_id: u32,
    pub possible_crtcs: u32,
    pub gamma_size: u32,
    pub count_format_types: u32,
    pub format_type_ptr: u64,
}

/// `struct drm_mode_set_plane`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeSetPlane {
    pub plane_id: u32,
    pub crtc_id: u32,
    pub fb_id: u32,
    pub flags: u32,
    pub crtc_x: i32,
    pub crtc_y: i32,
    pub crtc_w: u32,
    pub crtc_h: u32,
    pub src_x: u32,
    pub src_y: u32,
    pub src_h: u32,
    pub src_w: u32,
}

/// `struct drm_mode_obj_get_properties`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeObjGetProperties {
    pub props_ptr: u64,
    pub prop_values_ptr: u64,
    pub count_props: u32,
    pub obj_id: u32,
    pub obj_type: u32,
    pub pad: u32,
}

/// `struct drm_mode_obj_set_property`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeObjSetProperty {
    pub value: u64,
    pub prop_id: u32,
    pub obj_id: u32,
    pub obj_type: u32,
    pub pad: u32,
}

/// `struct drm_mode_closefb`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeCloseFb {
    pub fb_id: u32,
    pub pad: u32,
}

/// `struct drm_crtc_get_sequence` (`CRTC_GET_SEQUENCE`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmCrtcGetSequence {
    pub crtc_id: u32,
    pub active: u32,
    pub sequence: u64,
    pub sequence_ns: i64,
}

/// `struct drm_crtc_queue_sequence` (`CRTC_QUEUE_SEQUENCE`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmCrtcQueueSequence {
    pub crtc_id: u32,
    pub flags: u32,
    pub sequence: u64,
    pub user_data: u64,
}

/// `struct drm_mode_atomic`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmModeAtomic {
    pub flags: u32,
    pub count_objs: u32,
    pub objs_ptr: u64,
    pub count_props_ptr: u64,
    pub props_ptr: u64,
    pub prop_values_ptr: u64,
    pub reserved: u64,
    pub user_data: u64,
}

/// `struct drm_event` header.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmEvent {
    pub type_: u32,
    pub length: u32,
}

/// `struct drm_event_vblank`, delivered for flip completion and vblank events.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmEventVblank {
    pub type_: u32,
    pub length: u32,
    pub user_data: u64,
    pub tv_sec: u32,
    pub tv_usec: u32,
    pub sequence: u32,
    pub crtc_id: u32,
}

/// `struct drm_event_crtc_sequence` (`CRTC_QUEUE_SEQUENCE` completion).
///
/// Layout on x86_64: event header (8), `user_data` (8), `time_ns` (8) and
/// `sequence` (8), 32 bytes total. It shares the wire size of
/// [`DrmEventVblank`] but the tail fields are 64-bit values.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmEventCrtcSequence {
    pub type_: u32,
    pub length: u32,
    pub user_data: u64,
    pub time_ns: i64,
    pub sequence: u64,
}

/// `DRM_SYNCOBJ_CREATE_SIGNALED`: create the syncobj already signaled.
pub const DRM_SYNCOBJ_CREATE_SIGNALED: u32 = 1;
/// `DRM_SYNCOBJ_FD_TO_HANDLE_FLAGS_IMPORT_SYNC_FILE`.
pub const DRM_SYNCOBJ_FD_TO_HANDLE_FLAGS_IMPORT_SYNC_FILE: u32 = 1;
/// `DRM_SYNCOBJ_FD_TO_HANDLE_FLAGS_TIMELINE`.
pub const DRM_SYNCOBJ_FD_TO_HANDLE_FLAGS_TIMELINE: u32 = 2;
/// `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE`.
pub const DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE: u32 = 1;
/// `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_TIMELINE`.
pub const DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_TIMELINE: u32 = 2;
/// `DRM_SYNCOBJ_WAIT_FLAGS_WAIT_ALL`.
pub const DRM_SYNCOBJ_WAIT_FLAGS_WAIT_ALL: u32 = 1;
/// `DRM_SYNCOBJ_WAIT_FLAGS_WAIT_FOR_SUBMIT`.
pub const DRM_SYNCOBJ_WAIT_FLAGS_WAIT_FOR_SUBMIT: u32 = 2;
/// `DRM_SYNCOBJ_WAIT_FLAGS_WAIT_AVAILABLE`.
pub const DRM_SYNCOBJ_WAIT_FLAGS_WAIT_AVAILABLE: u32 = 4;
/// `DRM_SYNCOBJ_WAIT_FLAGS_WAIT_DEADLINE`.
pub const DRM_SYNCOBJ_WAIT_FLAGS_WAIT_DEADLINE: u32 = 8;
/// `DRM_SYNCOBJ_QUERY_FLAGS_LAST_SUBMITTED`.
pub const DRM_SYNCOBJ_QUERY_FLAGS_LAST_SUBMITTED: u32 = 1;

/// `struct drm_syncobj_create`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjCreate {
    pub handle: u32,
    pub flags: u32,
}

/// `struct drm_syncobj_destroy`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjDestroy {
    pub handle: u32,
    pub pad: u32,
}

/// `struct drm_syncobj_handle`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjHandle {
    pub handle: u32,
    pub flags: u32,
    pub fd: i32,
    pub pad: u32,
    pub point: u64,
}

/// `struct drm_syncobj_transfer`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjTransfer {
    pub src_handle: u32,
    pub dst_handle: u32,
    pub src_point: u64,
    pub dst_point: u64,
    pub flags: u32,
    pub pad: u32,
}

/// `struct drm_syncobj_wait`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjWait {
    pub handles: u64,
    pub timeout_nsec: i64,
    pub count_handles: u32,
    pub flags: u32,
    pub first_signaled: u32,
    pub pad: u32,
    pub deadline_nsec: u64,
}

/// `struct drm_syncobj_timeline_wait`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjTimelineWait {
    pub handles: u64,
    pub points: u64,
    pub timeout_nsec: i64,
    pub count_handles: u32,
    pub flags: u32,
    pub first_signaled: u32,
    pub pad: u32,
    pub deadline_nsec: u64,
}

/// `struct drm_syncobj_eventfd`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjEventfd {
    pub handle: u32,
    pub flags: u32,
    pub point: u64,
    pub fd: i32,
    pub pad: u32,
}

/// `struct drm_syncobj_array`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjArray {
    pub handles: u64,
    pub count_handles: u32,
    pub pad: u32,
}

/// `struct drm_syncobj_timeline_array`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrmSyncobjTimelineArray {
    pub handles: u64,
    pub points: u64,
    pub count_handles: u32,
    pub flags: u32,
}
