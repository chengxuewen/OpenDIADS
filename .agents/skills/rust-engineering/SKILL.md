---
name: rust-engineering
description: "Rust workspace workflow: fmt/clippy/test gates, unsafe and C ABI review, MSRV/edition awareness, deny/licenses. Use for cross-crate Rust changes or when establishing the Rust quality baseline."
---

# rust-engineering — The Rust Gate Baseline

> Every Rust slice ends at fmt + clippy(-D) + test, green.

## Baseline gates

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check          # when deny.toml lands
```

Run via `pixi run cargo ...` (pinned) or native `cargo` (fallback); the gate legs pin pixi (D1 addendum G).

## Rules

- **MSRV/edition**: respect `[workspace.package]` (`rust-version`, `edition`); do not use newer
  features without a recorded bump.
- **unsafe**: every block carries `// SAFETY:` naming the invariant.
- **C ABI**: exhaustive enums, explicit `#[repr]`, validate pointers/lengths at the boundary.
- **version single source**: crates inherit `version.workspace = true`; a per-crate literal is a gate failure (manifest leg).

## Hand-off

- Idioms -> `rust-patterns`; tests -> `rust-testing`.
- Contract change -> `api-interface-design`.