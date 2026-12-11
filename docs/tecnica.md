# kernel-gfx — documentación técnica

**Versión:** 0.5 · **Estado:** primitivas F4, renderizador de texto F4.0,
uAPI DRM/KMS F4.1 M3, entrada F4.2 y compositor software F4.3 core
implementados y testeados en host

## 1. Propósito

Proveer la ruta de píxeles y eventos de kernel sin depender de un compositor
externo: descriptor de framebuffer, DRM/KMS mínimo, entrada, composición
software con damage tracking y una consola de texto pura (fuente 8x16, grid y
subconjunto ANSI) lista para un framebuffer GOP. No accede a hardware ni ejecuta
ioctls; trabaja sobre descriptores y buffers del llamador.

## 2. Capa y dependencias

- Capa: servicios gráficos (F4).
- Depende de: **nada**. No hay `kernel-abi` ni `kernel-core` en
  `Cargo.toml`; los errores del dominio son `GfxError`, `DrmError` y
  `GridError`.
- Consumido por: `kernel`, que lo reexporta como `kernel::gfx`; el mapeo real
  del framebuffer y los drivers viven en `kernel-drivers`/`kernel`.
- `no_std` + `alloc` fuera de tests. El renderizador de texto no asigna.
- `lib.rs` declara `#![forbid(unsafe_code)]`: el crate no puede contener
  `unsafe` ni siquiera por accidente. Los tests de host pueden usar `std`, pero
  tampoco usan `unsafe`.

No añadir `kernel-abi`/`kernel-core` sin una necesidad real: el aislamiento
actual permite testear el crate solo y evita acoplar tipos de pantalla al TCB.

## 3. Modelo

```text
Framebuffer (GOP/DRM)          Surface (CPU)
        │                         │
        │                    Compositor ── DamageList → backend
        │
        └── FbSurface (ConsoleSurface) ← TextGrid (bytes + ANSI)
                    │
              palabras fg/bg, cursor, scroll de banda
```

- `Framebuffer` describe geometría y escribe en un `&mut [u8]`.
- `FbSurface` envuelve `Framebuffer` + buffer y expone operaciones de celda.
- `TextGrid` guarda bytes y estado de cursor/parser; no sabe dibujar.
- `ConsoleSurface` es el trait que conecta ambos y permite dobles de test.
- `Surface` es un `Vec<u32>` de píxeles CPU para el compositor.
- `Compositor` posee la `Surface` de pantalla y ventanas decoradas; `render`
  devuelve `DamageList` y `copy_screen_to` respeta el pitch del dumb buffer.
- `Terminal`, `Editor` y `Monitor` dibujan en surfaces de cliente con
  `draw_text`; no leen entrada ni contadores por sí mismos.
- El backend (driver/KMS) consume los buffers; este crate no presenta nada.

## 4. Framebuffer y rectángulos

`Framebuffer` es `repr(C)` con `width`, `height`, `stride` (bytes por línea),
`bpp`, `format` y `size` (bytes). `is_valid()` exige dimensiones no nulas,
`stride >= width * bpp` y `required_size() <= size`; no valida que `bpp` sea 3 o
4 (eso lo decide `put_pixel`).

- `pixel_offset(x, y)` comprueba bounds y overflow y devuelve el offset o
  `None`.
- `put_pixel` exige `buf.len() >= self.size`, acepta `bpp` 3 o 4 y escribe el
  color en little-endian.
- `PixelFormat::pack_rgb(r, g, b)` empaqueta canales de 8 bits en una palabra
  little-endian: `Rgb` produce los bytes `R, G, B, 0`; `Bgr` produce
  `B, G, R, 0`; `BitMask`/`Unknown` devuelven `None`.
- `clear` recorre todos los píxeles y llama a `put_pixel`; no usa un `fill`
  directo.
- Errores: `OutOfBounds`, `BufferTooSmall`, `UnsupportedFormat`.

`Rect` usa coordenadas `i32` (pueden ser negativas durante el recorte) y tamaño
`u32`; `right()`/`bottom()` calculan en `i64` para evitar overflow.
`intersect` devuelve `None` si no hay solape; `union` devuelve el rectángulo
mínimo que contiene ambos; `contains` usa semántica `[x, right) × [y, bottom)`.

## 5. Damage tracking

`DamageTracker` acumula hasta `MAX_DAMAGE_RECTS = 16` rectángulos:

- ignora rectángulos vacíos;
- fusiona el nuevo rectángulo con todos los que intersectan, repitiendo hasta
  que no queden intersecciones;
- si está lleno, fusiona el nuevo daño con el último rectángulo;
- `take()` devuelve un `DamageList` y resetea el tracker.

