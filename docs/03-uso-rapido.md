# Uso rápido (host)

Detalle canónico: [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md)
§4, [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6,
[`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 y
[`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.

Consola de texto:

```rust
use kernel_gfx::{FbSurface, Framebuffer, PixelFormat, TextGrid};

let fb = Framebuffer::new(640, 400, 640 * 4, 4, PixelFormat::Rgb, 640 * 400 * 4);
let mut buf = vec![0u8; fb.size];
let fg = PixelFormat::Rgb.pack_rgb(0xE8, 0xE8, 0xE8).unwrap();
let bg = PixelFormat::Rgb.pack_rgb(0x10, 0x10, 0x18).unwrap();
let cursor = PixelFormat::Rgb.pack_rgb(0xFF, 0x60, 0x20).unwrap();

let mut grid = TextGrid::new(80, 25).unwrap();
grid.print("kernel-gfx\r\nconsola de texto\r\n");

let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
grid.render(&mut surface, fg, bg, cursor).unwrap();
```

Dumb scanout contra el mock:

```rust
use kernel_gfx::drm::{
    DrmDevice, DumbBuffer, KmsMode, MockDrm, PageFlip, SetCrtcRequest, DRM_FORMAT_XRGB8888,
    MOCK_CONNECTOR_ID, MOCK_CRTC_ID,
};

let mut drm = MockDrm::new();
let mode = drm.mode();
let dumb = drm.create_dumb(DumbBuffer::new(mode.width, mode.height, 32)).unwrap();
let mut fb = kernel_gfx::drm::DrmModeFbCmd2::default();
fb.width = mode.width;
fb.height = mode.height;
fb.pixel_format = DRM_FORMAT_XRGB8888;
fb.handles[0] = dumb.handle;
fb.pitches[0] = dumb.pitch;
let fb_id = drm.add_fb2(fb).unwrap();
drm.set_crtc(&SetCrtcRequest::new(
    MOCK_CRTC_ID,
    fb_id,
    Some(mode),
    &[MOCK_CONNECTOR_ID],
))
.unwrap();
drm.page_flip(PageFlip::new(MOCK_CRTC_ID, fb_id, 1)).unwrap();
assert!(drm.scanout().enabled);
```

`FbSurface` solo acepta framebuffers de 4 bytes por píxel con formato `Rgb` o
`Bgr`; el resto se rechaza en la construcción con `GfxError::UnsupportedFormat`.
El llamador conserva el ownership del descriptor y del buffer.
