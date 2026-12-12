# Licencia y referencias

## Documentación

- [`README.md`](README.md): índice y estado.
- [`tecnica.md`](tecnica.md): índice de las páginas técnicas y regla de lectura.
- Páginas técnicas: [`01`](tecnica/01-modelo-framebuffer.md),
  [`02`](tecnica/02-drm-kms-uapi.md), [`03`](tecnica/03-input-evdev.md),
  [`04`](tecnica/04-compositor-damage.md), [`05`](tecnica/05-texto-fuente-fb.md)
  y [`06`](tecnica/06-rendimiento-tests-limites.md).
- [`estructura.md`](estructura.md): árbol, responsabilidades y dónde
  añadir un primitivo, un tipo DRM o un backend.

## Licencia

Doble licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor <x@xscriptor.com>. Ver `../LICENSE`, `../LICENSE-GPL-3.0` y `../COMMERCIAL.md`.

La tabla de glifos embebida deriva de Terminus Font, Copyright (C) 2020 Dimitar
Toshkov Zhekov, con Reserved Font Name "Terminus Font", bajo SIL Open Font
License 1.1. El texto completo de la OFL-1.1 y la procedencia (fichero fuente,
SHA-256, revisión y método de extracción) están en `../NOTICE`; el resumen técnico,
en [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.

## Workspace

Este repositorio forma parte del workspace de kernel. Los crates cruzan a otros
repos con dependencias `path` hermanas (`../kernel-*`); para construir hay que
tener el workspace completo.
