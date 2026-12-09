# HAL — L3 Hardware Abstraction Layer

> Status: reference ported. The hardware abstraction layer between the compiled program and the
> machine.

## Ported reference docs (19)

| File | Lines | What it covers |
|---|---|---|
| [`amw-middleware-design.md`](amw-middleware-design.md) | 205 | `amw` abstraction: HalTransport + HalDiscovery + HalQoS |
| [`config-barrier-design.md`](config-barrier-design.md) | 333 | Config queue + cycle-boundary apply, LockLevel |
| [`design-decisions.md`](design-decisions.md) | 138 | The consolidated decision record for HAL |
| [`error-model-design.md`](error-model-design.md) | 565 | 5-class error hierarchy, recovery, escalation |
| [`functional-safety-design.md`](functional-safety-design.md) | 160 | Black-channel model, SIL boundary (not certified) |
| [`hal-comparison-analysis.md`](hal-comparison-analysis.md) | 270 | Cross-comparison vs LinuxCNC / ROS2 / dora-rs / OpenPLC |
| [`hal-protocol-design.md`](hal-protocol-design.md) | 772 | Three primitives, amw, type system, porting |
| [`iec-type-system-design.md`](iec-type-system-design.md) | 186 | 19 IEC types -> 14 HAL values |
| [`implementation-roadmap.md`](implementation-roadmap.md) | 18 | Phased rollout |
| [`industrial-qos-design.md`](industrial-qos-design.md) | 316 | `HalQoS`: Deadline / Liveliness / Security Domain |
| [`io-mapping-design.md`](io-mapping-design.md) | 390 | `IoImageTable`, drivers, MODBUS/EtherCAT/PROFINET |
| [`latency-validation.md`](latency-validation.md) | 31 | How latency claims are verified |
| [`multi-language-strategy.md`](multi-language-strategy.md) | 200 | Three-layer language strategy (Rust RT / FlatBuffers) |
| [`porting-strategy-design.md`](porting-strategy-design.md) | 136 | Porting LinuxCNC / OpenPLC / ROS2 onto HAL |
| [`protocol-spec-yaml.md`](protocol-spec-yaml.md) | 176 | The protocol spec in YAML |
| [`ros2-actions-design.md`](ros2-actions-design.md) | 317 | Mapping ROS2 Actions to HAL |
| [`rt-memory-and-scheduling.md`](rt-memory-and-scheduling.md) | 345 | PreAllocPool, RT memory, Rate Monotonic |
| [`scan-barrier-design.md`](scan-barrier-design.md) | 191 | Double barrier, atomic output publish |
| [`thread-scheduling-design.md`](thread-scheduling-design.md) | 467 | Four-system comparison + hybrid model |

All nineteen are full translations (brand normalised to OpenDIADS).

## Placement under the D24 platform matrix (2026-12-09, ruling M2 = A)

The 19 docs below are **reference material**, not OpenDIADS architecture. Under the
D24 three layers (freestanding core / platform shim / host persona) each doc family maps:

| Family | Reference artifacts | D24 placement | Note |
|---|---|---|---|
| Primitives + amw | `hal-protocol-design.md`, `amw-middleware-design.md` | Signal semantics already live in the C89 core's signal array; RPC/discovery/factory are host-persona extensions | semantic split, not wholesale |
| I/O mapping + drivers | `io-mapping-design.md` | host persona (L5 armor); the yaml shape is the edge-tier deploy-artifact precedent for the V5 binding (program stops at the 8-bit index) | drivers never enter the C89 core |
| Scan/config barriers | `scan-barrier-design.md`, `config-barrier-design.md` | **candidate for the C89 core boundary** — the atomicity discipline multi-VM (D23) needs | deferred to contract v2 design (blocked on v2 shape) |
| RT memory + threads | `rt-memory-and-scheduling.md`, `thread-scheduling-design.md` | Linux persona configuration (mlockall, PREEMPT_RT, RMS) | outside the core; host config |
| 14-type system + multilang | `iec-type-system-design.md`, `multi-language-strategy.md`, `protocol-spec-yaml.md` | contract v2 input (D19 typed bindings) | FlatBuffers encoding never enters the contract (M1) |
| Comparison/porting/QoS/safety/error | `hal-comparison-analysis.md`, `porting-strategy-design.md`, `implementation-roadmap.md`, `latency-validation.md`, `functional-safety-design.md`, `error-model-design.md`, `industrial-qos-design.md` | pure reference (how the reference project did it) | read for ideas, adopt nothing wholesale |

## What we take (summary)

- **Signal / StreamChannel / RPC** primitive split, not merged.
- **RT thread no-I/O invariant** — the operating-system twin of our T-2.
- **Scan barrier + atomic publish** — Phase 2 when we have >1 context (v2 pending).
- **Pre-allocated memory pool** — Phase 2.

## What we defer

- 14-type `HalValue` system (Phase 1 is `i32` only; typed bindings enter contract v2, D19).
- Full `amw` middleware, `HalQoS` triple, config barrier.

## Dependencies

`bc` (the contract), and the runtime module.