`DamageList` ofrece `len`, `is_empty`, `iter` y `bounding_box`. El compositor
usa el daño para recortar el redibujado (`render` limpia y repinta solo esos
rectángulos); `compose` es un envoltorio heredado que además copia la pantalla
completa al slice del llamador.

## 6. DRM/KMS

### 6.1 Alcance y ubicación

La uAPI se implementa para x86_64 Linux en `src/drm/`:

- `ioctl.rs`: codificación `_IOC` (dirección, tipo `'d'`, número y tamaño) y
  números de request.
- `uapi.rs`: structs `repr(C)` con el mismo orden, padding y tamaño que
  `include/uapi/drm/drm.h` y `drm_mode.h`.
- `mock.rs` + `mock/device.rs`: `MockDrm`, estado del dispositivo e
  implementación de `DrmDevice`.
- `drm.rs`: errores, versión del driver, límites, tipos de alto nivel y trait.

Los punteros de usuario son `u64`; este crate no los dereferencia. El
`copy_from_user`/`copy_to_user`, el registro del char device y la VMA viven en
`kernel`/`kernel-drivers`.

### 6.2 Contrato ioctl x86_64

| ioctl | Número | Struct | Tamaño |
|---|---|---|---:|
| `VERSION` | `0xc0406400` | `DrmVersion` | 64 |
| `GET_MAGIC` / `AUTH_MAGIC` | `0x80046402` / `0x40046411` | `DrmAuth` | 4 |
| `GET_CAP` | `0xc010640c` | `DrmGetCap` | 16 |
| `SET_MASTER` / `DROP_MASTER` | `0x0000641e` / `0x0000641f` | ninguno | 0 |
| `MODE_GETRESOURCES` | `0xc04064a0` | `DrmModeCardRes` | 64 |
| `MODE_GETCRTC` / `SETCRTC` | `0xc06864a1` / `0xc06864a2` | `DrmModeCrtc` | 104 |
| `MODE_GETENCODER` | `0xc01464a6` | `DrmModeGetEncoder` | 20 |
| `MODE_GETCONNECTOR` | `0xc05064a7` | `DrmModeGetConnector` | 80 |
| `MODE_GETFB` / `ADDFB` | `0xc01c64ad` / `0xc01c64ae` | `DrmModeFbCmd` | 28 |
| `MODE_RMFB` | `0xc00464af` | `u32` | 4 |
| `MODE_ADDFB2` / `GETFB2` | `0xc06864b8` / `0xc06864ce` | `DrmModeFbCmd2` | 104 |
| `MODE_CREATE_DUMB` | `0xc02064b2` | `DumbBuffer` | 32 |
| `MODE_MAP_DUMB` | `0xc01064b3` | `DrmModeMapDumb` | 16 |
| `MODE_DESTROY_DUMB` | `0xc00464b4` | `DrmModeDestroyDumb` | 4 |
| `MODE_PAGE_FLIP` | `0xc01864b0` | `DrmModeCrtcPageFlip` | 24 |
| `WAIT_VBLANK` | `0xc018643a` | `DrmWaitVblankRequest`/`Reply` | 16/24 |

`DrmModeModeInfo` mide 68 bytes y `DrmModeCrtcPageFlip` incluye el `reserved`
explícito en offset 12. `PageFlip` conserva la API original de cuatro campos;
el hueco de offset 12 es padding implícito, por lo que también mide 24 bytes.
Los structs de leases miden 24 (`create`), 16 (`list`), 16 (`get`) y 4
(`revoke`) y se declaran, pero responden `ENOTTY`.

Las direcciones se comprueban en tests: `GET_MAGIC` es `_IOR`, `AUTH_MAGIC` es
`_IOW`, `SET_MASTER`/`DROP_MASTER` son `_IO` y el resto de la tabla es `_IOWR`.
Cada constante se valida contra `size_of` de su struct, además de contra el
número conocido de las cabeceras Linux.

### 6.3 Límites y validación

- Dumb: `pitch = align_up(width * 4, 64)`, ancho/alto 1..=4096, pitch máximo
  16384, presupuesto total 64 MiB, 64 handles y 64 framebuffers.
- Formato único `DRM_FORMAT_XRGB8888` de 32 bpp; `ADDFB` legacy acepta
  `bpp = 32` y `depth = 24` o `32`.
- `ADDFB2` exige un solo plano, sin offsets, sin modificadores, `fb_id = 0` y
  pitch/dimensiones iguales al dumb buffer.
- `SETCRTC` exige CRTC/connector/fb válidos, modo del connector, `x = y = 0` y
  fb del tamaño del modo. `fb_id = 0` desactiva el CRTC.
- `RMFB` falla con `EBUSY` si el fb está en scanout; `DESTROY_DUMB` falla con
  `EBUSY` si el handle tiene mappings o está referenciado por un fb.
