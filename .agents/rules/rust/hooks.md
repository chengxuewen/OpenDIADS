# Rust Hooks

> This file extends [common/hooks.md](../common/hooks.md) with Rust-specific content.

## PostToolUse (after editing a .rs file)

Run the narrowest check that proves the edit:

```bash
cargo check -p <crate>            # 5-15s
```

Before declaring a slice done:

```bash
cargo test -p <crate>
cargo clippy -p <crate> -- -D warnings
```

## Format discipline

Never run a workspace-wide `cargo fmt` from an interactive edit -- scope it to the changed files.
A workspace-wide format while subagents run elsewhere rewrites their working tree (edit-safety).

## Verification order

1. `cargo check -p <crate>` (syntax + type)
2. `cargo test -p <crate>` (behaviour)
3. `cargo clippy -p <crate> -- -D warnings` (lint)
4. only then stage the change.

## Native fallback

When pixi is unavailable, the same commands run under the system toolchain: `cargo check`,
`cargo test`, `cargo clippy`. Keep both documented; do not make pixi the only path.