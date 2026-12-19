//! x86_64 Linux ioctl encoding and DRM request numbers.
//!
//! Values are computed from the Linux `_IOC` layout: direction in bits 30-31,
//! size in bits 16-29, type in bits 8-15 and number in bits 0-7. Every constant
//! is checked against its `repr(C)` argument size in the tests below.

use core::mem::size_of;

use super::uapi::*;

/// `_IOC_NONE`.
pub const IOC_NONE: u32 = 0;
/// `_IOC_WRITE` (user to kernel).
pub const IOC_WRITE: u32 = 1;
/// `_IOC_READ` (kernel to user).
pub const IOC_READ: u32 = 2;
/// `_IOC_READ | _IOC_WRITE`.
pub const IOC_READ_WRITE: u32 = IOC_READ | IOC_WRITE;
/// `_IOC_SIZEBITS`.
pub const IOC_SIZE_BITS: u32 = 14;
/// `_IOC_SIZEMASK`.
pub const IOC_SIZE_MASK: u32 = (1 << IOC_SIZE_BITS) - 1;
/// `DRM_IOCTL_BASE` (`'d'`).
pub const DRM_IOCTL_BASE: u8 = b'd';

/// Encodes `_IOC(dir, 'd', nr, size)` for x86_64 Linux.
pub const fn ioc(dir: u32, nr: u8, size: usize) -> u32 {
    ((dir & IOC_READ_WRITE) << 30)
        | ((DRM_IOCTL_BASE as u32) << 8)
        | (nr as u32)
        | (((size as u32) & IOC_SIZE_MASK) << 16)
}

/// `_IO('d', nr)`.
pub const fn io(nr: u8) -> u32 {
    ioc(IOC_NONE, nr, 0)
}

/// `_IOR('d', nr, size)`.
pub const fn ior(nr: u8, size: usize) -> u32 {
    ioc(IOC_READ, nr, size)
}

/// `_IOW('d', nr, size)`.
pub const fn iow(nr: u8, size: usize) -> u32 {
    ioc(IOC_WRITE, nr, size)
}

/// `_IOWR('d', nr, size)`.
pub const fn iowr(nr: u8, size: usize) -> u32 {
    ioc(IOC_READ_WRITE, nr, size)
}

/// Direction bits of an encoded request.
pub const fn ioc_dir(request: u32) -> u32 {
    (request >> 30) & IOC_READ_WRITE
}

/// Ioctl type byte of an encoded request.
pub const fn ioc_type(request: u32) -> u8 {
    ((request >> 8) & 0xff) as u8
}

/// Ioctl number of an encoded request.
pub const fn ioc_nr(request: u32) -> u8 {
    (request & 0xff) as u8
}

/// Argument size of an encoded request.
pub const fn ioc_size(request: u32) -> usize {
    ((request >> 16) & IOC_SIZE_MASK) as usize
}

