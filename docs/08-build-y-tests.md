# Build y tests

Detalle canónico: [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §11.

Desde la raíz del workspace:

```bash
source scripts/env.sh
cargo test -p kernel-gfx --offline
cargo clippy -p kernel-gfx --all-targets --offline -- -D warnings
```

Los tests unitarios viven en cada módulo; los de integración, en `tests/`
(`text_renderer.rs`, `fb_surface.rs`, `input_queue.rs` y `compositor.rs`, con
`std` permitido). Los e2e de screenshot/input corresponden a
`kernel-tests`/`xtask`.
