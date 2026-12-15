# kernel-gfx — estructura

## Árbol

```text
kernel-gfx/
├── Cargo.toml            # crate no_std; sin dependencias
├── LICENSE
├── NOTICE                # GPL del crate + atribución y OFL-1.1 de Terminus
├── README.md             # índice de documentación
├── rust-toolchain.toml   # toolchain del workspace (1.100.0)
├── src/
│   ├── lib.rs            # módulos y reexports públicos
│   ├── framebuffer.rs    # geometría, píxeles y pack_rgb
│   ├── font.rs           # tabla Terminus 8x16 y fallback (const)
│   ├── text.rs           # TextGrid, ANSI y trait ConsoleSurface
│   ├── fb_surface.rs     # FbSurface: glifos, cursor y scroll de banda
│   ├── rect.rs           # rectángulos enteros
│   ├── damage.rs         # DamageTracker/DamageList
│   ├── drm.rs            # errores, límites, tipos de alto nivel y trait
│   ├── drm/
│   │   ├── ioctl.rs      # números y direcciones ioctl x86_64 (core + extendidos)
│   │   ├── uapi.rs       # structs repr(C) y constantes uAPI base
│   │   ├── uapi/extended.rs # structs/constantes extendidas (planos, atomic, props, eventos)
│   │   ├── uapi/tests.rs # tamaños, offsets y números conocidos
│   │   ├── mock.rs       # MockDrm: estado, tablas y helpers
│   │   ├── mock/device.rs# impl DrmDevice del mock (ARGB8888, CAP_PRIME=0)
│   │   └── mock/tests.rs # dumb, map, fb, SETCRTC, flip, recursos y rechazos
│   ├── input.rs          # eventos evdev, cola acotada, keymap y modifiers
│   └── compositor/       # compositor software F4.3 core
│       ├── mod.rs        # Compositor: pantalla, z-order, damage y render
│       ├── surface.rs    # Surface: píxeles, fill_rect, blit, resize, stride
│       ├── window.rs     # Window y WindowStyle (borde y título)
│       ├── text_draw.rs  # draw_text con fg/bg, wrap y recorte
│       ├── terminal.rs   # Terminal con scrollback, cursor y prompt
│       ├── editor.rs     # Editor multilínea con cursor
│       ├── monitor.rs    # Monitor de líneas de contador
│       └── tests.rs      # z-order, clipping, move/resize, damage, foco
├── tests/
│   ├── text_renderer.rs  # tests de host de fuente y grid
│   ├── fb_surface.rs     # tests de host de blitting y scroll
│   ├── input_queue.rs    # cola, overflow, SYN, modifiers, who/tiempo y keymap
│   └── compositor.rs     # API pública, widgets, damage y dumb con pitch
└── docs/
    ├── README.md         # índice y estado
    ├── 01-proposito.md ... 09-licencia-y-referencias.md  # páginas del README raíz
    ├── tecnica.md        # índice de la documentación técnica
    ├── tecnica/
    │   ├── 01-modelo-framebuffer.md
    │   ├── 02-drm-kms-uapi.md
    │   ├── 03-input-evdev.md
    │   ├── 04-compositor-damage.md
    │   ├── 05-texto-fuente-fb.md
    │   └── 06-rendimiento-tests-limites.md
    └── estructura.md     # este documento
```

No hay `benches/` ni `examples/`. Los tests unitarios viven en cada módulo y
los de integración en `tests/`.

## Responsabilidad de cada archivo