/// `DRM_IOCTL_VERSION`.
pub const DRM_IOCTL_VERSION: u32 = iowr(0x00, size_of::<DrmVersion>());
/// `DRM_IOCTL_GET_UNIQUE` (declared for libdrm).
pub const DRM_IOCTL_GET_UNIQUE: u32 = iowr(0x01, size_of::<DrmUnique>());
/// `DRM_IOCTL_GET_MAGIC`.
pub const DRM_IOCTL_GET_MAGIC: u32 = ior(0x02, size_of::<DrmAuth>());
/// `DRM_IOCTL_SET_UNIQUE` (busid; clearing with `unique_len = 0` drops it).
pub const DRM_IOCTL_SET_UNIQUE: u32 = iow(0x10, size_of::<DrmUnique>());
/// Legacy alias for clearing the bus id: `SET_UNIQUE` with `unique_len = 0`.
pub const DRM_IOCTL_DROP_UNIQUE: u32 = DRM_IOCTL_SET_UNIQUE;
/// `DRM_IOCTL_SET_VERSION`.
pub const DRM_IOCTL_SET_VERSION: u32 = iowr(0x07, size_of::<DrmSetVersion>());
/// `DRM_IOCTL_GEM_CLOSE`.
pub const DRM_IOCTL_GEM_CLOSE: u32 = iow(0x09, size_of::<DrmGemClose>());
/// `DRM_IOCTL_GEM_FLINK`.
pub const DRM_IOCTL_GEM_FLINK: u32 = iowr(0x0a, size_of::<DrmGemFlink>());
/// `DRM_IOCTL_GEM_OPEN`.
pub const DRM_IOCTL_GEM_OPEN: u32 = iowr(0x0b, size_of::<DrmGemOpen>());
/// `DRM_IOCTL_GET_CAP`.
pub const DRM_IOCTL_GET_CAP: u32 = iowr(0x0c, size_of::<DrmGetCap>());
/// `DRM_IOCTL_SET_CLIENT_CAP`.
pub const DRM_IOCTL_SET_CLIENT_CAP: u32 = iow(0x0d, size_of::<DrmSetClientCap>());
/// `DRM_IOCTL_GET_CLIENT_CAP`: Kavrion extension (upstream Linux has only
/// `SET_CLIENT_CAP`); uses the same 16-byte capability/value struct.
pub const DRM_IOCTL_GET_CLIENT_CAP: u32 = iowr(0xd3, size_of::<DrmSetClientCap>());
/// `DRM_IOCTL_AUTH_MAGIC`.
pub const DRM_IOCTL_AUTH_MAGIC: u32 = iow(0x11, size_of::<DrmAuth>());
/// `DRM_IOCTL_SET_MASTER`.
pub const DRM_IOCTL_SET_MASTER: u32 = io(0x1e);
/// `DRM_IOCTL_DROP_MASTER`.
pub const DRM_IOCTL_DROP_MASTER: u32 = io(0x1f);
/// `DRM_IOCTL_WAIT_VBLANK`; the C argument is a 24-byte union.
pub const DRM_IOCTL_WAIT_VBLANK: u32 = iowr(0x3a, size_of::<DrmWaitVblankReply>());
/// `DRM_IOCTL_CRTC_GET_SEQUENCE` (vblank sequence and timestamp).
pub const DRM_IOCTL_CRTC_GET_SEQUENCE: u32 = iowr(0x3b, size_of::<DrmCrtcGetSequence>());
/// `DRM_IOCTL_CRTC_QUEUE_SEQUENCE` (queued sequence event).
pub const DRM_IOCTL_CRTC_QUEUE_SEQUENCE: u32 = iowr(0x3c, size_of::<DrmCrtcQueueSequence>());
/// `DRM_IOCTL_PRIME_HANDLE_TO_FD`.
pub const DRM_IOCTL_PRIME_HANDLE_TO_FD: u32 = iowr(0x2d, size_of::<DrmPrimeHandle>());
/// `DRM_IOCTL_PRIME_FD_TO_HANDLE`.
pub const DRM_IOCTL_PRIME_FD_TO_HANDLE: u32 = iowr(0x2e, size_of::<DrmPrimeHandle>());
/// `DRM_IOCTL_SET_CLIENT_NAME`.
pub const DRM_IOCTL_SET_CLIENT_NAME: u32 = iowr(0xd1, size_of::<DrmSetClientName>());

