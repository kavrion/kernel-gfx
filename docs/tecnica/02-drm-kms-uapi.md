# 6. DRM/KMS

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

## 6.1 Alcance y ubicación

La uAPI se implementa para x86_64 Linux en `src/drm/`:

- `ioctl.rs`: codificación `_IOC` (dirección, tipo `'d'`, número y tamaño) y
  números de request (incluidos GET_UNIQUE/SET_UNIQUE, GEM_CLOSE/FLINK/OPEN,
  PRIME, client caps/name, DIRTYFB, planos, propiedades/blobs, OBJ_*, ATOMIC,
  GETFB2 y los no soportados SYNCOBJ_CREATE/leases) con `SUPPORTED_IOCTLS`.
- `uapi.rs`: structs `repr(C)` con el mismo orden, padding y tamaño que
  `include/uapi/drm/drm.h` y `drm_mode.h`; `uapi/extended.rs` añade
  `DrmModeAtomic`, `DrmModeGetPlane`/`SetPlane`, `DrmModeGetProperty`/blobs,
  `DrmSetClientName`, `DrmPrimeHandle`, `DrmModeFbDirtyCmd` y
  `DrmEvent`/`DrmEventVblank` con sus constantes de flags/objetos/eventos.
- `mock.rs` + `mock/device.rs`: `MockDrm`, estado del dispositivo e
  implementación de `DrmDevice`.
- `drm.rs`: errores (`AccessDenied`, `OperationNotSupported` incluidos),
  versión del driver, límites, tipos de alto nivel y trait.

Los punteros de usuario son `u64`; este crate no los dereferencia. El
`copy_from_user`/`copy_to_user`, el registro del char device y la VMA viven en
`kernel`/`kernel-drivers`.

## 6.2 Contrato ioctl x86_64

| ioctl | Número | Struct | Tamaño |
|---|---|---:|---:|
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

`drm/ioctl.rs` añade además los números (calculados con `size_of` de su struct,
sin repetir aquí la tabla) de `GET_UNIQUE`/`SET_UNIQUE` (alias `DROP_UNIQUE`),
`GEM_CLOSE`/`GEM_FLINK`/`GEM_OPEN`, `PRIME_HANDLE_TO_FD`/`PRIME_FD_TO_HANDLE`,
`SET_CLIENT_CAP`/`GET_CLIENT_CAP` (extensión Kavrion), `SET_CLIENT_NAME`,
`MODE_DIRTYFB`, `MODE_GETPLANERESOURCES`/`MODE_GETPLANE`/`MODE_SETPLANE`,
`MODE_GETPROPERTY`/`MODE_GETPROPBLOB`/`MODE_CREATEPROPBLOB`/
`MODE_DESTROYPROPBLOB`, `MODE_OBJ_GETPROPERTIES`/`MODE_OBJ_SETPROPERTY`,
`MODE_SETPROPERTY`, `MODE_ATOMIC`, `CRTC_GET_SEQUENCE`,
`CRTC_QUEUE_SEQUENCE`, `MODE_CLOSEFB` y los no soportados `SYNCOBJ_CREATE` y
leases; `SUPPORTED_IOCTLS` lista los que el contrato declara implementados.

`DrmModeModeInfo` mide 68 bytes y `DrmModeCrtcPageFlip` incluye el `reserved`
explícito en offset 12. `DrmModeAtomic` mide 64 bytes y `DrmEventVblank` 32.
`PageFlip` conserva la API original de cuatro campos;
el hueco de offset 12 es padding implícito, por lo que también mide 24 bytes.
Los structs de leases miden 24 (`create`), 16 (`list`), 16 (`get`) y 4
(`revoke`) y se declaran, pero responden `ENOTTY`.

Las direcciones se comprueban en tests: `GET_MAGIC` es `_IOR`, `AUTH_MAGIC` es
`_IOW`, `SET_MASTER`/`DROP_MASTER` son `_IO`, `SET_UNIQUE`/`GEM_CLOSE`/
`SET_CLIENT_CAP`/`PRIME_*` son `_IOW` o `_IOWR` según el struct y el resto de
la tabla es `_IOWR`. Cada constante se valida contra `size_of` de su struct,
además de contra el número conocido de las cabeceras Linux.

## 6.3 Límites y validación

- Dumb: `pitch = align_up(width * 4, 64)`, ancho/alto 1..=4096, pitch máximo
  16384, presupuesto total 64 MiB, 64 handles y 64 framebuffers.
