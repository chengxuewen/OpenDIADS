---
name: incremental-implementation
description: "Thin vertical slices: implement -> test -> verify -> commit per slice, each leaving the workspace compilable and green. Use for multi-file, multi-crate changes or any change touching 2+ crates."
---

# incremental-implementation — Thin Slices

> One slice at a time; each slice leaves the workspace green.

## Slice cycle

```
Implement -> check -> test -> commit -> next slice
```

## Verify per slice type

| Slice type | Commands |
|---|---|
| single-crate lib | `cargo check -p <crate> && cargo test -p <crate>` |
| multi-crate | `cargo check --workspace && cargo test --workspace` |
| feature-gated | `cargo check -p <crate> --features <f>` |
| bytecode contract | golden-frame round-trip (whitepaper section 5) |

## Rules

- Each slice is independently revertable.
- Do not mix an unrelated change into a slice.
- Commit per slice with a conventional message (C3).

## Hand-off

- Each slice needs a test first -> `test-driven-development`.
- Cross-crate contract change -> `api-interface-design`.
- Rollout decision -> `shipping-and-launch` (P2 skill).