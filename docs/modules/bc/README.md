# L2 — Bytecode Contract

> Status: spec written; implementation not started.
> This module is the hub of the five-layer split.

## What it is

The single exchange format between L1 (toolchain) and L3 (runtime). It is the
only layer that does not exist in the donor: the donor compilers emit
runtime-private structures, while OpenDIADS pins a frozen bytecode before either
side is built.

The frozen surface is `docs/contracts/opendiads-bc.md`.

## Responsibilities

- Define the file header, section table, and version-number rules.
- Provide the minimal reader/writer (validation only, no execution).
- Maintain a minimal reproducible round-trip example under `examples/`.

## Not responsibilities

- No execution semantics (that is L3).
- No optimization or profile data (that is L1 internals).
- No forward compatibility beyond the declared minor version.

## Dependencies

None. This module must not depend on any other crate in the repo.

## Status

Not started. It is the first deliverable of P0.

## Acceptance

```
cargo test -p bc
round-trip: example -> read -> write -> bytes identical
```

## Open questions

1. Section table as fixed offsets or as a variable-length list.
2. Constant-pool de-duplication: defer to v1 or v2 (lean: defer to v2).