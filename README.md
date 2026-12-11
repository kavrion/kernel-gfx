# kernel-gfx

Gráficos de kernel: framebuffer GOP, uAPI DRM/KMS mínima, entrada evdev,
compositor software y renderizador de texto puro para la futura consola de
framebuffer. Sin aceleración real en v1 y sin acceso a hardware: opera sobre
descriptores y buffers del llamador.

## Propósito

Proveer la ruta de píxeles y eventos sin depender de un compositor externo:
geometría de framebuffer, rectángulos, damage tracking, vocabulario DRM/KMS con
un dispositivo mock probable en host, eventos de entrada, composición software
y texto (fuente 8x16, grid con subconjunto ANSI y blitting sobre framebuffer).

El crate es `no_std` (con `alloc` fuera de tests cuando lo necesita el
compositor), no usa crates externos y aplica `#![forbid(unsafe_code)]`.

## Módulos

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

## Uso rápido (host)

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

## Compositor software y ventanas (F4.3 core)

`Compositor` compone en una `Surface` de pantalla propia (`Vec<u32>`), sin tocar
framebuffer ni DRM. La API mínima para un compositor de userland es:

```rust
use kernel_gfx::compositor::{Compositor, Terminal, Window};
use kernel_gfx::drm::dumb_pitch;
use kernel_gfx::Rect;

let mut screen = Compositor::with_background(1024, 768, 0x0010_1018);
let mut shell = Terminal::with_prompt(60, 20, "$ ");
shell.feed(b"hola\r\n");

let mut window = Window::with_title(1, Rect::new(40, 40, 520, 360), "terminal");
shell.render(&mut window.surface, 0x00e8_e8e8, 0x0000_0000, 0x00ff_8030);
screen.add_window(window);
screen.focus_window(1);

let damage = screen.render();          // solo rectángulos sucios
let pitch = dumb_pitch(1024).unwrap(); // pitch en bytes
let stride = (pitch / 4) as usize;     // píxeles por fila en el dumb
let mut dumb = vec![0u32; (768 - 1) * stride + 1024];
screen.copy_screen_to(&mut dumb, stride);
```

Operaciones de ventana: `add_window`, `remove_window`, `window`,
`window_mut`, `move_window`, `resize_window`, `raise_window`, `focus_window`,
`clear_focus`, `set_visible`, `window_at`, `damage_window`,
`damage_window_rect` (coordenadas de cliente), `damage_screen` y
`set_background`. La lista `windows()` va de abajo a arriba; `raise_window`
mueve al final. `focus_window` solo cambia el resaltado (no reordena); el
llamador decide si enfocar también eleva.

`Compositor::render` toma el `DamageTracker`, limpia **solo** los rectángulos
sucios, repinta todas las ventanas visibles recortadas a cada rectángulo y
devuelve el `DamageList` de ese frame. Una segunda llamada sin mutaciones
devuelve una lista vacía. `compose(&mut [u32])` se conserva como envoltorio
heredado; `render_to_surface` copia el resultado a otra `Surface` y
`copy_screen_to(dst, stride_pixels)` es el enganche para el dumb buffer.

Decoración: `WindowStyle::DEFAULT` usa borde de 1 px y barra de título de 16 px
(una fila 8x16); `WindowStyle::BARE` no decora. El área cliente es
`client_rect()` y `window.surface` tiene exactamente ese tamaño. `Window::new`
crea una ventana decorada con título vacío; `Window::bare` crea una ventana sin
decoración; `Window::with_title` acepta un título. El foco cambia el color del
borde, del fondo de la barra y del texto; no hay sombras ni transparencias.

`draw_text`/`draw_text_unwrapped` dibujan texto 8x16 con fg/bg, recorte y wrap
opcional usando la fuente embebida. Los widgets incluidos son:

- `Terminal`: grid ASCII con scrollback acotado (`DEFAULT_SCROLLBACK_LINES =
  128`), CR/LF/backspace/TAB, wrap diferido, cursor visible y prompt opcional;
  `feed`/`feed_str`/`put_byte` reciben bytes y `render` dibuja en la surface de
  la ventana.
- `Editor`: varias líneas, `insert_byte`/`insert_str`/`insert_newline`,
  `delete`/`backspace`, cursores `left`/`right`/`up`/`down`/`home`/`end` y
  `render`.
- `Monitor`: lista acotada de líneas de contador (`cpu`, `mem`, `uptime`...)
  que el llamador formatea; no lee relojes ni contadores del kernel.

