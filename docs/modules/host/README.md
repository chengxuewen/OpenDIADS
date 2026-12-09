# L5 — Host Extensions

> Status: not started.
> The integration surface outside the runtime. Each extension is a separate crate.

## What it is

The host-extension layer: modbus, hart, zenoh, agent, and similar adapters. Each
extension adapts one external protocol to the runtime capability table.

## Responsibilities

- Protocol adapters for modbus, hart, zenoh, agent, and their peers.
- A unified registration form: read the L3 capability table, declare what it needs.

## Not responsibilities

- No reverse dependency on the internals of L3.
- No extension-specific branches left inside L3 (a discovered branch means the
  boundary was drawn wrong).

## Dependencies

`runtime` (the public capability interface only).

## Status

Not started. P3 starts with modbus, one at a time.

## Acceptance

```
cargo test -p host-modbus
negative: when the extension is not mounted, the call returns "unavailable",
          not a crash
```

## Open questions

Extension discovery: compile-time registration or runtime loading
(lean: compile-time, simpler).