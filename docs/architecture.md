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
| Event | priority queue: alarms, state machines, 61499 chains — ordered by (priority, insertion order), a total order (D22) | best effort |

## Documents

This file is the single entry point of the `docs/` tree.

| What | Where |
|---|---|
| Product positioning, scenarios, phasing | [`plans/product-roadmap/PLAN.md`](plans/product-roadmap/PLAN.md) |
| Bytecode contract (frozen surface) | [`contracts/opendiads-bc.md`](contracts/opendiads-bc.md) |
| RTE Phase-1 execution plan | [`plans/rte-phase1/PLAN.md`](plans/rte-phase1/PLAN.md) |
| Agent governance layer | [`plans/agent-governance-port/PLAN.md`](plans/agent-governance-port/PLAN.md) |
| Module design docs (full index) | [`modules/README.md`](modules/README.md) |
| Reference corpus + source analysis | [`reference/README.md`](reference/README.md) |
| Plans index | [`plans/README.md`](plans/README.md) |
| Outward-facing authority | `.refinfo/OpenDIADS-whitepaper.md` (read-only) |

## Modules

`docs/modules/` mirrors the donor module tree one-to-one: 41 translated design docs across
8 domains, plus our own `bc/` and `deploy/` layers. Per-layer rulings live in each
directory's `README.md`; the full index is [`modules/README.md`](modules/README.md).

| Layer | Directory | Donor domain(s) | Status |
|---|---|---|---|
| L1 | [`modules/compiler/`](modules/compiler/README.md) | `compiler/` (2) | ported; rulings |
| L2 | [`modules/bc/`](modules/bc/README.md) | none (our hub) | 3 design docs |
| L3/L4 | [`modules/runtime/`](modules/runtime/README.md) | `runtime/` (8) | ported + 3 design docs (dir carries L3 design + L4 donor ports) |
| L3 | [`modules/hal/`](modules/hal/README.md) | `hal/` (19) | ported |
| L4 | [`modules/deploy/`](modules/deploy/README.md) | none | rulings |
| L5 | [`modules/host/`](modules/host/README.md) | none | rulings |
| L5 | [`modules/agent/`](modules/agent/README.md) | `agent/` (1) | ported |
| L5 | [`modules/hub/`](modules/hub/README.md) | `hub/` (1) | ported; P3 |
| P3 | [`modules/cnc/`](modules/cnc/README.md) | `cnc/` (5) | ported; deferred (F-3) |
| frozen | [`modules/studio/`](modules/studio/README.md) | `studio/` (4) | ported; frozen (D119) |
| frozen | [`modules/ld-editor/`](modules/ld-editor/README.md) | `ld-editor/` (1) | ported; frozen (D119) |

## Open

- `odi_vm_ctx` layout: ruled — register file is a pointer to a caller-provided array
  (D23, superseding D4's inline form); multiple VM instances coexist.
- MCU scope: ruled — L4b executes programs but carries no management plane, network or
  hot update (D17, superseding D6).
- MISRA/GJB: licensed tooling or an explicitly abandoned compliance gate.