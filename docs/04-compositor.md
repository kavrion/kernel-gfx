# Compositor software y ventanas (F4.3 core)

Detalle canónico: [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.

`Compositor` compone en una `Surface` de pantalla propia (`Vec<u32>`), sin tocar
framebuffer ni DRM. La API mínima para un compositor de userland es:

```rust
use kernel_gfx::compositor::{Compositor, Terminal, Window};
use kernel_gfx::drm::dumb_pitch;
use kernel_gfx::Rect;

let mut screen = Compositor::with_background(1024, 768, 0x0010_1018);
let mut shell = Terminal::with_prompt(60, 20, "$ ");
shell.feed(b"hola\r\n");

let mut window = Window::with_title(1, Rect::new(40, 40, 520, 360), "terminal");
shell.render(&mut window.surface, 0x00e8_e8e8, 0x0000_0000, 0x00ff_8030);
screen.add_window(window);
screen.focus_window(1);

let damage = screen.render();          // solo rectángulos sucios
let pitch = dumb_pitch(1024).unwrap(); // pitch en bytes
let stride = (pitch / 4) as usize;     // píxeles por fila en el dumb
let mut dumb = vec![0u32; (768 - 1) * stride + 1024];
screen.copy_screen_to(&mut dumb, stride);
```

Operaciones de ventana: `add_window`, `remove_window`, `window`,
`window_mut`, `move_window`, `resize_window`, `raise_window`, `focus_window`,
`clear_focus`, `set_visible`, `window_at`, `damage_window`,
`damage_window_rect` (coordenadas de cliente), `damage_screen` y
`set_background`. La lista `windows()` va de abajo a arriba; `raise_window`
mueve al final. `focus_window` solo cambia el resaltado (no reordena); el
llamador decide si enfocar también eleva.

`Compositor::render` toma el `DamageTracker`, limpia **solo** los rectángulos
sucios, repinta todas las ventanas visibles recortadas a cada rectángulo y
devuelve el `DamageList` de ese frame. Una segunda llamada sin mutaciones
devuelve una lista vacía. `compose(&mut [u32])` se conserva como envoltorio
heredado; `render_to_surface` copia el resultado a otra `Surface` y
`copy_screen_to(dst, stride_pixels)` es el enganche para el dumb buffer.

Decoración: `WindowStyle::DEFAULT` usa borde de 1 px y barra de título de 16 px
(una fila 8x16); `WindowStyle::BARE` no decora. El área cliente es
`client_rect()` y `window.surface` tiene exactamente ese tamaño. `Window::new`
crea una ventana decorada con título vacío; `Window::bare` crea una ventana sin
decoración; `Window::with_title` acepta un título. El foco cambia el color del
borde, del fondo de la barra y del texto; no hay sombras ni transparencias.

`draw_text`/`draw_text_unwrapped` dibujan texto 8x16 con fg/bg, recorte y wrap
opcional usando la fuente embebida. Los widgets incluidos son:

- `Terminal`: grid ASCII con scrollback acotado (`DEFAULT_SCROLLBACK_LINES =
  128`), CR/LF/backspace/TAB, wrap diferido, cursor visible y prompt opcional;
  `feed`/`feed_str`/`put_byte` reciben bytes y `render` dibuja en la surface de
  la ventana.
- `Editor`: varias líneas, `insert_byte`/`insert_str`/`insert_newline`,
  `delete`/`backspace`, cursores `left`/`right`/`up`/`down`/`home`/`end` y
  `render`.
- `Monitor`: lista acotada de líneas de contador (`cpu`, `mem`, `uptime`...)
  que el llamador formatea; no lee relojes ni contadores del kernel.

El crate no conecta entrada ni DRM: el glue de userland lee evdev, traduce a
bytes/acciones, llama a los widgets, marca damage y presenta.

## Presentación en userland (F4.3 → DRM)

Ruta implementada por `repos/kernel-tests/userland/compositor.rs` sin cambios
en este crate:

1. Crear el `Compositor` con la geometría del modo (`KmsMode`).
2. Crear un dumb buffer XRGB8888 (`CREATE_DUMB`), mapearlo (`MAP_DUMB` + mmap)
   y registrar el fb (`ADDFB2`).
3. Configurar el CRTC con `SETCRTC` la primera vez.
4. En cada frame, alimentar la entrada (`EventQueue`/`key_action`), actualizar
   los widgets y llamar a `Compositor::render`.
5. Copiar `screen()` al dumb con `copy_screen_to(dumb_pixels, pitch / 4)`;
   respetar el pitch evita escribir el padding.
6. `PAGE_FLIP` síncrono (o `SETCRTC` si el backend no soporta flip) y repetir.
   El flip asíncrono con eventos y el vsync real quedan fuera de F4.3.

El compositor no conoce `drm.rs`: recibe píxeles y devuelve `DamageList`; el
backend decide qué rectángulos copiar y cómo presentar.
