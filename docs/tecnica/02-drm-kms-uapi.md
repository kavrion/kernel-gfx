# 6. DRM/KMS

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

## 6.1 Alcance y ubicación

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

`DrmModeModeInfo` mide 68 bytes y `DrmModeCrtcPageFlip` incluye el `reserved`
explícito en offset 12. `PageFlip` conserva la API original de cuatro campos;
el hueco de offset 12 es padding implícito, por lo que también mide 24 bytes.
Los structs de leases miden 24 (`create`), 16 (`list`), 16 (`get`) y 4
(`revoke`) y se declaran, pero responden `ENOTTY`.

Las direcciones se comprueban en tests: `GET_MAGIC` es `_IOR`, `AUTH_MAGIC` es
`_IOW`, `SET_MASTER`/`DROP_MASTER` son `_IO` y el resto de la tabla es `_IOWR`.
Cada constante se valida contra `size_of` de su struct, además de contra el
número conocido de las cabeceras Linux.

## 6.3 Límites y validación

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
`EBUSY`, `EINVAL`, `ENOTTY` y `ENOSPC`.

## 6.5 Integración con `/dev/dri/card0`

El glue pendiente en `kernel`/`kernel-drivers` debe registrar `226:0` solo para
root, validar `is_supported(request)`, copiar el struct completo, llamar al
`DrmDevice`, copiar la respuesta y devolver `errno`. `GETRESOURCES` y
`GETCONNECTOR` usan el patrón de dos llamadas. `MAP_DUMB` devuelve un offset que
la capa VMA traduce a una `MAP_SHARED` RW y NX sobre el buffer DMA del kernel;
en x86/QEMU la coherencia es de hardware y los hooks de sync son no-op.
Con ese glue queda cubierto el camino libdrm de `kmscube`/`modedb` para dumb
buffers, `AddFB`/`AddFB2`, `SetCrtc` y flip síncrono. No hay `renderD128`,
GBM, EGL, atomic, planos, eventos de flip ni PRIME/dma-buf.
