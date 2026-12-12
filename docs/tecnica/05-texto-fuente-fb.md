# 9. Renderizador de texto

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

El renderizador es puro: no hay I/O, asignación dinámica, `unsafe` ni parsing
de fuentes en runtime. Se compone de `font`, `text` y `fb_surface`.

## 9.1 Fuente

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

## 9.2 TextGrid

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

## 9.3 Subconjunto ANSI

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

## 9.4 ConsoleSurface y FbSurface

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

## 9.5 Glue futuro con el kernel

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
