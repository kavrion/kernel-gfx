# kernel-gfx — documentación técnica

## 1. Propósito

Proveer la ruta de píxeles y eventos de kernel sin depender de un compositor
externo: descriptor de framebuffer, DRM/KMS mínimo, entrada y composición
software con damage tracking.

## 2. Capa y dependencias

- Capa: servicios gráficos (F4).
- Depende de: `kernel-abi` (tipos), `kernel-core` (errores).
- Consumido por: `kernel` y `kernel-user` (compositor).
- `no_std` + `alloc`; **sin `unsafe`** en este crate.

## 3. Modelo

```
Framebuffer (GOP/DRM)      Surface (CPU)
        │                       │
        └──── Compositor ───────┘
                 │
             DamageList  → backend (KMS page flip / fb)
```

- `Framebuffer` describe geometría y escribe en un `&mut [u8]`.
- `Surface` es un `Vec<u32>` de píxeles CPU.
- `Compositor` compone ventanas visibles, recorta al screen y devuelve el daño.

## 4. DRM/KMS

| Estructura | Uso |
|---|---|
| `DumbBuffer` | petición/respuesta de `CREATE_DUMB` |
| `KmsMode` | modo de pantalla |
| `PageFlip` | flip de framebuffer |
| `DrmDevice` | trait que implementa el driver |

Los ioctls reales (`DRM_IOCTL_MODE_*`) se implementan en `kernel-drivers`/kernel en
F4; aquí solo viven los tipos y el contrato.

## 5. Entrada

- `InputEvent` replica `struct input_event` (24 B).
- Códigos de teclas Linux (`key::*`), modificadores y tipos evdev.
- virtio-input y USB HID producen estos eventos; libinput es userland.

## 6. Compositor

- `add_window`, `window_mut`, `damage_window`, `compose`.
- `compose` limpia el buffer, pinta ventanas visibles recortadas y devuelve
  `DamageList`.
- Damage tracking: merge de intersecciones, tope de 16 rectángulos.
- Sin vsync ni page flip aquí: eso es backend.

## 7. Rendimiento

- 60 FPS en 1080p para compositor software simple (objetivo QEMU).
- Redibujar solo daño; evitar copias completas.
- Surface por ventana; sin reasignar en cada frame.
- Medir con `xtask`/screenshot y benchmarks.

## 8. Testing

- Unit tests de host: rect, damage, framebuffer bounds, key codes, compositor.
- E2E F4: input inyectado + comparación de píxeles (screenshot).
- 24 h de compositor sin fugas.

## 9. Próximos pasos

1. `DrmDevice` real con ioctls KMS/dumb.
2. virtio-gpu 2D.
3. Backend de presentación (page flip o copia al FB).
4. Wayland/wlroots o protocolo propio mínimo.
5. Mesa llvmpipe/EGL.
