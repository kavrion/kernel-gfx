# Modelo, framebuffer y rectángulos

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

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
