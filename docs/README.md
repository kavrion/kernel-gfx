# kernel-gfx — documentación

Esta carpeta documenta `kernel-gfx`, el crate de primitivas gráficas puras del
kernel: framebuffer lineal, rectángulos, damage tracking, tipos de DRM/KMS,
eventos de entrada y compositor software. El índice no repite el diseño de
`tecnica.md` ni el árbol de `estructura.md`; ayuda a localizar el módulo, la
sección y la prueba de cada cambio.

## Qué es esta carpeta y cómo usarla

`docs/` separa tres responsabilidades:

- `tecnica.md`: modelo de datos, framebuffer, damage, DRM, entrada, compositor,
  rendimiento y limitaciones.
- `estructura.md`: organización de `src/`, mapa de módulos, dónde añadir código
  y qué no debe entrar.
- `README.md` (este archivo): portal de navegación y mapa por tareas.

Rutas de lectura recomendadas:

| Perfil | Orden |
|---|---|
| Consumir la API desde `kernel` | `../README.md` → `tecnica.md` §3-§8 → módulo concreto |
| Añadir una primitiva | `estructura.md` «Un primitivo gráfico nuevo» → `tecnica.md` §4-§5 |
| Implementar un backend DRM | `estructura.md` «Un driver» → `tecnica.md` §6 |
| Añadir una feature del compositor | `estructura.md` «Una feature del compositor» → `tecnica.md` §8 |
| Revisar límites | `tecnica.md` §11 → `estructura.md` «Qué no debe entrar» |

Convenciones: documentación en español; identificadores y comentarios técnicos
en inglés; sin `unsafe` por disciplina; sin crates externos ni dependencias del
workspace.

## Inventario de documentos

| Documento | Propósito | Contenido | Cuándo usarlo | Secciones clave |
|---|---|---|---|---|
| [`../README.md`](../README.md) | Resumen del crate | Propósito, módulos, estado, límites y comandos | Primera consulta o para ver la API exportada | Módulos, Estado, Build y tests |
| [`tecnica.md`](tecnica.md) | Diseño técnico | Modelo, framebuffer/rectángulos, damage, DRM/KMS, entrada, compositor, rendimiento, tests y límites | Antes de implementar o revisar una primitiva | §3 Modelo, §4 Framebuffer y rectángulos, §5 Damage, §6 DRM/KMS, §7 Entrada, §8 Compositor, §9 Rendimiento, §10 Testing, §11 Limitaciones |
| [`estructura.md`](estructura.md) | Organización del crate | Árbol, responsabilidad por archivo, mapa de módulos, dónde añadir código, tests y límites | Antes de añadir un módulo, tipo DRM o feature del compositor | Responsabilidad de cada archivo, Mapa de módulos, Dónde añadir código nuevo, Dónde van los tests, Qué no debe entrar |
| `README.md` | Portal de navegación | Inventario, tareas, módulos, contratos, tests y deuda | Para orientarse rápido | Este documento |

Referencias primarias fuera de `docs/`:
[`../src/lib.rs`](../src/lib.rs) (módulos y re-exports),
[`../Cargo.toml`](../Cargo.toml) (sin dependencias) y los módulos de `../src/`.

## Mapa orientado a tareas

| Quiero... | Documento y sección | Código | Verificación |
|---|---|---|---|
| Pintar una ventana en un buffer | `tecnica.md` §8 | `../src/compositor.rs` (`Surface`, `Window`, `Compositor::compose`) | `compositor::tests`; `cargo test -p kernel-gfx` |
| Escribir un píxel en un framebuffer | `tecnica.md` §4 | `../src/framebuffer.rs` (`Framebuffer::put_pixel`, `clear`) | `framebuffer::tests` |
| Recortar o unir rectángulos | `tecnica.md` §4 | `../src/rect.rs` (`Rect::intersect`, `union`, `contains`) | `rect::tests` |
| Acumular damage entre frames | `tecnica.md` §5 | `../src/damage.rs` (`DamageTracker`, `DamageList`) | `damage::tests` |
| Implementar ioctls DRM/KMS | `tecnica.md` §6 | `../src/drm.rs` (`DrmDevice`, `DumbBuffer`, `KmsMode`, `PageFlip`); el driver va fuera | `drm::tests`; sin ioctl real todavía |
| Añadir virtio-gpu | `estructura.md` «Un driver» | Contrato en `../src/drm.rs`; el driver vive en `kernel-drivers`/`kernel` | Sin implementación ni smoke actual |
| Presentar un frame (page flip o copia) | `tecnica.md` §3 y §6 | `../src/drm.rs` (`DrmDevice::page_flip`); backend fuera | Sin backend real; tests de layout en `drm::tests` |
| Añadir un backend de entrada | `tecnica.md` §7 | `../src/input.rs` (`InputEvent`, `EventType`, `key`, `Modifiers`); origen fuera | `input::tests`; sin backend real |
| Añadir z-order, alpha o cursor | `tecnica.md` §8 y §11 | `../src/compositor.rs` | Tests nuevos de composición y píxeles |
| Redibujar solo el damage | `tecnica.md` §5 y §9 | `../src/compositor.rs` (`compose` aún limpia todo el buffer) | Tests de `compositor`; no hay benchmark |
| Añadir una primitiva (blend, texto) | `estructura.md` «Un primitivo gráfico nuevo» | Módulo nuevo en `../src/`; reexport en `../src/lib.rs` | Tests de host con bordes y buffers pequeños |
| Entender tamaños ABI | `tecnica.md` §6 y §7 | `../src/drm.rs`, `../src/input.rs` | Tests de `size_of`/`offset_of!` |
| Medir rendimiento | `tecnica.md` §9 | `../src/compositor.rs`, `../src/framebuffer.rs` | No hay `benches/`; objetivos sin medir |
| Revisar límites y dependencias | `tecnica.md` §2 y §11; `estructura.md` «Qué no debe entrar» | `../Cargo.toml`, `../src/lib.rs` | `cargo check -p kernel-gfx` |

