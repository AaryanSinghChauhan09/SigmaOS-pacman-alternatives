# SigmaOS-pacman-alternatives

update-alternatives model: link groups, priority-based selection, auto/manual mode.

## Status & Architecture
- **Maturity:** `Beta`
- **Provides:** `alternatives-db`, `link-group`, `priority-selection`
- **Depends On:** None declared
- **Test Evidence:** 16 tests green; CLI e2e verified (install/remove/auto/manual/show/list, slave links, JSON persistence)
- **Source Modules:** `src/alternatives.rs`, `src/lib.rs`, `src/main.rs`

## Verification
```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
