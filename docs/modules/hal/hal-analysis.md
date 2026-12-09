# HAL — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/hal/` (19 files, 5,208
> lines). Read directly; records what the donor HAL does, what OpenDIADS takes, and where
> we differ. Not a translation, not a product claim.

## 1. What the donor HAL is

The hardware abstraction layer between the compiled program and the machine. 19 design
docs cover: protocol (three primitives), middleware (amw), type system, thread scheduling,
I/O mapping, industrial QoS, error model, config barrier, scan barrier, realtime memory,
functional safety, latency, multi-language, porting, protocol spec, ROS2 actions, and a
cross-system comparison.

The through-line: **one pure executor (RT thread) + everything else pushed off the RT path.**

## 2. The three communication primitives (hal-protocol-design)

The donor's canonical split, and our clearest borrow:

| Primitive | Role | Our equivalent |
|---|---|---|
| **Signal** | single-writer, multi-reader, latest-value | `SIG` opcode / host signal array |
| **StreamChannel** | buffered, ordered, high-throughput | out of Phase 1 scope |
| **RPC** | request/response, control plane only | out of Phase 1 scope |

The donor's rule: Signal = control (zero buffer, low latency), StreamChannel = data (buffer,
high throughput). **These are not merged** — merged, and the RT path loses determinism.

## 3. The machine model the donor converges on (and we already hold)

Reading across `thread-scheduling-design.md`, `scan-barrier-design.md`,
`rt-memory-and-scheduling.md`, and `hal-comparison-analysis.md`, four systems
(LinuxCNC, ROS2, OpenPLC, dora-rs) converge on:

1. **RT thread does compute only** — no I/O, no heap alloc, no log write.
2. **`read → compute → write` three phases** in one cycle.
3. **Scan barrier**: freeze inputs to a snapshot before compute, publish outputs atomically after.
4. **Pre-allocated memory pool** — `PreAllocPool`, O(1) alloc/free, no `Vec::push` on the RT path.
5. **`funct_list` ordered by declaration** — explicit, auditable, deterministic.

This is the operating-system twin of our bytecode T-2 invariant (no file-scope mutable
state). Our `odi_vm_ctx` is the register file; the donor's `ReadBarrier`/`WriteBarrier` are
the cycle boundary. **Same shape, different layer.**

## 4. The type system (iec-type-system-design)

Donor maps 19 IEC types down to 14 HAL values:

- 11 scalar types (Bool, S8..U64, F32, F64) — direct 1:1.
- 3 variable-length containers (Blob, Array<T>, String).
- Time/date types (TIME, DATE, TOD, DT) **encoded as integers**, not first-class.

Our Phase-1 contract has `i32` only. That is the same "Phase-1 minimalism" — the donor
also started minimal and widened. The 14-type system is a Phase-2 target, not a Phase-1
requirement.

## 5. What OpenDIADS takes (concepts only)

| Concept | Take it? | Note |
|---|---|---|
| Signal/StreamChannel/RPC not merged | yes | corroborates our `SIG`-only Phase-1 choice |
| RT thread: no I/O, no heap, no log | yes | the RT-path invariant we already hold as T-2 |
| Scan barrier + atomic publish | yes (Phase 2) | needed when we have >1 context |
| PreAllocPool (O(1), fixed capacity) | yes (Phase 2) | RT-safe memory, matches no-realloc rule |
| 14-type HALValue / FlatBuffers | no (Phase 1) | `i32`-only, widen later |
| Full amw middleware (HalTransport+Discovery+QoS) | no | Phase 2+, we have no multi-node yet |
| Panel / HMI 5-layer | **no** | Studio frozen (D119); external project |

## 6. Where we deliberately diverge

- **No `HalQoS` triple (Deadline/Liveliness/Security)** in Phase 1: needs a multi-process
  deployment and a running runtime — we have neither.
- **No `funct_list` — we have a bytecode instruction stream** (`pc`, `switch` dispatch).
  The donor's function list is a C-function-pointer scheduler; ours is a bytecode VM. The
  determinism goal is the same, the mechanism differs by design (our contract §1).
- **No `config_barrier`** in Phase 1: we have no live reconfiguration yet.

## 7. Source

`.refinfo/weftik/docs/modules/hal/` 19 files, 5,208 lines, 2026-07-09..15.
Read-only donor under `.refinfo/`.