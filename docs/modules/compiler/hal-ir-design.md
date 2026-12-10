# HAL IR — Intermediate Representation Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-16
> Design goal: define the OpenDIADS HAL IR format — the stable interface between ST compiler output and the HAL Runtime
> Depends on decisions: D10 (communication primitives), D12 (14-type system), D19 (FlatBuffers), D22 (compiler strategy), D24 (runtime FlatBuffers)
>
> **Reference scoping (2026-12-09, D24/M1 ruling)**: this document describes the reference design's
> Linux/desktop runtime design, ported verbatim for reference. It is NOT the OpenDIADS
> runtime architecture: OpenDIADS compilers emit the frozen bytecode contract
> (`docs/contracts/opendiads-bc.md`); the HalProgram/FlatBuffers encoding never enters
> the contract. Its semantic ideas (typed bindings, constants table, Call/Ret,
> Timer/Counter, Edge) are being selectively absorbed into contract v2 (D18/D19). The
> D-ids above are reference decision ids, not local ledger entries.

---

## Design principles

**HAL IR is the compiler's "product delivery format", not the compiler's internal representation.** It defines a standardized binary program description such that:
- Any IEC 61131-3 compiler frontend (RuSTy, in-house ST→IR, future FBD→IR) outputs the same format
- The IR engine of the HAL Runtime only needs to understand this one format
- Compiler frontend and backend can be replaced independently, with zero awareness on the user's ST code (D22 core goal)

**HAL IR does not pursue generality — it only expresses the semantics the HAL runtime can execute.** This includes: reading/writing Signals, reading/writing StreamChannel, arithmetic and logical operations, conditional/loop control flow. It does not include: GC, exception handling, dynamic types, closures.

**Phase 1 minimalism:** only the instruction set needed by simple ST programs is supported. Function calls, timers, structs and multi-task scheduling are deferred to Phase 2+.

---

## 1. Core concepts

A HAL IR program is a FlatBuffers binary file containing three parts:

### 1.1 Signal bindings

Map program variables to HAL Signals. The compiler identifies all `%IW*` / `%QW*` address mappings or HAL component variable declarations from the ST program and generates the binding table.

```
ST program variable counter AT %IW0 : INT;
→ in IR SignalBinding { hal_signal_name: "sensor.counter", program_var: "counter", direction: Read, hal_type: S16 }
```

**Binding is contract**: when loading an IR program, the HAL Runtime registers Signal read/write operations according to the binding table. Variable names are virtual registers internal to the IR.

### 1.2 StreamChannel bindings

Map program I/O to named StreamChannels. Used for log output, alarm streams, and data channels to the Supervisor.

### 1.3 Instruction stream

A linear instruction sequence, based on a register virtual machine model:

- **16 general-purpose registers** `r0`–`r15`: used for intermediate computation
- **Named variables** (from Signal bindings): interact with registers through Load/Store instructions
- **Instruction pointer (IP)**: sequential execution, jump instructions modify the IP
- **No stack** (Phase 1): no function calls, all logic in one flat instruction stream

---

## 2. FlatBuffers Schema

The following is the FlatBuffers schema of HAL IR. This schema will be added to the existing `crates/opendiads-hal-flatbuffers/schema/` directory (alongside `hal_value.fbs`).

### 2.1 Main program table

```fbs
// HAL IR — Compiled IEC 61131-3 Program
// Schema: hal_ir.fbs
// Phase 1: simple ST programs only

namespace opendiads.hal.ir;

// ── Program entry point ──

table HalProgram {
  name: string;                    // Program name from ST source
  version: uint32;                 // IR format version (current: 1)
  registers: uint8 = 16;           // Number of general-purpose registers
  signals: [SignalBinding];        // Signal ⇄ variable bindings
  channels: [ChannelBinding];      // StreamChannel bindings
  constants: [Constant];           // Literal constants table (shared)
  instructions: [Instruction];     // Executable instruction stream
}

root_type HalProgram;
```

### 2.2 Binding tables

```fbs
// ── I/O direction ──

enum Direction : byte {
  Read = 0,
  Write = 1,
  ReadWrite = 2
}

// ── Signal binding — maps a program variable to a HAL Signal ──

table SignalBinding {
  hal_signal_name: string;         // e.g., "sensor.temp" (D10: component.interface.name)
  program_var: string;             // Variable name in IR (register alias)
  direction: Direction;
  hal_type: HalType;               // From hal_value.fbs (S32, F64, Bool, etc.)
}

// ── StreamChannel binding — maps program variable to a named channel ──

table ChannelBinding {
  channel_name: string;            // e.g., "alarms.overheat" (D10: domain.stream_name)
  program_var: string;
  direction: Direction;
  hal_type: HalType;
  buffer_size: uint16 = 64;        // Local buffer depth for consumer
}
```

