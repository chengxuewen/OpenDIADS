# Common Patterns

## Skeleton projects

When implementing new functionality, search for battle-tested skeletons first, evaluate in parallel
(security, extensibility, relevance), adopt the best match, iterate within its structure.

## Design patterns

- **Repository pattern** -- encapsulate data access behind a consistent interface; business logic
  depends on the abstract interface, not the storage.
- **API response envelope** -- consistent shape: a success/status indicator, a data payload
  (nullable on error), an error message (nullable on success), and pagination metadata.

## Rust idioms (see rust/patterns.md for depth)

- Errors: `thiserror` for libraries, `anyhow` for applications.
- Borrow over clone; `&str` over `String`, `&[T]` over `Vec<T>` at call boundaries.

## Executable checks

```bash
# Verify: no oversized source files
find crates/ -name "*.rs" -exec wc -l {} + 2>/dev/null | awk '$1>800{print}'
```