# Rendimiento, testing y límites

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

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