### 2.3 Constants table

```fbs
// ── Literal constant — scalar values shared across instructions ──

table Constant {
  index: uint16;                   // Referenced by LoadConst instruction
  type: HalType;                   // From hal_value.fbs
  // one of the following:
  bool_val: bool;
  int8_val: byte;
  uint8_val: ubyte;
  int16_val: short;
  uint16_val: ushort;
  int32_val: int;
  uint32_val: uint;
  int64_val: long;
  uint64_val: ulong;
  float32_val: float;
  float64_val: double;
}
```

### 2.4 Instruction set

```fbs
// ── Opcode enumeration ──

enum Opcode : byte {
  // Data movement
  Nop = 0,
  Load = 1,          // reg ← signal
  Store = 2,         // signal ← reg
  LoadConst = 3,     // reg ← constants[idx]
  LoadChannel = 4,   // reg ← channel
  StoreChannel = 5,  // channel ← reg

  // Arithmetic (on registers)
  Add = 10,          // reg_a + reg_b → reg_out
  Sub = 11,          // reg_a - reg_b → reg_out
  Mul = 12,          // reg_a * reg_b → reg_out
  Div = 13,          // reg_a / reg_b → reg_out
  Mod = 14,          // reg_a % reg_b → reg_out
  Neg = 15,          // -reg_a → reg_out

  // Bitwise
  And = 20,          // reg_a & reg_b → reg_out
  Or = 21,           // reg_a | reg_b → reg_out
  Xor = 22,          // reg_a ^ reg_b → reg_out
  Not = 23,          // ~reg_a → reg_out
  Shl = 24,          // reg_a << reg_b → reg_out
  Shr = 25,          // reg_a >> reg_b → reg_out

  // Comparison (sets flags)
  CmpEq = 30,        // reg_a == reg_b ? flags_zero = 1 : 0
  CmpNe = 31,        // reg_a != reg_b ?
  CmpLt = 32,        // reg_a < reg_b ?
  CmpLe = 33,        // reg_a <= reg_b ?
  CmpGt = 34,        // reg_a > reg_b ?
  CmpGe = 35,        // reg_a >= reg_b ?

  // Control flow
  Jump = 40,         // ip = target (unconditional)
  JumpIf = 41,       // if flags_zero: ip = target
  JumpIfNot = 42,    // if !flags_zero: ip = target

  // Conversion
  Cast = 50,         // Convert reg from src_type to dst_type

  // Special
  Halt = 255         // End program (or scan cycle boundary)
}

// ── Operand union — register index or constant index ──

union OperandValue {
  reg: uint8,        // Register index (0-15)
  const_idx: uint16, // Constant table index
}

table Operand {
  kind: OperandValue;
}

// ── Instruction — one VM instruction ──

table Instruction {
  opcode: Opcode;
  operands: [Operand];  // 0-3 operands depending on opcode
}
```

### 2.5 Operand conventions

