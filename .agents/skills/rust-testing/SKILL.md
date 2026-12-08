---
name: rust-testing
description: "Rust testing patterns: unit/integration tests, async testing, property-based testing, mocking, coverage, TDD discipline. Use when adding or changing Rust tests or establishing a crate's test strategy."
---

# rust-testing — Prove Behaviour in Rust

> A test you never ran is not a test; a coverage number without a positive control is not proof.

## Layers

- Unit: `#[cfg(test)]` modules in the same file.
- Integration: `crates/<crate>/tests/`.
- Property-based: `proptest`/`quickcheck` for parsers and invariants.

## Rules

- TDD: failing test first (RED), minimal pass (GREEN), refactor.
- AAA structure; descriptive names ("returns empty when no match").
- Async: use a deterministic runtime where possible; avoid real sleeps.
- Coverage is judged at a boundary, with a seeded positive control proving the suite ran.

## Gates

```bash
cargo test --workspace
cargo test -p <crate> --features <f>
```

## Hand-off

- Skeleton from a spec -> `test-harness`.
- A failing case to diagnose -> `debugging-and-error-recovery`.