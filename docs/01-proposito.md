# Propósito y dependencias

Detalle canónico: [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §1-§2.

Gráficos de kernel: framebuffer GOP, uAPI DRM/KMS mínima, entrada evdev,
compositor software y renderizador de texto puro para la futura consola de
framebuffer. Sin aceleración real en v1 y sin acceso a hardware: opera sobre
descriptores y buffers del llamador.

## Propósito

Proveer la ruta de píxeles y eventos sin depender de un compositor externo:
geometría de framebuffer, rectángulos, damage tracking, vocabulario DRM/KMS con
un dispositivo mock probable en host, eventos de entrada, composición software
y texto (fuente 8x16, grid con subconjunto ANSI y blitting sobre framebuffer).

El crate es `no_std` (con `alloc` fuera de tests cuando lo necesita el
compositor), no usa crates externos y aplica `#![forbid(unsafe_code)]`.

## Dependencias

Ninguna. `kernel-gfx` no depende de `kernel-abi` ni `kernel-core`; los errores
del dominio son `GfxError`, `DrmError` y `GridError`. No usa crates externos.
La fuente Terminus embebida es la única pieza con licencia distinta
(OFL-1.1); ver `../NOTICE` y [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.1.

`kernel` lo reexporta como `kernel::gfx`. La integración con MMIO, PCI,
virtio-gpu, ioctls DRM y el mapeo real del framebuffer pertenece a
`kernel-drivers`/`kernel`, no a este crate.