| Opcode | Operands | Semantics |
|--------|----------|------|
| `Nop` | 0 | No operation |
| `Load` | 2: `dest_reg, signal_name(const_idx)` | `r[dest] ← read_signal(signal)` |
| `Store` | 2: `signal_name(const_idx), src_reg` | `publish_signal(signal, r[src])` |
| `LoadConst` | 2: `dest_reg, const_idx` | `r[dest] ← constants[const_idx]` |
| `LoadChannel` | 2: `dest_reg, channel_name(const_idx)` | `r[dest] ← channel.read()` |
| `StoreChannel` | 2: `channel_name(const_idx), src_reg` | `channel.write(r[src])` |
| `Add` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] + r[b]` |
| `Sub` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] - r[b]` |
| `Mul` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] * r[b]` |
| `Div` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] / r[b]` (integer truncation, floating point IEEE 754) |
| `Mod` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] % r[b]` (integer only) |
| `Neg` | 2: `reg_a, reg_out` | `r[out] ← -r[a]` |
| `And` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] & r[b]` |
| `Or` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] | r[b]` |
| `Shl` | 3: `reg_a, reg_b, reg_out` | `r[out] ← r[a] << r[b]` |
| `CmpEq` | 2: `reg_a, reg_b` | Set `flags_zero` if equal |
| `Jump` | 1: `target_ip` | `ip = target` |
| `JumpIf` | 1: `target_ip` | `if(flags_zero) ip = target` |
| `JumpIfNot` | 1: `target_ip` | `if(!flags_zero) ip = target` |
| `Cast` | 3: `reg, src_type(const_idx), dst_type(const_idx)` | Type conversion |
| `Halt` | 0 | End of scan cycle |

**Types are inferred from HalType tags**: the operand types of Arithmetic/Comparison instructions are determined by the `hal_type` field of the Signal Binding. The runtime executes the correct operation semantics from the declared type (integer division, floating point IEEE 754).

---

## 3. Execution model

### 3.1 Runtime virtual machine

```
┌──────────────────────────────────────┐
│            HAL IR Engine              │
│                                       │
│  r0 r1 r2 ... r15   (register file)   │
│  flags_zero         (comparison flag) │
│  ip                 (instruction ptr) │
│                                       │
│  constants[]        (constants table) │
│  signal_bindings[]  (Signal bindings) │
│──────────────────────────────────────│
│                                       │
│  ┌──────────┐       ┌──────────────┐  │
│  │ HalTransport │◄───┤   IR Engine  │  │
│  │  (traits)    │    │  (execute)   │  │
│  └─────┬────┘       └──────────────┘  │
│        │                               │
│  publish_signal()   read_signal()     │
└────────┴──────────────────────────────┘
```

### 3.2 Scan cycle

The IR engine executes during the HAL read→compute→write cycle (see `docs/modules/hal/thread-scheduling-design.md`):

```
For each RT cycle:
  1. Load phase: execute all Load instructions (read from Signals into registers)
  2. Compute phase: execute arithmetic/logical/control-flow instructions (computation between registers)
  3. Write phase: execute all Store instructions (write registers into Signals)
  4. Halt: IP wraps back to instruction 0, waiting for the next cycle
```

**Phase 1 simplification**: the instruction stream is executed sequentially (single-threaded). The compiler is not required to separate the Load/Compute/Write phases — the IR is only a flat instruction sequence, interpreted sequentially by the runtime. Phase 2+ may introduce multi-tasking, where the scheduler decides the execution timing of each task's IR.

### 3.3 Example: a simple counter

```pascal
// ST source
PROGRAM SimpleCounter
VAR
    counter : INT := 0;
    sensor AT %IW0 : INT;
    output AT %QW0 : INT;
END_VAR

counter := sensor + 1;
output := counter;
END_PROGRAM
```

Compiled to HAL IR (pseudo-code illustration):

```yaml
signals:
  - { hal_signal_name: "sensor.value", program_var: "sensor", direction: Read, hal_type: S16 }
  - { hal_signal_name: "actuator.counter", program_var: "output", direction: Write, hal_type: S16 }
constants:
  - { index: 0, type: S16, int16_val: 1 }
  - { index: 1, type: S16, int16_val: 0 }
instructions:
  - { opcode: Load,        operands: [r0, "sensor.value"] }      # r0 ← read signal
  - { opcode: LoadConst,    operands: [r1, const_0] }             # r1 ← 1
  - { opcode: Add,          operands: [r0, r1, r2] }              # r2 ← r0 + r1
  - { opcode: Store,        operands: ["actuator.counter", r2] }  # publish signal ← r2
  - { opcode: Halt }
```

### 3.4 Conditional branch example

```pascal
IF sensor > 100 THEN
    output := 1;
ELSE
    output := 0;
END_IF;
```

Compiled to:

```yaml
instructions:
  - { opcode: Load,        operands: [r0, "sensor.value"] }
  - { opcode: LoadConst,    operands: [r1, const_100] }          # r1 ← 100
  - { opcode: CmpGt,        operands: [r0, r1] }                 # flags_zero = (r0 > r1)
  - { opcode: JumpIfNot,    operands: [lbl_else] }               # if !(sensor>100) goto else
  - { opcode: LoadConst,    operands: [r2, const_1] }            # then: r2 ← 1
  - { opcode: Store,        operands: ["actuator.output", r2] }
  - { opcode: Jump,         operands: [lbl_end] }                # goto end
lbl_else:
  - { opcode: LoadConst,    operands: [r2, const_0] }            # else: r2 ← 0
  - { opcode: Store,        operands: ["actuator.output", r2] }