/// `DRM_IOCTL_MODE_GETRESOURCES`.
pub const DRM_IOCTL_MODE_GETRESOURCES: u32 = iowr(0xA0, size_of::<DrmModeCardRes>());
/// `DRM_IOCTL_MODE_GETCRTC`.
pub const DRM_IOCTL_MODE_GETCRTC: u32 = iowr(0xA1, size_of::<DrmModeCrtc>());
/// `DRM_IOCTL_MODE_SETCRTC`.
pub const DRM_IOCTL_MODE_SETCRTC: u32 = iowr(0xA2, size_of::<DrmModeCrtc>());
/// `DRM_IOCTL_MODE_GETGAMMA`.
pub const DRM_IOCTL_MODE_GETGAMMA: u32 = iowr(0xA4, size_of::<DrmModeCrtcLut>());
/// `DRM_IOCTL_MODE_SETGAMMA`.
pub const DRM_IOCTL_MODE_SETGAMMA: u32 = iowr(0xA5, size_of::<DrmModeCrtcLut>());
/// `DRM_IOCTL_MODE_GETENCODER`.
pub const DRM_IOCTL_MODE_GETENCODER: u32 = iowr(0xA6, size_of::<DrmModeGetEncoder>());
/// `DRM_IOCTL_MODE_GETCONNECTOR`.
pub const DRM_IOCTL_MODE_GETCONNECTOR: u32 = iowr(0xA7, size_of::<DrmModeGetConnector>());
/// `DRM_IOCTL_MODE_GETPROPERTY`.
pub const DRM_IOCTL_MODE_GETPROPERTY: u32 = iowr(0xAA, size_of::<DrmModeGetProperty>());
/// `DRM_IOCTL_MODE_SETPROPERTY` (legacy connector property set).
pub const DRM_IOCTL_MODE_SETPROPERTY: u32 = iowr(0xAB, size_of::<DrmModeConnectorSetProperty>());
/// `DRM_IOCTL_MODE_GETPROPBLOB`.
pub const DRM_IOCTL_MODE_GETPROPBLOB: u32 = iowr(0xAC, size_of::<DrmModeGetBlob>());
/// `DRM_IOCTL_MODE_GETFB` (legacy).
pub const DRM_IOCTL_MODE_GETFB: u32 = iowr(0xAD, size_of::<DrmModeFbCmd>());
/// `DRM_IOCTL_MODE_ADDFB` (legacy, enables kmscube's `drmModeAddFB`).
pub const DRM_IOCTL_MODE_ADDFB: u32 = iowr(0xAE, size_of::<DrmModeFbCmd>());
/// `DRM_IOCTL_MODE_RMFB`; argument is a single `u32` id.
pub const DRM_IOCTL_MODE_RMFB: u32 = iowr(0xAF, size_of::<u32>());
/// `DRM_IOCTL_MODE_PAGE_FLIP`.
pub const DRM_IOCTL_MODE_PAGE_FLIP: u32 = iowr(0xB0, size_of::<DrmModeCrtcPageFlip>());
/// `DRM_IOCTL_MODE_DIRTYFB`.
pub const DRM_IOCTL_MODE_DIRTYFB: u32 = iowr(0xB1, size_of::<DrmModeFbDirtyCmd>());
/// `DRM_IOCTL_MODE_CREATE_DUMB`.
pub const DRM_IOCTL_MODE_CREATE_DUMB: u32 = iowr(0xB2, size_of::<DumbBuffer>());
/// `DRM_IOCTL_MODE_MAP_DUMB`.
pub const DRM_IOCTL_MODE_MAP_DUMB: u32 = iowr(0xB3, size_of::<DrmModeMapDumb>());
/// `DRM_IOCTL_MODE_DESTROY_DUMB`.
pub const DRM_IOCTL_MODE_DESTROY_DUMB: u32 = iowr(0xB4, size_of::<DrmModeDestroyDumb>());
/// `DRM_IOCTL_MODE_GETPLANERESOURCES`.
pub const DRM_IOCTL_MODE_GETPLANERESOURCES: u32 = iowr(0xB5, size_of::<DrmModeGetPlaneRes>());
/// `DRM_IOCTL_MODE_GETPLANE`.
pub const DRM_IOCTL_MODE_GETPLANE: u32 = iowr(0xB6, size_of::<DrmModeGetPlane>());
/// `DRM_IOCTL_MODE_SETPLANE`.
pub const DRM_IOCTL_MODE_SETPLANE: u32 = iowr(0xB7, size_of::<DrmModeSetPlane>());
/// `DRM_IOCTL_MODE_ADDFB2`.
pub const DRM_IOCTL_MODE_ADDFB2: u32 = iowr(0xB8, size_of::<DrmModeFbCmd2>());
/// `DRM_IOCTL_MODE_OBJ_GETPROPERTIES`.
pub const DRM_IOCTL_MODE_OBJ_GETPROPERTIES: u32 = iowr(0xB9, size_of::<DrmModeObjGetProperties>());
/// `DRM_IOCTL_MODE_OBJ_SETPROPERTY`.
pub const DRM_IOCTL_MODE_OBJ_SETPROPERTY: u32 = iowr(0xBA, size_of::<DrmModeObjSetProperty>());
/// `DRM_IOCTL_MODE_ATOMIC`.
pub const DRM_IOCTL_MODE_ATOMIC: u32 = iowr(0xBC, size_of::<DrmModeAtomic>());
/// `DRM_IOCTL_MODE_CREATEPROPBLOB`.
pub const DRM_IOCTL_MODE_CREATEPROPBLOB: u32 = iowr(0xBD, size_of::<DrmModeCreateBlob>());
/// `DRM_IOCTL_MODE_DESTROYPROPBLOB`.
pub const DRM_IOCTL_MODE_DESTROYPROPBLOB: u32 = iowr(0xBE, size_of::<DrmModeDestroyBlob>());
/// `DRM_IOCTL_SYNCOBJ_CREATE`.
pub const DRM_IOCTL_SYNCOBJ_CREATE: u32 = iowr(0xBF, size_of::<DrmSyncobjCreate>());
/// `DRM_IOCTL_SYNCOBJ_DESTROY`.
pub const DRM_IOCTL_SYNCOBJ_DESTROY: u32 = iowr(0xC0, size_of::<DrmSyncobjDestroy>());
/// `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD`.
pub const DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD: u32 = iowr(0xC1, size_of::<DrmSyncobjHandle>());
/// `DRM_IOCTL_SYNCOBJ_FD_TO_HANDLE`.
pub const DRM_IOCTL_SYNCOBJ_FD_TO_HANDLE: u32 = iowr(0xC2, size_of::<DrmSyncobjHandle>());
/// `DRM_IOCTL_SYNCOBJ_WAIT`.
pub const DRM_IOCTL_SYNCOBJ_WAIT: u32 = iowr(0xC3, size_of::<DrmSyncobjWait>());
/// `DRM_IOCTL_SYNCOBJ_RESET`.
pub const DRM_IOCTL_SYNCOBJ_RESET: u32 = iowr(0xC4, size_of::<DrmSyncobjArray>());
/// `DRM_IOCTL_SYNCOBJ_SIGNAL`.
pub const DRM_IOCTL_SYNCOBJ_SIGNAL: u32 = iowr(0xC5, size_of::<DrmSyncobjArray>());
/// `DRM_IOCTL_MODE_CREATE_LEASE` (unsupported).
pub const DRM_IOCTL_MODE_CREATE_LEASE: u32 = iowr(0xC6, size_of::<DrmModeCreateLease>());
/// `DRM_IOCTL_MODE_LIST_LESSEES` (unsupported).
pub const DRM_IOCTL_MODE_LIST_LESSEES: u32 = iowr(0xC7, size_of::<DrmModeListLessees>());
/// `DRM_IOCTL_MODE_GET_LEASE` (unsupported).
pub const DRM_IOCTL_MODE_GET_LEASE: u32 = iowr(0xC8, size_of::<DrmModeGetLease>());
/// `DRM_IOCTL_MODE_REVOKE_LEASE` (unsupported).
pub const DRM_IOCTL_MODE_REVOKE_LEASE: u32 = iowr(0xC9, size_of::<DrmModeRevokeLease>());
/// `DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT`.
pub const DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT: u32 = iowr(0xCA, size_of::<DrmSyncobjTimelineWait>());
/// `DRM_IOCTL_SYNCOBJ_QUERY`.
pub const DRM_IOCTL_SYNCOBJ_QUERY: u32 = iowr(0xCB, size_of::<DrmSyncobjTimelineArray>());
/// `DRM_IOCTL_SYNCOBJ_TRANSFER`.
pub const DRM_IOCTL_SYNCOBJ_TRANSFER: u32 = iowr(0xCC, size_of::<DrmSyncobjTransfer>());
/// `DRM_IOCTL_SYNCOBJ_TIMELINE_SIGNAL`.
pub const DRM_IOCTL_SYNCOBJ_TIMELINE_SIGNAL: u32 = iowr(0xCD, size_of::<DrmSyncobjTimelineArray>());
/// `DRM_IOCTL_SYNCOBJ_EVENTFD`.
pub const DRM_IOCTL_SYNCOBJ_EVENTFD: u32 = iowr(0xCF, size_of::<DrmSyncobjEventfd>());
/// `DRM_IOCTL_MODE_GETFB2`.
pub const DRM_IOCTL_MODE_GETFB2: u32 = iowr(0xCE, size_of::<DrmModeFbCmd2>());
/// `DRM_IOCTL_MODE_CLOSEFB`; argument is `struct drm_mode_closefb`.
pub const DRM_IOCTL_MODE_CLOSEFB: u32 = iowr(0xD0, size_of::<DrmModeCloseFb>());

