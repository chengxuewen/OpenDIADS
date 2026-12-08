# Rust Testing

> This file extends [common/testing.md](../common/testing.md) with Rust-specific content.

## Frameworks

- Unit tests: `#[cfg(test)]` modules in the same file.
- Integration tests: `crates/<crate>/tests/`.
- `cargo test --workspace` in the gate.

## What to test

- Every public function with a branch, loop, parser, money/security path, or a whole new module.
- Golden-frame / round-trip tests for the bytecode contract boundary (whitepaper section 5).

## Structure

- AAA (Arrange-Act-Assert); descriptive test names stating the behaviour.
- A failing test first (TDD) for behaviour changes.

## Positive control for zero-count claims

Before "0 warnings / 0 failures", prove the suite actually ran the target (a seeded failing test must
turn red). A bare zero is not proof the test executed.

## Executable checks

```bash
cargo test --workspace
```