# Rust Patterns

> This file extends [common/patterns.md](../common/patterns.md) with Rust-specific content.

## Error strategy

- Library crates: `thiserror` enums, one per domain boundary.
- Binary crates: `anyhow::Result` with contextual messages.
- Do not re-wrap build-tool errors in retry logic (they are not transient).

## Enum dispatch over trait objects

- Prefer exhaustive enums for closed sets (protocol messages, bytecode opcodes); a new variant must
  break the build, not silently fall through a `_` arm.
- Use `dyn Trait` for open extension points only.

## Iterator style

- Chain iterators over manual index loops where it reads clearly; collect at the boundary.

## Module layout

- `lib.rs` thin; logic in focused modules; re-export the public surface explicitly.