# Módulos

Detalle canónico: [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md)
§3 y [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6, y
[`estructura.md`](estructura.md).

| Módulo | Responsabilidad |
|---|---|
| `framebuffer` | geometría GOP, `put_pixel`/`clear` con bounds, `PixelFormat::pack_rgb` |
| `font` | tabla `const` Terminus 8x16 ASCII 0x20..=0x7E y glifo de respaldo |
| `text` | `TextGrid` sin alloc, controles CR/LF/BS/TAB, wrap, scroll, ANSI y `ConsoleSurface` |
| `fb_surface` | `FbSurface`: blitting de glifos, cursor y scroll de banda sobre `Framebuffer` |
| `rect` | intersección/unión/contains |
| `damage` | coalescencia de rectángulos sucios |
| `drm` | números ioctl x86_64, structs `repr(C)`, trait `DrmDevice` y `MockDrm` con scanout de dumb buffers |
| `input` | `InputEvent` (24 B), `EventType`, key codes, modifiers, `EventQueue` de 256, keymap ASCII/acciones |
| `compositor` | `Surface`, `Window` decorada y `Compositor` z-order con damage; `Terminal`, `Editor`, `Monitor` y `draw_text` |

`drm` se organiza en `src/drm.rs` (trait, errores, límites y tipos de alto
nivel), `src/drm/ioctl.rs` (números y direcciones), `src/drm/uapi.rs` (structs
`repr(C)`) y `src/drm/mock.rs` + `src/drm/mock/device.rs` (dispositivo mock).
