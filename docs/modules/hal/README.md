# HAL — L3 Hardware Abstraction Layer

> Ruling sync (D227-D251): these 19 translated pages are non-normative donor reference scope
> (D243); D229/OpenDIADS contracts rule; D244 places fieldbus/industrial protocol profiles at
> host/L5 adapters over the D193 bus manifest/slot table rather than in the core; D238-D242
> require threat model, key/session/gateway boundaries, safe-stop priority, redaction/secure
> endpoints and untrusted-input/path/resource limits for HAL/device configuration; D245
> functional-safety claims stay not certified and require the independent supervisor contract;
> D246/D247 add NFR profiles and verification tiers; D232/D251 keep one C89 core and slice
> order. Implementation/tests/profiles owed.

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

All nineteen are full translations (brand normalised to OpenDIADS). They are donor
reference designs, not local ruling surface; post-D129 OpenDIADS rulings supersede their
core-facing assumptions: v2 core types/extension table (D137/D161/D181/D183/D188/D224,
not donor FlatBuffers HalValue), bounded sync seam/field-access table and short critical
sections (D143/D173/D215), single tick-boundary coordinator and snapshot pool (D174/D213/
D216), independent hardware safety supervisor and protected boot/reset storage (D211/D212),
signature/manifest/anti-rollback (D167/D204/D205), and strict fail-fast numeric faults
(D26/D94/D224).

## Placement under the D24 platform matrix (2026-12-09, ruling M2 = A)

The 19 docs below are **reference material**, not OpenDIADS architecture. Under the
D24 three layers (freestanding core / platform shim / host persona) each doc family maps:

| Family | Reference artifacts | D24 placement | Note |
|---|---|---|---|
| Primitives + amw | `hal-protocol-design.md`, `amw-middleware-design.md` | Signal semantics already live in the C89 core's signal array; RPC/discovery/factory are host-persona extensions | semantic split, not wholesale |
| I/O mapping + drivers | `io-mapping-design.md` | host persona (L5 armor); the yaml shape is the edge-tier deploy-artifact precedent for the V5 binding (program stops at the 8-bit index) | drivers never enter the C89 core |
| Scan/config barriers | `scan-barrier-design.md`, `config-barrier-design.md` | **candidate for the C89 core boundary** — the atomicity discipline multi-VM (D23) needs | superseded direction: D143/D173/D215 bounded sync seam/field table, D174/D216 tick-boundary coordinator, D213 snapshot pool; donor design remains referencee) |
| RT memory + threads | `rt-memory-and-scheduling.md`, `thread-scheduling-design.md` | Linux persona configuration (mlockall, PREEMPT_RT, RMS) | outside the core; host config |
| 14-type system + multilang | `iec-type-system-design.md`, `multi-language-strategy.md`, `protocol-spec-yaml.md` | contract v2 input (D19 typed bindings) | FlatBuffers encoding never enters the contract (M1) |
| Comparison/porting/QoS/safety/error | `hal-comparison-analysis.md`, `porting-strategy-design.md`, `implementation-roadmap.md`, `latency-validation.md`, `functional-safety-design.md`, `error-model-design.md`, `industrial-qos-design.md` | pure reference (how the reference project did it) | read for ideas, adopt nothing wholesale |

## What we take (summary)

- **Signal / StreamChannel / RPC** primitive split, not merged.
- **RT thread no-I/O invariant** — the operating-system twin of our T-2.
- **Scan barrier + atomic publish** — Phase 2 when we have >1 context (v2 pending).
- **Pre-allocated memory pool** — Phase 2.

## What we defer

- 14-type `HalValue` system (v1 is `i32` only; v2 core defines BOOL/INT/DINT/REAL/TIME/LTIME
  slots and strict typed rules in D137/D161/D181/D183/D188/D224 — not the donor 14-type
  FlatBuffers value system; FlatBuffers stays outside the contract per M1).
- Full `amw` middleware, `HalQoS` triple, config barrier; D215's `opendiads_sync.h` seam and
  D211 hardware safety supervisor are the OpenDIADS core/port contracts, not donor middleware.

## Dependencies

`bc` (the contract), and the runtime module.