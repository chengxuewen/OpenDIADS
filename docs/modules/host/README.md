# L5 — Host Extensions

> Status: not started. The integration surface outside the runtime; each extension is a
> separate crate.
>
> This page states what is **ruled**, what is **missing**, and what unlocks each gap.

## Design documents

| Where | What |
|---|---|
| [`../agent/`](../agent/README.md) | Agent (supervision tree) — reference ported; corroborates D14 |
| [`../hub/`](../hub/README.md) | Hub (fleet platform) — reference ported, deferred to P3 |

## What is ruled

| Item | Ruling | Source |
|---|---|---|
| Extensions named so far: modbus, hart, amw-zenoh, agent, runtime-client, dap-adapter, diag | yes | architecture.md overview, AGENTS.md repo role, the V16 crate map (D46) |
| Each extension is its own crate under `crates/` | yes | roadmap §6 L5; full inventory: [`crates.md`](../crates.md) |
| Extensions enter through the L3 capability table; no reverse dependency on L3 internals | yes | this module's boundary (T-2 spirit) |
| Modbus on real hardware is the P1 proof; the rest are P3 | yes | roadmap §7 P1/P3 |
| DAP debugging is a host L5 extension; the core exposes four primitives only (step, ctx read/write, pc-equality breakpoint, pause flag); debug info is compiler-emitted metadata | yes | R4, 2026-12-09 (D24 corollary) |
| Distributed layer (61499, zenoh transport, cross-node clock sync) is deferred | F-3, F-6 | decisions D2 |

## What is missing, and what unlocks it

| Gap | Blocking? | Unlocked by |
|---|---|---|
| The shape of the L3 capability table (what an extension actually binds to) | **yes, for every extension** | the `odi_vm_ctx` / capability decision in L3 (runtime README open question 1/3) |
| Extension discovery: compile-time registration vs runtime loading | no | lean: compile-time; a ruling when the second extension lands |
| Per-protocol design (modbus register mapping, hart burst, zenoh key space) | no | the extension's own crate; not an architecture blocker |
| Agent's relationship to the runtime (control plane vs peer) | no | P3; the reference design calls it a supervisor |
| Whether any extension may inject into L3's dispatch (answer expected: no) | yes, by principle | already answered: no. A discovered branch in L3 means the boundary was drawn wrong. |

The real dependency: **L5 cannot be designed before L3 publishes its capability table.**
Extension design that runs ahead of that table is speculative. That is why this page stops
at the boundary rule and does not sketch modbus register maps.

## Dependencies

`runtime` — the public capability interface only.

## Not responsibilities

- No reverse dependency on L3 internals.
- No extension-specific `if` branches inside L3.
- No protocol work in Phase 1 (P1 is modbus-on-hardware only; the rest is P3).

## Acceptance (when an extension exists)

```
cargo test -p opendiads-modbus
# negative: with the extension not mounted, the capability call returns
# "unavailable" -- not a crash
```

## Open questions

1. Capability table shape: static declaration in L3 (D5).
2. Compile-time extension discovery (D13).
3. Agent: control-plane supervisor (D14).