| Archivo | Responsabilidad |
|---|---|
| `Cargo.toml` | Paquete, edición 2024, `rust-version = 1.100`; sin `[dependencies]` |
| `src/lib.rs` | `#![cfg_attr(not(test), no_std)]`, `#![forbid(unsafe_code)]`, `extern crate alloc`, módulos y reexports. Sin lógica |
| `src/framebuffer.rs` | `Framebuffer`, `PixelFormat`, `GfxError`; bounds checks, escritura en buffers y `pack_rgb` |
| `src/font.rs` | Constantes 8x16, `FONT_8X16` (95 glifos), `FALLBACK_GLYPH`, `glyph`, `is_printable` |
| `src/text.rs` | `TextGrid` estático, controles, wrap/scroll, parser ANSI y trait `ConsoleSurface` |
| `src/fb_surface.rs` | `FbSurface`, `CURSOR_HEIGHT`, blitting de glifos, cursor, borrado y scroll stride-aware |
| `src/rect.rs` | `Rect` y operaciones geométricas |
| `src/damage.rs` | `DamageTracker`, `DamageList`, `MAX_DAMAGE_RECTS` |
| `src/drm.rs` | `DrmError` (incluye `AccessDenied`/`OperationNotSupported`), `DriverVersion`, `DumbLimits`, `KmsMode`, `PageFlip`, `ResourceInfo`, `CrtcState`, `EncoderInfo`, `ConnectorInfo`, `SetCrtcRequest`, `DrmDevice`, `align_up`, `dumb_pitch` y reexports |
| `src/drm/ioctl.rs` | Codificación `_IOC`, constantes `DRM_IOCTL_*` (base + GET_UNIQUE/SET_UNIQUE, GEM, PRIME, client caps/name, DIRTYFB, planos, propiedades/blobs, OBJ_*, ATOMIC, GETFB2, syncobj/leases), accesores de dirección/número/tamaño y lista `SUPPORTED_IOCTLS` |
| `src/drm/uapi.rs` | Structs `repr(C)` de versión/auth/caps, recursos, modos, framebuffers, dumb, page flip, vblank y leases; constantes de formato (`XRGB8888`/`ARGB8888`)/cap/conector; `mod extended; pub use extended::*` |
| `src/drm/uapi/extended.rs` | `DrmPrimeHandle`, `DrmSetClientName`, `DrmModeFbDirtyCmd`/`DrmClipRect`, `DrmModePropertyEnum`/`GetProperty`/`ConnectorSetProperty`, blobs, `DrmModeGetPlaneRes`/`GetPlane`/`SetPlane`, `DrmModeObjGetProperties`/`ObjSetProperty`, `DrmModeAtomic`, `DrmEvent`/`DrmEventVblank`; `DRM_CLIENT_CAP_*`, `DRM_MODE_ATOMIC_*`, `DRM_MODE_PROP_*`, `DRM_MODE_OBJECT_*`, `DRM_EVENT_*` |
| `src/drm/mock.rs` | `MockDrm`: modo 1024x768@60, tablas de handles/fbs, scanout, contadores y helpers de host |
| `src/drm/mock/device.rs` | Implementación de `DrmDevice` para `MockDrm` con validación de SETCRTC, flip, `ADDFB2` XRGB8888/ARGB8888, `DRM_CAP_PRIME=0` y errores errno |
| `src/drm/uapi/tests.rs` y `src/drm/mock/tests.rs` | Layout ABI, números ioctl y comportamiento del mock |
| `src/input.rs` | `InputEvent`, `EventType`, `key`, `Modifiers`, `EventQueue` (256), `EventRecord`, `ascii`, `key_action` |
| `src/compositor/mod.rs` | `Color`, `Surface`, `Window`, `WindowStyle`, `Compositor`, reexports de widgets y `draw_text` |
| `src/compositor/surface.rs` | `Surface`: píxeles, `fill_rect`, `blit` opaco, `resize`, `copy_to_stride` |
| `src/compositor/window.rs` | `Window`, `WindowStyle`, `client_rect`, constantes de borde/título |
| `src/compositor/text_draw.rs` | `draw_text`/`draw_text_unwrapped` con fg/bg, wrap y clip |
| `src/compositor/terminal.rs` | `Terminal`: grid ASCII, scrollback acotado, CR/LF/BS/TAB, prompt y cursor |
| `src/compositor/editor.rs` | `Editor`: líneas, inserción, borrado, newline, flechas y render |
| `src/compositor/monitor.rs` | `Monitor`: líneas de contador acotadas y render |
| `src/compositor/tests.rs` | Tests de z-order, clipping, move/resize, damage y decoraciones |
| `tests/text_renderer.rs` | Fuente, controles, ANSI, secuencias partidas, topes de geometría |
| `tests/fb_surface.rs` | Glifos con padding y ambos formatos, cursor, scroll de banda, rechazos |
| `tests/input_queue.rs` | Capacidad/overflow, lotes SYN, modifiers, `who`/timestamp y keymap ASCII/flechas |
| `tests/compositor.rs` | Pantalla→dumb con pitch, widgets en surfaces, damage y determinismo |
| `README.md` | Índice del repositorio y enlaces a `docs/` |
| `docs/README.md` | Índice y estado |
| `docs/tecnica.md` | Índice de la documentación técnica: tabla de páginas y regla de lectura |
| `docs/tecnica/` | Páginas por tema: modelo/framebuffer, DRM/KMS, entrada, compositor/damage, texto y rendimiento/tests/límites |
| `docs/estructura.md` | Este mapa |

