# L5 — Host Extensions

> Ruling sync (D227-D251): D239 adds the unified key/session/authn/replay contract; D240
> makes local/supervisor/timeout safety stops bypass gateway auth and fail-closed audit while
> restart/mutation/remote stop stay fail-closed; D241 adds privacy/redaction/retention and
> secure-by-default endpoints; D242 treats host/CLI/DAP inputs and paths as untrusted with
> centralized limits; D244 places OPC UA/fieldbus standard adapters at host/L5; D207 audit/
> diagnostic split stays; D247 verifies negative/security cases; D251 sequences host slices
> behind the walking skeleton. Implementation/tests owed.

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
| DAP debugging is a host L5 extension; v2 exposes public core debug APIs/snapshots and API-only mutation through the D191 gateway/durable audit (D219), not direct raw core writes; raw ctx offsets are authoritative only suspended/stopped; compiler emits debug metadata | yes, supersedes four primitives sketch | R4/D24 corollary, D198, D219 |
| High-privilege host operations (force/clear, write, pause/resume/step/breakpoints, stop/restart, reload/warm update/boot switch, security/deployment config) go through the authenticated/authorized/replay-protected security gateway with synchronous durable append-only tamper-evident fail-closed privileged audit; diagnostic/telemetry logs are async/droppable and never audit evidence (D191/D206/D207) | yes, owed | D191, D206, D207 |
| Host I/O duties: one tick-boundary coordinator/I/O order, bounded D213 snapshot publication, D214 force overlay, bus quiesce, stop/join/readback, D220 one-shot stop-readback status, D211 hardware supervisor early trigger, D212 protected boot token/reset cause reading, D225 host clock correlation/loss reporting; host reads task data via D131/D190 accessors, never parses image tables | yes, owed | D131, D148, D153, D174, D190, D210-D213, D220, D225 |
| Host/L5 owns 61499 event routing/object tables via explicit adapter to D194 task-event latches; CNC/G-code motion service sits host/L5 hard-RT/pass-external; VM never synchronously calls host/native/network/slow-ring tables (D223) | yes, direction ruled; concrete 61499/CNC P3 specs owed | D25, D42, D43, D223 |
| Distributed layer (61499, zenoh transport, cross-node clock sync) is deferred | F-3, F-6 | decisions D2 |

## What is missing, and what unlocks it

| Gap | Blocking? | Unlocked by |
|---|---|---|
| The shape of the L3 capability table (what an extension actually binds to) | **yes, for every extension** | v2 capability surface is ruled as D171 exact-pair public headers/APIs (ctx/runtime/caps/control-block/debug/snapshot/readback), D192 caps, D219 debug API and D223 native-block registry; concrete header/binding slices owed after explicit approval |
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