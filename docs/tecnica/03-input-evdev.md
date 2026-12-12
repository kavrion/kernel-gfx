# 7. Entrada

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

## 7.1 Tipos evdev

- `InputEvent` replica `struct input_event` (24 B, `type_` en offset 16,
  `sec`/`usec` en 0/8). `InputEvent::raw` acepta un `type_` sin validar;
  `InputEvent::new` usa `EventType`.
- `EventType`: `Syn`, `Key`, `Rel`, `Abs`, `Msc`, `Sw`, `Led`; `from_u16`
  devuelve `None` para tipos desconocidos.
- `key::*` es un subconjunto de códigos Linux (letras, dígitos, modificadores,
  flechas, función, edición); no están todos.
- `Modifiers` es un bitset (`SHIFT`, `CTRL`, `ALT`, `CAPS`) con `contains` y
  `union`. `modifier_for_key` mapea los códigos de Shift/Ctrl/Alt/Caps.
- `syn` y `key_state` fijan `SYN_REPORT`/`SYN_DROPPED` y
  `RELEASE`/`PRESS`/`REPEAT` sin números mágicos.

## 7.2 Cola acotada (`EventQueue`)

`EventQueue` tiene capacidad fija `EVENT_QUEUE_CAPACITY = 256` (sin `alloc`) y
almacena `EventRecord { who: u32, event: InputEvent }`. El campo `who` es el
identificador de la fuente (por ejemplo el índice del dispositivo) y se inyecta
con `EventQueue::with_who`, `set_who` o `push_with_who`; la marca de tiempo se
inyecta con `set_now` + `push_now`, `push_at(sec, usec, event)` o se conserva la
del `InputEvent`. Los tests de host usan esa inyección para comprobar que
`who`/timestamp sobreviven al `push`/`pop`.

Semántica:

- `push` encola y actualiza los modifiers en el mismo orden en que llegan los
  eventos; un `SYN_REPORT` cierra el lote (`batches()`).
- `pop` devuelve un registro.
- `read(&mut [EventRecord])` devuelve un lote completo: se detiene tras
  `SYN_REPORT`, tras `SYN_DROPPED` o al llenar el buffer. Si no hay `SYN`, los
  eventos disponibles se devuelven como lote parcial (`batch_complete = false`)
  y `pending_batch()` indica que no se cerró.
- Política de overflow: al llenarse la cola se descartan los eventos nuevos,
  `dropped()` los cuenta y el primer `pop`/`read` posterior entrega un
  `EV_SYN`/`SYN_DROPPED` sintético (con `who` y el reloj inyectado) antes de los
  registros antiguos, como exige el contrato evdev; los modifiers se limpian
  porque el estado ya no es fiable. Un `SYN_DROPPED` real también corta el
  `read`.
- Los modificadores se actualizan en `push`: Shift/Ctrl/Alt se activan con
  `PRESS` y se liberan con `RELEASE`; Caps Lock conmuta con `PRESS`; `REPEAT`
  no cambia el estado.

## 7.3 Keymap ASCII

`ascii(code, modifiers)` mapea un teclado US a un byte: letras con
Shift/Caps, dígitos y sus símbolos con Shift, `- = \ , . /`, espacio, Enter
(`\n`), Backspace (`0x08`), Tab (`\t`) y Escape (`0x1b`). `key_action` añade
`Left`/`Right`/`Up`/`Down`, `Home`/`End`, `PageUp`/`PageDown`,
`Insert`/`Delete` y envuelve `ascii` en `KeyAction::Ascii`. Ctrl/Alt no se
consumen aquí: el shell decide atajos.

## 7.4 Límites

- No hay semántica de dispositivos relativos/absolutos: `Rel`/`Abs` se pueden
  encolar, pero el compositor no mueve cursor ni procesa ejes.
- No hay LEDs (`EV_LED`), estado de locks ni cola de salida.
- No hay temporizadores de repetición: el driver solo transporta `REPEAT` si la
  feature `VIRTIO_INPUT_F_REPEAT` se negoció; el timer, si existe, es del
  kernel/userland.
- No hay capa evdev (`file_operations`, `unlocked_ioctl`, `poll_wait`,
  `copy_to_user`): este crate solo define la cola y el keymap.

## 7.5 Glue exacto en el kernel

El backend real vive fuera de `kernel-gfx`; el contrato mínimo es:

1. Registrar el dispositivo de entrada y crear `/dev/input/event0` (char
   major 13, minor 64; el input core de Linux lo crea al registrar).
2. `read(fd, buf, 24)` devuelve `struct input_event` de 24 B (este
   `InputEvent`), con tantos registros como quepan; `poll(fd, POLLIN)` despierta
   cuando hay un lote y `O_NONBLOCK` devuelve `EAGAIN` si no hay datos.
3. `ioctl` tipados: `EVIOCGNAME(256)` = `0x81004506` copia el nombre
   NUL-terminado, `EVIOCGBIT(0, 4)` = `0x80044520` devuelve los tipos soportados
   y `EVIOCGBIT(EV_KEY, 96)` = `0x80604521` el bitmap de teclas. La fórmula es
   `_IOC(_IOC_READ, 'E', nr, len)` con `nr = 0x06` para `EVIOCGNAME` y
   `nr = 0x20 + ev` para `EVIOCGBIT`; el glue debe validar `len`, copiar con
   `copy_to_user` y devolver `EINVAL`/`ENOTTY` como corresponda.
4. El driver virtio-input (`kernel-drivers::virtio_input`) entrega eventos por
   `EventSink`; el adaptador del kernel envuelve esta `EventQueue` en un newtype
   (las reglas de orphan impiden implementar el trait foráneo directamente),
   llama a `set_who` con el índice del dispositivo y a `set_now` con el reloj
   del kernel, y hace `push` de cada evento decodificado.

virtio-input y USB HID producen estos eventos; el backend real no está en este
crate y libinput es userland. El protocolo virtio-input, la negociación y el
polling viven en `kernel-drivers::virtio_input`.