## Mapa de módulos

| Módulo | Archivo | Responsabilidad | API pública principal | Tests host |
|---|---|---|---|---:|
| `framebuffer` | [`framebuffer.rs`](../src/framebuffer.rs) | Geometría GOP/DRM y escritura de píxeles con bounds checks | `Framebuffer`, `PixelFormat`, `GfxError` | 4 |
| `rect` | [`rect.rs`](../src/rect.rs) | Rectángulos enteros con intersección, unión y contains | `Rect` | 4 |
| `damage` | [`damage.rs`](../src/damage.rs) | Coalescencia de rectángulos sucios y snapshot por frame | `DamageTracker`, `DamageList`, `MAX_DAMAGE_RECTS` | 4 |
| `drm` | [`drm.rs`](../src/drm.rs) | Tipos de la uAPI mínima DRM/KMS y contrato de dispositivo | `DumbBuffer`, `KmsMode`, `PageFlip`, `DrmDevice`, `DrmError` | 2 |
| `input` | [`input.rs`](../src/input.rs) | Eventos evdev, tipos, subconjunto de key codes y modifiers | `InputEvent`, `EventType`, `key`, `Modifiers` | 3 |
| `compositor` | [`compositor.rs`](../src/compositor.rs) | Surfaces, ventanas y composición software con damage | `Color`, `Surface`, `Window`, `Compositor` | 3 |

Total actual: **20 tests de host**.

## Contratos con el kernel y reglas de dependencia

Dependencias del crate:

```text
kernel-gfx -> (ninguna)
```

El crate no depende de `kernel-abi` ni de `kernel-core`. Los errores del
dominio son `GfxError` y `DrmError`; no se usa `KernelError` para no acoplar las
primitivas gráficas al TCB.

Contratos que no deben romperse:

- `Framebuffer` describe geometría (`width`, `height`, `stride`, `bpp`,
  `format`, `size`) y escribe en un `&mut [u8]` del llamador. `is_valid()`
  exige dimensiones no nulas, `stride >= width * bpp` y tamaño suficiente.
- `put_pixel` acepta `bpp` 3 o 4, escribe little-endian y devuelve
  `OutOfBounds`, `BufferTooSmall` o `UnsupportedFormat`.
- `PixelFormat` es descriptivo: no convierte canales ni reordena componentes.
  Se duplica respecto a `kernel-boot`; la integración debe mapear ambos.
- `Rect` usa coordenadas `i32` y tamaño `u32`; `right()`/`bottom()` calculan en
  `i64` para evitar overflow.
- `DamageTracker` acumula hasta 16 rectángulos, fusiona intersecciones e ignora
  rectángulos vacíos; `take()` devuelve un `DamageList` y resetea el tracker.
- `DrmDevice` es el seam de la uAPI DRM: `create_dumb`, `map_dumb` y
  `page_flip`. Los ioctls, el mapping y la gestión GEM se implementan fuera.
- `InputEvent` replica `struct input_event` (24 bytes) y es el formato de
  intercambio; el origen real (virtio-input, USB HID) no pertenece a este
  crate.
- `Surface` es un `Vec<u32>` de píxeles CPU; `Compositor` compone en un buffer
  del llamador y devuelve el damage. El backend presenta; el crate no toca
  pantalla.

Integración con `kernel`:

- `kernel` reexporta el crate como `kernel::gfx`.
- El framebuffer real de arranque (GOP) y su mapping viven en `kernel-boot`/
  `kernel`; `kernel-gfx` solo describe geometría y píxeles.