- Formatos `DRM_FORMAT_XRGB8888` y `DRM_FORMAT_ARGB8888` de 32 bpp; `ADDFB`
  legacy sigue usando XRGB8888 y acepta `bpp = 32` y `depth = 24` o `32`;
  `ADDFB2` acepta ambos formatos.
- `ADDFB2` exige un solo plano, sin offsets, sin modificadores, `fb_id = 0` y
  pitch/dimensiones iguales al dumb buffer. La uAPI compartida define
  `DRM_MODE_FB_INTERLACED` (0x1) y `DRM_MODE_FB_MODIFIERS` (0x2); el mock de
  kernel-gfx rechaza cualquier `flags != 0`, mientras el backend real de
  `kernel` acepta `DRM_MODE_FB_MODIFIERS` con `modifier = LINEAR (0)` e ignora
  `modifier[]` cuando el flag no está.
- `GET_CAP`: `DRM_CAP_DUMB_BUFFER = 1`, `DRM_CAP_DUMB_PREFERRED_DEPTH = 24`;
  el mock declara `DRM_CAP_PRIME = 0` (el backend real de `kernel` anuncia
  `DRM_PRIME_CAP_IMPORT | DRM_PRIME_CAP_EXPORT`), al igual que async flip,
  cursor, ADDFB2 modifiers, syncobj y leases. Una capability desconocida da
  `EINVAL`.
- `SETCRTC` exige CRTC/connector/fb válidos, modo del connector, `x = y = 0` y
  fb del tamaño del modo. `fb_id = 0` desactiva el CRTC.
- `RMFB` falla con `EBUSY` si el fb está en scanout; `DESTROY_DUMB` falla con
  `EBUSY` si el handle tiene mappings o está referenciado por un fb.
- `PAGE_FLIP` solo acepta `flags = 0` y un CRTC activo; el dispatcher debe
  exigir `reserved = 0` en el struct uAPI. El flip es síncrono y actualiza el
  estado de scanout.
- `WAIT_VBLANK` es un stub inmediato: acepta los tipos absoluto/relativo y
  devuelve la secuencia actual sin dormir. Los flags altos responden `ENOTTY`.

## 6.4 MockDrm

`MockDrm::new()` crea un dispositivo 1024x768@60 con un CRTC (id 1), un encoder
virtual (id 1) y un connector virtual conectado (id 1). Mantiene tablas
`Vec` de handles y framebuffers, el estado de scanout, un contador
`page_flip_fence` y una secuencia de vblank. `with_budget` permite reducir el
presupuesto en tests para provocar `ENOSPC` sin reservar 64 MiB.

Helpers de host, fuera de la uAPI: `dumb_bytes`/`dumb_bytes_mut`, `map_count`,
`unmap_dumb` (modelo de `munmap`), `scanout`, `page_flip_fence`,
`vblank_sequence`, `is_master`, `dumb_count`, `fb_count` y `max_total_bytes`.

Errores: `DrmError` es `repr(i32)` y expone `errno()`: `ENOENT`, `ENOMEM`,
`EBUSY`, `EINVAL`, `ENOTTY`, `ENOSPC`, `EACCES` y `EOPNOTSUPP`.

## 6.5 Integración con `/dev/dri/card0`

El glue implementado en `kernel/src/drm/` registra `226:0`
(`/dev/dri/card0`, master solo root) y `renderD128` (no master), valida
`is_supported(request)`, copia el struct completo, llama al `DrmDevice`, copia
la respuesta y devuelve `errno`. `GETRESOURCES` y `GETCONNECTOR` usan el patrón
de dos llamadas. `MAP_DUMB` devuelve un offset que la capa VMA de
`kernel/src/drm/` traduce a una `MAP_SHARED` RW y NX sobre el buffer DMA del
kernel; en x86/QEMU la coherencia es de hardware y los hooks de sync son no-op.
El glue cubre el camino libdrm de `kmscube`/`modedb` para dumb buffers,
`AddFB`/`AddFB2`, `SetCrtc` y flip, e implementa GEM FLINK/OPEN/CLOSE,
PRIME/dma-buf con fds reales (`DRM_CAP_PRIME=IMPORT|EXPORT`), propiedades/blobs,
plano primario, `MODE_ATOMIC` con validación coherente, `MODE_CLOSEFB`,
`CRTC_GET_SEQUENCE`, `LIST_LESSEES` vacío y `PAGE_FLIP` con eventos
`drm_event_vblank`. El driver virtio-gpu 2D vive en
`kernel-drivers::virtio_gpu` y `kernel/src/drm/virtio.rs`. Este crate no
implementa GBM/EGL ni sincronización GPU; cursor, flip asíncrono, modifiers con
tiling, syncobj operativo y leases operativas siguen fuera.