El crate no conecta entrada ni DRM: el glue de userland lee evdev, traduce a
bytes/acciones, llama a los widgets, marca damage y presenta.

## Presentación en userland (F4.3 → DRM)

Ruta implementada por `repos/kernel-tests/userland/compositor.rs` sin cambios
en este crate:

1. Crear el `Compositor` con la geometría del modo (`KmsMode`).
2. Crear un dumb buffer XRGB8888 (`CREATE_DUMB`), mapearlo (`MAP_DUMB` + mmap)
   y registrar el fb (`ADDFB2`).
3. Configurar el CRTC con `SETCRTC` la primera vez.
4. En cada frame, alimentar la entrada (`EventQueue`/`key_action`), actualizar
   los widgets y llamar a `Compositor::render`.
5. Copiar `screen()` al dumb con `copy_screen_to(dumb_pixels, pitch / 4)`;
   respetar el pitch evita escribir el padding.
6. `PAGE_FLIP` síncrono (o `SETCRTC` si el backend no soporta flip) y repetir.
   El flip asíncrono con eventos y el vsync real quedan fuera de F4.3.

El compositor no conoce `drm.rs`: recibe píxeles y devuelve `DamageList`; el
backend decide qué rectángulos copiar y cómo presentar.

## DRM/KMS uAPI mínima (F4.1 M3)

La uAPI se define para x86_64 Linux: números `_IOC` con dirección, tipo `'d'`,
número y tamaño, más structs `repr(C)` con tests de `size_of`/`offset_of!`.
Los punteros de usuario se modelan como `u64`; este crate nunca los dereferencia.

| Grupo | ioctls | Estado |
|---|---|---|
| Identidad | `VERSION`, `GET_CAP`, `GET_MAGIC`, `AUTH_MAGIC`, `SET_MASTER`, `DROP_MASTER` | Implementado; master es no-op root-only |
| Recursos | `MODE_GETRESOURCES`, `MODE_GETCRTC`, `MODE_GETENCODER`, `MODE_GETCONNECTOR` | Implementado con arrays de dos llamadas |
| Framebuffers | `MODE_GETFB`, `MODE_ADDFB`, `MODE_GETFB2`, `MODE_ADDFB2`, `MODE_RMFB` | Solo XRGB8888 de 32 bpp |
| Dumb | `MODE_CREATE_DUMB`, `MODE_MAP_DUMB`, `MODE_DESTROY_DUMB` | Pitch alineado a 64; 4096x4096 máximo |
| Presentación | `MODE_SETCRTC`, `MODE_PAGE_FLIP`, `WAIT_VBLANK` | SETCRTC validado; flip síncrono; vblank es stub inmediato |

Límites del dispositivo mock:

- Tamaño máximo 4096x4096 y pitch máximo 16384 bytes (4096 píxeles x 4).
- Pitch calculado como `align_up(width * 4, 64)`.
- Presupuesto total de dumb buffers de 64 MiB, 64 handles y 64 framebuffers.
- Formato único `DRM_FORMAT_XRGB8888`; `ADDFB` legacy acepta `bpp = 32` y
  `depth = 24` o `32`.
- `SETCRTC` exige CRTC/connector/fb existentes, modo del connector, `x = y = 0`
  y dimensiones del fb iguales al modo. `fb_id = 0` desactiva el CRTC.
- `PAGE_FLIP` solo acepta `flags = 0` y CRTC activo; no hay eventos de flip.
- `WAIT_VBLANK` devuelve de inmediato la secuencia actual y no duerme.
- Los handles empiezan en 1, son opacos y se validan en cada operación.

Los errores tipados `DrmError` se corresponden con errno: `EINVAL` (22),
`ENOENT` (2), `ENOSPC` (28), `ENOMEM` (12), `EBUSY` (16) y `ENOTTY` (25).
`DESTROY_DUMB` devuelve `EBUSY` si el handle está mapeado o en un fb;
`RMFB` devuelve `EBUSY` si el fb está en scanout.

`MockDrm` mantiene una tabla de handles, una tabla de framebuffers, el estado de
scanout, un contador `page_flip_fence`, una secuencia de vblank y un modo
1024x768@60 con un CRTC, un encoder y un connector virtual. Expone helpers de
host (`dumb_bytes`, `map_count`, `unmap_dumb`) que no forman parte de la uAPI.

## Rutas libdrm habilitadas

El subconjunto cubre el camino de scanout con dumb buffers usado por clientes
sencillos tipo `kmscube`/`modedb` (`modetest`) en su primera configuración:

1. `drmGetVersion`, `drmGetCap` y `drmSetMaster`/`drmDropMaster`.
2. `drmModeGetResources`, `drmModeGetConnector` y la elección de modo.
3. `drmModeCreateDumbBuffer`, `drmModeMapDumbBuffer` y el `mmap` del offset.
4. `drmModeAddFB` (legacy) o `drmModeAddFB2` con XRGB8888.
5. `drmModeSetCrtc` para activar el modo.
6. `drmModePageFlip` síncrono (sin `DRM_MODE_PAGE_FLIP_EVENT`).
7. `drmModeRmFB` y `drmModeDestroyDumbBuffer` al cerrar.

Lo que **no** se habilita:

- GBM, EGL, Mesa, render node (`renderD128`) y PRIME/dma-buf.
- Atomic/KMS planes, cursor plane, propiedades, leases operativas y syncobj.
- Page-flip asíncrono o con evento; un cliente que espere el evento de flip debe
  caer a `SETCRTC` o desactivar esa ruta.
- `GEM_CLOSE`/`GEM_FLINK`/`GEM_OPEN` y `SET_CLIENT_CAP`; se declaran para
  libdrm pero responden `ENOTTY`.
- Modos entrelazados, YUV, formatos exóticos o múltiples planos.

Por tanto, `kmscube` puede usar su asignación de dumb buffers, `drmModeAddFB` y
su modeset inicial; su bucle de page flip con evento no está cubierto. La
presentación síncrona es el contrato del compositor propio de F4.

## Integración prevista con `/dev/dri/card0`

El crate es puro; el glue vive en `kernel`/`kernel-drivers` y debe:

1. Registrar un dispositivo char `226:0` (`/dev/dri/card0`) accesible solo a
   root. No se crea `renderD128`.
2. Despachar ioctls comprobando `drm::is_supported(request)`; un request
   desconocido o no soportado se responde con `DrmError::NotSupported`
   (`ENOTTY`).
3. Hacer `copy_from_user` del struct `repr(C)` completo, validar tamaños y
   punteros, convertirlo a los tipos de alto nivel y llamar al `DrmDevice`
   (inicialmente `MockDrm`, luego virtio-gpu).
4. Copiar las salidas con `copy_to_user`; para `GETRESOURCES`/`GETCONNECTOR`
   implementar el patrón de dos llamadas: primero counts con arrays nulos,
   después arrays del usuario con capacidad y counts reales.
5. Implementar `MAP_DUMB` como búsqueda del handle y creación de una VMA
   `MAP_SHARED`, RW y NX sobre el buffer DMA del kernel, nunca sobre páginas de
   usuario arbitrarias. En x86/QEMU la coherencia es de hardware;
   `sync_for_device`/`sync_for_cpu` quedan como no-op y punto de extensión.
6. Actualizar el scanout en `SETCRTC`/`PAGE_FLIP` y presentar de forma
   síncrona. No hay eventos DRM ni cola de flips pendientes.
7. Aplicar la comprobación de root/CAP_SYS_ADMIN para `SET_MASTER` antes de
   llamar al dispositivo; el mock solo mantiene el flag.
8. Mantener el fallback: si no hay virtio-gpu o el probe falla, no se crea
   `card0` y la consola GOP sigue siendo la salida de arranque.

## Límites del renderizador

- `TextGrid`: `MAX_COLS = 512`, `MAX_ROWS = 64`, 32 KiB de celdas estáticas
  (`u8` por celda); sin asignación dinámica. Pensado para vivir en un `static`.
- Celda de 8x16 píxeles; el grid almacena bytes, no UTF-8.
- ASCII imprimible 0x20..=0x7E; cualquier otro byte imprimible (0x7F..=0xFF) se
  guarda como `?` y usa el glifo de respaldo.
- ANSI: `ESC[2J`, `ESC[H`/`ESC[f`, `ESC[r;cH` (1-based, clamp), `ESC[K`
  (`0K`, `1K`, `2K`); SGR `m` y secuencias desconocidas se consumen. El parser
  conserva estado entre escrituras partidas.
- Wrap diferido en la última columna, scroll de una línea al llegar al fondo,
  TAB a paradas de 8 columnas y BS sin borrar.
- `FbSurface::scroll_up` copia solo la banda visible con `copy_within`;
  respeta `stride` y no toca padding ni filas fuera de la banda.
- No hay UTF-8, glyphs anchos, selección de fuente, escalado, parpadeo de
  cursor, regiones de scroll ni redibujado parcial de celdas todavía.