## Mapa de módulos

```text
lib
├── framebuffer   -> (sin dependencias internas)
├── font          -> (sin dependencias internas)
├── text          -> font, framebuffer (GfxError)
├── fb_surface    -> framebuffer, font, text (ConsoleSurface)
├── rect          -> (sin dependencias internas)
├── damage        -> rect
├── compositor    -> rect, damage, font (sin drm, text ni fb_surface)
├── drm           -> ioctls/uapi/mock (core, alloc; sin otros módulos)
└── input         -> (sin dependencias internas)
```

Reglas:

- `rect` y `damage` son la base del compositor; no deben depender de
  `framebuffer`, `drm`, `font`, `text` ni `input`.
- `compositor` no debe importar `drm`; el backend presenta el buffer y el daño.
  Sus widgets usan la tabla `font` y su propia `Surface`, no `fb_surface`.
- `text` no debe importar `fb_surface`, `drm` ni `compositor`: solo conoce el
  trait `ConsoleSurface` y `GfxError`.
- `fb_surface` no debe importar `drm` ni `compositor`; es un adaptador entre
  `TextGrid` y `Framebuffer`.
- `font` no debe importar nada: es una tabla `const` con funciones de índice.
- `lib.rs` solo declara y reexporta; `PageFlip` y `DrmError` se pueden importar
  desde `kernel_gfx::drm` aunque no estén en la raíz.

## Dónde añadir código nuevo

### Un primitivo gráfico nuevo (blend, gradiente, cursor, texto)

1. Crea `src/<dominio>.rs` con tipos y funciones puras; usa `Rect` y buffers del
   llamador.
2. Declara `mod <dominio>;` y reexporta solo la API pública en `lib.rs`.
3. Añade tests de host con casos límite (bordes, buffers pequeños, overflow).
4. Si el archivo supera 600 líneas, pártelo en una carpeta con `mod.rs` y
   submódulos por responsabilidad.

### Un cambio en fuente o texto

