# L3 — Runtime

> Status: not started.
> The only place that executes L2 bytecode. Host-capability provider and gatekeeper.

## What it is

The C89 runtime core lives in the separate `OpenDIADS-RTE` repo. This module
describes the runtime side of the split: load bytecode, validate it, execute it.

## Responsibilities

- Load and validate bytecode (reject unknown major version).
- Execute, manage memory, and report errors.
- Declare the host-capability table that L5 plugs into.

## Not responsibilities

- No source parsing.
- No built-in business extensions (modbus and friends all go through L5).
- No persistent scheduling (that is L4/L5).

## Dependencies

`bc`.

## Status

Not started. P1 target: run `examples/hello.bc`.

## Acceptance

```
cargo run -p runtime -- --bc spec/bc/examples/hello.bc
rejection: tampered version number -> explicit error, no execution
```

## Open questions

1. Single-threaded or thread-pool start (lean: single-threaded first, correctness first).
2. Capability table as static declaration or as runtime-injected startup parameters.