lbl_end:
  - { opcode: Halt }
```

---

## 4. Integration points

### 4.1 Compiler frontend → HAL IR

```
┌──────────┐   ST Source     ┌──────────────┐   HalProgram    ┌──────────────┐
│  RuSTy   │ ──────────────► │ HAL Binding   │ ─────────────► │  .hal_ir.fbs  │
│ (Phase1) │                 │ Generator     │                │  (binary file)│
└──────────┘                 └──────────────┘                └──────────────┘
```

- **RuSTy (Phase 1)**: compiles ST → RuSTy internal IR → HAL Binding Generator maps to HAL primitives → outputs a `.hal_ir.fbs` binary
- **In-house ST frontend (Phase 2)**: ST → AST → HAL IR (same output format, user code unchanged)
- **FBD→ST→IR (Phase 2)**: CODESYS pattern — FBD is first converted to ST, then goes through the same compilation pipeline

### 4.2 HAL IR → Runtime

```
┌──────────────┐   flatc decode   ┌──────────────┐   execute    ┌────────────────┐
│  .hal_ir.fbs  │ ──────────────► │  IR Engine    │ ──────────► │  HalTransport   │
│  (binary file)│                │  (Rust VM)    │            │  publish/read   │
└──────────────┘                 └──────────────┘             └────────────────┘
```

- **Runtime loading**: `HalProgram` is read via FlatBuffers zero-copy (`get_root_as_hal_program(buf)`)
- **IR Engine execution**: interprets the instruction stream sequentially; each instruction invokes the corresponding `HalTransport` method
- **Signal mapping**: Load/Store instructions resolve `program_var` → `hal_signal_name` → `HalTransport::read_signal()` / `publish_signal()` through the `SignalBinding` table
- **Stream processing**: `LoadChannel`/`StoreChannel` map to the StreamChannel trait through the `ChannelBinding` table

### 4.3 Build pipeline

```
YAML project file (.opendiads.yml)
    │
    ├── ST source (.st)
    │       │
    │       ▼ (ruSTy / in-house compiler)
    │   HalProgram FlatBuffers (.hal_ir)
    │       │
    │       ▼ (flatc --rust)
    │   Rust bindings (hal_ir_generated.rs)
    │
    └── Signal definitions (YAML) ──► hal_value FlatBuffers
                                    │
                                    ▼
                            HAL Runtime loads and executes
```

> Reference D24: during development YAML is human-readable; at build time it is compiled to FlatBuffers binary; at runtime it is loaded zero-copy.

---

## 5. Relationship to existing code

### 5.1 Roles of existing crates

| Crate | Role | How HAL IR connects |
|-------|------|----------------|
| `opendiads-hal-core` | HalTransport trait, HalValue enum, HalPinType | The IR Engine calls `HalTransport::publish_signal()` / `read_signal()` to execute Load/Store |
| `opendiads-hal-flatbuffers` | `hal_value.fbs` (HalType, HalValue, HalSignal) | The IR schema (`hal_ir.fbs`) reuses the `HalType` enum and `HalValue` table from `hal_value.fbs`. Referenced via `include "hal_value.fbs"` |
| `amw_inproc` | HalTransport implementation (in-process) | The IR Engine is unaware of the transport implementation — it depends only on the `HalTransport` trait |
| (new crate, Phase 1 M0.4) | IR Engine — a Rust VM that interprets HalProgram | New crate: `opendiads-hal-ir`, placed in `crates/opendiads-hal-ir/` |

### 5.2 Schema reuse approach

`hal_ir.fbs` reuses the type definitions from `hal_value.fbs` through the FlatBuffers `include`:

```fbs
// Top of hal_ir.fbs
include "hal_value.fbs";

namespace opendiads.hal.ir;