- `PAGE_FLIP` solo acepta `flags = 0` y un CRTC activo; el dispatcher debe
  exigir `reserved = 0` en el struct uAPI. El flip es síncrono y actualiza el
  estado de scanout.
- `WAIT_VBLANK` es un stub inmediato: acepta los tipos absoluto/relativo y
  devuelve la secuencia actual sin dormir. Los flags altos responden `ENOTTY`.

### 6.4 MockDrm

`MockDrm::new()` crea un dispositivo 1024x768@60 con un CRTC (id 1), un encoder
virtual (id 1) y un connector virtual conectado (id 1). Mantiene tablas
`Vec` de handles y framebuffers, el estado de scanout, un contador
`page_flip_fence` y una secuencia de vblank. `with_budget` permite reducir el
presupuesto en tests para provocar `ENOSPC` sin reservar 64 MiB.

Helpers de host, fuera de la uAPI: `dumb_bytes`/`dumb_bytes_mut`, `map_count`,
`unmap_dumb` (modelo de `munmap`), `scanout`, `page_flip_fence`,
`vblank_sequence`, `is_master`, `dumb_count`, `fb_count` y `max_total_bytes`.

Errores: `DrmError` es `repr(i32)` y expone `errno()`: `ENOENT`, `ENOMEM`,
`EBUSY`, `EINVAL`, `ENOTTY` y `ENOSPC`.

### 6.5 Integración con `/dev/dri/card0`

El glue pendiente en `kernel`/`kernel-drivers` debe registrar `226:0` solo para
root, validar `is_supported(request)`, copiar el struct completo, llamar al
`DrmDevice`, copiar la respuesta y devolver `errno`. `GETRESOURCES` y
`GETCONNECTOR` usan el patrón de dos llamadas. `MAP_DUMB` devuelve un offset que
la capa VMA traduce a una `MAP_SHARED` RW y NX sobre el buffer DMA del kernel;
en x86/QEMU la coherencia es de hardware y los hooks de sync son no-op.
Con ese glue queda cubierto el camino libdrm de `kmscube`/`modedb` para dumb
buffers, `AddFB`/`AddFB2`, `SetCrtc` y flip síncrono. No hay `renderD128`,
GBM, EGL, atomic, planos, eventos de flip ni PRIME/dma-buf.

## 7. Entrada

### 7.1 Tipos evdev

- `InputEvent` replica `struct input_event` (24 B, `type_` en offset 16,
  `sec`/`usec` en 0/8). `InputEvent::raw` acepta un `type_` sin validar;
  `InputEvent::new` usa `EventType`.
- `EventType`: `Syn`, `Key`, `Rel`, `Abs`, `Msc`, `Sw`, `Led`; `from_u16`
  devuelve `None` para tipos desconocidos.
- `key::*` es un subconjunto de códigos Linux (letras, dígitos, modificadores,
  flechas, función, edición); no están todos.
- `Modifiers` es un bitset (`SHIFT`, `CTRL`, `ALT`, `CAPS`) con `contains` y
  `union`. `modifier_for_key` mapea los códigos de Shift/Ctrl/Alt/Caps.
- `syn` y `key_state` fijan `SYN_REPORT`/`SYN_DROPPED` y
  `RELEASE`/`PRESS`/`REPEAT` sin números mágicos.

### 7.2 Cola acotada (`EventQueue`)

`EventQueue` tiene capacidad fija `EVENT_QUEUE_CAPACITY = 256` (sin `alloc`) y
almacena `EventRecord { who: u32, event: InputEvent }`. El campo `who` es el
identificador de la fuente (por ejemplo el índice del dispositivo) y se inyecta
con `EventQueue::with_who`, `set_who` o `push_with_who`; la marca de tiempo se
inyecta con `set_now` + `push_now`, `push_at(sec, usec, event)` o se conserva la
del `InputEvent`. Los tests de host usan esa inyección para comprobar que
`who`/timestamp sobreviven al `push`/`pop`.

Semántica:

- `push` encola y actualiza los modifiers en el mismo orden en que llegan los
  eventos; un `SYN_REPORT` cierra el lote (`batches()`).
- `pop` devuelve un registro.
- `read(&mut [EventRecord])` devuelve un lote completo: se detiene tras
  `SYN_REPORT`, tras `SYN_DROPPED` o al llenar el buffer. Si no hay `SYN`, los
  eventos disponibles se devuelven como lote parcial (`batch_complete = false`)
  y `pending_batch()` indica que no se cerró.