/// Requests implemented by the F4.1 mock device and the future card0 layer.
pub const SUPPORTED_IOCTLS: &[u32] = &[
    DRM_IOCTL_VERSION,
    DRM_IOCTL_GET_UNIQUE,
    DRM_IOCTL_SET_UNIQUE,
    DRM_IOCTL_GET_MAGIC,
    DRM_IOCTL_AUTH_MAGIC,
    DRM_IOCTL_SET_MASTER,
    DRM_IOCTL_DROP_MASTER,
    DRM_IOCTL_GET_CAP,
    DRM_IOCTL_SET_CLIENT_CAP,
    DRM_IOCTL_GET_CLIENT_CAP,
    DRM_IOCTL_SET_CLIENT_NAME,
    DRM_IOCTL_GEM_CLOSE,
    DRM_IOCTL_GEM_FLINK,
    DRM_IOCTL_GEM_OPEN,
    DRM_IOCTL_WAIT_VBLANK,
    DRM_IOCTL_MODE_GETRESOURCES,
    DRM_IOCTL_MODE_GETCRTC,
    DRM_IOCTL_MODE_SETCRTC,
    DRM_IOCTL_MODE_GETENCODER,
    DRM_IOCTL_MODE_GETCONNECTOR,
    DRM_IOCTL_MODE_GETPROPERTY,
    DRM_IOCTL_MODE_SETPROPERTY,
    DRM_IOCTL_MODE_GETPROPBLOB,
    DRM_IOCTL_MODE_GETFB,
    DRM_IOCTL_MODE_ADDFB,
    DRM_IOCTL_MODE_RMFB,
    DRM_IOCTL_MODE_PAGE_FLIP,
    DRM_IOCTL_MODE_DIRTYFB,
    DRM_IOCTL_MODE_CREATE_DUMB,
    DRM_IOCTL_MODE_MAP_DUMB,
    DRM_IOCTL_MODE_DESTROY_DUMB,
    DRM_IOCTL_MODE_GETPLANERESOURCES,
    DRM_IOCTL_MODE_GETPLANE,
    DRM_IOCTL_MODE_SETPLANE,
    DRM_IOCTL_MODE_ADDFB2,
    DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
    DRM_IOCTL_MODE_OBJ_SETPROPERTY,
    DRM_IOCTL_MODE_ATOMIC,
    DRM_IOCTL_MODE_CREATEPROPBLOB,
    DRM_IOCTL_MODE_DESTROYPROPBLOB,
    DRM_IOCTL_MODE_GETFB2,
    DRM_IOCTL_MODE_CLOSEFB,
    DRM_IOCTL_SYNCOBJ_CREATE,
    DRM_IOCTL_SYNCOBJ_DESTROY,
    DRM_IOCTL_SYNCOBJ_WAIT,
    DRM_IOCTL_SYNCOBJ_RESET,
    DRM_IOCTL_SYNCOBJ_SIGNAL,
    DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT,
    DRM_IOCTL_SYNCOBJ_QUERY,
    DRM_IOCTL_SYNCOBJ_TRANSFER,
    DRM_IOCTL_SYNCOBJ_TIMELINE_SIGNAL,
    DRM_IOCTL_CRTC_GET_SEQUENCE,
    DRM_IOCTL_CRTC_QUEUE_SEQUENCE,
    DRM_IOCTL_MODE_GETGAMMA,
    DRM_IOCTL_MODE_SETGAMMA,
];

