# Reproducible Build / 可重現建置

Creator: HHHuang. License: MIT.

## Requirements
- Rust stable (edition 2021), `curl` on PATH at runtime.

## Build
```bash
cargo build --release --locked
# binary: target/release/taiwan-air-quality
cargo test --locked
```

- `Cargo.lock` is committed; `--locked` pins exact dependency versions.
- Release profile: `opt-level=3`, fat LTO, `codegen-units=1`, stripped.
- mimalloc is a default feature; build without it via
  `cargo build --release --locked --no-default-features`.
- Runtime env for mimalloc services (as in `systemd/`):
  `MIMALLOC_ARENA_EAGER_COMMIT=0`, `MIMALLOC_PURGE_DELAY=0`.

## Run
```bash
export MOENV_API_KEY=your-api-key        # user-supplied, never commit
export CWA_API_KEY=your-cwa-key          # optional (UV)
IDLE_TIMEOUT_SECS=0 ./target/release/taiwan-air-quality   # http://127.0.0.1:8928
```
`IDLE_TIMEOUT_SECS` defaults to 600 (socket-activation friendly); set `0` to
run resident. `PORT` overrides 8928 when not socket-activated.
`AIR_QUALITY_DATA_DIR` overrides the local `data/` directory.

## Verify a release
See `docs/SIGNING.md` (SHA256 + cosign) and `docs/SBOM.md` / `docs/AUDIT.md`.
