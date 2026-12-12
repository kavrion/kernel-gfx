# kernel-gfx

Gráficos de kernel: framebuffer GOP, uAPI DRM/KMS mínima, entrada evdev,
compositor software y renderizador de texto puro para la futura consola de
framebuffer. Sin aceleración real en v1 y sin acceso a hardware: opera sobre
descriptores y buffers del llamador.

Estado: F4.0 (texto), F4.1 M3 (DRM/KMS), F4.2 core (entrada) y F4.3 core
(compositor) implementados y testeados en host; 103 tests (78 unitarios + 25 de
integración). Crate puro, sin I/O ni aceleración.

| Página | Contenido |
|---|---|
| [docs/01-proposito.md](docs/01-proposito.md) | Propósito, alcance y dependencias. |
| [docs/02-modulos.md](docs/02-modulos.md) | Tabla de módulos y organización de `drm`. |
| [docs/03-uso-rapido.md](docs/03-uso-rapido.md) | Ejemplos de consola de texto y dumb scanout. |
| [docs/04-compositor.md](docs/04-compositor.md) | Compositor, ventanas, widgets y presentación en userland. |
| [docs/05-drm-kms.md](docs/05-drm-kms.md) | uAPI DRM/KMS, rutas libdrm y glue de `/dev/dri/card0`. |
| [docs/06-limites.md](docs/06-limites.md) | Límites del renderizador, del compositor y DRM. |
| [docs/07-estado.md](docs/07-estado.md) | Estado, implementado, pendiente y límites de entrada. |
| [docs/08-build-y-tests.md](docs/08-build-y-tests.md) | Comandos de test, clippy y ubicación de la suite. |
| [docs/09-licencia-y-referencias.md](docs/09-licencia-y-referencias.md) | Documentación relacionada, licencia y workspace. |
| [docs/README.md](docs/README.md) | Portal de documentación, mapa por tareas y estado. |

Licencia: doble GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; la tabla de glifos Terminus es OFL-1.1 (ver `NOTICE`).

Workspace: parte del workspace de kernel; los crates entre repos usan dependencias `path` hermanas (`../kernel-*`).
