# kernel-gfx

Gráficos de kernel: framebuffer GOP, DRM/KMS mínimo, entrada evdev y compositor
software. Sin aceleración real en v1 y sin acceso a hardware: opera sobre
descriptores y buffers del llamador.

## Propósito

Proveer la ruta de píxeles y eventos sin depender de un compositor externo:
geometría de framebuffer, rectángulos, damage tracking, tipos de DRM/KMS,
eventos de entrada y composición software.

## Módulos

| Módulo | Responsabilidad |
|---|---|
| `framebuffer` | geometría GOP, `put_pixel`/`clear` con bounds |
| `rect` | intersección/unión/contains |
| `damage` | coalescencia de rectángulos sucios |
| `drm` | `DumbBuffer`, `KmsMode`, `PageFlip`, trait `DrmDevice` |
| `input` | `InputEvent` (24 B), `EventType`, key codes, modifiers |
| `compositor` | `Surface`, `Window`, `Compositor` con damage tracking |

## Dependencias

Ninguna. `kernel-gfx` no depende de `kernel-abi` ni `kernel-core`; los errores
del dominio son `GfxError` y `DrmError`. No usa crates externos.

`kernel` lo reexporta como `kernel::gfx`. La integración con MMIO, PCI,
virtio-gpu, ioctls DRM y el mapeo real del framebuffer pertenece a
`kernel-drivers`/`kernel`, no a este crate.

## Estado

F4 (diseño): primitivas implementadas y testeadas en host (20 tests). Es un
crate puro, sin I/O ni aceleración.

Implementado:

- `Framebuffer` con `is_valid`, `required_size`, `pixel_offset`, `put_pixel`
  para 3/4 bytes por píxel y `clear`;
- `Rect` con `intersect`, `union`, `contains` y `area`;
- `DamageTracker`/`DamageList` con merge de intersecciones y tope de 16
  rectángulos;
- tipos de DRM (`DumbBuffer`, `KmsMode`, `PageFlip`) y trait `DrmDevice`;
- `InputEvent`, `EventType`, subconjunto de key codes y `Modifiers`;
- `Surface`, `Window` y `Compositor` con `compose`.

Placeholders o pendiente:

- driver DRM real (ioctls KMS/dumb) y mapping del framebuffer;
- driver virtio-gpu;
- backend de presentación (page flip o copia al framebuffer);
- backend real de entrada (virtio-input/USB HID) y libinput (userland);
- Wayland/wlroots o protocolo propio;
- render con Mesa llvmpipe.

`compose` hoy limpia todo el buffer de destino y redibuja todas las ventanas
visibles; el damage se devuelve al backend, pero no se usa todavía para limitar
el redibujado. No hay z-order, alpha, escalado, cursor ni vsync.

`lib.rs` no declara `#![forbid(unsafe_code)]` (solo
`#![deny(unsafe_op_in_unsafe_fn)]`); el crate no contiene `unsafe`, pero la
prohibición es de revisión, no del compilador. `kernel-net` sí la aplica a nivel
de crate.

## Build y tests

Desde la raíz del workspace:

```bash
cargo test -p kernel-gfx
cargo check -p kernel-gfx
```

No hay carpeta `tests/` local; los 20 tests son unitarios y viven en cada
módulo. Los e2e de screenshot/input corresponden a `kernel-tests`/`xtask`.

## Documentación

- [`docs/README.md`](docs/README.md): índice y estado.
- [`docs/tecnica.md`](docs/tecnica.md): modelo, DRM, entrada, compositor y
  limitaciones.
- [`docs/estructura.md`](docs/estructura.md): árbol, responsabilidades y dónde
  añadir un primitivo, un tipo DRM o un backend.
## Licencia

GPL-3.0-or-later. Copyright (C) 2026 xscriptor <x@xscriptor.com>. Ver `LICENSE`.

## Workspace

Este repositorio forma parte del workspace de kernel. Los crates cruzan a otros
repos con dependencias `path` hermanas (`../kernel-*`); para construir hay que
tener el workspace completo.
