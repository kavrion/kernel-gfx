# kernel-gfx — documentación

## Propósito

Reunir las primitivas gráficas puras del kernel: framebuffer lineal,
rectángulos, damage tracking, tipos de DRM/KMS, eventos de entrada y compositor
software. No accede a hardware ni ejecuta ioctls; trabaja sobre buffers y
descriptores del llamador.

## Estado actual

Implementado y testeado en host (20 tests):

- `Framebuffer` con bounds checks y `put_pixel` para 3/4 bytes por píxel;
- `Rect` con intersección, unión, contains y área;
- `DamageTracker`/`DamageList` con merge y tope de 16 rectángulos;
- `DumbBuffer`, `KmsMode`, `PageFlip`, `DrmDevice` y `DrmError`;
- `InputEvent`, `EventType`, key codes y `Modifiers`;
- `Surface`, `Window` y `Compositor` con `compose`.

Placeholders o pendientes:

- driver DRM real, ioctls KMS/dumb y mapping del framebuffer;
- driver virtio-gpu;
- backend de presentación y de entrada;
- Wayland/wlroots, Mesa llvmpipe y render acelerado;
- redibujado parcial basado en damage, z-order, alpha, escalado, cursor y
  vsync.

El crate no depende de otros crates del workspace ni de crates externos. No
contiene `unsafe`; `lib.rs` no aplica `#![forbid(unsafe_code)]`, solo
`#![deny(unsafe_op_in_unsafe_fn)]`, así que la prohibición es de revisión.

## Documentos

| Documento | Contenido |
|---|---|
| [`../README.md`](../README.md) | propósito, módulos, estado y límites |
| [`tecnica.md`](tecnica.md) | framebuffer, damage, DRM, entrada y compositor |
| [`estructura.md`](estructura.md) | árbol, módulos, dónde añadir código y límites |

## Por dónde empezar

1. Lee `../README.md` para el alcance y el estado real.
2. Lee `tecnica.md` §3 a §8 para el modelo y las limitaciones del compositor.
3. Sigue el orden de dependencias internas: `rect`, `damage`, `framebuffer`,
   `compositor`; `drm` e `input` son independientes.
4. Antes de añadir un driver, lee `estructura.md` §"Dónde añadir código nuevo":
   los drivers no van en este repo.

## Build y tests

Desde la raíz del workspace:

```bash
cargo test -p kernel-gfx
cargo check -p kernel-gfx
```

Los 20 tests son unitarios y viven en cada módulo. No hay carpeta `tests/`
local; los e2e de screenshot/input van en `kernel-tests`/`xtask`.

## Límites

- Sin MMIO, PCI, DMA, interrupciones, ioctls ni acceso a hardware.
- Sin syscalls, procesos ni userland.
- Sin compositor Wayland ni protocolo de ventanas.
- Sin `unsafe` (por disciplina; ver la nota sobre `lib.rs`).
- Sin crates externos ni dependencias del workspace.
