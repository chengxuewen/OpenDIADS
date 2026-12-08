---
name: debugging-and-error-recovery
description: "Systematic debugging: reproduce, capture evidence, localize the layer, narrow with bisect or a minimal input, fix minimally, prove the fix, record the lesson. Use for test failures, runtime errors, or any 'it does not work' report."
---

# debugging-and-error-recovery — Reproduce, Localize, Fix, Prove

> Do not guess. Reproduce first, then narrow the search by evidence.

## Steps

1. **Reproduce** deterministically; record the exact command and output.
2. **Capture evidence** — the error, the log lines, the failing input.
3. **Localize the layer** — which component/boundary actually fails (do not fix the symptom).
4. **Narrow** — git bisect, a minimal reproducer, or a single-variable experiment.
5. **Fix minimally** — the root cause, once, in the shared code (not every caller).
6. **Prove** — the failing case now passes; the surrounding suite stays green.
7. **Record** — write the pitfall to `.agents/memorys/pitfalls.md` (five-part form).

## Anti-patterns

- Changing code before reproducing (you fix a guess).
- Stacking fixes on an unverified failure (edit-safety: STOP, re-read, restore).
- Attributing to a library before verifying the protocol/fact layer.

## Verification

```bash
cargo test -p <crate>
```

## Hand-off

- Decide whether the fix is worth it -> `think-before-act`.
- Performance regression -> `performance-optimization`.
- Durable lesson -> `lesson-review`.