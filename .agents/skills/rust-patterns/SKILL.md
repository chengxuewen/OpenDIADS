---
name: rust-patterns
description: "Idiomatic Rust: ownership/borrowing, error handling (thiserror/anyhow), traits vs enums, concurrency, and safety. Use when choosing Rust patterns, structuring modules, or reviewing ownership and error design."
---

# rust-patterns — Idiomatic Ownership & Errors

> Borrow over clone; enums for closed sets; typed errors at library boundaries.

## Ownership & borrowing

- `&str` over `String`, `&[T]` over `Vec<T>` at call boundaries.
- Borrow first; clone only with a stated reason.
- Immutability by default; mutation explicit and local.

## Errors

- Libraries: `thiserror` enums, one per domain boundary.
- Applications: `anyhow` with `.with_context(...)`.
- No `unwrap()`/`expect()` in production paths; `?` propagates.
- Do not retry build failures; retry only transient runtime failures.

## Traits vs enums

- Closed sets (protocol messages, opcodes) -> exhaustive enums; a new variant must break the build
  (no wildcard `_` arm).
- Open extension points -> `dyn Trait`.

## Concurrency

- Prefer message-passing / channels over shared mutable state.
- Document the invariants a `Send`/`Sync` bound relies on.

## Hand-off

- Gate baseline -> `rust-engineering`; tests -> `rust-testing`.