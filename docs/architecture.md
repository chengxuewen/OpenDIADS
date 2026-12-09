# OpenDIADS — Architecture

> Status: living. The five-layer split is ruled; implementations land phase by phase.

## Overview

OpenDIADS is an open-source distributed industrial automation development system:
*one program, simulator and steel.*

Two repositories, one contract between them:

```
OpenDIADS (this repo, Rust)            OpenDIADS-RTE (separate repo, C89)
  L1 toolchain: 6 IEC 61131-3           L3 runtime core: register VM
     compilers + G-code + DAP             cycle/event scheduler, HAL, AMW
  L5 host extensions: modbus,           L4a/L4b: Linux/edge + MCU/RTOS
     hart, zenoh, agent                  include/opendiads_bc.h  <-- the hub (L2)
                    \                       /
                     generation -> bytecode -> execution
```

**The hub is the bytecode contract**, not either side. The Rust toolchain emits bytes; the
C89 runtime executes them. Once frozen, the two sides evolve independently.

## Ruled shape

| Decision | Effect |
|---|---|
| Rust toolchain in this repo, C89 core in `OpenDIADS-RTE` | two build systems, two gate sets, priced in |
| C89 first (F-1) | the contract is defined before an implementation can define it |
| No donor code ported in (F-2) | the donors are read-only reference; cross-checks run against them in place |
| C89 runtime has no file-scope mutable state (T-2) | multiple VM instances per process; all state via `odi_vm_ctx *` |
| Rust binds the header, never mirrors it (T-1/T-2) | `opendiads-bc` constants -> `opendiads-rte-sys` generated FFI -> `opendiads-rte` wrapper |
| `project.yaml` single file + `includes` (F-4) | one project entry point, no invented format |

## Scheduling model

One programming model (all events; a cyclic task is a function block subscribed to a timer
event), two execution tiers:

| Tier | Model | Real-time |
|---|---|---|
| Hard real-time | dedicated thread, PREEMPT_RT | bounded jitter, never the event scheduler |
| Event | priority queue: alarms, state machines, 61499 chains | best effort |

## Documents

| What | Where |
|---|---|
| Product positioning, scenarios, phasing | [`plans/product-roadmap/PLAN.md`](plans/product-roadmap/PLAN.md) |
| Bytecode contract (frozen surface) | [`contracts/opendiads-bc.md`](contracts/opendiads-bc.md) |
| RTE Phase-1 execution plan | [`plans/rte-phase1/PLAN.md`](plans/rte-phase1/PLAN.md) |
| Agent governance layer | [`plans/agent-governance-port/PLAN.md`](plans/agent-governance-port/PLAN.md) |
| Module design docs | [`modules/README.md`](modules/README.md) |
| Outward-facing authority | `.refinfo/OpenDIADS-whitepaper.md` (read-only) |

## Open

- `odi_vm_ctx` layout (register file inline vs caller array) — settles when the RTE header
  is transcribed.
- MCU scope: full control program, or acquire-and-report only (decides whether L4b exists).
- MISRA/GJB: licensed tooling or an explicitly abandoned compliance gate.