Límites del compositor (F4.3 core):

- Copia opaca únicamente: sin alpha, blend, blur, sombras ni shaders.
- Sin escalado ni rotación; cada ventana copia su surface 1:1 al área cliente.
- Sin backend DRM ni page flip dentro del compositor; `MockDrm`/`card0` y el
  glue de presentación viven fuera. El fixture F4.3
  (`repos/kernel-tests/userland/compositor.rs`) es el consumidor real: compone
  640x400, copia con `pitch / 4` y presenta con `ADDFB2`/`SETCRTC`/`PAGE_FLIP`.
- Sin plumbing de entrada: no hay lectura evdev, repetición de teclas ni foco
  automático; el llamador alimenta bytes o acciones.
- Sin cursor de puntero, arrastre, redimensionado interactivo ni protocolo de
  ventanas; las operaciones son llamadas explícitas.
- Fuente 8x16 ASCII y título de una línea; sin UTF-8, iconos ni decoración
  dibujada por el cliente.
- El daño se coalesce a 16 rectángulos; si se llena, el último se une con el
  nuevo y puede crecer hasta la pantalla completa.
- `Terminal` conserva hasta `scrollback_limit` líneas (128 por defecto) y
  `Monitor` 8 líneas por defecto; ambos son acotados y usan `alloc`.

Límites DRM actuales:

- No hay ioctl dispatch real, VMA de dispositivo, MMIO, PCI, DMA ni IRQ en este
  crate.
- No hay driver virtio-gpu ni backend de presentación real.
- `MockDrm` no modela refcounts de mmap: `DESTROY_DUMB` falla con `EBUSY`
  mientras haya mappings; el `munmap` real debe liberar la referencia.
- Sin GBM, atomic, planos, cursor, PRIME/dma-buf, syncobj ni leases.
- Sin eventos de page flip ni vsync real; `WAIT_VBLANK` no espera.

## Dependencias

Ninguna. `kernel-gfx` no depende de `kernel-abi` ni `kernel-core`; los errores
del dominio son `GfxError`, `DrmError` y `GridError`. No usa crates externos.
La fuente Terminus embebida es la única pieza con licencia distinta
(OFL-1.1); ver `NOTICE` y `docs/tecnica.md`.

`kernel` lo reexporta como `kernel::gfx`. La integración con MMIO, PCI,
virtio-gpu, ioctls DRM y el mapeo real del framebuffer pertenece a
`kernel-drivers`/`kernel`, no a este crate.

## Estado

F4.0 (texto): renderizador de texto puro implementado y testeado en host.
F4.1 M3 (DRM/KMS): vocabulario uAPI x86_64 y `MockDrm` implementados y
testeados en host. F4.2 core (entrada): cola evdev acotada, batching por
`SYN_REPORT`, modifiers, keymap US y tests de host. F4.3 core (compositor):
ventanas decoradas con z-order, damage parcial, `Terminal`, `Editor`, `Monitor`,
`draw_text` y copia al dumb buffer probados en host. Total: 78 tests unitarios +
25 de integración = 103 tests. Es un crate puro, sin I/O ni aceleración.

Implementado:

- `Framebuffer` con `is_valid`, `required_size`, `pixel_offset`, `put_pixel`
  para 3/4 bytes por píxel y `clear`; `PixelFormat::pack_rgb` para Rgb/Bgr;
- `font`: Terminus Regular 8x16 para ASCII 0x20..=0x7E, tabla `const` extraída
  una vez (sin build script ni parsing en runtime) y fallback `?`;
- `TextGrid`: celdas estáticas, CR/LF/BS/TAB, wrap diferido, scroll, cursor y
  subconjunto ANSI con estado de parser persistente;
- `ConsoleSurface` y `FbSurface`: blitting de glifos con palabras fg/bg,
  subrayado de cursor, borrado de celda y scroll de banda stride-aware;
- `Rect` con `intersect`, `union`, `contains` y `area`;
- `DamageTracker`/`DamageList` con merge de intersecciones y tope de 16
  rectángulos;
- `drm`: números ioctl x86_64, structs `repr(C)` de versión/auth/caps,
  recursos, framebuffers, dumb, page flip, vblank y leases; `DrmDevice` y
  `MockDrm` con pitch a 64, tablas de handles/fbs, SETCRTC, flip síncrono y
  errores tipados;
