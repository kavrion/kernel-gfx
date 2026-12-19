# DRM/KMS uAPI mínima (F4.1 M3)

Detalle canónico: [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.

La uAPI se define para x86_64 Linux: números `_IOC` con dirección, tipo `'d'`,
número y tamaño, más structs `repr(C)` con tests de `size_of`/`offset_of!`.
Los punteros de usuario se modelan como `u64`; este crate nunca los dereferencia.

| Grupo | ioctls | Estado |
|---|---|---|
| Identidad | `VERSION`, `GET_CAP`, `GET_MAGIC`, `AUTH_MAGIC`, `SET_MASTER`, `DROP_MASTER` | Implementado; master es no-op root-only |
| Recursos | `MODE_GETRESOURCES`, `MODE_GETCRTC`, `MODE_GETENCODER`, `MODE_GETCONNECTOR` | Implementado con arrays de dos llamadas |
| Framebuffers | `MODE_GETFB`, `MODE_ADDFB`, `MODE_GETFB2`, `MODE_ADDFB2`, `MODE_RMFB`, `MODE_CLOSEFB` | Solo XRGB8888/ARGB8888 de 32 bpp |
| Dumb | `MODE_CREATE_DUMB`, `MODE_MAP_DUMB`, `MODE_DESTROY_DUMB` | Pitch alineado a 64; 4096x4096 máximo |
| Presentación | `MODE_SETCRTC`, `MODE_PAGE_FLIP`, `WAIT_VBLANK`, `CRTC_GET_SEQUENCE` | SETCRTC validado; flip síncrono; vblank y secuencia inmediatos |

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

## Extensiones de escritorio (2026-12-19)

La uAPI pura incorpora los bloques que necesita una sesión Wayland genérica:

- **Presupuesto dumb:** `DRM_MAX_DUMB_BYTES` sube a 256 MiB por dispositivo
  para dar cabida a doble buffer 4K; el límite geométrico sigue en 4096x4096.
- **Syncobj:** structs `DrmSyncobjCreate/Destroy/Handle/Transfer/Wait/
  TimelineWait/Eventfd/Array/TimelineArray` y números de ioctl
  `SYNCOBJ_{CREATE,DESTROY,HANDLE_TO_FD,FD_TO_HANDLE,WAIT,RESET,SIGNAL,
  TIMELINE_WAIT,QUERY,TRANSFER,TIMELINE_SIGNAL,EVENTFD}` con tamaños x86_64
  comprobados mediante `size_of`/`offset_of!`.
- **Evento de secuencia:** `DrmEventCrtcSequence` (32 B) y
  `CRTC_QUEUE_SEQUENCE` completan el vocabulario de vblank/secuencia.
- **Formatos/EDID:** `DRM_FORMAT_MOD_LINEAR`, conectores `UNKNOWN`,
  `DISPLAYPORT`, `HDMIA` y `eDP` además de `VIRTUAL`.
- **Gamma legacy:** `DrmModeCrtcLut` (32 B) con ioctls
  `MODE_GETGAMMA` (0xA4) y `MODE_SETGAMMA` (0xA5).

Las extensiones son genéricas: no incluyen políticas de compositor ni
constantes específicas de un escritorio.
