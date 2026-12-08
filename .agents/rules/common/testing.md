# Testing Requirements

## Minimum test coverage: 80%

Test types (all required where applicable): unit, integration, E2E (critical flows).

## TDD workflow

1. Write test first (RED)  2. Run -- it should FAIL  3. Minimal implementation (GREEN)
4. Run -- it should PASS  5. Refactor  6. Verify coverage.

## Test structure (AAA)

Arrange-Act-Assert; descriptive names that explain the behaviour under test.

## Zero-count assertions need a positive control first

Before reporting any "0 warnings / 0 errors / 0 matches" result, first prove the target path was
actually exercised (a positive control: `grep -c '<marker>' > 0`, or a seeded defect that must be
caught). Only then does a `== 0` check count as a pass. A bare zero count is not verification.

**Verify**: the positive control's output (> 0) is captured in the same transcript as the zero
assertion; no control, no claim.

## Executable checks

```bash
# Verify: tests pass (native fallback if pixi absent)
cargo test --workspace
# Verify: coverage (if tarpaulin present)
cargo tarpaulin --workspace 2>/dev/null || echo "tarpaulin not installed"