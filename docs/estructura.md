# kernel-gfx — estructura

## Árbol

```text
kernel-gfx/
├── Cargo.toml            # crate no_std; sin dependencias
├── LICENSE
├── NOTICE
├── README.md             # propósito, módulos y estado
├── rust-toolchain.toml   # toolchain del workspace (1.100.0)
├── src/
│   ├── lib.rs            # módulos y reexports públicos
│   ├── framebuffer.rs    # geometría y escritura de píxeles
│   ├── rect.rs           # rectángulos enteros
│   ├── damage.rs         # DamageTracker/DamageList
│   ├── drm.rs            # tipos DRM/KMS y trait DrmDevice
│   ├── input.rs          # eventos evdev y key codes
│   └── compositor.rs     # Surface, Window y Compositor
└── docs/
    ├── README.md         # índice y estado
    ├── tecnica.md        # diseño y limitaciones
    └── estructura.md     # este documento
```

No hay `tests/`, `benches/` ni `examples/`; los tests están en cada módulo.

## Responsabilidad de cada archivo

| Archivo | Responsabilidad |
|---|---|
| `Cargo.toml` | Paquete, edición 2024, `rust-version = 1.100`; sin `[dependencies]` |
| `src/lib.rs` | `#![cfg_attr(not(test), no_std)]`, `extern crate alloc`, módulos y reexports. Sin lógica |
| `src/framebuffer.rs` | `Framebuffer`, `PixelFormat`, `GfxError`; bounds checks y escritura en buffers |
| `src/rect.rs` | `Rect` y operaciones geométricas |
| `src/damage.rs` | `DamageTracker`, `DamageList`, `MAX_DAMAGE_RECTS` |
| `src/drm.rs` | `DumbBuffer`, `KmsMode`, `PageFlip`, `DrmDevice`, `DrmError` |
| `src/input.rs` | `InputEvent`, `EventType`, `key`, `Modifiers` |
| `src/compositor.rs` | `Color`, `Surface`, `Window`, `Compositor` |
| `README.md` | Resumen y comandos |
| `docs/README.md` | Índice y estado |
| `docs/tecnica.md` | Modelo, formatos y limitaciones |
| `docs/estructura.md` | Este mapa |

## Mapa de módulos

```text
lib
├── rect          -> (sin dependencias internas)
├── damage        -> rect
├── framebuffer   -> (sin dependencias internas)
├── compositor    -> rect, damage
├── drm           -> (sin dependencias internas)
└── input         -> (sin dependencias internas)
```

Reglas:

- `rect` y `damage` son la base del compositor; no deben depender de
  `framebuffer`, `drm` ni `input`.
- `compositor` no debe importar `drm`; el backend presenta el buffer y el daño.
- `lib.rs` solo declara y reexporta; `PageFlip` y `DrmError` se pueden importar
  desde `kernel_gfx::drm` aunque no estén en la raíz.

## Dónde añadir código nuevo

### Un primitivo gráfico nuevo (blend, gradiente, cursor, texto)

1. Crea `src/<dominio>.rs` con tipos y funciones puras; usa `Rect` y buffers del
   llamador.
2. Declara `mod <dominio>;` y reexporta solo la API pública en `lib.rs`.
3. Añade tests de host con casos límite (bordes, buffers pequeños, overflow).
4. Si el archivo supera 600 líneas, pártelo en una carpeta con `mod.rs` y
   submódulos por responsabilidad.

### Un tipo o contrato DRM nuevo

- Añádelo a `src/drm.rs` si es parte de la uAPI mínima (`DumbBuffer`, `KmsMode`,
  `PageFlip`, `DrmDevice`).
- Si el módulo crece, conviértelo en `drm/mod.rs` + `drm/dumb.rs`,
  `drm/mode.rs`, `drm/device.rs`.
- El ioctl real, el mapping y la gestión de memoria del dispositivo van en
  `kernel-drivers`/`kernel`, no aquí.

### Un driver (virtio-gpu, GOP, KMS real)

- El driver vive en `kernel-drivers` (o en `kernel` si es el backend de
  presentación) e implementa `DrmDevice` o consume `Framebuffer`.
- En este repo solo se define el contrato y, si hace falta, un mock de test.
- No añadas MMIO, PCI, DMA ni interrupciones a `kernel-gfx`.

### Un backend de presentación o de entrada

- Define el trait/contrato en `kernel-gfx` si es genérico y puro.
- La implementación que toca hardware o hace ioctls va fuera del crate.
- `InputEvent` es el formato de intercambio; el origen real (virtio-input, USB
  HID) no pertenece a este repo.

### Una feature del compositor (z-order, alpha, cursor, daño parcial)

- Empieza en `src/compositor.rs`; si crece, `compositor/` con `surface.rs`,
  `window.rs`, `compose.rs`, `tests.rs`.
- Mantén el damage como dato de salida y añade tests que comparen píxeles y
  rectángulos dañados.
- No mezcles presentación (page flip) con composición.

## Dónde van los tests

- **Unitarios**: en cada archivo, `#[cfg(test)] mod tests`; es el modelo actual
  (20 tests).
- **Layout ABI**: en `drm.rs`/`input.rs` con `size_of`/`offset_of` cuando se
  añadan structs.
- **E2E**: screenshot, input inyectado y comparación de píxeles en
  `kernel-tests`/`xtask` (fuera de este repo).
- **Benchmarks**: no hay; si se añaden, en `benches/` o en la infraestructura
  del workspace, no en `src/` de producción.

## Qué no debe entrar

- MMIO, PCI, DMA, interrupciones, ioctls o acceso a hardware.
- Drivers reales (virtio-gpu, KMS, GOP mapping): `kernel-drivers`/`kernel`.
- Syscalls, procesos, scheduler o userland.
- Wayland/wlroots, protocolo de ventanas o libinput.
- Crates externos o dependencias del workspace sin justificación.
- `unsafe` (y, si se añade por excepción, `// SAFETY:` y nota de migración).
- Estado global mutable o asignación de frames del kernel.

## Límites y convenciones

- Límite blando de 600 líneas, duro de 800; dividir por responsabilidad.
- `#[repr(C)]` en structs que modelan uAPI (`Framebuffer`, `DumbBuffer`,
  `PageFlip`, `InputEvent`, `Rect`); tests de tamaño/offset.
- Píxeles de 32 bits en `Surface`; `Color = u32` y el backend define el formato.
- Documentación en español; identificadores y comentarios técnicos en inglés.
- Sin `unwrap`/`expect`/`todo!`/`unimplemented!` fuera de tests.
