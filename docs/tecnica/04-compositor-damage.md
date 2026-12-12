# Damage tracking y compositor

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

## 5. Damage tracking

`DamageTracker` acumula hasta `MAX_DAMAGE_RECTS = 16` rectángulos:

- ignora rectángulos vacíos;
- fusiona el nuevo rectángulo con todos los que intersectan, repitiendo hasta
  que no queden intersecciones;
- si está lleno, fusiona el nuevo daño con el último rectángulo;
- `take()` devuelve un `DamageList` y resetea el tracker.

`DamageList` ofrece `len`, `is_empty`, `iter` y `bounding_box`. El compositor
usa el daño para recortar el redibujado (`render` limpia y repinta solo esos
rectángulos); `compose` es un envoltorio heredado que además copia la pantalla
completa al slice del llamador.

## 8. Compositor (F4.3 core)

### 8.1 Modelo y API

`Compositor` posee una `Surface` de pantalla (`Vec<u32>`), un `Vec<Window>` en
orden de abajo a arriba, un `DamageTracker`, el id enfocado y el color de
fondo. No depende de `drm` ni de `fb_surface`: la entrada son bytes o acciones
del llamador y la salida es `screen()` más un `DamageList`.

API pública:

- estado: `new`, `with_background`, `width`, `height`, `screen`, `windows`,
  `focused`, `background`, `pending_damage`, `set_background`;
- ventanas: `add_window`, `remove_window`, `window`, `window_mut`, `move_window`,
  `resize_window`, `raise_window`, `focus_window`, `clear_focus`, `set_visible`,
  `window_at`;
- daño: `damage_window`, `damage_window_rect` (cliente), `damage_screen`;
- render: `render() -> DamageList`, `compose(&mut [u32])` heredado,
  `render_to_surface` y `copy_screen_to(dst, stride_pixels)`.

`windows()` va de abajo a arriba. `add_window` apila al final; `raise_window`
mueve al final; `focus_window` solo cambia el resaltado y no reordena (para
foco-al-elevar, `raise_window` y después `focus_window`). `resize_window`
rechaza dimensiones cero y conserva el solape de la surface cliente;
`move_window` y `resize_window` dañan el rectángulo viejo y el nuevo.

### 8.2 Damage, clipping y render
Cada mutación añade a `DamageTracker` el rectángulo afectado ya recortado a la
pantalla. `DamageTracker` ignora vacíos, fusiona intersecciones y mantiene como
máximo 16 rectángulos; si se llena, une el último con el nuevo (la unión puede
crecer hasta la pantalla completa). `Compositor::render`:

1. hace `take()` del tracker;
2. para cada rectángulo dañado, limpia **solo** ese rectángulo al fondo;
3. recorre todas las ventanas visibles de abajo a arriba y pinta cada una
   recortada a ese rectángulo;
4. devuelve la lista exacta del frame.

Un frame sin mutaciones devuelve una lista vacía y no escribe píxeles. Si las
ventanas dañadas no se solapan, el área repintada es la suma de sus
rectángulos, no `W × H`; si se solapan, el tracker las fusiona. El clipping se
aplica en la surface de destino y en el rectángulo de daño, así que una ventana
total o parcialmente fuera de pantalla solo pinta la parte visible.

La copia de la surface cliente es opaca y 1:1: no hay alpha, blend, escalado,
rotación, blur, sombras ni shaders. `Surface::blit` recorta origen/destino y
copia filas con `copy_from_slice`.

### 8.3 Ventanas y decoración
`Window` contiene `id`, `rect` (marco exterior), `surface` (área cliente),
`visible`, `title` y `style`. `WindowStyle` define el grosor de borde, la altura
de título, el fondo del cliente y los colores de borde, fondo de título y texto
para los estados normal y enfocado.

- `inner_rect()` descuenta el borde.
- `client_rect()` descuenta borde y barra de título; `window.surface` tiene
  exactamente ese tamaño.