- Política de overflow: al llenarse la cola se descartan los eventos nuevos,
  `dropped()` los cuenta y el primer `pop`/`read` posterior entrega un
  `EV_SYN`/`SYN_DROPPED` sintético (con `who` y el reloj inyectado) antes de los
  registros antiguos, como exige el contrato evdev; los modifiers se limpian
  porque el estado ya no es fiable. Un `SYN_DROPPED` real también corta el
  `read`.
- Los modificadores se actualizan en `push`: Shift/Ctrl/Alt se activan con
  `PRESS` y se liberan con `RELEASE`; Caps Lock conmuta con `PRESS`; `REPEAT`
  no cambia el estado.

### 7.3 Keymap ASCII

`ascii(code, modifiers)` mapea un teclado US a un byte: letras con
Shift/Caps, dígitos y sus símbolos con Shift, `- = \ , . /`, espacio, Enter
(`\n`), Backspace (`0x08`), Tab (`\t`) y Escape (`0x1b`). `key_action` añade
`Left`/`Right`/`Up`/`Down`, `Home`/`End`, `PageUp`/`PageDown`,
`Insert`/`Delete` y envuelve `ascii` en `KeyAction::Ascii`. Ctrl/Alt no se
consumen aquí: el shell decide atajos.

### 7.4 Límites

- No hay semántica de dispositivos relativos/absolutos: `Rel`/`Abs` se pueden
  encolar, pero el compositor no mueve cursor ni procesa ejes.
- No hay LEDs (`EV_LED`), estado de locks ni cola de salida.
- No hay temporizadores de repetición: el driver solo transporta `REPEAT` si la
  feature `VIRTIO_INPUT_F_REPEAT` se negoció; el timer, si existe, es del
  kernel/userland.
- No hay capa evdev (`file_operations`, `unlocked_ioctl`, `poll_wait`,
  `copy_to_user`): este crate solo define la cola y el keymap.

### 7.5 Glue exacto en el kernel

El backend real vive fuera de `kernel-gfx`; el contrato mínimo es:

1. Registrar el dispositivo de entrada y crear `/dev/input/event0` (char
   major 13, minor 64; el input core de Linux lo crea al registrar).
2. `read(fd, buf, 24)` devuelve `struct input_event` de 24 B (este
   `InputEvent`), con tantos registros como quepan; `poll(fd, POLLIN)` despierta
   cuando hay un lote y `O_NONBLOCK` devuelve `EAGAIN` si no hay datos.
3. `ioctl` tipados: `EVIOCGNAME(256)` = `0x81004506` copia el nombre
   NUL-terminado, `EVIOCGBIT(0, 4)` = `0x80044520` devuelve los tipos soportados
   y `EVIOCGBIT(EV_KEY, 96)` = `0x80604521` el bitmap de teclas. La fórmula es
   `_IOC(_IOC_READ, 'E', nr, len)` con `nr = 0x06` para `EVIOCGNAME` y
   `nr = 0x20 + ev` para `EVIOCGBIT`; el glue debe validar `len`, copiar con
   `copy_to_user` y devolver `EINVAL`/`ENOTTY` como corresponda.
4. El driver virtio-input (`kernel-drivers::virtio_input`) entrega eventos por
   `EventSink`; el adaptador del kernel envuelve esta `EventQueue` en un newtype
   (las reglas de orphan impiden implementar el trait foráneo directamente),
   llama a `set_who` con el índice del dispositivo y a `set_now` con el reloj
   del kernel, y hace `push` de cada evento decodificado.

virtio-input y USB HID producen estos eventos; el backend real no está en este
crate y libinput es userland. El protocolo virtio-input, la negociación y el
polling viven en `kernel-drivers::virtio_input`.


## 8. Compositor (F4.3 core)

### 8.1 Modelo y API

`Compositor` posee una `Surface` de pantalla (`Vec<u32>`), un `Vec<Window>` en
orden de abajo a arriba, un `DamageTracker`, el id enfocado y el color de
fondo. No depende de `drm` ni de `fb_surface`: la entrada son bytes o acciones
del llamador y la salida es `screen()` más un `DamageList`.

API pública:

- estado: `new`, `with_background`, `width`, `height`, `screen`, `windows`,
  `focused`, `background`, `pending_damage`, `set_background`;
- ventanas: `add_window`, `remove_window`, `window`, `window_mut`, `move_window`,
  `resize_window`, `raise_window`, `focus_window`, `clear_focus`, `set_visible`,
  `window_at`;
- daño: `damage_window`, `damage_window_rect` (cliente), `damage_screen`;
- render: `render() -> DamageList`, `compose(&mut [u32])` heredado,
  `render_to_surface` y `copy_screen_to(dst, stride_pixels)`.