- La tabla vive en `src/font.rs`; si se cambia la fuente, actualiza `NOTICE`,
  [`docs/tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.1 y
  el SHA-256 de procedencia.
- Los controles y el parser ANSI viven en `src/text.rs`; mantén el estado del
  parser entre bytes y añade tests de secuencias partidas.
- El dibujo de glifos/cursor/scroll vive en `src/fb_surface.rs`; no mezcles
  estado lógico (`TextGrid`) con píxeles (`FbSurface`).

### Un tipo o contrato DRM nuevo

- Si es un struct `repr(C)` de la uAPI, añádelo a `src/drm/uapi.rs` con su
  comentario de cabecera Linux, constante de tamaño y tests de `size_of` /
  `offset_of!`.
- Si es un número ioctl, añádelo a `src/drm/ioctl.rs`, calcula el tamaño con
  `size_of` y añade su valor conocido a los tests.
- Si es un tipo de alto nivel o un método de `DrmDevice`, añádelo a
  `src/drm.rs`; mantén un default `ENOTTY` para no romper implementaciones.
- La lógica del mock va en `src/drm/mock.rs` (estado/helpers) y
  `src/drm/mock/device.rs` (impl); los tests, en `src/drm/mock/tests.rs`.
- El ioctl real, el mapping y la gestión de memoria del dispositivo van en
  `kernel-drivers`/`kernel`, no aquí.

### Un driver (virtio-gpu, GOP, KMS real)

- El driver vive en `kernel-drivers` (o en `kernel` si es el backend de
  presentación) e implementa `DrmDevice` o consume `Framebuffer`.
- En este repo solo se define el contrato y, si hace falta, un mock de test.
  `MockDrm` es el ejemplo vigente: un CRTC/encoder/connector, dumb buffers y
  scanout síncrono; no es un driver.
- No añadas MMIO, PCI, DMA ni interrupciones a `kernel-gfx`.

### Un backend de presentación, de entrada o consola

- Define el trait/contrato en `kernel-gfx` si es genérico y puro.
- La implementación que toca hardware o hace ioctls va fuera del crate.
- Para la consola GOP, el glue (mapear el framebuffer, crear el `static`
  `TextGrid`, alimentar bytes desde el teclado y presentar) va en
  `kernel-boot`/`kernel`; aquí solo viven `FbSurface` y `TextGrid`.
- `InputEvent` es el formato de intercambio; el origen real (virtio-input, USB
  HID) no pertenece a este repo.

### Una feature del compositor (alpha, cursor, daño parcial, widget)

- El compositor ya está dividido en `src/compositor/`: `mod.rs` (z-order,
  foco, damage y render), `surface.rs`, `window.rs`, `text_draw.rs` y un archivo
  por widget (`terminal.rs`, `editor.rs`, `monitor.rs`).
- Mantén el damage como dato de salida y añade tests que comparen píxeles y
  rectángulos dañados. No añadas una limpieza de pantalla completa.
- No mezcles presentación (dumb buffer, page flip) con composición; el enganche
  es `screen()` + `copy_screen_to(stride)`.
- Si un widget nuevo crece, ponlo en su propio archivo y reexpórtalo desde
  `mod.rs`; no superes 600 líneas.

## Dónde van los tests

- **Unitarios**: en cada archivo, `#[cfg(test)] mod tests`; 81 tests actuales
  (29 en `compositor/`; `drm` suma 36 entre `drm.rs`, `uapi/tests.rs`,
  `ioctl.rs` y `mock/tests.rs`).
- **Integración de host**: en `tests/`; 25 tests actuales
  (`text_renderer.rs`, `fb_surface.rs`, `input_queue.rs` y `compositor.rs`).
  Pueden usar `std`, pero no `unsafe` ni crates externos. Total de host: 106.
- **Layout ABI**: en `drm/uapi/tests.rs`, `drm/ioctl.rs` e `input.rs` con
  `size_of`/`offset_of!` y números conocidos de x86_64 Linux; la cola y el
  keymap se cubren en `tests/input_queue.rs`.
- **E2E**: screenshot, input inyectado y comparación de píxeles en
  `kernel-tests`/`xtask` (fuera de este repo).
- **Benchmarks**: no hay; si se añaden, en `benches/` o en la infraestructura
  del workspace, no en `src/` de producción.

## Qué no debe entrar

- MMIO, PCI, DMA, interrupciones, ioctls o acceso a hardware.
- Drivers reales (virtio-gpu, KMS, GOP mapping): `kernel-drivers`/`kernel`.
- Syscalls, procesos, scheduler o userland.
- Wayland/wlroots, protocolo de ventanas o libinput.
- Crates externos o dependencias del workspace sin justificación.
- `unsafe`: el crate aplica `#![forbid(unsafe_code)]`; no hay excepciones.
- Estado global mutable o asignación de frames del kernel.
- Parsing de fuentes en build/runtime o build scripts para generar la tabla.

## Límites y convenciones

- Límite blando de 600 líneas, duro de 800; dividir por responsabilidad.
- `#[repr(C)]` en structs que modelan uAPI (`Framebuffer`, `DumbBuffer`,
  `PageFlip`, `DrmMode*`, `InputEvent`, `Rect`); tests de tamaño/offset.
- Los punteros de la uAPI DRM son `u64` y no se dereferencian; el
  `copy_from_user`/`copy_to_user` vive en el glue del kernel.
- Píxeles de 32 bits en `Surface`; `Color = u32` y el backend define el formato.
- `Window` separa rectángulo exterior y surface cliente (`client_rect`); la
  decoración (borde 1 px + título 16 px) la pinta el compositor, no el cliente.
- `Compositor::render` limpia solo los rectángulos dañados y devuelve el
  `DamageList`; `copy_screen_to` usa stride en píxeles (`pitch / 4`).
- `TextGrid`: 8x16 por celda, `MAX_COLS = 512`, `MAX_ROWS = 64`, 32 KiB
  estáticos; sin `alloc`. No añadir `Vec` al grid.
- `FbSurface`: solo `bpp = 4` y `Rgb`/`Bgr`; siempre `stride`, nunca
  `width * 4` como stride; no escribir padding.
- Documentación en español; identificadores y comentarios técnicos en inglés.
- Sin `unwrap`/`expect`/`todo!`/`unimplemented!` fuera de tests.