- `Window::new` crea una ventana decorada con título vacío;
  `Window::with_title` añade título; `Window::bare` usa `WindowStyle::BARE`
  (sin borde ni título) y una surface del tamaño del rect.
- `Window::resize` reasigna la surface cliente conservando el solape;
  `set_title` cambia el texto.

Pintado de una ventana: se rellena el marco exterior con el color de borde (el
enfocado usa `border_focused`), se rellena el interior con el fondo de título,
se rellena y copia la surface cliente recortada, y se dibuja el título con
`draw_text_unwrapped` recortado a la barra. El foco cambia borde, título y
texto; no hay animación ni sombra.

### 8.4 Texto y widgets
`draw_text(target, x, y, clip, text, fg, bg)` dibuja con la fuente 8x16,
rellenando cada celda con foreground o background, y hace wrap al ancho del
clip. `draw_text_unwrapped` no hace wrap y corta al llegar al borde derecho.
Ambas funciones aceptan `\n`, `\r`, `\t` (parada de cuatro celdas), usan `?`
para bytes no ASCII y devuelven el número de celdas que intersecaron el clip.
El recorte es por píxel: un glifo parcialmente visible se dibuja recortado.

Widgets incluidos:

- `Terminal`: grid ASCII (`columns x rows`), scrollback acotado
  (`DEFAULT_SCROLLBACK_LINES = 128`, configurable), CR/LF/backspace/TAB,
  wrap diferido, cursor visible y prompt opcional. `feed`, `feed_str` y
  `put_byte` reciben entrada; `reset`/`clear_screen`/`clear_scrollback` limpian
  estado; `render(surface, fg, bg, cursor)` dibuja filas con `draw_text` y un
  bloque de cursor. El prompt se reescribe tras CR/LF.
- `Editor`: varias líneas con cursor `(row, column)`; `insert_byte`,
  `insert_char`, `insert_str`, `insert_newline`/`newline`, `delete`,
  `backspace`, `left`, `right`, `up`, `down`, `home`, `end`, `clear` y
  `render`. Al pasar de línea, la columna se recorta a la longitud; al borrar
  en el inicio de línea se une con la anterior.
- `Monitor`: lista acotada de líneas de texto (`DEFAULT_MONITOR_LINES = 8`)
  con `set_line`, `push_line`, `set_lines`, `line`, `clear` y `render`. El
  llamador formatea `cpu`, `mem`, `uptime`, etc.; el widget no lee relojes ni
  contadores del kernel.

Los tres widgets asignan con `alloc` y están acotados por su grid, capacidad o
la surface de destino. No conocen `drm`, `fb_surface` ni el teclado real.

### 8.5 Presentación en userland (screen → dumb → flip)

Ruta prevista para el futuro compositor de userland, sin código DRM en este
crate:

1. Crear `Compositor::new(width, height)` con la geometría de `KmsMode`.
2. Crear el dumb buffer XRGB8888 (`CREATE_DUMB`), mapearlo (`MAP_DUMB` + mmap) y
   registrar el framebuffer (`ADDFB2`).
3. Activar el modo con `SETCRTC`.
4. En cada frame: leer evdev (`EventQueue`/`key_action`), alimentar los widgets,
   marcar damage y llamar a `Compositor::render`.
5. Copiar `screen()` al dumb con `copy_screen_to(dumb_pixels, pitch / 4)`;
   `pitch` viene de `dumb_pitch(width)` y el padding no se escribe.
6. `PAGE_FLIP` síncrono (o `SETCRTC` si el backend no soporta flip). Los
   eventos de flip y el vsync real quedan fuera de F4.3.

Límites de esta fase: sin alpha/blur/shaders, sin input plumbing (el llamador
lee y traduce eventos), sin backend DRM dentro del compositor, sin cursor de
puntero ni redimensionado interactivo, sin escalado y sin fuentes más allá de
ASCII 8x16.
