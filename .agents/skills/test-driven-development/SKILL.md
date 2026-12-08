---
name: test-driven-development
description: "Red-green-refactor: write the failing test first, make it pass minimally, then refactor under the gate. Use before any new feature or bug fix where behaviour changes."
---

# test-driven-development — Red, Green, Refactor

> A behaviour change starts with a failing test, not with code.

## Cycle

1. **RED** — write the test that expresses the intended behaviour; run it; it must FAIL.
2. **GREEN** — write the minimal code to pass; run it; it must PASS.
3. **REFACTOR** — improve under a green gate; re-run.
4. **Verify** coverage at the layer boundary (not a bare zero count — positive control first).

## Rules

- One behaviour per cycle; do not batch several behaviours into one red.
- The test names the behaviour ("returns empty when no match").
- A test you never ran is not a test.
- For a bug fix: reproduce the bug as a failing test first, then fix it.

## Verification

```bash
cargo test -p <crate>          # Rust
cargo test --workspace         # after a multi-crate slice
```

## Hand-off

- Coverage skeleton from a spec -> `test-harness` (P2 skill).
- The failing behaviour is a mystery -> `debugging-and-error-recovery`.
- Multi-file rollout -> `incremental-implementation`.