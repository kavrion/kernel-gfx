# Estado

Detalle canónico: [`README.md`](README.md) (portal y estado) y
[`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §11.

F4.0 (texto): renderizador de texto puro implementado y testeado en host.
F4.1 M3 (DRM/KMS): vocabulario uAPI x86_64 y `MockDrm` implementados y
testeados en host. F4.2 core (entrada): cola evdev acotada, batching por
`SYN_REPORT`, modifiers, keymap US y tests de host. F4.3 core (compositor):
ventanas decoradas con z-order, damage parcial, `Terminal`, `Editor`, `Monitor`,
`draw_text` y copia al dumb buffer probados en host. Total: 81 tests unitarios +
25 de integración = 106 tests. Es un crate puro, sin I/O ni aceleración.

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
- `drm`: números ioctl x86_64 (core y extendidos), structs `repr(C)` de
  versión/auth/caps, recursos, framebuffers, dumb, page flip, vblank, leases,
  `uapi/extended.rs` (GEM/PRIME, client caps/name, planos, propiedades/blobs,
  `MODE_ATOMIC`, eventos); `DrmDevice` y `MockDrm` con pitch a 64, tablas de
  handles/fbs, SETCRTC, flip síncrono, `ADDFB2` XRGB8888/ARGB8888,
  `DRM_CAP_PRIME=EXPORT|IMPORT` y errores tipados;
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

Placeholders o pendiente en este crate (el glue real vive en `kernel`):

- glue de consola en `kernel-boot`/`kernel`: el `fbcon` ya usa `TextGrid` y
  `FbSurface`; falta ampliar colores/SGR y escalado en este crate;
- driver DRM real (`card0`/`renderD128`), ioctl dispatch, copias de usuario y
  VMA: implementados en `kernel/src/drm/` sobre estos números/structs;
- driver virtio-gpu 2D y presentación real: en
  `kernel-drivers::virtio_gpu`, `kernel/src/virtio_gpu.rs` y
  `kernel/src/drm/virtio.rs`;
- eventos de page flip/vblank: el glue de `kernel` ya usa `DrmEventVblank`;
- backend real de entrada (virtio-input/USB HID): el glue y los ioctls viven en
  `kernel/src/input/`; libinput (userland) sigue fuera;
- Wayland/wlroots o protocolo propio;
- render con Mesa llvmpipe (depende del kernel/userland, no de este crate).

Límites de entrada (F4.2 core): este crate solo aporta `InputEvent`,
`EventQueue`, keymap y modifiers; no hay semántica rel/abs, LEDs ni timer de
repetición. La capa evdev (`EVIOC*`, grab, reloj, reenvío de eventos) está en
`kernel/src/input/` y se documenta en `kernel/docs/tecnica/11-input-evdev.md`.

`Compositor::render` limpia solo los rectángulos dañados y repinta las ventanas
recortadas a cada uno; el backend recibe esa lista y decide qué copiar. El
`compose(&mut [u32])` heredado sigue copiando la pantalla completa al slice.
`TextGrid::render` redibuja todo el grid; el scroll de banda de `FbSurface` ya
evita reescribir la pantalla completa. No hay alpha, escalado, cursor de
puntero ni vsync; el compositor no lee entrada ni presenta.

## Extensiones de escritorio (2026-12-19)

- `drm`: añadidos los números/estructuras de syncobj binario y timeline
  (`uapi/extended.rs`, `drm/ioctl.rs`), `DrmEventCrtcSequence`,
  `DRM_FORMAT_MOD_LINEAR`, conectores de hardware comunes y presupuesto dumb
  de 256 MiB; tests de tamaños/offsets y de codificación `_IOC`.
- El resto del comportamiento (planes cursor, LUT gamma, EDID, IN_FORMATS,
  syncobj, DPMS, VT/master, backend GOP) vive en `kernel/src/drm/` y se
  documenta en `kernel/docs/tecnica/06-virtio/05-gpu.md`.
