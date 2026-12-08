# Performance

## Context window management

Avoid the last 20% of the context window for large refactors, multi-file features, and complex
debugging. Single-file edits, independent utilities, docs, and simple fixes are lower-sensitivity.

## Performance is a gate at stage boundaries

Do not optimize prematurely (KISS/YAGNI). When a change touches a hot path, measure before and
after with a reproducible command; report the numbers, not an impression.

## Build troubleshooting

If the build fails: read the error, fix incrementally, verify after each fix. Build-tool failures are
not transient -- do not wrap a build in retry logic; fix the root cause.

## Executable checks

```bash
# Verify: no unwrap abuse in non-test Rust
grep -rn "unwrap()" --include="*.rs" crates/ 2>/dev/null | grep -v "test" | grep -v "// OK" || true
```