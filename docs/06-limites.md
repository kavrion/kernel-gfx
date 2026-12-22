# Límites del renderizador

Detalle canónico: [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §12 y
[`estructura.md`](estructura.md) «Qué no debe entrar».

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
  crate; el glue y los drivers viven en `kernel`/`kernel-drivers`.
- No hay driver virtio-gpu ni backend de presentación real en este crate.
- `MockDrm` no modela refcounts de mmap: `DESTROY_DUMB` falla con `EBUSY`
  mientras haya mappings; el `munmap` real debe liberar la referencia.
- La uAPI extendida (`uapi/extended.rs`, ioctls de planos/propiedades/atomic/
  eventos) está declarada y validada en tamaño; el mock acepta `ADDFB2` con
  XRGB8888/ARGB8888 y publica `DRM_CAP_PRIME = 0`. Sin GBM/EGL en este crate;
  cursor, flip asíncrono, modifiers, PRIME/dma-buf, syncobj y leases no se
  modelan.
- Sin eventos de page flip ni vsync real en el mock; `WAIT_VBLANK` no espera. El
  glue de `kernel` implementa la cola `drm_event_vblank` y `read`/`poll`.

## Extensiones de escritorio (2026-12-19)

- La uAPI declara syncobj binario/timeline; en el kernel los puntos se
  mantienen síncronamente y no hay fences asíncronas. `HANDLE_TO_FD`/
  `FD_TO_HANDLE` y `SYNCOBJ_EVENTFD` están reconocidos pero devuelven
  `EOPNOTSUPP` (falta un objeto sync_file en la tabla de descriptores).
- El plano cursor, `IN_FORMATS` (modificador LINEAR), `EDID`, `GAMMA_LUT` y
  `DEGAMMA_LUT` se anuncian en la uAPI; la aplicación de la LUT al scanout
  queda para drivers con hardware real.
- `DumbLimits::KAVRION` admite hasta 256 MiB por dispositivo; la asignación
  física sigue siendo contigua, por lo que un buffer individual muy grande
  puede fallar si el asignador no encuentra un tramo contiguo.
