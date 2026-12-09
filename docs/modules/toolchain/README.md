# L1 — Toolchain

> Status: not started.
> Source -> L2 bytecode. The producer of diagnostics.

## What it is

The L1 toolchain compiles source into bytecode that conforms to the L2 contract.
It is the source-facing side of the split: 6 IEC 61131-3 compilers plus the
G-code compiler and the DAP adapter live here.

## Responsibilities

- Lexer, parser, semantic checks for each source language.
- Emit a product that conforms to the L2 contract.
- Emit structured diagnostics (file, line, column, error code).

## Not responsibilities

- No execution and no profiling.
- No awareness of the target environment's resource limits (that is L4).

## Dependencies

`bc` (read-only use of the spec and validator).

## Status

Not started. P0 runs in parallel with `bc`, doing only hello-level code.

## Acceptance

```
cargo run -p toolchain -- examples/hello.src -o out.bc
diagnostics: error codes stable, same input -> same output (no timestamp / RNG)
```

## Open questions

1. Error-code numbering scheme (proposal: 1xxx / 2xxx / 3xxx by phase).
2. Whether an `--emit-ast` mode is needed for debugging.