/// Returns true when the request is part of the supported dumb-scanout subset.
pub fn is_supported(request: u32) -> bool {
    SUPPORTED_IOCTLS.contains(&request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioc_encoding_matches_linux_layout() {
        assert_eq!(io(0x1e), 0x0000_641e);
        assert_eq!(io(0x1f), 0x0000_641f);
        assert_eq!(ior(0x02, 4), 0x8004_6402);
        assert_eq!(iow(0x11, 4), 0x4004_6411);
        assert_eq!(iowr(0x00, 64), 0xc040_6400);
        assert_eq!(ioc_dir(DRM_IOCTL_VERSION), IOC_READ_WRITE);
        assert_eq!(ioc_type(DRM_IOCTL_VERSION), b'd');
        assert_eq!(ioc_nr(DRM_IOCTL_VERSION), 0x00);
        assert_eq!(ioc_size(DRM_IOCTL_VERSION), 64);
    }

    #[test]
    fn known_drm_ioctl_numbers_match_x86_64_headers() {
        assert_eq!(DRM_IOCTL_VERSION, 0xc040_6400);
        assert_eq!(DRM_IOCTL_GET_UNIQUE, 0xc010_6401);
        assert_eq!(DRM_IOCTL_GET_MAGIC, 0x8004_6402);
        assert_eq!(DRM_IOCTL_SET_VERSION, 0xc010_6407);
        assert_eq!(DRM_IOCTL_GEM_CLOSE, 0x4008_6409);
        assert_eq!(DRM_IOCTL_GEM_FLINK, 0xc008_640a);
        assert_eq!(DRM_IOCTL_GEM_OPEN, 0xc010_640b);
        assert_eq!(DRM_IOCTL_GET_CAP, 0xc010_640c);
        assert_eq!(DRM_IOCTL_SET_CLIENT_CAP, 0x4010_640d);
        assert_eq!(DRM_IOCTL_SET_UNIQUE, 0x4010_6410);
        assert_eq!(DRM_IOCTL_AUTH_MAGIC, 0x4004_6411);
        assert_eq!(DRM_IOCTL_SET_MASTER, 0x0000_641e);
        assert_eq!(DRM_IOCTL_DROP_MASTER, 0x0000_641f);
        assert_eq!(DRM_IOCTL_WAIT_VBLANK, 0xc018_643a);
        assert_eq!(DRM_IOCTL_CRTC_GET_SEQUENCE, 0xc018_643b);
        assert_eq!(DRM_IOCTL_CRTC_QUEUE_SEQUENCE, 0xc018_643c);
        assert_eq!(DRM_IOCTL_SET_CLIENT_NAME, 0xc010_64d1);
        assert_eq!(DRM_IOCTL_GET_CLIENT_CAP, 0xc010_64d3);
    }

    #[test]
    fn mode_ioctl_numbers_match_x86_64_headers() {
        assert_eq!(DRM_IOCTL_MODE_GETRESOURCES, 0xc040_64a0);
        assert_eq!(DRM_IOCTL_MODE_GETCRTC, 0xc068_64a1);
        assert_eq!(DRM_IOCTL_MODE_SETCRTC, 0xc068_64a2);
        assert_eq!(DRM_IOCTL_MODE_GETENCODER, 0xc014_64a6);
        assert_eq!(DRM_IOCTL_MODE_GETCONNECTOR, 0xc050_64a7);
        assert_eq!(DRM_IOCTL_MODE_GETFB, 0xc01c_64ad);
        assert_eq!(DRM_IOCTL_MODE_ADDFB, 0xc01c_64ae);
        assert_eq!(DRM_IOCTL_MODE_RMFB, 0xc004_64af);
        assert_eq!(DRM_IOCTL_MODE_PAGE_FLIP, 0xc018_64b0);
        assert_eq!(DRM_IOCTL_MODE_CREATE_DUMB, 0xc020_64b2);
        assert_eq!(DRM_IOCTL_MODE_MAP_DUMB, 0xc010_64b3);
        assert_eq!(DRM_IOCTL_MODE_DESTROY_DUMB, 0xc004_64b4);
        assert_eq!(DRM_IOCTL_MODE_DIRTYFB, 0xc018_64b1);
        assert_eq!(DRM_IOCTL_MODE_GETPLANERESOURCES, 0xc010_64b5);
        assert_eq!(DRM_IOCTL_MODE_GETPLANE, 0xc020_64b6);
        assert_eq!(DRM_IOCTL_MODE_SETPLANE, 0xc030_64b7);
        assert_eq!(DRM_IOCTL_MODE_ADDFB2, 0xc068_64b8);
        assert_eq!(DRM_IOCTL_MODE_OBJ_GETPROPERTIES, 0xc020_64b9);
        assert_eq!(DRM_IOCTL_MODE_OBJ_SETPROPERTY, 0xc018_64ba);
        assert_eq!(DRM_IOCTL_MODE_ATOMIC, 0xc038_64bc);
        assert_eq!(DRM_IOCTL_MODE_CREATEPROPBLOB, 0xc010_64bd);
        assert_eq!(DRM_IOCTL_MODE_DESTROYPROPBLOB, 0xc004_64be);
        assert_eq!(DRM_IOCTL_MODE_GETPROPERTY, 0xc040_64aa);
        assert_eq!(DRM_IOCTL_MODE_SETPROPERTY, 0xc010_64ab);
        assert_eq!(DRM_IOCTL_MODE_GETPROPBLOB, 0xc010_64ac);
        assert_eq!(DRM_IOCTL_SYNCOBJ_CREATE, 0xc008_64bf);
        assert_eq!(DRM_IOCTL_SYNCOBJ_DESTROY, 0xc008_64c0);
        assert_eq!(DRM_IOCTL_SYNCOBJ_WAIT, 0xc028_64c3);
        assert_eq!(DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT, 0xc030_64ca);
        assert_eq!(DRM_IOCTL_MODE_CREATE_LEASE, 0xc018_64c6);
        assert_eq!(DRM_IOCTL_MODE_LIST_LESSEES, 0xc010_64c7);
        assert_eq!(DRM_IOCTL_MODE_GET_LEASE, 0xc010_64c8);
        assert_eq!(DRM_IOCTL_MODE_REVOKE_LEASE, 0xc004_64c9);
        assert_eq!(DRM_IOCTL_MODE_GETFB2, 0xc068_64ce);
        assert_eq!(DRM_IOCTL_MODE_CLOSEFB, 0xc008_64d0);
        assert_eq!(DRM_IOCTL_PRIME_HANDLE_TO_FD, 0xc00c_642d);
        assert_eq!(DRM_IOCTL_PRIME_FD_TO_HANDLE, 0xc00c_642e);
    }

    #[test]
    fn every_constant_encodes_its_argument_size() {
        let cases = [
            (DRM_IOCTL_VERSION, size_of::<DrmVersion>()),
            (DRM_IOCTL_GET_UNIQUE, size_of::<DrmUnique>()),
            (DRM_IOCTL_GET_MAGIC, size_of::<DrmAuth>()),
            (DRM_IOCTL_SET_VERSION, size_of::<DrmSetVersion>()),
            (DRM_IOCTL_GEM_CLOSE, size_of::<DrmGemClose>()),
            (DRM_IOCTL_GEM_FLINK, size_of::<DrmGemFlink>()),
            (DRM_IOCTL_GEM_OPEN, size_of::<DrmGemOpen>()),
            (DRM_IOCTL_GET_CAP, size_of::<DrmGetCap>()),
            (DRM_IOCTL_SET_CLIENT_CAP, size_of::<DrmSetClientCap>()),
            (DRM_IOCTL_AUTH_MAGIC, size_of::<DrmAuth>()),
            (DRM_IOCTL_WAIT_VBLANK, size_of::<DrmWaitVblankReply>()),
            (DRM_IOCTL_CRTC_GET_SEQUENCE, size_of::<DrmCrtcGetSequence>()),
            (
                DRM_IOCTL_CRTC_QUEUE_SEQUENCE,
                size_of::<DrmCrtcQueueSequence>(),
            ),
            (DRM_IOCTL_MODE_GETRESOURCES, size_of::<DrmModeCardRes>()),
            (DRM_IOCTL_MODE_GETCRTC, size_of::<DrmModeCrtc>()),
            (DRM_IOCTL_MODE_SETCRTC, size_of::<DrmModeCrtc>()),
            (DRM_IOCTL_MODE_GETGAMMA, size_of::<DrmModeCrtcLut>()),
            (DRM_IOCTL_MODE_SETGAMMA, size_of::<DrmModeCrtcLut>()),
            (DRM_IOCTL_MODE_GETENCODER, size_of::<DrmModeGetEncoder>()),
            (
                DRM_IOCTL_MODE_GETCONNECTOR,
                size_of::<DrmModeGetConnector>(),
            ),
            (DRM_IOCTL_MODE_GETFB, size_of::<DrmModeFbCmd>()),
            (DRM_IOCTL_MODE_ADDFB, size_of::<DrmModeFbCmd>()),
            (DRM_IOCTL_MODE_RMFB, size_of::<u32>()),
            (DRM_IOCTL_MODE_PAGE_FLIP, size_of::<DrmModeCrtcPageFlip>()),
            (DRM_IOCTL_MODE_CREATE_DUMB, size_of::<DumbBuffer>()),
            (DRM_IOCTL_MODE_MAP_DUMB, size_of::<DrmModeMapDumb>()),
            (DRM_IOCTL_MODE_DESTROY_DUMB, size_of::<DrmModeDestroyDumb>()),
            (DRM_IOCTL_MODE_ADDFB2, size_of::<DrmModeFbCmd2>()),
            (DRM_IOCTL_MODE_DIRTYFB, size_of::<DrmModeFbDirtyCmd>()),
            (DRM_IOCTL_MODE_GETPROPERTY, size_of::<DrmModeGetProperty>()),
            (
                DRM_IOCTL_MODE_SETPROPERTY,
                size_of::<DrmModeConnectorSetProperty>(),
            ),
            (DRM_IOCTL_MODE_GETPROPBLOB, size_of::<DrmModeGetBlob>()),
            (
                DRM_IOCTL_MODE_GETPLANERESOURCES,
                size_of::<DrmModeGetPlaneRes>(),
            ),
            (DRM_IOCTL_MODE_GETPLANE, size_of::<DrmModeGetPlane>()),
            (DRM_IOCTL_MODE_SETPLANE, size_of::<DrmModeSetPlane>()),
            (
                DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
                size_of::<DrmModeObjGetProperties>(),
            ),
            (
                DRM_IOCTL_MODE_OBJ_SETPROPERTY,
                size_of::<DrmModeObjSetProperty>(),
            ),
            (DRM_IOCTL_MODE_ATOMIC, size_of::<DrmModeAtomic>()),
            (
                DRM_IOCTL_MODE_CREATEPROPBLOB,
                size_of::<DrmModeCreateBlob>(),
            ),
            (
                DRM_IOCTL_MODE_DESTROYPROPBLOB,
                size_of::<DrmModeDestroyBlob>(),
            ),
            (DRM_IOCTL_SET_UNIQUE, size_of::<DrmUnique>()),
            (DRM_IOCTL_SET_CLIENT_NAME, size_of::<DrmSetClientName>()),
            (DRM_IOCTL_GET_CLIENT_CAP, size_of::<DrmSetClientCap>()),
            (DRM_IOCTL_GEM_CLOSE, size_of::<DrmGemClose>()),
            (DRM_IOCTL_GEM_FLINK, size_of::<DrmGemFlink>()),
            (DRM_IOCTL_GEM_OPEN, size_of::<DrmGemOpen>()),
            (DRM_IOCTL_PRIME_HANDLE_TO_FD, size_of::<DrmPrimeHandle>()),
            (DRM_IOCTL_PRIME_FD_TO_HANDLE, size_of::<DrmPrimeHandle>()),
            (DRM_IOCTL_MODE_CREATE_LEASE, size_of::<DrmModeCreateLease>()),
            (DRM_IOCTL_MODE_LIST_LESSEES, size_of::<DrmModeListLessees>()),
            (DRM_IOCTL_MODE_GET_LEASE, size_of::<DrmModeGetLease>()),
            (DRM_IOCTL_MODE_REVOKE_LEASE, size_of::<DrmModeRevokeLease>()),
            (DRM_IOCTL_MODE_GETFB2, size_of::<DrmModeFbCmd2>()),
            (DRM_IOCTL_MODE_CLOSEFB, size_of::<DrmModeCloseFb>()),
            (DRM_IOCTL_SYNCOBJ_CREATE, size_of::<DrmSyncobjCreate>()),
            (DRM_IOCTL_SYNCOBJ_DESTROY, size_of::<DrmSyncobjDestroy>()),
            (
                DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD,
                size_of::<DrmSyncobjHandle>(),
            ),
            (
                DRM_IOCTL_SYNCOBJ_FD_TO_HANDLE,
                size_of::<DrmSyncobjHandle>(),
            ),
            (DRM_IOCTL_SYNCOBJ_WAIT, size_of::<DrmSyncobjWait>()),
            (DRM_IOCTL_SYNCOBJ_RESET, size_of::<DrmSyncobjArray>()),
            (DRM_IOCTL_SYNCOBJ_SIGNAL, size_of::<DrmSyncobjArray>()),
            (
                DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT,
                size_of::<DrmSyncobjTimelineWait>(),
            ),
            (
                DRM_IOCTL_SYNCOBJ_QUERY,
                size_of::<DrmSyncobjTimelineArray>(),
            ),
            (DRM_IOCTL_SYNCOBJ_TRANSFER, size_of::<DrmSyncobjTransfer>()),
            (
                DRM_IOCTL_SYNCOBJ_TIMELINE_SIGNAL,
                size_of::<DrmSyncobjTimelineArray>(),
            ),
            (DRM_IOCTL_SYNCOBJ_EVENTFD, size_of::<DrmSyncobjEventfd>()),
        ];
        for (request, size) in cases {
            assert_eq!(ioc_type(request), DRM_IOCTL_BASE, "request {request:#x}");
            assert_eq!(ioc_size(request), size, "request {request:#x}");
        }
        for request in [DRM_IOCTL_VERSION, DRM_IOCTL_MODE_GETRESOURCES] {
            assert_eq!(ioc_dir(request), IOC_READ_WRITE);
        }
        assert_eq!(ioc_dir(DRM_IOCTL_SET_MASTER), IOC_NONE);
        assert_eq!(ioc_dir(DRM_IOCTL_AUTH_MAGIC), IOC_WRITE);
        assert_eq!(ioc_dir(DRM_IOCTL_GET_MAGIC), IOC_READ);
    }

    #[test]
    fn supported_subset_is_explicit() {
        for request in SUPPORTED_IOCTLS {
            assert_eq!(ioc_type(*request), DRM_IOCTL_BASE);
            assert!(is_supported(*request));
        }
        assert!(is_supported(DRM_IOCTL_MODE_ATOMIC));
        assert!(is_supported(DRM_IOCTL_SET_CLIENT_CAP));
        assert!(is_supported(DRM_IOCTL_MODE_OBJ_GETPROPERTIES));
        assert!(!is_supported(DRM_IOCTL_MODE_CREATE_LEASE));
        assert!(!is_supported(DRM_IOCTL_PRIME_HANDLE_TO_FD));
        assert!(is_supported(DRM_IOCTL_SYNCOBJ_CREATE));
        assert!(is_supported(DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT));
        assert!(!is_supported(DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD));
        assert!(!is_supported(0));
    }
}