`windows()` va de abajo a arriba. `add_window` apila al final; `raise_window`
mueve al final; `focus_window` solo cambia el resaltado y no reordena (para
foco-al-elevar, `raise_window` y después `focus_window`). `resize_window`
rechaza dimensiones cero y conserva el solape de la surface cliente;
`move_window` y `resize_window` dañan el rectángulo viejo y el nuevo.

### 8.2 Damage, clipping y render
Cada mutación añade a `DamageTracker` el rectángulo afectado ya recortado a la
pantalla. `DamageTracker` ignora vacíos, fusiona intersecciones y mantiene como
máximo 16 rectángulos; si se llena, une el último con el nuevo (la unión puede
crecer hasta la pantalla completa). `Compositor::render`:

1. hace `take()` del tracker;
2. para cada rectángulo dañado, limpia **solo** ese rectángulo al fondo;
3. recorre todas las ventanas visibles de abajo a arriba y pinta cada una
   recortada a ese rectángulo;
4. devuelve la lista exacta del frame.

Un frame sin mutaciones devuelve una lista vacía y no escribe píxeles. Si las
ventanas dañadas no se solapan, el área repintada es la suma de sus
rectángulos, no `W × H`; si se solapan, el tracker las fusiona. El clipping se
aplica en la surface de destino y en el rectángulo de daño, así que una ventana
total o parcialmente fuera de pantalla solo pinta la parte visible.

La copia de la surface cliente es opaca y 1:1: no hay alpha, blend, escalado,
rotación, blur, sombras ni shaders. `Surface::blit` recorta origen/destino y
copia filas con `copy_from_slice`.

### 8.3 Ventanas y decoración
`Window` contiene `id`, `rect` (marco exterior), `surface` (área cliente),
`visible`, `title` y `style`. `WindowStyle` define el grosor de borde, la altura
de título, el fondo del cliente y los colores de borde, fondo de título y texto
para los estados normal y enfocado.

- `inner_rect()` descuenta el borde.
- `client_rect()` descuenta borde y barra de título; `window.surface` tiene
  exactamente ese tamaño.
- `Window::new` crea una ventana decorada con título vacío;
  `Window::with_title` añade título; `Window::bare` usa `WindowStyle::BARE`
  (sin borde ni título) y una surface del tamaño del rect.
- `Window::resize` reasigna la surface cliente conservando el solape;
  `set_title` cambia el texto.

Pintado de una ventana: se rellena el marco exterior con el color de borde (el
enfocado usa `border_focused`), se rellena el interior con el fondo de título,
se rellena y copia la surface cliente recortada, y se dibuja el título con
`draw_text_unwrapped` recortado a la barra. El foco cambia borde, título y
texto; no hay animación ni sombra.

### 8.4 Texto y widgets
`draw_text(target, x, y, clip, text, fg, bg)` dibuja con la fuente 8x16,
rellenando cada celda con foreground o background, y hace wrap al ancho del
clip. `draw_text_unwrapped` no hace wrap y corta al llegar al borde derecho.
Ambas funciones aceptan `\n`, `\r`, `\t` (parada de cuatro celdas), usan `?`
para bytes no ASCII y devuelven el número de celdas que intersecaron el clip.
El recorte es por píxel: un glifo parcialmente visible se dibuja recortado.

Widgets incluidos:

- `Terminal`: grid ASCII (`columns x rows`), scrollback acotado
  (`DEFAULT_SCROLLBACK_LINES = 128`, configurable), CR/LF/backspace/TAB,
  wrap diferido, cursor visible y prompt opcional. `feed`, `feed_str` y
  `put_byte` reciben entrada; `reset`/`clear_screen`/`clear_scrollback` limpian
  estado; `render(surface, fg, bg, cursor)` dibuja filas con `draw_text` y un
  bloque de cursor. El prompt se reescribe tras CR/LF.
- `Editor`: varias líneas con cursor `(row, column)`; `insert_byte`,
  `insert_char`, `insert_str`, `insert_newline`/`newline`, `delete`,
  `backspace`, `left`, `right`, `up`, `down`, `home`, `end`, `clear` y
  `render`. Al pasar de línea, la columna se recorta a la longitud; al borrar
  en el inicio de línea se une con la anterior.
- `Monitor`: lista acotada de líneas de texto (`DEFAULT_MONITOR_LINES = 8`)
  con `set_line`, `push_line`, `set_lines`, `line`, `clear` y `render`. El
  llamador formatea `cpu`, `mem`, `uptime`, etc.; el widget no lee relojes ni
  contadores del kernel.

Los tres widgets asignan con `alloc` y están acotados por su grid, capacidad o
la surface de destino. No conocen `drm`, `fb_surface` ni el teclado real.

### 8.5 Presentación en userland (screen → dumb → flip)

Ruta prevista para el futuro compositor de userland, sin código DRM en este
crate:

