# kernel-gfx

Gráficos de kernel: framebuffer GOP, DRM/KMS mínimo, entrada evdev y compositor
software. Sin aceleración real en v1 y sin `unsafe`: opera sobre descriptores y
buffers del llamador.

## Módulos

| Módulo | Responsabilidad |
|---|---|
| `framebuffer` | geometría GOP, `put_pixel`/`clear` con bounds |
| `rect` | intersección/unión/contains |
| `damage` | coalescencia de rectángulos sucios |
| `drm` | `DumbBuffer`, `KmsMode`, `PageFlip`, trait `DrmDevice` |
| `input` | `InputEvent` (24 B), `EventType`, key codes, modifiers |
| `compositor` | `Surface`, `Window`, `Compositor` con damage tracking |

## Estado

F4 (diseño): primitivas listas y testeadas en host. Faltan:
- driver DRM real (ioctls) y mapping del framebuffer,
- driver virtio-gpu,
- backend Wayland/input real,
- render con Mesa llvmpipe.

## Build

```bash
cargo test -p kernel-gfx
```

## License

GPL-3.0-or-later. Copyright (C) 2026 xscriptor <x@xscriptor.com>. See `LICENSE`.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../kernel-*`); check out the full workspace to build.