// ...uses the HalType enum from hal_value.fbs
table SignalBinding {
  hal_signal_name: string;
  program_var: string;
  direction: Direction;
  hal_type: opendiads.hal.HalType;  // references the type from hal_value.fbs
}
```

---

## 6. Phase 1 scope and limitations

### Phase 1 support

- Simple ST programs: variable declarations, assignment, arithmetic, comparison, if/else, while loops
- Scalar types: Bool, S8–S64, U8–U64, F32, F64 (corresponding to the 11 scalar kinds of HalValue)
- Signal read/write: through Load/Store instructions
- Linear execution within a single scan cycle

### Explicitly not supported in Phase 1 (deferred to Phase 2+)

| Feature | Reason for deferral | Deferred to |
|------|---------|--------|
| Function calls (FUN/FB) | Requires stack frames, parameter passing, return addresses — significantly increases VM complexity | Phase 2 |
| Timers/counters (TON, TOF, CTU, CTD) | Requires persistent state management, time source injection — runtime infrastructure must be ready first | Phase 2 |
| Struct/array access | Requires field offset computation, array bounds checking, Array<T> instruction support | Phase 2 |
| Multi-task scheduling | Requires concurrent multiple IR programs, priority preemption, scan barrier coordination | Phase 2 |
| String operations | The String type supports I/O binding, but operators (CONCAT) are not supported | Phase 2 |
| StreamChannel instructions | Channel infrastructure (UDS/Zenoh) becomes ready in Phase 2 | Phase 2 |
| Exception/error handling | Requires error boundary semantics, try/catch counterparts | Phase 3 |

---

## 7. Decision record

| Decision | Rationale |
|------|------|
| Register virtual machine (not stack-based) | A register VM has fewer instructions (Add r0,r1,r2 vs push/push/add/pop), lower interpretation overhead, and is closer to LLVM IR |
| 16 general-purpose registers | Simple ST programs do not need more. Under high register pressure, spilling to `constants[]` temporary variables is possible |
| Types declared by signal_binding, not checked at runtime | The compiler has already verified type correctness. Type checking at runtime is duplicated work that adds RT overhead |
| Constants in a separate table, instructions reference indices | Avoids literal duplication in the instruction stream (the same constant may be referenced by multiple LoadConst). The FlatBuffers `[Constant]` table supports this naturally |
| Comparison instructions set a flag (flags_zero), jumps read the flag | Classic two-stage form: compare + conditional jump. Consistent with the real CPU model, easy for compiler backends to map |
| FlatBuffers as the IR binary format | Zero-copy loading (consistent with D19/D24). The schema is the documentation. `flatc` automatically generates parsing code for 15 languages |
| `hal_ir.fbs` includes `hal_value.fbs` | Avoids duplicating type definitions. The hal_type field of Signal bindings is exactly consistent with the runtime HalValue type |
| Phase 1 does not need separate Load/Compute/Write phase markers | Single-threaded sequential execution suffices. Phase boundaries need compiler markers for the scheduler only when multi-tasking |

---

## 8. Open questions (Phase 2+)

The following questions have been identified but are outside Phase 1 scope; they are recorded here for reference in later design:

1. **Function call model**: how are FB (Function Block) instances represented in IR? Is each FB instance an independent HalProgram, or a subroutine within the same HalProgram? Stack frames and calling conventions are required.
2. **Timer representation**: TON/TOF need time source injection. Is it done through a special Signal (`system.tick`) or a time API built into the IR engine?
3. **Structs/arrays**: how are the offsets of STRUCT members encoded? How are ARRAY indices represented? `LoadIndexed` / `StoreIndexed` instructions are required.
4. **Multi-task IR scheduling**: how are multiple HalPrograms distributed across different RT cycles? Scheduling metadata (period, priority, dependencies) must be attached to HalProgram.
5. **Incremental loading / hot update**: is replacing a single HalProgram without stopping the Runtime allowed? Version numbers and an atomic switch mechanism are required.
6. **IR version compatibility**: when the version number is upgraded 1→2, does the Runtime need to support loading old-version IR? Should the policy be forward compatibility or requiring recompilation?

---

## 9. References

- D10: HAL communication primitives (Signal / StreamChannel / RPC) — `.agents/memorys/decisions.md`
- D12: 14 unified type system — `docs/modules/hal/iec-type-system-design.md`
- D19: multi-language strategy (Rust + FlatBuffers) — `docs/modules/hal/multi-language-strategy.md`
- D22: compiler strategy (RuSTy → HAL IR → in-house) — `.agents/memorys/decisions.md`
- D24: configuration format (YAML + FlatBuffers) — `.agents/memorys/decisions.md`
- HalValue enum — `crates/opendiads-hal-core/src/value.rs`
- HalTransport trait — `crates/opendiads-hal-core/src/transport.rs`
- FlatBuffers Schema — `crates/opendiads-hal-flatbuffers/schema/hal_value.fbs`
- Thread scheduling — `docs/modules/hal/thread-scheduling-design.md`