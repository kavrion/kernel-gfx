# kernel-gfx — documentación técnica

**Versión:** 0.2 · **Estado:** primitivas F4 implementadas y testeadas en host

## 1. Propósito

Proveer la ruta de píxeles y eventos de kernel sin depender de un compositor
externo: descriptor de framebuffer, DRM/KMS mínimo, entrada y composición
software con damage tracking. No accede a hardware ni ejecuta ioctls; trabaja
sobre descriptores y buffers del llamador.

## 2. Capa y dependencias

- Capa: servicios gráficos (F4).
- Depende de: **nada**. No hay `kernel-abi` ni `kernel-core` en
  `Cargo.toml`; los errores del dominio son `GfxError` y `DrmError`.
- Consumido por: `kernel`, que lo reexporta como `kernel::gfx`; el mapeo real
  del framebuffer y los drivers viven en `kernel-drivers`/`kernel`.
- `no_std` + `alloc` fuera de tests.
- El crate no contiene `unsafe`, pero `lib.rs` solo declara
  `#![deny(unsafe_op_in_unsafe_fn)]`, no `#![forbid(unsafe_code)]`. La garantía
  es de revisión; no la impone el compilador.

No añadir `kernel-abi`/`kernel-core` sin una necesidad real: el aislamiento
actual permite testear el crate solo y evita acoplar tipos de pantalla al TCB.

## 3. Modelo

```text
Framebuffer (GOP/DRM)      Surface (CPU)
        │                       │
        └──── Compositor ───────┘
                 │
             DamageList  → backend (KMS page flip / copia al FB)
```

- `Framebuffer` describe geometría y escribe en un `&mut [u8]`.
- `Surface` es un `Vec<u32>` de píxeles CPU.
- `Compositor` compone ventanas visibles, recorta al screen y devuelve el daño.
- El backend (driver/KMS) consume el buffer y el `DamageList`; este crate no
  presenta nada en pantalla.

## 4. Framebuffer y rectángulos

`Framebuffer` es `repr(C)` con `width`, `height`, `stride` (bytes por línea),
`bpp`, `format` y `size` (bytes). `is_valid()` exige dimensiones no nulas,
`stride >= width * bpp` y `required_size() <= size`; no valida que `bpp` sea 3 o
4 (eso lo decide `put_pixel`).

- `pixel_offset(x, y)` comprueba bounds y overflow y devuelve el offset o
  `None`.
- `put_pixel` exige `buf.len() >= self.size`, acepta `bpp` 3 o 4 y escribe el
  color en little-endian. `PixelFormat` es descriptivo: no convierte canales ni
  reordena componentes; el llamador elige el valor de píxel.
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

`DamageList` ofrece `len`, `is_empty`, `iter` y `bounding_box`. El daño es una
pista para el backend; `compose` no lo usa todavía para recortar el redibujado.

## 6. DRM/KMS

| Estructura | Uso |
|---|---|
| `DumbBuffer` | petición/respuesta de `CREATE_DUMB`; `new` deja `pitch`/`size` a 0 y `required_size()` usa `pitch * height` |
| `KmsMode` | modo de pantalla (ancho, alto, refresco) |
| `PageFlip` | flip de framebuffer (CRTC, FB, flags, user data) |
| `DrmDevice` | trait: `create_dumb`, `map_dumb`, `page_flip` |
| `DrmError` | `NotSupported`, `InvalidArgument`, `OutOfMemory`, `Busy` |

`DumbBuffer` mide 32 bytes y `PageFlip` 24 bytes en x86_64 (tests de layout).
Los ioctls reales (`DRM_IOCTL_MODE_*`), el mapping y la gestión de GEM se
implementan en `kernel-drivers`/`kernel` en F4; aquí solo viven los tipos y el
contrato. `PageFlip` es público en el módulo `drm`, pero no se reexporta en la
raíz del crate.

## 7. Entrada

