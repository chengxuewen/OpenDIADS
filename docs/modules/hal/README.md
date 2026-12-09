# HAL — L3 Hardware Abstraction Layer

> Status: donor ported. The hardware abstraction layer between the compiled program and the
> machine.

## Ported donor docs (19)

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

## What we take (summary)

- **Signal / StreamChannel / RPC** primitive split, not merged.
- **RT thread no-I/O invariant** — the operating-system twin of our T-2.
- **Scan barrier + atomic publish** — Phase 2 when we have >1 context.
- **Pre-allocated memory pool** — Phase 2.

## What we defer

- 14-type `HalValue` system (Phase 1 is `i32` only).
- Full `amw` middleware, `HalQoS` triple, config barrier.

## Dependencies

`bc` (the contract), and the runtime module.