1. Crear `Compositor::new(width, height)` con la geometría de `KmsMode`.
2. Crear el dumb buffer XRGB8888 (`CREATE_DUMB`), mapearlo (`MAP_DUMB` + mmap) y
   registrar el framebuffer (`ADDFB2`).
3. Activar el modo con `SETCRTC`.
4. En cada frame: leer evdev (`EventQueue`/`key_action`), alimentar los widgets,
   marcar damage y llamar a `Compositor::render`.
5. Copiar `screen()` al dumb con `copy_screen_to(dumb_pixels, pitch / 4)`;
   `pitch` viene de `dumb_pitch(width)` y el padding no se escribe.
6. `PAGE_FLIP` síncrono (o `SETCRTC` si el backend no soporta flip). Los
   eventos de flip y el vsync real quedan fuera de F4.3.

Límites de esta fase: sin alpha/blur/shaders, sin input plumbing (el llamador
lee y traduce eventos), sin backend DRM dentro del compositor, sin cursor de
puntero ni redimensionado interactivo, sin escalado y sin fuentes más allá de
ASCII 8x16.

## 9. Renderizador de texto

El renderizador es puro: no hay I/O, asignación dinámica, `unsafe` ni parsing
de fuentes en runtime. Se compone de `font`, `text` y `fb_surface`.

### 9.1 Fuente

- Tabla `FONT_8X16` de 95 glifos ASCII (`0x20..=0x7E`) más
  `FALLBACK_GLYPH` (`?`); cada glifo son 16 bytes, un byte por scanline, bit 7
  a la izquierda y bit a 1 = foreground.
- Origen: Terminus Regular 8x16, fichero `ter-u16n.otb`, Copyright (C) 2020
  Dimitar Toshkov Zhekov, Reserved Font Name "Terminus Font".
- SHA-256 del fichero fuente:
  `e8c40f9ee38c1d19e6f6868ff819af386e85b56ba1e8ddf528c6b06f9e50ba40`;
  `head.fontRevision` 1.0, OS/2 versión 4.
- Extracción: una sola rasterización a 16 px nativos (celda 8x16) con
  Pillow/FreeType y umbral del 50 %, volcada como `const` (fontTools no estaba
  instalado en el host; Pillow usa FreeType). No hay build script, no se lee el
  `.otb` en compilación ni en arranque y no se parsea ninguna fuente en
  runtime.
- Licencia: SIL Open Font License 1.1. La tabla derivada sigue siendo Font
  Software bajo OFL-1.1; el nombre reservado no se reclama. El texto completo y
  la atribución están en `NOTICE`.
- `font::glyph(byte)` devuelve el glifo ASCII o el fallback; `is_printable`
  distingue el rango cubierto.

### 9.2 TextGrid

`TextGrid` reserva `MAX_CELLS = MAX_COLS * MAX_ROWS` bytes (`512 * 64 = 32768`)
en una matriz estática; no usa `Vec` ni `alloc`. `new(cols, rows)` rechaza
geometrías nulas o por encima de los topes con `GridError`. Está pensado para
vivir en un `static` del kernel, no para copiarse por valor en cada frame.

Controles y política:

| Byte/estado | Comportamiento |
|---|---|
| `0x20..=0x7E` | escribe el byte y avanza; wrap diferido en la última columna |
| `0x7F..=0xFF` | escribe `?` (fallback) y avanza |
| `\r` | columna 0 |
| `\n` | columna 0 y baja una fila (LF implica CR); en el fondo, scroll de 1 |
| `\x08` (BS) | retrocede una columna sin borrar, saturando en 0 |
| `\t` | salta a la siguiente parada de 8 columnas; si no cabe, nueva línea |
| otros C0 | se ignoran |

El wrap es diferido: tras escribir en la última columna el cursor permanece
allí con `pending_wrap`; el siguiente byte imprimible hace la nueva línea y
escribe en la columna 0. El scroll mueve las filas con `copy_within` dentro de
la matriz y limpia la última fila. El cursor es `(col, row)` cero-based y puede
ocultarse con `set_cursor_visible` (afecta solo al render).

API principal: `new`, `print`, `write_bytes`, `put_byte`, `cell`, `row_cells`,
`cells`, `clear`, `home`, `set_cursor`, `erase_to_eol`, `erase_from_start`,
`erase_line`, `scroll_up`, `render`, `columns`, `rows`, `cursor`.

### 9.3 Subconjunto ANSI

