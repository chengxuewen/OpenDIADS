# OpenDIADS Compiler Pipeline Design

> **Generated**: 2026-07-31
> **Decision**: D108 (compiler pipeline architecture)
>
> **Reference scoping (2026-12-09, D24/M1 ruling)**: the pipeline shape (graphical languages
> linearise through IL) is reference material; the claimed outputs (HalProgram, 34-opcode
> IR, `crates/opendiads-*` implementations) describe the reference design, not this repo. OpenDIADS
> compilers emit the frozen bytecode contract; the IL subset rides contract v3 as the
> graphical-language carrier (D20). "D108" is a reference decision id, not a local entry.

## Overview

OpenDIADS has 6 source-language compilers, all of which output HalProgram (HAL IR bytecode), running on a 16-register VM.

```
ST ──→ opendiads-hal-binding-gen ──→ HalProgram        (direct)
G-code ──→ opendiads-gcode-compiler ──→ HalProgram      (direct)
LD ──→ opendiads-ld-compiler ──→ IL text ──→ opendiads-il-compiler ──→ HalProgram
FBD ──→ opendiads-fbd-compiler ──→ IL text ──→ opendiads-il-compiler ──→ HalProgram
SFC ──→ opendiads-sfc-compiler ──→ IL text ──→ opendiads-il-compiler ──→ HalProgram
```

## Design Decisions

### Why are ST/G-code compiled directly?

| Language | Input form | Compile path | Rationale |
|------|----------|----------|------|
| **ST** | Text → AST (with if/while/for/case/function) | Direct | The AST maps directly to Jump/Call/Ret of HalIR |
| **G-code** | Text → AST (with G/M code commands) | Direct | Not an IEC language, no IL counterpart |

### Why do LD/FBD/SFC go through IL?

| Language | Input form | Compile path | Rationale |
|------|----------|----------|------|
| **LD** | Graphic (contacts/coils/parallel/series) | Via IL | The graphic structure must be linearized into an instruction sequence |
| **FBD** | Graphic (function blocks/signal lines) | Via IL | Function block connections must be linearized |
| **SFC** | Graphic (steps/transitions/actions) | Via IL | The state machine must be linearized |

IL (Instruction List) is the "assembly language" defined by the IEC 61131-3 standard, used to linearize graphic languages.

## Compiler Details

### ST Compiler (`opendiads-hal-binding-gen`)

- **Input**: IEC 61131-3 Structured Text
- **Output**: HalProgram (direct)
- **Pipeline**: source → tokenize → parse_program → compile_ast → HalProgram
- **Code**: 1043 lines of codegen, supporting if/while/for/case/function
- **Tests**: 32 `#[test]` annotations, covering 34 HAL IR opcodes

### IL Compiler (`opendiads-il-compiler`)

- **Input**: IEC 61131-3 Instruction List text
- **Output**: HalProgram
- **Pipeline**: source → tokenize → parse → compile_ast → HalProgram
- **Code**: 253 lines lexer + 227 lines parser + 347 lines codegen
- **Supported instructions**: 23 mnemonics (LD/LDN/ST/AND/ANDN/OR/ORN/XOR/ADD/SUB/MUL/DIV/GT/GE/EQ/NE/LE/LT/JMP/JMPC/JMPCN/CAL/RET)
- **Missing instructions**: S/R/NOT/MOD/timer/counter/edge/bistable (planned fix in Phase 1-2)
- **Tests**: 32 `#[test]`

### LD Compiler (`opendiads-ld-compiler`)

- **Input**: LD text format (NETWORK + NO/NC/OUT/SET/RESET)
- **Output**: IL text (compiled to HalProgram by the IL compiler)
- **Pipeline**: source → tokenize → parse_networks → generate_il → IL text
- **LD→IL mapping**:
  - NO contact (first) → `LD var`
  - NC contact (first) → `LDN var`
  - NO contact (subsequent) → `AND var`
  - NC contact (subsequent) → `ANDN var`
  - OUT coil → `ST var`
  - SET coil → `S var`
  - RESET coil → `R var`
- **Missing**: parallel branches (OR/ORN), multiple outputs, positive/negative transition contacts (planned fix in Phase 1)

### FBD Compiler (`opendiads-fbd-compiler`)

- **Input**: FbdGraph JSON (function block graph)
- **Output**: IL text
- **Pipeline**: graph → convertGraphToIl → IL text

### SFC Compiler (`opendiads-sfc-compiler`)

- **Input**: SFC text format (STEP/TRANSITION/ACTION)
- **Output**: IL text
- **Pipeline**: source → parse → generate_il → IL text
- **Constraint**: Phase 1 has sequential steps only, no parallel/alternative branches

### G-code Compiler (`opendiads-gcode-compiler`)

- **Input**: ISO 6983 / RS274 G-code
- **Output**: HalProgram (direct)
- **Pipeline**: source → tokenize → parse_all → compile_commands → HalProgram
- **Supported**: G0/G1/G2/G3, M3/M4/M5, G17-G21/G90/G91/G80/M30

## HAL IR Opcodes (34)

| Category | Opcodes | Description |
|------|--------|------|
| Data movement | Nop, Load, Store | Basic data movement |
| Arithmetic | Add, Sub, Mul, Div, Mod, Neg | Complete arithmetic |
| Comparison | Eq, Neq, Gt, Lt, Gte, Lte | Complete comparison |
| Logic | And, Or, Xor, Not | Complete bitwise logic |
| Control flow | Jump, JumpIf, Call, Ret | Basic control flow |
| Arrays | LoadIndex, StoreIndex | Array access |
| Timers | TimerRun, ReadTimer | TON/TOF/TP |
| Counters | CounterRun, ReadCounter | CTU/CTD/CTUD |
| Bistable | SrRun, ReadSr | SR/RS |
| Edge | EdgeRun, ReadEdge | R_TRIG/F_TRIG |
| Termination | Halt | End of scan cycle |

## IEC 61131-3:2025 Compliance

> **Important**: IEC 61131-3 Edition 4 (May 2025) has removed IL. The standard now recognizes only: ST, LD, FBD, SFC.

| Language | Standards compliance | Description |
|------|:----------:|------|
| ST | ✅ Complete | Supports if/while/for/case/function |
| LD | 🟡 Basic | NO/NC/OUT/SET/RESET, missing parallel/multiple outputs |
| FBD | 🟡 Basic | Function blocks + signal lines, missing a complete FB library |
| SFC | 🟡 Basic | Sequential steps, no parallel branches |
| IL | 🟡 Basic | 23/35+ instructions |
| G-code | ✅ RS274 subset | G0/G1/G2/G3 + M codes |

> **Note**: Although IEC 61131-3:2025 has removed IL as a standard language, OpenDIADS still uses IL as the **internal intermediate representation** (IR) for LD/FBD/SFC. IL's linearizing property as an "assembly language" makes it an ideal intermediate layer from graphic languages to HalProgram. Users do not write IL code directly.

## References

- D108: Compiler pipeline architecture decision (decisions.md)
- `crates/opendiads-hal-ir/src/instruction.rs` — HAL IR opcode definitions
- `crates/opendiads-il-compiler/` — IL compiler implementation
- `crates/opendiads-ld-compiler/` — LD compiler implementation
- `crates/opendiads-hal-binding-gen/` — ST compiler implementation
- `crates/opendiads-gcode-compiler/` — G-code compiler implementation
- `crates/opendiads-fbd-compiler/` — FBD compiler implementation
- `crates/opendiads-sfc-compiler/` — SFC compiler implementation