- `InputEvent`, `EventType`, subconjunto de key codes y `Modifiers`;
- `EventQueue` acotada (256), `EventRecord` con `who`, `push`/`pop`/`read` por
  lotes, overflow con `SYN_DROPPED` sintético y tracking de Shift/Ctrl/Alt/Caps;
- `ascii` y `key_action`: keymap US para letras/dígitos/símbolos, Enter,
  Backspace, Tab, Escape, flechas y edición;
- `Compositor` con `Surface` de pantalla, ventanas decoradas, z-order,
  raise/focus/visibilidad, move/resize, damage por ventana y por pantalla y
  `render` que solo redibuja rectángulos sucios;
- `WindowStyle` (borde de 1 px y barra de título de 16 px) con resaltado de
  foco, `client_rect` y surfaces de cliente redimensionables;
- `draw_text`/`draw_text_unwrapped` con fg/bg, wrap y recorte;
- `Terminal` con scrollback acotado, CR/LF/BS/TAB, wrap, cursor y prompt;
- `Editor` multilínea con inserción, borrado, newline y cursores;
- `Monitor` de líneas de contador y `copy_screen_to` con stride para el dumb.

Placeholders o pendiente:

- glue de consola en `kernel-boot`/`kernel`: tomar el `Framebuffer` GOP, mapear
  el buffer, crear `TextGrid` en un `static` y llamar a `render`;
- glue de `card0`: registro char, dispatch ioctl, `copy_from_user`/`to_user`,
  VMA y permisos root;
- driver virtio-gpu 2D, DMA con liberación y presentación real;
- eventos de page flip y vsync;
- backend real de entrada (virtio-input/USB HID): el protocolo está en
  `kernel-drivers::virtio_input`, pero faltan el glue de colas/DMA, el char
  `/dev/input/event0` (`read` de 24 B, `poll`, `EVIOCGNAME`, `EVIOCGBIT`) y
  libinput (userland);
- Wayland/wlroots o protocolo propio;
- render con Mesa llvmpipe.

Límites de entrada (F4.2 core): no hay semántica de dispositivos relativos o
absolutos, ni LEDs, ni temporizadores de repetición, ni capa evdev de ioctls.
La cola y el keymap son puros; el timer de repeat, el registro del char device y
`copy_to_user` pertenecen al kernel. El detalle del glue exacto está en
[`docs/tecnica.md`](docs/tecnica.md) §7.5.

`Compositor::render` limpia solo los rectángulos dañados y repinta las ventanas
recortadas a cada uno; el backend recibe esa lista y decide qué copiar. El
`compose(&mut [u32])` heredado sigue copiando la pantalla completa al slice.
`TextGrid::render` redibuja todo el grid; el scroll de banda de `FbSurface` ya
evita reescribir la pantalla completa. No hay alpha, escalado, cursor de
puntero ni vsync; el compositor no lee entrada ni presenta.

## Build y tests

Desde la raíz del workspace:

```bash
source scripts/env.sh
cargo test -p kernel-gfx --offline
cargo clippy -p kernel-gfx --all-targets --offline -- -D warnings
```

Los tests unitarios viven en cada módulo; los de integración, en `tests/`
(`text_renderer.rs`, `fb_surface.rs`, `input_queue.rs` y `compositor.rs`, con
`std` permitido). Los e2e de screenshot/input corresponden a
`kernel-tests`/`xtask`.

## Documentación

- [`docs/README.md`](docs/README.md): índice y estado.
- [`docs/tecnica.md`](docs/tecnica.md): modelo, framebuffer, damage, texto,
  ANSI, uAPI DRM, entrada, compositor, rendimiento y limitaciones.
- [`docs/estructura.md`](docs/estructura.md): árbol, responsabilidades y dónde
  añadir un primitivo, un tipo DRM o un backend.

## Licencia

Doble licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor <x@xscriptor.com>. Ver `LICENSE`, `LICENSE-GPL-3.0` y `COMMERCIAL.md`.

La tabla de glifos embebida deriva de Terminus Font, Copyright (C) 2020 Dimitar
Toshkov Zhekov, con Reserved Font Name "Terminus Font", bajo SIL Open Font
License 1.1. El texto completo de la OFL-1.1 y la procedencia (fichero fuente,
SHA-256, revisión y método de extracción) están en `NOTICE`; el resumen técnico,
en `docs/tecnica.md` §9.

## Workspace

Este repositorio forma parte del workspace de kernel. Los crates cruzan a otros
repos con dependencias `path` hermanas (`../kernel-*`); para construir hay que
tener el workspace completo.