| Secuencia | Efecto |
|---|---|
| `ESC[2J` | borra todas las celdas; no mueve el cursor |
| `ESC[H`, `ESC[f` | cursor a (0, 0) |
| `ESC[r;cH`, `ESC[r;cf` | cursor 1-based, clamp a filas/columnas |
| `ESC[K` / `ESC[0K` | borra desde el cursor al final de la línea |
| `ESC[1K` | borra desde el inicio de la línea hasta el cursor |
| `ESC[2K` | borra la línea completa |
| `ESC[...m` | SGR consumido, sin estilo |
| otras CSI | se consumen hasta el byte final `0x40..=0x7E` |

El parser tiene tres estados (`Ground`, `Escape`, `Csi`) y guarda parámetros
`u16` con saturación. El estado, los parámetros y `pending_wrap` sobreviven a
escrituras partidas: `ESC`, `[`, dígitos, `;` y el byte final pueden llegar en
llamadas distintas a `put_byte`/`write_bytes`. No hay OSC, DCS, secuencias
privadas con efecto (por ejemplo `?25l`) ni estilos SGR.

### 9.4 ConsoleSurface y FbSurface

`ConsoleSurface` expone coordenadas de celda: `cell_width`, `cell_height`,
`columns`, `rows`, `draw_cell`, `erase_cell`, `draw_cursor`, `clear_all` y
`scroll_up`. `TextGrid::render` comprueba que la surface tenga al menos las
mismas columnas/filas, dibuja todas las celdas y luego el subrayado del cursor;
si no cabe, devuelve `GfxError::OutOfBounds` sin dibujar.

`FbSurface::new(&Framebuffer, &mut [u8])` exige `bpp = 4`, formato `Rgb` o
`Bgr`, descriptor válido y buffer de al menos `size` bytes. Cualquier otro
formato se rechaza con `UnsupportedFormat`; un buffer corto, con
`BufferTooSmall`; una geometría inválida, con `OutOfBounds`.

Operaciones:

- `put_pixel`, `pixel`, `fill_rect` (recorte seguro) escriben/leen palabras
  little-endian de 32 bits;
- `draw_glyph` recorre las 16 scanlines del glifo, elige fg/bg por bit y escribe
  solo el ancho visible de cada línea;
- `draw_cursor` pinta un subrayado de 2 píxeles (`CURSOR_HEIGHT`);
- `erase_cell` rellena la celda con el fondo;
- `clear` rellena el área visible;
- `scroll_up(top, bottom, lines, bg)` desplaza la banda de filas de texto con
  `copy_within` scanline a scanline, limpia las filas expuestas y deja intactos
  los bytes de padding y las filas fuera de `top..bottom`.

El direccionamiento usa siempre `stride` (nunca `width * 4` como stride), y solo
se escribe `width * 4` por línea para no tocar el padding.

### 9.5 Glue futuro con el kernel

La integración prevista, fuera de este repo:

1. `kernel-boot`/`kernel` obtiene el `Framebuffer` GOP y mapea su buffer.
2. Se crea un `static` (o un campo de un servicio) con `TextGrid::new(80, 25)`.
3. Se construye `FbSurface::new(&fb, buffer)` y, por cada salida de consola, se
   llama a `print` + `render`, o a operaciones incrementales cuando exista
   damage de texto.
4. El scroll de la consola usa `FbSurface::scroll_up(0, rows, 1, bg)`;
   `TextGrid` ya mantiene el estado lógico y el cursor.
5. El teclado (virtio-input/USB HID) alimenta `TextGrid` con bytes; el cursor
   se dibuja con el color de acento configurado.

Este crate no hace MMIO, no mapea BARs y no conoce GOP: solo recibe geometría y
un `&mut [u8]`.

## 10. Rendimiento

Objetivos de diseño (no medidos todavía):

- 60 FPS en 1080p para compositor software simple en QEMU;
- redibujar solo daño;
- evitar copias completas;
- una surface por ventana, sin reasignar en cada frame.

Estado real: `Compositor::render` limpia solo los rectángulos dañados y
repinta las ventanas recortadas a cada uno; el coste por frame es proporcional
al área dañada más el solape de ventanas, no a la pantalla completa. La copia
de cada ventana es fila a fila (`copy_from_slice`) y la surface cliente no se
reasigna si el tamaño no cambia. `TextGrid::render` redibuja el grid completo
(como máximo 512x64 celdas); `FbSurface::scroll_up` ya limita la copia a la
banda y respeta el stride. No hay benchmarks en este repo.

## 11. Testing

78 tests unitarios en `#[cfg(test)]` dentro de cada módulo y 25 de integración
en `tests/` (con `std` permitido). Total: **103**.

