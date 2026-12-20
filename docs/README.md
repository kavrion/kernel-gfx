# kernel-gfx — documentación

Esta carpeta documenta `kernel-gfx`, el crate de primitivas gráficas puras del
kernel: framebuffer lineal, rectángulos, damage tracking, uAPI DRM/KMS mínima
con dispositivo mock, eventos de entrada, compositor software y renderizador de
texto (fuente 8x16, grid ANSI y blitting sobre framebuffer). El índice no repite
el diseño de las páginas de `tecnica/` ni el árbol de `estructura.md`; ayuda a
localizar el módulo, la sección y la prueba de cada cambio.

## Qué es esta carpeta y cómo usarla

`docs/` separa tres responsabilidades:

- `tecnica.md`: índice de las páginas técnicas y regla de lectura.
- `tecnica/`: modelo/framebuffer, DRM/KMS, entrada, compositor/damage, texto y
  rendimiento/tests/límites.
- `estructura.md`: organización de `src/`, mapa de módulos, dónde añadir código
  y qué no debe entrar.
- `README.md` (este archivo): portal de navegación y mapa por tareas.

Rutas de lectura recomendadas:

| Perfil | Orden |
|---|---|
| Consumir la API desde `kernel` | [`03-uso-rapido.md`](03-uso-rapido.md) → [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §3-§4, [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6, [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7 y [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 → módulo concreto |
| Implementar la consola GOP | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9 → `../src/text.rs` y `../src/fb_surface.rs` |
| Cambiar la fuente | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.1 → `../src/font.rs` → `NOTICE` |
| Añadir una primitiva | `estructura.md` «Un primitivo gráfico nuevo» → [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §4 y [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9 |
| Implementar un backend DRM | `estructura.md` «Un driver» → [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6 |
| Usar el mock de dumb scanout | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.4 → `../src/drm/mock.rs` |
| Integrar `/dev/dri/card0` | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.5 → [`05-drm-kms.md`](05-drm-kms.md) |
| Añadir una feature del compositor | `estructura.md` «Una feature del compositor» → [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 |
| Revisar límites | [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §12 → `estructura.md` «Qué no debe entrar» |

Convenciones: documentación en español; identificadores y comentarios técnicos
en inglés; sin `unsafe` (`#![forbid(unsafe_code)]`); sin crates externos ni
dependencias del workspace.

## Inventario de documentos

| Documento | Propósito | Contenido | Cuándo usarlo | Secciones clave |
|---|---|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` | Primera lectura | Enlaces |
| [`tecnica.md`](tecnica.md) | Índice técnico | Tabla de páginas, regla de lectura y navegación | Para elegir la página del tema | Tabla de páginas |
| [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) | Modelo y base | Propósito, capa/dependencias, modelo y framebuffer/rectángulos | Antes de tocar píxeles o rectángulos | §1-§4 |
| [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) | DRM/KMS | Contrato ioctl x86_64, límites, `MockDrm` y glue de `/dev/dri/card0` | Antes de implementar o revisar un ioctl o el mock | §6 |
| [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) | Entrada | Tipos evdev, cola acotada, keymap ASCII, límites y glue del kernel | Antes de tocar la cola o el keymap | §7 |
| [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) | Damage y compositor | Damage tracking, ventanas, clipping, widgets y presentación en userland | Antes de cambiar el render o una feature del compositor | §5 y §8 |
| [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) | Texto | Fuente 8x16, `TextGrid`, ANSI, `FbSurface` y glue futuro | Antes de tocar la fuente, el grid o el blitting | §9 |
| [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) | Calidad | Rendimiento, testing y limitaciones/próximos pasos | Antes de medir, añadir tests o revisar límites | §10-§12 |
| [`estructura.md`](estructura.md) | Organización del crate | Árbol, responsabilidad por archivo, mapa de módulos, dónde añadir código, tests y límites | Antes de añadir un módulo, tipo DRM o feature del compositor | Responsabilidad de cada archivo, Mapa de módulos, Dónde añadir código nuevo, Dónde van los tests, Qué no debe entrar |
| `README.md` | Portal de navegación | Inventario, tareas, módulos, contratos, tests y deuda | Para orientarse rápido | Este documento |

Referencias primarias fuera de `docs/`:
[`../src/lib.rs`](../src/lib.rs) (módulos y re-exports),
[`../Cargo.toml`](../Cargo.toml) (sin dependencias) y los módulos de `../src/`.

## Páginas del README raíz

El README raíz es un índice breve. El contenido que alojaba está en:

| Página | Contenido |
|---|---|
| [`01-proposito.md`](01-proposito.md) | Propósito, alcance y dependencias. |
| [`02-modulos.md`](02-modulos.md) | Tabla de módulos y organización de `drm`. |
| [`03-uso-rapido.md`](03-uso-rapido.md) | Ejemplos de consola de texto y dumb scanout. |
| [`04-compositor.md`](04-compositor.md) | Compositor, ventanas, widgets y presentación en userland. |
| [`05-drm-kms.md`](05-drm-kms.md) | uAPI DRM/KMS, rutas libdrm y glue de `/dev/dri/card0`. |
| [`06-limites.md`](06-limites.md) | Límites del renderizador, del compositor y DRM. |
| [`07-estado.md`](07-estado.md) | Estado, implementado, pendiente y límites de entrada. |
| [`08-build-y-tests.md`](08-build-y-tests.md) | Comandos de test, clippy y ubicación de la suite. |
| [`09-licencia-y-referencias.md`](09-licencia-y-referencias.md) | Documentación relacionada, licencia y workspace. |

## Mapa orientado a tareas

| Quiero... | Documento y sección | Código | Verificación |
|---|---|---|---|
| Pintar una ventana en un buffer | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 | `../src/compositor/` (`Surface`, `Window`, `Compositor::render`) | `compositor::tests`; `tests/compositor.rs` |
| Escribir un píxel en un framebuffer | [`tecnica/01-modelo-framebuffer.md#4-framebuffer-y-rectángulos`](tecnica/01-modelo-framebuffer.md#4-framebuffer-y-rectángulos) §4 | `../src/framebuffer.rs` (`Framebuffer::put_pixel`, `clear`) | `framebuffer::tests` |
| Empaquetar un color Rgb/Bgr | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §4 | `../src/framebuffer.rs` (`PixelFormat::pack_rgb`) | `framebuffer::tests` y `tests/fb_surface.rs` |
| Imprimir texto en una consola | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9 | `../src/text.rs` (`TextGrid`), `../src/fb_surface.rs` (`FbSurface`) | `tests/text_renderer.rs`; `tests/fb_surface.rs` |
| Añadir controles o ANSI | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.2-§9.3 | `../src/text.rs` (`put_byte`, parser CSI) | Tests de secuencias partidas y controles |
| Cambiar la fuente o el fallback | [`tecnica/05-texto-fuente-fb.md#91-fuente`](tecnica/05-texto-fuente-fb.md#91-fuente) §9.1 | `../src/font.rs` (`FONT_8X16`), `NOTICE` | `tests/text_renderer.rs`; SHA-256 en `NOTICE` |
| Implementar la consola GOP | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.5 | `FbSurface` + `TextGrid` en `kernel-boot`/`kernel` | Tests de host; e2e en `kernel-tests`/`xtask` |
| Recortar o unir rectángulos | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §4 | `../src/rect.rs` (`Rect::intersect`, `union`, `contains`) | `rect::tests` |
| Acumular damage entre frames | [`tecnica/04-compositor-damage.md#5-damage-tracking`](tecnica/04-compositor-damage.md#5-damage-tracking) §5 | `../src/damage.rs` (`DamageTracker`, `DamageList`) | `damage::tests` |
| Implementar ioctls DRM/KMS | [`tecnica/02-drm-kms-uapi.md#62-contrato-ioctl-x86_64`](tecnica/02-drm-kms-uapi.md#62-contrato-ioctl-x86_64) §6.2-§6.3 | `../src/drm/ioctl.rs`, `../src/drm/uapi.rs`, `../src/drm.rs` (`DrmDevice`) | `drm::ioctl::tests`, `drm::uapi::tests` |
| Probar un dumb scanout | [`tecnica/02-drm-kms-uapi.md#64-mockdrm`](tecnica/02-drm-kms-uapi.md#64-mockdrm) §6.4 | `../src/drm/mock.rs` y `../src/drm/mock/device.rs` (`MockDrm`) | `drm::mock::tests` |
| Integrar `/dev/dri/card0` | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.5 | Implementado en `kernel/src/drm/`: registro de `card0`/`renderD128`, dispatch, VMA y permisos sobre la uAPI de este crate | Tests de `kernel` y smokes DRM; este crate solo aporta números/structs |
| Añadir virtio-gpu | `estructura.md` «Un driver» | Contrato en `../src/drm.rs`; driver virtio-gpu 2D en `kernel-drivers::virtio_gpu` y `kernel/src/drm/virtio.rs`/`kernel/src/virtio_gpu.rs` | Implementado en `kernel-drivers`/`kernel`; sin smoke en este repo |
| Presentar un frame (page flip o copia) | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §3 y [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.3 | `DrmDevice::page_flip` síncrono en el mock; en `kernel` hay `PAGE_FLIP` con eventos `drm_event_vblank` | `drm::mock::tests`; eventos reales en `kernel` |
| Añadir un backend de entrada | [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7 | `../src/input.rs` (`InputEvent`, `EventQueue`, `ascii`, `key_action`); protocolo en `kernel-drivers::virtio_input`; backend evdev real e ioctls en `kernel/src/input/` | `input::tests` y `tests/input_queue.rs`; e2e en `kernel` |
| Usar z-order, foco o mover/redimensionar | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.1-§8.3 | `../src/compositor/mod.rs` (`Compositor`, `Window`) | `compositor::tests`; `tests/compositor.rs` |
| Escribir un terminal, editor o panel | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.4 | `../src/compositor/terminal.rs`, `editor.rs`, `monitor.rs` | Tests unitarios de cada widget e integración |
| Redibujar solo el damage | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §5 y §8.2; [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §10 | `../src/compositor/mod.rs` (`Compositor::render`, `copy_screen_to`) | `compositor::tests::damage_*`; `tests/compositor.rs` |
| Presentar la pantalla en un dumb buffer | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.5 | `Compositor::screen` + `copy_screen_to`; DRM fuera del crate | `tests/compositor.rs::screen_to_pitch_aligned_dumb_buffer` |
| Añadir una primitiva (blend, gradiente, texto) | `estructura.md` «Un primitivo gráfico nuevo» | Módulo nuevo en `../src/`; reexport en `../src/lib.rs` | Tests de host con bordes y buffers pequeños |
| Entender tamaños ABI | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.2 y [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7 | `../src/drm/uapi.rs`, `../src/drm/ioctl.rs`, `../src/input.rs` | Tests de `size_of`/`offset_of!` y números conocidos |
| Medir rendimiento | [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §10 | `../src/compositor/mod.rs`, `../src/fb_surface.rs` | No hay `benches/`; objetivos sin medir |
| Revisar límites y dependencias | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §2 y [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §12; `estructura.md` «Qué no debe entrar» | `../Cargo.toml`, `../src/lib.rs` | `cargo check -p kernel-gfx` |

## Mapa de módulos

| Módulo | Archivo | Responsabilidad | API pública principal | Tests unitarios |
|---|---|---|---|---:|
| `framebuffer` | [`framebuffer.rs`](../src/framebuffer.rs) | Geometría GOP/DRM, escritura de píxeles y empaquetado de color | `Framebuffer`, `PixelFormat`, `GfxError` | 5 |
| `font` | [`font.rs`](../src/font.rs) | Tabla Terminus 8x16 ASCII y fallback | `FONT_8X16`, `FALLBACK_GLYPH`, `glyph`, `is_printable`, constantes 8x16 | 0 (cubierto por integración) |
| `text` | [`text.rs`](../src/text.rs) | Grid estático, controles, ANSI y seam de surface | `TextGrid`, `GridError`, `ConsoleSurface`, `MAX_COLS`, `MAX_ROWS` | 0 (cubierto por integración) |
| `fb_surface` | [`fb_surface.rs`](../src/fb_surface.rs) | Blitting de glifos, cursor y scroll de banda | `FbSurface`, `CURSOR_HEIGHT` | 0 (cubierto por integración) |
| `rect` | [`rect.rs`](../src/rect.rs) | Rectángulos enteros con intersección, unión y contains | `Rect` | 4 |
| `damage` | [`damage.rs`](../src/damage.rs) | Coalescencia de rectángulos sucios y snapshot por frame | `DamageTracker`, `DamageList`, `MAX_DAMAGE_RECTS` | 4 |
| `drm` | [`drm.rs`](../src/drm.rs) + [`drm/`](../src/drm/) | Números ioctl x86_64, structs `repr(C)` (núcleo en `uapi.rs`, ampliaciones en `uapi/extended.rs`), contrato de dispositivo y mock de dumb scanout | `DrmDevice`, `MockDrm`, `DrmError`, `DumbBuffer`, `KmsMode`, `PageFlip`, `DrmMode*`, `DrmModeAtomic`, `DrmModeGetPlane`/`SetPlane`, `DrmModeGetProperty`/`GetBlob`, `DrmEventVblank`, `DRM_IOCTL_*` | 36 |
| `input` | [`input.rs`](../src/input.rs) | Eventos evdev, tipos, key codes, modifiers, cola acotada con batching y keymap US | `InputEvent`, `EventType`, `EventQueue`, `EventRecord`, `key`, `Modifiers`, `ascii`, `key_action`, `KeyAction` | 3 + 7 integración |
| `compositor` | [`compositor/`](../src/compositor/) | Surfaces, ventanas decoradas z-order, damage parcial, texto, terminal, editor y monitor | `Color`, `Surface`, `Window`, `WindowStyle`, `Compositor`, `Terminal`, `Editor`, `Monitor`, `draw_text` | 29 |

Unitarios: **81**. Integración: **25** (`tests/text_renderer.rs` 9 +
`tests/fb_surface.rs` 5 + `tests/input_queue.rs` 7 + `tests/compositor.rs` 4).
Total: **106 tests de host**.

## Contratos con el kernel y reglas de dependencia

Dependencias del crate:

```text
kernel-gfx -> (ninguna)
```

El crate no depende de `kernel-abi` ni de `kernel-core`. Los errores del
dominio son `GfxError`, `DrmError` y `GridError`; no se usa `KernelError` para no
acoplar las primitivas gráficas al TCB.

Contratos que no deben romperse:

- `Framebuffer` describe geometría (`width`, `height`, `stride`, `bpp`,
  `format`, `size`) y escribe en un `&mut [u8]` del llamador. `is_valid()`
  exige dimensiones no nulas, `stride >= width * bpp` y tamaño suficiente.
- `put_pixel` acepta `bpp` 3 o 4 y escribe little-endian; `pack_rgb` solo
  define `Rgb`/`Bgr` y devuelve `None` para `BitMask`/`Unknown`.
- `Rect` usa coordenadas `i32` y tamaño `u32`; `right()`/`bottom()` calculan en
  `i64` para evitar overflow.
- `DamageTracker` acumula hasta 16 rectángulos, fusiona intersecciones e ignora
  rectángulos vacíos; `take()` devuelve un `DamageList` y resetea el tracker.
- `DRM_IOCTL_*` codifica `_IOC` para x86_64 y se valida contra el tamaño de su
  struct en tests. Los structs `repr(C)` de `drm::uapi` replican
  `drm.h`/`drm_mode.h` (punteros como `u64`); no se dereferencian.
  `drm::uapi::extended` añade las estructuras y constantes extendidas:
  `DrmPrimeHandle`, `DrmSetClientName`, `DrmModeFbDirtyCmd`/`DrmClipRect`,
  `DrmModePropertyEnum`/`DrmModeGetProperty`/`DrmModeConnectorSetProperty`,
  `DrmModeGetBlob`/`CreateBlob`/`DestroyBlob`, `DrmModeGetPlaneRes`/`GetPlane`/
  `SetPlane`, `DrmModeObjGetProperties`/`ObjSetProperty`, `DrmModeAtomic`,
  `DrmEvent`/`DrmEventVblank` y flags de cliente/atomic/propiedad/objeto/evento
  (`DRM_CLIENT_CAP_*`, `DRM_MODE_ATOMIC_*`, `DRM_MODE_PROP_*`,
  `DRM_MODE_OBJECT_*`, `DRM_EVENT_*`).
- `drm/ioctl.rs` añade los números de GET_UNIQUE/SET_UNIQUE (alias DROP_UNIQUE),
  GEM_CLOSE/FLINK/OPEN, PRIME_HANDLE_TO_FD/PRIME_FD_TO_HANDLE, SET/GET_CLIENT_CAP,
  SET_CLIENT_NAME, MODE_DIRTYFB, GETPLANERESOURCES/GETPLANE/SETPLANE,
  GETPROPERTY/GETPROPBLOB/CREATEPROPBLOB/DESTROYPROPBLOB,
  OBJ_GETPROPERTIES/OBJ_SETPROPERTY, MODE_ATOMIC, GETFB2 y los no soportados
  SYNCOBJ_CREATE/leases; `SUPPORTED_IOCTLS` lista los implementados por el
  contrato.
- `DrmDevice` separa el contrato del driver: versión/caps, master/auth,
  recursos, CRTC/encoder/connector, dumb, framebuffers, SETCRTC, page flip y
  vblank. Los métodos nuevos tienen default `ENOTTY` para no romper
  implementaciones antiguas; los ioctls extendidos (planos, propiedades,
  atomic, eventos, GEM/PRIME) no añaden métodos nuevos al trait en esta fase.
- `MockDrm` exige pitch alineado a 64, 4096x4096 máximo, 64 MiB de presupuesto,
  handles/fbs acotados, XRGB8888/ARGB8888 en `ADDFB2`, y validación de SETCRTC.
  Devuelve `DrmError` con errno (`EINVAL`, `ENOENT`, `ENOSPC`, `ENOMEM`, `EBUSY`,
  `ENOTTY`, `EACCES`, `EOPNOTSUPP`). `get_cap(DRM_CAP_PRIME)` devuelve `0`
  (dma-buf no soportado); `DRM_CAP_DUMB_BUFFER=1` y
  `DRM_CAP_DUMB_PREFERRED_DEPTH=24`. `DESTROY_DUMB`/`RMFB` responden `EBUSY`
  mientras haya mappings o scanout.
- `InputEvent` replica `struct input_event` (24 bytes) y es el formato de
  intercambio; el origen real (virtio-input, USB HID) no pertenece a este
  crate. `EventQueue` tiene capacidad 256 y almacena `EventRecord` con `who`;
  `read` corta en `SYN_REPORT`/`SYN_DROPPED` y el overflow descarta lo nuevo,
  cuenta `dropped()` y entrega un `SYN_DROPPED` sintético. `ascii`/`key_action`
  asumen layout US. Sin semántica rel/abs, LEDs, timer de repeat ni ioctls
  evdev.
- `Surface` es un `Vec<u32>` de píxeles CPU con `fill_rect`, `blit` opaco,
  `resize` y `copy_to_stride`. `Compositor` posee la surface de pantalla,
  mantiene ventanas de abajo a arriba, damage coalescido y foco; `render` solo
  redibuja rectángulos sucios y devuelve `DamageList`. El backend presenta; el
  crate no toca pantalla.
- `Window` tiene rectángulo exterior, surface de cliente, título, visibilidad y
  `WindowStyle`; el área cliente excluye borde y barra de título. La copia es
  1:1 y opaca (sin alpha, escalado ni blur).
- `Terminal` acota su scrollback (128 por defecto) y su grid; `Editor` mantiene
  líneas y cursor; `Monitor` guarda líneas de contador. Ninguno llama al
  kernel ni lee relojes.
- `font::FONT_8X16` es una tabla `const` de 95 glifos, 16 bytes por glifo, bit 7
  a la izquierda. Deriva de Terminus Regular 8x16 (OFL-1.1); `NOTICE` contiene
  la atribución, el SHA-256 y el texto completo de la licencia.
- `TextGrid` usa celdas estáticas (`MAX_COLS = 512`, `MAX_ROWS = 64`), no
  asigna y conserva el estado del parser ANSI entre escrituras partidas. El
  wrap es diferido y el scroll interno limpia la última fila.
- `ConsoleSurface` define coordenadas de celda; `FbSurface` solo acepta
  `bpp = 4` con `Rgb`/`Bgr`, respeta `stride` y no escribe padding ni filas
  fuera de la banda de scroll.

Integración con `kernel`:

- `kernel` reexporta el crate como `kernel::gfx`.
- El framebuffer real de arranque (GOP) y su mapping viven en `kernel-boot`/
  `kernel`; `kernel-gfx` solo describe geometría y píxeles.
- La consola GOP (`fbcon`) en `kernel` usa `FbSurface::new(&fb, mapped_buffer)`
  y `TextGrid`, alimenta bytes desde el teclado y llama a `render`/`scroll_up`.
- Este crate no contiene driver DRM, char device, VMA, ioctl dispatch ni
  virtio-gpu: el mock define el contrato y el glue real vive en
  `kernel/src/drm/` (dispatch, VMA, permisos y registro de `/dev/dri/card0` y
  `/dev/dri/renderD128`), con el driver virtio-gpu 2D en
  `kernel-drivers::virtio_gpu` y `kernel/src/drm/virtio.rs`/
  `kernel/src/virtio_gpu.rs`.
- La capa evdev real (`read` 24 B, `poll`, `EVIOC*`, grab y reloj) y su backend
  virtio-input/xHCI/PS-2 viven en `kernel/src/input/` sobre
  `kernel-drivers::virtio_input` y `kernel-drivers::i8042`.
- `MAP_DUMB` devuelve un offset que la capa VMA de `kernel/src/drm/` traduce a
  `MAP_SHARED` RW/NX sobre el buffer DMA del kernel; no se aceptan páginas de
  usuario.
- `lib.rs` declara `#![forbid(unsafe_code)]`; no hay excepciones.

Reglas de dependencia:

- Sin MMIO, PCI, DMA, interrupciones, ioctls ni acceso a hardware.
- Sin drivers reales (virtio-gpu, KMS, GOP mapping); eso va en
  `kernel-drivers`/`kernel`.
- Sin syscalls, procesos, scheduler ni userland.
- Sin Wayland/wlroots, protocolo de ventanas ni libinput.
- Sin crates externos ni dependencias del workspace sin justificación.
- Sin parsing de fuentes en build/runtime ni build scripts para la tabla.
- Sin estado global mutable ni asignación de frames del kernel.

## Tests host y smokes QEMU

Comandos locales:

```bash
source scripts/env.sh
cargo test -p kernel-gfx --offline
cargo clippy -p kernel-gfx --all-targets --offline -- -D warnings
```

Cobertura de host: geometría/offsets/pack_rgb, recorte y unión de rectángulos,
merge/tope de damage, números/direcciones/tamaños ioctl y offsets uAPI,
límites/pitch de dumb, map/unmap, fb add/get/remove, SETCRTC, PAGE_FLIP,
recursos, connector, caps/master, rechazos de ioctls, layout/key codes,
cola acotada (overflow, lotes SYN, `who`/timestamp), modifiers, keymap ASCII y
flechas, z-order/raise/focus, recorte en bordes, move/resize con damage viejo y
nuevo, merge de damage sin pantalla completa, decoraciones y glifos de título,
scrollback/wrap/cursor del terminal, edición del editor, render del monitor,
determinismo del render y copia a dumb con pitch, cobertura/fallback de la
fuente, controles CR/LF/BS/TAB, wrap/scroll, ANSI con secuencias partidas,
glifos con stride padding y ambos formatos, cursor/erase y scroll de banda sin
tocar bytes fuera.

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

Los smokes de compositor, DRM/KMS, texto y entrada viven en `kernel-tests`
(aunque el compositor de este crate se valida con `compositor-smoke.py`). No hay
`benches/` ni `examples/` locales; los 106 tests son de host (unitarios +
integración).

## Límites, deuda y próximos pasos

Límites actuales:

- Este crate no incluye driver DRM real, registro char, ioctl dispatch,
  `copy_from_user`/`to_user`, VMA ni mapping de framebuffer: viven en
  `kernel/src/drm/`, que registra `card0` y `renderD128` y usa los números y
  structs de este crate. `MockDrm` es el contrato probado en host.
- El driver virtio-gpu 2D y la presentación real viven en
  `kernel-drivers::virtio_gpu` y `kernel/src/drm/virtio.rs`/
  `kernel/src/virtio_gpu.rs`; en este crate el flip del mock es síncrono, sin
  eventos ni vsync y `WAIT_VBLANK` no duerme.
- Sin GBM, EGL ni drivers reales en este crate; el soporte de atomic/planos/
  propiedades, eventos vblank, PRIME/dma-buf, GEM FLINK/OPEN/CLOSE y
  `renderD128` lo implementa el glue de `kernel/src/drm/`. Cursor, flip
  asíncrono, modifiers con tiling, syncobj operativo y leases operativas siguen
  fuera.
- El backend real de entrada vive en `kernel/src/input/` sobre
  `kernel-drivers::virtio_input`, xHCI y el fallback PS/2 (`kernel/src/input/`):
  expone `/dev/input/event0` con `read` 24 B, `poll`, `EVIOC*`, grab y reloj.
  Este crate no incluye rel/abs, LEDs, timer de repeat ni ioctls evdev; libinput
  no está soportado.
- Sin Wayland/wlroots ni protocolo propio de ventanas.
- Sin Mesa llvmpipe/EGL ni render acelerado.
- `Compositor::render` ya recorta por damage; no hay benchmark del compositor.
- `TextGrid::render` redibuja todo el grid; `FbSurface::scroll_up` ya limita la
  copia a la banda.
- Sin alpha, blend, blur, sombras, shaders, escalado ni rotación; sin cursor de
  puntero, arrastre ni redimensionado interactivo; sin plumbing de entrada ni
  integración DRM dentro del compositor.
- El daño se coalesce a 16 rectángulos; un frame con más regiones puede acabar
  en una unión grande.
- `PixelFormat` se duplica respecto a `kernel-boot` y no se convierte.
- `FbSurface` solo soporta `bpp = 4` y `Rgb`/`Bgr`.
- Fuente fija 8x16 y solo ASCII; sin UTF-8, glyphs anchos, selección de fuente,
  escalado, negrita/cursiva, parpadeo ni estilos SGR.
- ANSI limitado: sin regiones de scroll, OSC/DCS, alternate screen ni
  secuencias privadas con efecto.
- La consola aún no está conectada a `kernel-boot`/`kernel`.
- Sin benchmarks; los objetivos de 60 FPS en 1080p son de diseño, no medidos.

Deuda y próximos pasos (F4):

1. Ampliar la consola GOP (`fbcon` en `kernel`) con colores/SGR y escalado.
2. Damage de texto/celdas y benchmark del compositor.
3. Completar el backend DRM de `kernel/src/drm/`: cursor, flip asíncrono,
   modifiers con tiling, syncobj operativo y leases; ampliar virtio-gpu más
   allá de 2D.
4. Wayland/wlroots o protocolo propio mínimo en userland; Mesa llvmpipe/EGL.

F3 (9p/virtio-fs, nodos de bloque, virtio-net, ext4 RW, xpm) no toca este
crate; el trabajo gráfico pertenece a F4.

## Documentos relacionados y mantenimiento

- [`../README.md`](../README.md): índice del repositorio y enlaces a `docs/`.
- [`tecnica.md`](tecnica.md): índice de las páginas técnicas y regla de lectura.
- Páginas técnicas: [`01`](tecnica/01-modelo-framebuffer.md),
  [`02`](tecnica/02-drm-kms-uapi.md), [`03`](tecnica/03-input-evdev.md),
  [`04`](tecnica/04-compositor-damage.md), [`05`](tecnica/05-texto-fuente-fb.md)
  y [`06`](tecnica/06-rendimiento-tests-limites.md).
- [`estructura.md`](estructura.md): árbol, módulos y reglas de dependencia.
- En el workspace, `repos/kernel-tests/qemu/README.md` y el `xtask` documentan
  el arranque, el screenshot y sus requisitos.

Al cambiar este repo:

1. Si añades un módulo, actualiza el mapa de módulos de este índice y el de
   `estructura.md`.
2. Si añades tests, actualiza el recuento y la columna de verificación; el
   número vigente se obtiene de los `#[test]` de `src/` y `tests/`.
3. Si cambias la fuente, actualiza `NOTICE` (atribución, SHA-256 y OFL) y
   [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.1.
4. Si añades un backend o un smoke, documenta dónde vive la implementación y
   enlaza el script; no lo presentes como parte de este crate.
5. Mantén `compositor` sin dependencias de `drm` y `text` sin dependencias de
   `fb_surface`; el backend presenta el buffer y el damage. Los widgets del
   compositor usan la fuente embebida, no `fb_surface`.
6. No dupliques el diseño de `tecnica/`; enlaza la página y la sección concretas
   y verifica los enlaces a `../src/`.

Licencia: doble GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor. La tabla de fuente
Terminus es OFL-1.1; ver `../NOTICE`.