- No hay driver DRM, virtio-gpu ni backend de presentación en este repo.
- `lib.rs` no declara `#![forbid(unsafe_code)]`, solo
  `#![deny(unsafe_op_in_unsafe_fn)]`; el crate no contiene `unsafe`, pero la
  prohibición es de revisión, no del compilador.

Reglas de dependencia:

- Sin MMIO, PCI, DMA, interrupciones, ioctls ni acceso a hardware.
- Sin drivers reales (virtio-gpu, KMS, GOP mapping); eso va en
  `kernel-drivers`/`kernel`.
- Sin syscalls, procesos, scheduler ni userland.
- Sin Wayland/wlroots, protocolo de ventanas ni libinput.
- Sin crates externos ni dependencias del workspace sin justificación.
- Sin estado global mutable ni asignación de frames del kernel.

## Tests host y smokes QEMU

Comandos locales:

```bash
cargo test -p kernel-gfx
cargo check -p kernel-gfx
```

Cobertura de host: geometría y offsets, escritura y buffers pequeños, recorte y
unión de rectángulos, merge/tope de damage, layouts de `DumbBuffer` y
`PageFlip`, layout/key codes de entrada y composición con recorte.

Los e2e de framebuffer, screenshot e input no viven en este repo:

```bash
cargo xtask screenshot
bash repos/kernel-tests/qemu/boot-smoke.sh esp
bash repos/kernel-tests/qemu/matrix-smoke.sh
```

| Comprobación | Qué valida | Relación con este crate |
|---|---|---|
| `cargo xtask screenshot` | Bandas RGB/W por píxeles sobre el framebuffer de QEMU | Valida la ruta de framebuffer del kernel/GOP, no el compositor de `kernel-gfx` |
| `boot-smoke.sh` | Arranque, framebuffer y consola | Comprueba que el framebuffer de arranque está disponible |
| `matrix-smoke.sh` | Matriz completa, incluido screenshot | Orquesta el arranque y la comprobación de píxeles |

No hay smoke de compositor, DRM/KMS ni entrada porque esos backends todavía no
existen. Tampoco hay `tests/`, `benches/` ni `examples/` locales; los 20 tests
son unitarios.

## Límites, deuda y próximos pasos

Límites actuales:

- Sin driver DRM real, ioctls KMS/dumb ni mapping del framebuffer.
- Sin virtio-gpu ni backend de presentación (page flip o copia al framebuffer).
- Sin backend real de entrada (virtio-input/USB HID); libinput es userland.
- Sin Wayland/wlroots ni protocolo propio de ventanas.
- Sin Mesa llvmpipe/EGL ni render acelerado.
- `compose` limpia todo el buffer de destino y redibuja todas las ventanas
  visibles; el damage se calcula pero no se usa para recortar el redibujado.
- Sin z-order configurable (manda el orden de inserción), alpha, escalado,
  cursor, decoraciones ni vsync.
- `PixelFormat` se duplica respecto a `kernel-boot` y no se convierte.
- `lib.rs` no aplica `forbid(unsafe_code)`; conviene alinearlo con el estándar
  de servicios cuando se toque el crate.
- Sin benchmarks; los objetivos de 60 FPS en 1080p son de diseño, no medidos.

Deuda y próximos pasos (F4):

1. `DrmDevice` real con ioctls KMS/dumb en `kernel-drivers`/`kernel`.
2. virtio-gpu 2D.
3. Backend de presentación (page flip o copia al FB).
4. Wayland/wlroots o protocolo propio mínimo.
5. Mesa llvmpipe/EGL.
6. Redibujado parcial basado en `DamageList`, z-order/alpha/cursor y
   benchmarks.

F3 (9p/virtio-fs, nodos de bloque, virtio-net, ext4 RW, xpm) no toca este
crate; el trabajo gráfico pertenece a F4.

## Documentos relacionados y mantenimiento

- [`../README.md`](../README.md): resumen, módulos y límites.
- [`tecnica.md`](tecnica.md): modelo, formatos y limitaciones.
- [`estructura.md`](estructura.md): árbol, módulos y reglas de dependencia.
- En el workspace, `repos/kernel-tests/qemu/README.md` y el `xtask` documentan
  el arranque, el screenshot y sus requisitos.

Al cambiar este repo:

1. Si añades un módulo, actualiza el mapa de módulos de este índice y el de
   `estructura.md`.
2. Si añades tests, actualiza el recuento y la columna de verificación; el
   número vigente se obtiene de los `#[test]` de `src/`.
3. Si añades un backend o un smoke, documenta dónde vive la implementación y
   enlaza el script; no lo presentes como parte de este crate.
4. Mantén `compositor` sin dependencias de `drm`; el backend presenta el buffer
   y el damage.
5. No dupliques el diseño de `tecnica.md`; enlaza la sección concreta y verifica
   los enlaces a `../src/`.

Licencia: GPL-3.0-or-later. Copyright (C) 2026 xscriptor.