| Módulo/fichero | Tests | Cubre |
|---|---:|---|
| `framebuffer` | 5 | geometría, offsets, escritura, buffer pequeño, bpp no soportado, `pack_rgb` |
| `rect` | 4 | intersección/unión, disjuntos, vacío, contains |
| `damage` | 4 | merge, disjuntos, vacío, tope de 16 |
| `compositor` | 29 | surface, blit, resize/stride, texto, ventana/decoración, z-order/raise/focus, clipping, move/resize, damage merge, terminal (scrollback/wrap/cursor), editor, monitor y determinismo |
| `drm` | 33 | números/direcciones/tamaños ioctl, offsets uAPI, límites y pitch de dumb, map/unmap, fb add/get/remove, SETCRTC, PAGE_FLIP, recursos, connector, caps/master y rechazos |
| `input` | 3 | layout de `InputEvent`, key codes, modifiers |
| `tests/input_queue.rs` | 7 | capacidad/overflow con `SYN_DROPPED`, lotes `SYN_REPORT`, modifiers Shift/Ctrl/Alt/Caps, `who`/timestamp y keymap ASCII/flechas |
| `tests/text_renderer.rs` | 9 | cobertura/fallback de fuente, CR/LF/BS/TAB, wrap, scroll, ANSI, secuencias partidas, no-ASCII, topes |
| `tests/fb_surface.rs` | 5 | glifos con stride padding y ambos formatos, cursor/erase, scroll de banda, formatos/buffers rechazados, render grid→surface |
| `tests/compositor.rs` | 4 | pantalla→dumb con pitch, widgets en surfaces, damage sin pantalla completa y determinismo entre ejecuciones |

No hay tests del kernel ni e2e en este repo; screenshot/input y la comprobación
de píxeles pertenecen a `kernel-tests`/`xtask`.

## 12. Limitaciones y próximos pasos

- Sin driver DRM real, ioctl dispatch, VMA de dispositivo ni mapping de
  framebuffer; `MockDrm` es solo el contrato probable en host.
- Sin virtio-gpu ni backend de presentación; el flip es síncrono y no hay
  eventos ni vsync real (WAIT_VBLANK no espera).
- Sin GBM, atomic, planos, cursor, PRIME/dma-buf, syncobj ni leases operativas.
- Sin backend real de entrada: el protocolo virtio-input está en
  `kernel-drivers::virtio_input`, pero faltan la cola DMA, el char device
  `/dev/input/event0`, `read`/`poll`/`EVIOCGNAME`/`EVIOCGBIT`, `copy_to_user` y
  libinput. En este crate no hay semántica rel/abs, LEDs, timer de repeat ni
  capa evdev de ioctls.
- Sin Wayland/wlroots ni protocolo propio.
- Sin Mesa llvmpipe/EGL.
- Compositor sin alpha, blend, blur, sombras, shaders, escalado ni rotación;
  sin cursor de puntero, arrastre ni redimensionado interactivo.
- Sin plumbing de entrada dentro del compositor: el llamador lee evdev y
  alimenta bytes/acciones; no hay foco automático ni repetición de teclas.
- Sin backend DRM ni page flip dentro del compositor; `copy_screen_to` prepara
  el dumb, pero la presentación pertenece a userland.
- El damage se coalesce a 16 rectángulos; `TextGrid::render` redibuja todo el
  grid y no hay benchmark del compositor.
- `PixelFormat` se duplica respecto a `kernel-boot` y no se convierte; la
  integración debe mapear ambos.
- `put_pixel` solo soporta 3/4 bytes por píxel y no interpreta el formato;
  `FbSurface` solo soporta 4 bytes y Rgb/Bgr.
- Fuente fija 8x16, solo ASCII; sin UTF-8, glyphs anchos, selección de fuente,
  escalado, negrita/cursiva, parpadeo ni estilos SGR.
- ANSI limitado: sin regiones de scroll, OSC/DCS, alternate screen ni
  secuencias privadas con efecto.
- La consola aún no está conectada a `kernel-boot`/`kernel`.

Próximos pasos:

1. Glue de consola GOP en `kernel-boot`/`kernel` con `FbSurface` + `TextGrid`.
2. Entrada de teclado hacia la consola y cursor visible: adaptar
   `virtio_input::EventSink` a una `EventQueue` con `set_who`/`set_now`, y
   exponer `/dev/input/event0` con `read` de 24 B, `poll`, `EVIOCGNAME(256)` y
   `EVIOCGBIT(EV_KEY, 96)`.
3. Damage de texto para redibujar solo celdas/filas cambiadas.
4. Glue de `card0`: char device, dispatch ioctl, `copy_from_user`/`to_user`,
   VMA para `MAP_DUMB` y permisos root.
5. virtio-gpu 2D, DMA con liberación y backend de presentación real.
6. Eventos de page flip y vsync cuando el compositor los necesite.
7. Wayland/wlroots o protocolo propio mínimo; Mesa llvmpipe/EGL.
