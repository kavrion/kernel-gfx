# Estado

Detalle canónico: [`README.md`](README.md) (portal y estado) y
[`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §11.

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
[`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7.5.

`Compositor::render` limpia solo los rectángulos dañados y repinta las ventanas
recortadas a cada uno; el backend recibe esa lista y decide qué copiar. El
`compose(&mut [u32])` heredado sigue copiando la pantalla completa al slice.
`TextGrid::render` redibuja todo el grid; el scroll de banda de `FbSurface` ya
evita reescribir la pantalla completa. No hay alpha, escalado, cursor de
puntero ni vsync; el compositor no lee entrada ni presenta.
