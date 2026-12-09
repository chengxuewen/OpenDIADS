# Runtime — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/runtime/` (8 files, 3,206
> lines). Read directly; records what the donor runtime does, what OpenDIADS takes, and
> where we differ. Not a translation, not a product claim.

## 1. What the donor runtime is

The execution substrate of a soft-PLC / industrial-control runtime. Eight design docs
cover: alarm management, recipe management, upgrade strategy, hardware requirements,
observability, IPC security, panel architecture, and audit logging. The through-line:
deterministic RT execution + multi-process complement (Agent / Runtime / Panel / Debug).

## 2. Domain docs and their load-bearing content

| Doc | Lines | Core content | Maps to |
|---|---|---|---|
| `alarm-management-design.md` | 47 | ISA-18.2 alarm lifecycle; 5 priorities; operator response | L3 (observability sibling) |
| `recipe-management-design.md` | 40 | TOML recipe; parameter set -> HAL signal mapping; lifecycle | L3 (config) |
| `upgrade-strategy.md` | 282 | SemVer; FlatBuffers schema migration; hot-swap; brownout; rollback | L3/L4 |
| `hardware-requirements.md` | 402 | 3-tier hardware; PREEMPT_RT; cyclictest; CPU isolation | L4 (deploy) |
| `observability-design.md` | 567 | Health endpoint; Prometheus; structured log; alerting | L3 |
| `ipc-security-design.md` | 495 | UDS SO_PEERCRED; HMAC token; mTLS; RBAC | L3 |
| `panel-architecture-design.md` | 856 | 5-layer Panel; SignalBridge; React widget | L5 (Studio, frozen) |
| `audit-logging-design.md` | 521 | JSONL -> SQLite WAL; SHA-256 hash chain; tamper detection | L3 |

## 3. The through-line: RT path zero-overhead

Every doc repeats one rule: **the RT path (SCHED_FIFO thread) does no IOC, no heap alloc,
no log write**. Observability samples after the cycle; audit writes async; IPC auth happens
only at connection time (SO_PEERCRED), then HMAC token for subsequent messages.

This is the same invariant our contract holds at the bytecode level (T-2: no file-scope
mutable state). The runtime's job is to keep the executor free of the operating-system
noise the bytecode executor cannot afford.

## 4. What OpenDIADS takes (concepts only)

| Concept | Take it? | Why |
|---|---|---|
| IPC auth: SO_PEERCRED + HMAC token | yes (Phase 2) | kernel-provided identity, unforgeable |
| Audit log: append-only + hash chain | yes (Phase 2) | IEC 62443 tamper-detection |
| Observability: pull metrics, RT-safe sampling | yes (Phase 2) | the standard for a long-running runtime |
| Upgrade: hot-swap + rollback checkpoint | yes (Phase 2) | industrial system cannot restart |
| Hardware tier: PREEMPT_RT + isolcpus | yes (L4) | deterministic RT needs an RT kernel |
| Panel 5-layer / SignalBridge | **no** | Studio route frozen (D119); Panel is an external project |

## 5. Where the contract already has the seed

The runtime's "no file-scope mutable state" is the operating-system twin of our T-2
invariant. Both say: the executor is a pure function of its context; shared mutable state
lives nowhere.

Our Phase-1 runtime (single-threaded, `odi_vm_ctx` inline) is the seed. The donor runtime
is the grown-up form: multi-process, IPC-secured, observability-instrumented.

## 6. What must NOT be taken

- **Panel whole** (856 lines): D119 already froze the Studio route. Panel is an external
  project; we keep only the IPC contract shape.
- **The runtime's full security stack in Phase 1**: it needs a multi-process deployment
  (Agent / Runtime / Debug on different processes per hardware doc). Phase-1 is one process.
- **The upgrade machinery in Phase 1**: hot-swap needs a running Runtime to swap into; we
  do not have one yet.

## 7. Source

`.refinfo/weftik/docs/modules/runtime/` 8 files, 3,206 lines, 2026-07-15..20. Read-only
donor under `.refinfo/`.