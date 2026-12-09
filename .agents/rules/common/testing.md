# Testing Requirements

## Test Coverage: no coverage gate yet (cargo-test green is the current bar; the coverage gate lands with the first crates)

80% hard is ACTIVE, measured at stage/acceptance boundaries; runtime bins + fixture
crates are boundary-excluded from the denominator (reference precedent; no local equivalent yet
false-FAIL; the metric definition is part of the claim).
Tool: cargo test --workspace (pixi-routed); a coverage tool is chosen when the first crates land.

Test Types (ALL required):
1. **Unit Tests** - Individual functions, utilities, components
2. **Integration Tests** - API endpoints, database operations
3. **E2E Tests** - Critical user flows (framework chosen per language)

## Test-Driven Development

MANDATORY workflow:
1. Write test first (RED)
2. Run test - it should FAIL
3. Write minimal implementation (GREEN)
4. Run test - it should PASS
5. Refactor (IMPROVE)
6. Verify coverage: cargo test --workspace green

## Troubleshooting Test Failures

1. Use **tdd-guide** agent
2. Check test isolation
3. Verify mocks are correct
4. Fix implementation, not tests (unless tests are wrong)

## Agent Support

- **tdd-guide** - Use PROACTIVELY for new features, enforces write-tests-first

## Test Structure (AAA Pattern)

Prefer Arrange-Act-Assert structure for tests:

```typescript
test('calculates similarity correctly', () => {
  // Arrange
  const vector1 = [1, 0, 0]
  const vector2 = [0, 1, 0]

  // Act
  const similarity = calculateCosineSimilarity(vector1, vector2)

  // Assert
  expect(similarity).toBe(0)
})
```

### Test Naming

Use descriptive names that explain the behavior under test:

```typescript
test('returns empty array when no markets match query', () => {})
test('throws error when API key is missing', () => {})
test('falls back to substring search when Redis is unavailable', () => {})
```

## Metric Integrity (orchestrator rule, 2026-10-19)

Any metric an agent reports (coverage %, test totals, timing) gets RE-COMPUTED with the
orchestrator's own parser before it can move a gate - the S2-M4 "core 81.33" was a
different aggregation, rejected; the honest 78.52 kept the hook armed until real
payment. The metric definition is part of the claim.

## Zero-count assertions need a positive control first

Before reporting any "0 warnings / 0 errors / 0 matches" result, first prove the target path was
actually exercised (a positive control: `grep -c '<marker>' > 0`, or a seeded defect that must be
caught). Only then does a `== 0` check count as a pass. A bare zero count is not verification.

**Verify**: the positive control's output (> 0) is captured in the same transcript as the zero
assertion; no control, no claim.

## Runnable Check

```bash
# Verify: tests pass (pixi-routed; native fallback below when pixi is absent)
pixi run cargo test --workspace
cargo test --workspace
# Verify: coverage (boundary exclusions per the reference precedent)
pixi run cargo test --workspace 2>/dev/null || cargo test --workspace 2>/dev/null || echo "cargo unavailable (native fallback)"
cargo tarpaulin --workspace 2>/dev/null || echo "tarpaulin not installed"
```
