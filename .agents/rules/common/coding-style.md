# Coding Style

> Always-on. Mirror rule: this common file is inherited by language packs (Rust overrides where idioms differ).

## Immutability (CRITICAL)

ALWAYS create new values, NEVER mutate existing ones in place:

```
WRONG:  modify(original, field, value) -> changes original in-place
CORRECT: update(original, field, value) -> returns a new copy with the change
```

## Core Principles

- **KISS** -- prefer the simplest solution that works; avoid premature optimization.
- **DRY** -- extract repeated logic when repetition is real, not speculative.
- **YAGNI** -- do not build features or abstractions before they are needed.

## File Organization

MANY SMALL FILES > FEW LARGE FILES: high cohesion, low coupling; 200-400 lines typical, 800 max.

## Error Handling

Handle errors explicitly at every level; never silently swallow. Retry only transient failures
(connection refused, timeout, 503) with exponential backoff + jitter; never retry auth/validation
(4xx) or build-tool failures (fix the root cause).

## No Hardcoded Values (CRITICAL)

NEVER hardcode ports, hostnames, IPs, URLs, secrets, timeouts, or buffer sizes -- use config,
environment, or named constants. A temporary hardcode MUST carry a `TODO:` marker, else it blocks.

## Code Quality Checklist

- [ ] Readable and well-named
- [ ] Functions small (< 50 lines); files focused (< 800 lines)
- [ ] No deep nesting (> 4 levels)
- [ ] Errors handled explicitly; no mutation
- [ ] No hardcoded values