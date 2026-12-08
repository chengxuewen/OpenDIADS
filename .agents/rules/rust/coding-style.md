# Rust Coding Style

> This file extends [common/coding-style.md](../common/coding-style.md) with Rust-specific content.

## Toolchain

- Edition 2024 where the MSRV allows; `cargo clippy -- -D warnings` in the gate.
- `cargo fmt --all -- --check` (always with a file scope in interactive edits -- never workspace-wide
  while agents run elsewhere).
- Toolchain via pixi (`pixi run cargo ...`); native `cargo` is the documented fallback (R2).

## Errors

- Libraries: `thiserror` typed errors. Applications: `anyhow` with `.with_context(...)`.
- No `unwrap()` / `expect()` in production paths; use `?`. Test-only `unwrap()` is acceptable.
- Business-critical enums use exhaustive `match` -- no wildcard `_` arm that hides a new variant.

## Ownership & borrowing

- `&str` over `String`, `&[T]` over `Vec<T>` at call boundaries.
- Borrow over clone; clone only with a stated reason.
- Immutability by default; mutation is explicit and local.

## Unsafe

- Every `unsafe` block carries a `// SAFETY:` comment stating the invariant that makes it sound.

## File size

- 200-400 lines typical, 800 max. Extract modules (high cohesion, low coupling).

## Executable checks

```bash
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```