- `InputEvent` replica `struct input_event` (24 B, `type_` en offset 16).
- `EventType`: `Syn`, `Key`, `Rel`, `Abs`, `Msc`, `Sw`, `Led`.
- `key::*` es un subconjunto de códigos Linux (letras, dígitos, modificadores,
  flechas, función, edición); no están todos.
- `Modifiers` es un bitset (`SHIFT`, `CTRL`, `ALT`, `CAPS`) con `contains` y
  `union`.

virtio-input y USB HID producen estos eventos; el backend real no está en este
crate y libinput es userland.

## 8. Compositor

- `Surface`: buffer `Vec<u32>`, `width`/`height`, `pixels`, `fill`, `put_pixel`,
  `pixel`.
- `Window`: `id`, `rect`, `surface` y `visible`.
- `Compositor`: `new`, `width`, `height`, `windows`, `add_window`,
  `window_mut`, `damage_window` y `compose`.

`compose(out)`:

1. si `out.len() < width * height`, devuelve `DamageList` vacía sin dibujar;
2. limpia todo el buffer de destino;
3. recorre las ventanas en orden de inserción, salta las no visibles y recorta
   cada rectángulo al screen;
4. copia píxel a píxel desde la surface y añade el rectángulo visible al daño;
5. devuelve el `DamageList` y resetea el tracker.

Limitaciones actuales: no hay z-order configurable (manda el orden de
inserción), alpha, escalado, cursor, decoraciones, vsync ni page flip.
`window_mut` marca daño aunque la ventana no cambie.

## 9. Rendimiento

Objetivos de diseño (no medidos todavía):

- 60 FPS en 1080p para compositor software simple en QEMU;
- redibujar solo daño;
- evitar copias completas;
- una surface por ventana, sin reasignar en cada frame.

Estado real: `compose` limpia el buffer completo y redibuja todas las ventanas
visibles; el damage se calcula, pero el recorte por daño aún no está
implementado. No hay benchmarks en este repo.

## 10. Testing

20 tests de host, en `#[cfg(test)]` dentro de cada módulo:

| Módulo | Tests | Cubre |
|---|---:|---|
| `framebuffer` | 4 | geometría, offsets, escritura, buffer pequeño, bpp no soportado |
| `rect` | 4 | intersección/unión, disjuntos, vacío, contains |
| `damage` | 4 | merge, disjuntos, vacío, tope de 16 |
| `compositor` | 3 | surface, composición, recorte |
| `drm` | 2 | tamaño de `DumbBuffer` y `PageFlip` |
| `input` | 3 | layout de `InputEvent`, key codes, modifiers |

No hay `tests/` local. Los e2e de screenshot/input y la comprobación de píxeles
pertenecen a `kernel-tests`/`xtask` (fuera de este repo).

## 11. Limitaciones y próximos pasos

- Sin driver DRM real ni mapping de framebuffer.
- Sin virtio-gpu ni backend de presentación.
- Sin backend real de entrada.
- Sin Wayland/wlroots ni protocolo propio.
- Sin Mesa llvmpipe/EGL.
- Sin alpha, escalado, z-order, cursor ni vsync.
- Sin uso del damage para redibujado parcial.
- `PixelFormat` se duplica respecto a `kernel-boot` y no se convierte; la
  integración debe mapear ambos.
- `put_pixel` solo soporta 3/4 bytes por píxel y no interpreta el formato.
- `lib.rs` no aplica `forbid(unsafe_code)`; conviene alinearlo con el estándar
  de servicios cuando se toque el crate.

Próximos pasos:

1. `DrmDevice` real con ioctls KMS/dumb en `kernel-drivers`/`kernel`.
2. virtio-gpu 2D.
3. Backend de presentación (page flip o copia al FB).
4. Wayland/wlroots o protocolo propio mínimo.
5. Mesa llvmpipe/EGL.
6. Redibujado parcial basado en `DamageList` y benchmarks.
