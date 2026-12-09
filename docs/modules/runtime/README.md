# Runtime — L3/L4

> Status: reference ported + our design docs. The runtime executes L2 bytecode; the C89 core
> lives in the separate `OpenDIADS-RTE` repo (blocked on S-1: submodule wired manually).

## Our design docs (L3)

| File | What it covers |
|---|---|
| [`design-rationale.md`](design-rationale.md) | Why the runtime is split from the toolchain; the T-2 invariant |
| [`machine-model.md`](machine-model.md) | Registers, `odi_vm_ctx`, address space, `odi_vm_step` |
| [`source-layout.md`](source-layout.md) | The T3–T8 files the RTE repo will own |

## Ported reference docs (8)

| File | Lines | What it covers |
|---|---|---|
| [`alarm-management-design.md`](alarm-management-design.md) | 47 | ISA-18.2 alarm lifecycle, priorities |
| [`audit-logging-design.md`](audit-logging-design.md) | 521 | JSONL -> SQLite WAL, SHA-256 hash chain |
| [`hardware-requirements.md`](hardware-requirements.md) | 402 | 3-tier hardware, PREEMPT_RT, isolcpus |
| [`ipc-security-design.md`](ipc-security-design.md) | 495 | UDS SO_PEERCRED, HMAC token, mTLS, RBAC |
| [`observability-design.md`](observability-design.md) | 567 | Health endpoints, Prometheus, structured logs |
| [`panel-architecture-design.md`](panel-architecture-design.md) | 856 | Panel 5-layer, SignalBridge |
| [`recipe-management-design.md`](recipe-management-design.md) | 40 | TOML recipe, signal mapping |
| [`upgrade-strategy.md`](upgrade-strategy.md) | 282 | SemVer, hot-swap, brownout, rollback |

All eight are full translations (brand normalised to OpenDIADS).

**Reference placement (D24/M4)**: the panel and observability docs are reference
input for the simulator persona's P2 observation UI (never a separate engine — the
simulator runs the same C89 core, D24). The audit/ipc/hardware/upgrade/alarm/recipe docs
describe the reference design's Linux edge-management persona, not this repo's runtime core.

## Machine model (summary)

| Item | Value |
|---|---|
| Registers | 16, `r0`..`r15`, each `i32` |
| Register file | lives in `odi_vm_ctx`, never in file-scope mutable state |
| Signals | host-owned in-process array; 8-bit index |
| Program counter | instruction index, not byte offset |
| Iteration | `odi_vm_step` executes one instruction; no recursion |
| Startup | single-threaded first (D3); thread pool deferred to L4/L5 |

## Rulings

| Question | Ruling | Decision |
|---|---|---|
| Startup thread model | Single-threaded first | D3 |
| `odi_vm_ctx` register layout | Pointer to a caller-provided array | D4, superseded by D23 |
| Capability table | Static declaration | D5 |
| Execution semantics | Single-pass VM; cyclicality is the host outer loop | D24 (M3) |
| 61499 ECC | Compiled into the instruction stream; host routes events | D25 |

## Dependencies

`bc` (the contract), and nothing else.