# RuSTy — A Rust-Implemented IEC 61131-3 Structured Text Compiler

> Document positioning: Provide a compiler backend reference for OpenDIADS' possible future IEC 61131-3 ST support.

---

## Table of Contents

1. [Product Profile](#1-product-profile)
2. [Technical Characteristics](#2-technical-characteristics)
3. [Feature Overview](#3-feature-overview)
4. [Current State and Ecosystem](#4-current-state-and-ecosystem)
5. [Market Positioning](#5-market-positioning)
6. [Product Highlights](#6-product-highlights)
7. [Reference Value for OpenDIADS](#7-reference-value-for-opendiads)

---

## 1. Product Profile

### 1.1 Basic Information

| Attribute | Content |
|------|------|
| **Full Project Name** | RuSTy (Rust Structured Text Compiler) |
| **Project Positioning** | An IEC 61131-3 Structured Text (ST) compiler based on Rust and LLVM |
| **Developers** | The PLC-lang community; core maintainers are the open-source contributor team |
| **License** | LGPL (Lesser General Public License) |
| **Project Repository** | https://github.com/PLC-lang/rusty |
| **First Released** | ~2022 |
| **v1.0.0 Official Release** | June 3, 2026 |
| **Development Languages** | Rust (compiler core), ST (standard library), Markdown (documentation) |
| **Backend** | LLVM compiler infrastructure (generates native machine code) |
| **Official Documentation** | https://plc-lang.github.io/rusty/ |

### 1.2 GitHub Repository Statistics (as of July 2026)

| Metric | Value |
|------|------|
| **Stars** | 1,000+ |
| **Forks** | 100+ |
| **Commit Count** | 3,000+ |
| **Contributors** | 50+ |
| **Open Issues** | Active |
| **Latest Activity** | Daily active development (April 2026 committed #1688: IEC 61131-3:2025 Edition property syntax migration) |

### 1.3 Project Origin and Background

RuSTy originated from the industrial automation community's need for an **open, modern, natively compiled IEC 61131-3 compiler**. Traditional industrial PLC programming environments (such as CODESYS, Beckhoff TwinCAT, Siemens TIA Portal), while feature-complete, have closed compiler technology stacks and depend on proprietary runtimes.

RuSTy's development motivations include:
1. **Breaking vendor lock-in**: The PLC world has long been monopolized by a few vendors' compilers/runtimes; the open-source community needs a shared compiler foundation
2. **Leveraging modern compiler technology**: LLVM provides world-class optimization and backend support; the ST compiler should not remain at 1990s technology
3. **Rust's safety**: The compiler is a critical component in the Trust Chain — a compiler written in Rust can eliminate a large class of memory safety vulnerabilities
4. **Cross-platform native compilation**: From x86 servers to ARM embedded devices to RISC-V microcontrollers and even WASM browsers — LLVM backend switches with one key

The project maintainers once stated: "The more companies use our foundation, the better we can cover various niche compatibility scenarios." This vision is highly similar to the development path of the Linux kernel.

### 1.4 Core Value Proposition

RuSTy's core value can be summarized in four keywords:

| Value | Description |
|------|------|
| **Open** | LGPL licensed, usable in commercial products (dynamic linking or providing target files for users to relink) |
| **Native** | Directly compiled to native machine code (x86/ARM/RISC-V/WASM), no virtual machine or interpreter |
| **Modern** | Follows IEC 61131-3:2025 Edition (property syntax), uses Rust + LLVM modern technology stack |
| **Runtime-free** | RuSTy does not include a runtime; it outputs pure target files (.o / .so), which users schedule themselves |

---

## 2. Technical Characteristics

### 2.1 Compiler Architecture

RuSTy adopts a **direct AST→LLVM IR code generation** architecture (current version; future plans introduce Mid-level IR):

```
┌────────────────────────────────────────────────────────────┐
│  IEC 61131-3 Structured Text Source (.st)                  │
│  PROGRAM MyController                                       │
│  VAR                                                        │
│    sensor AT %IW0 : INT;                                    │
│    setpoint : REAL := 100.0;                                │
│  END_VAR                                                    │
│  sensor := sensor + 1;                                      │
│  IF sensor > setpoint THEN ... END_IF                       │
│  END_PROGRAM                                                │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  Lexer (lexical analysis) — based on the logos crate        │
│  • Recognizes IEC 61131-3 keywords (PROGRAM, VAR, IF, THEN, ...)  │
│  • Supports IEC 61131-3:2025 new keywords (PROPERTY_GET/PROPERTY_SET)│
│  • Token stream output                                      │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  Parser (syntax analysis) — hand-written recursive descent  │
│  • Constructs Concrete Syntax Tree                          │
│  • Supports POUs (Program/Function Block/Function)          │
│  • Supports Class/Interface/Method (IEC 61131-3 OOP extension)│
│  • IEC 61131-3:2025 Property syntax parsing                 │
│  • Hardware address binding (AT %IW0)                        │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  AST (Abstract Syntax Tree) — plc_ast crate                 │
│  • Typed AST                                                │
│  • PropertyBlock — PROPERTY_GET/PROPERTY_SET aggregation    │
│  • ConfigVariable — hardware address binding %IX1 etc.      │
│  • Visitor pattern (Visitor + MutVisitor)                   │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  Validation & Semantic Analysis                             │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ • Type Checking                                        │ │
│  │ • Scope Resolution                                     │ │
│  │ • Type Inference                                       │ │
│  │ • Property Validation                                  │ │
│  │ • Diagnostics generation (error codes E001-E117+)      │ │
│  └────────────────────────────────────────────────────────┘ │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  Lowering — plc_lowering crate                              │
│  • High-level ST structure → low-level IR-friendly form     │
│  • Polymorphism Dispatch Table generation                   │
│  • Inheritance hierarchy expansion                          │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  Codegen — direct AST → LLVM IR                            │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ • Current state: complex but fully functional direct code generation logic │ │
│  │ • Handles state machines, control flow, OOP virtual function dispatch │ │
│  │ • Future plan: introduce Mid-level IR (MIR) to simplify code generation │ │
│  │ • Community discussion: #1556 "Architectural inquiry: Direct │ │
│  │   AST-to-LLVM vs Intermediate Representation"          │ │
│  └────────────────────────────────────────────────────────┘ │
└────────────────────────┬───────────────────────────────────┘
                         ▼
┌────────────────────────────────────────────────────────────┐
│  LLVM Backend                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ • LLVM IR → optimization passes → target machine code   │ │
│  │ • Target architectures: x86_64, ARM64, RISC-V, WASM     │ │
│  │ • Output formats: .o (static object), .so/.dll (shared library), │ │
│  │            .ll (LLVM IR), .bc (LLVM Bitcode)           │ │
│  └────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────┘
```

### 2.2 Discussion on Mid-level IR (MIR)

The RuSTy maintainer shared deep insights on compiler architecture in GitHub Discussion #1556:

> **Direct AST→LLVM code generation** keeps the architecture lean, but makes the code generation logic quite complex, requiring handling of state and complex control flow.

The maintainer's key points:
- MIR has **significant benefits**: control flow expansion, ST-specific semantics (such as EN/ENO signal flow) can be handled uniformly at the MIR layer, then cleanly mapped to LLVM IR
- But MIR's **complexity shift**: code generation is simplified, but the complex work moves to an earlier stage (MIR construction and optimization)
- **Do not over-design from the start**: "At the beginning, let the system compile through first, then optimize it. If you can accommodate MIR at the design stage, that's great — it will be easier to maintain... but remember you're still doing the same steps, just earlier"
- RuSTy **plans to introduce MIR in the future**, which is already on the core team's roadmap

This experience applies directly to OpenDIADS if it implements its own ST compiler frontend in the future — it can first quickly produce a prototype (directly generating HAL API calls), then gradually introduce an optimization layer.

### 2.3 Type System

RuSTy fully implements the IEC 61131-3 type hierarchy. Below are the supported types and their LLVM mappings:

| IEC 61131-3 Type | Rusty Support | LLVM Mapping | Remarks |
|-----------------|-----------|-----------|------|
| **BOOL** | ✔ | i1 | Boolean type |
| **SINT** | ✔ | i8 | 8-bit signed integer |
| **INT** | ✔ | i16 | 16-bit signed integer |
| **DINT** | ✔ | i32 | 32-bit signed integer |
| **LINT** | ✔ | i64 | 64-bit signed integer |
| **USINT** | ✔ | i8 | 8-bit unsigned integer |
| **UINT** | ✔ | i16 | 16-bit unsigned integer |
| **UDINT** | ✔ | i32 | 32-bit unsigned integer |
| **ULINT** | ✔ | i64 | 64-bit unsigned integer |
| **REAL** | ✔ | f32 | 32-bit floating point |
| **LREAL** | ✔ | f64 | 64-bit floating point |
| **STRING** | ✔ | {i8*, i64} | String (pointer + length) |
| **WSTRING** | ✔ | {i16*, i64} | Wide string (UTF-16) |
| **DATE** | ✔ | i64 | Date type (64-bit timestamp) |
| **TIME** | ✔ | i64 | Time type |
| **TOD (Time of Day)** | ✔ | i64 | Time of day |
| **DT (Date and Time)** | ✔ | i64 | Date and time |
| **LDATE/LTIME/LTOD/LDT** | ✔ | i64 | Long integer time type |
| **ARRAY [lo..hi] OF type** | ✔ | [N x LLVMType] | Fixed-length array |
| **STRUCT** | ✔ | {LLVMTypes...} | Structure type |
| **ENUM** | ✔ | Corresponding integer type | Enumeration type |
| **ALIAS** | ✔ | Type alias | Type alias |
| **Sub-range** | ✔ | Base integer type + runtime check | Sub-range type |
| **Sized String (STRING[N])** | ✔ | [N x i8] | Fixed-length string |
| **REFERENCE TO** | ✔ | Pointer | Reference type |
| **Initial Values** | ✔ | Compile-time constant initialization | Initial value |

### 2.4 C Interoperability Layer (C Interoperability)

One of RuSTy's core designs is **binding to hardware through C ABI**:

```
┌───────────────────┐     C ABI      ┌───────────────────┐
│  IEC 61131-3 program │ ◄──────────► │  C/Rust runtime    │
│  (ST compiled to .so) │              │  (hardware abstraction layer) │
│                    │              │                    │
│  PROGRAM Main      │              │  void read_sensor( │
│    ...             │   extern     │    int* value);    │
│    result :=       │   FUNCTION   │                   │
│      read_sensor();│   read_sensor│  void write_act(   │
│    write_act(result│   : DINT;    │    int value);     │
│    );              │              │                    │
│  END_PROGRAM       │              │  int main() {      │
│                    │              │    // cyclic scheduling │
│                    │              │    // call ST program │
│                    │              │  }                 │
└───────────────────┘              └───────────────────┘
```

**External function declaration** (ST side):
```pascal
{external} FUNCTION read_sensor : DINT; END_FUNCTION
{external} FUNCTION write_act : DINT; VAR_INPUT value : DINT; END_VAR END_FUNCTION
```

**C side implementation**:
```c
#include <stdint.h>

int64_t read_sensor(void) {
    // read sensor value through hardware interface
    return hardware_read(SENSOR_REGISTER);
}

int64_t write_act(int64_t value) {
    // write to actuator through hardware interface
    hardware_write(ACTUATOR_REGISTER, value);
    return 0;
}
```

**Hardware address binding** (AT syntax):
```pascal
VAR_GLOBAL
    myInput AT %IX1.1 : BOOL;  // bound to input address %IX1.1
    myOutput AT %QW5 : WORD;    // bound to output address %QW5
END_VAR
```

These bound variables generate corresponding symbols (such as `__PI_1_1`) in the compiled target file; at runtime, DWARF debug symbols (parsed via the gimli crate) can be used to discover and bind variables for protocols such as Modbus to read.

> **Current limitation**: RuSTy currently only targets 64-bit systems (all pointers are 64-bit), and the date-time type is also 64-bit. For 32-bit targets (such as certain microcontrollers), the community welcomes contributions.

---

## 3. Feature Overview

### 3.1 IEC 61131-3 Language Support

RuSTy currently supports the **Structured Text (ST)** language. Below are the supported language features:

| Feature | Status | Remarks |
|------|------|------|
| **Basic assignment and arithmetic** | ✔ Fully supported | :=, +, -, *, /, MOD etc. |
| **Conditional statements** | ✔ Fully supported | IF/THEN/ELSIF/ELSE/END_IF, CASE/OF/ELSE/END_CASE |
| **Loop statements** | ✔ Fully supported | FOR/TO/BY/DO/END_FOR, WHILE/DO/END_WHILE, REPEAT/UNTIL/END_REPEAT |
| **Functions and function blocks** | ✔ Fully supported | FUNCTION, FUNCTION_BLOCK, PROGRAM, with VAR_INPUT/OUTPUT/IN_OUT |
| **Structured types** | ✔ Fully supported | STRUCT, ARRAY, ENUM, ALIAS, Sub-range |
| **String operations** | ✔ Fully supported | STRING, WSTRING, Sized String, string functions |
| **Date and time** | ✔ Fully supported | DATE, TIME, TOD, DT, with long integer variants |
| **OOP support** | ✔ Fully supported | CLASS, INTERFACE, METHOD, EXTENDS, IMPLEMENTS |
| **Properties** | ✔ IEC 61131-3:2025 | PROPERTY_GET / PROPERTY_SET (2025 Edition formal syntax) |
| **External functions** | ✔ Fully supported | {external} FUNCTION — C interoperability |
| **Hardware address binding** | ✔ Fully supported | AT %IX, %QX, %IW, %QW etc. |
| **Pointers/references** | ✔ Fully supported | REFERENCE TO, pointer dereference |
| **SFC** | ✘ Not supported | Sequential Function Chart |
| **LD** | ✘ Not supported | Ladder Diagram |
| **FBD** | ✘ Not supported | Function Block Diagram |
| **IL** | ✘ Not supported | Instruction List, removed in IEC 61131-3 3rd edition |

### 3.2 Compilation Targets

RuSTy leverages LLVM's cross-compilation capability to support multiple target architectures (currently only 64-bit):

| Target | Status | Purpose |
|------|------|------|
| **x86_64-linux** | ✔ Primary target | Server/industrial PC deployment |
| **x86_64-windows** | ✔ Supported | Windows industrial PC |
| **aarch64-linux** | ✔ Supported | ARM64 embedded controller |
| **riscv64** | ✔ Supported | RISC-V microcontroller/processor |
| **wasm32** | ✔ Supported | WebAssembly (browser/edge compute) |

Example compilation commands:
```bash
# Compile to local target
plc build --target=x86_64-linux

# Cross-compile to ARM64
plc build --target=aarch64-linux --sysroot=/path/to/sysroot --linker=aarch64-linux-gnu-gcc

# Generate LLVM IR (for debugging)
plc build --emit=ir

# Generate LLVM Bitcode
plc build --emit=bc
```

### 3.3 Standard Library (stdlib)

RuSTy includes a partial implementation of the IEC 61131-3 standard library, located at `libs/stdlib/iec61131-st/`:

| Standard library module | Content |
|-----------|------|
| **Bistable function blocks** | RS, SR (reset-priority/set-priority flip-flop) |
| **Edge detection** | R_TRIG, F_TRIG (rising/falling edge detection) |
| **Counters** | CTU, CTD, CTUD (up/down/up-down counter) |
| **Timers** | TON, TOF, TP (on-delay/off-delay/pulse timer) |
| **String functions** | LEN, LEFT, RIGHT, MID, CONCAT, INSERT, DELETE, REPLACE, FIND |
| **Numeric functions** | ABS, SQRT, LN, LOG, EXP, SIN, COS, TAN, ASIN, ACOS, ATAN |
| **Type conversion** | *_TO_* series type conversion functions |

### 3.4 Toolchain Integration (plc-toolkit)

RuSTy is the core compiler component of the **plc-toolkit** ecosystem:

| Tool | Function |
|------|------|
| **plc** | RuSTy's CLI front-end: compiling, building projects, running tests |
| **plc-project** | Project template management |
| **plc-debug** | Debug support (via DWARF symbol resolution) |
| **plc-lsp** | LSP (Language Server Protocol) server |

---

## 4. Current Status and Ecosystem

### 4.1 Version Status

| Version | Date | Key Changes |
|------|------|---------|
| **v0.x (development)** | ~2022-2025 | Core ST language support, LLVM code generation, OOP semantics |
| **v1.0.0** | 2026-06-03 | Stable API, official release, semantic versioning begins |
| **Current** | 2026-07 | Active development, IEC 61131-3:2025 Property syntax migration in progress |

### 4.2 Downstream Projects

| Project | Description |
|------|------|
| **plc-toolkit** | Toolchain suite for the RuSTy ecosystem (build system + LSP + debug) |
| **RoboCo++** | C++/ST hybrid programming project for robot control |
| **OpenPLC integration** | Community discussion and preliminary experiments integrating RuSTy with OpenPLC (see the "Beyond 2nd Edition OpenPLC Forum" document on Scribd) |

### 4.3 Community Activity

- **GitHub Discussions**: Active technical discussion area. Typical discussions include #1556 (AST→LLVM vs MIR architecture comparison), #1406 (actual hardware support status)
- **Issue Response**: Core maintainers usually respond to technical questions within a few days
- **Contribution Guide**: Contributions welcome, especially documentation (hardware binding documentation is explicitly flagged as needing improvement)
- **Roadmap Transparency**: Maintainers publicly discuss future plans (e.g. MIR introduction)

### 4.4 Known Limitations and To-Do

| Limitation | Impact | Plan |
|------|------|------|
| **Only 64-bit targets** | No 32-bit ARM Cortex-M etc. microcontroller support | Contributors welcome to submit PRs |
| **No runtime** | Users must write their own scheduling loop (timer-triggered ST program execution) | This is a design choice, no built-in runtime |
| **No SFC/LD/FBD** | Restricted to ST language | No clear plan yet |
| **Direct AST→LLVM code generation complexity** | High maintenance difficulty for code generation module | Plan to introduce MIR |
| **Property syntax transition period** | IEC 61131-3:2025 new syntax coexists with old custom syntax | Gradual migration in progress (see #1688) |
| **User documentation** | Documentation coverage incomplete (hardware binding is the contribution focus) | Documentation contributions welcome |
| **Library ecosystem** | Limited standard library features (compared to CODESYS/Beremiz) | Gradual expansion |

---

## 5. Market Positioning

### 5.1 Comparison with Other IEC 61131-3 Compilers

| Dimension | RuSTy | CODESYS Compiler | MatIEC (Beremiz/OpenPLC) | logi.CAD |
|------|-------|-----------------|--|--|
| **License** | LGPL (open source) | Proprietary (runtime licensed per device) | GPLv2 (MatIEC), GPL/LGPL (Beremiz) | Proprietary |
| **Implementation language** | Rust | C | C++ | Proprietary |
| **Back-end** | LLVM (multi-target native code) | Self-developed native code generator (x86/ARM/PowerPC/TriCore etc. 12+ targets) | Self-developed intermediate code (IL) → C code generation | Self-developed |
| **Optimization quality** | LLVM optimization passes (O0-O3) | Proprietary optimization (good, but closed source) | Basic optimization | Medium |
| **IEC version** | IEC 61131-3:2025 Edition | IEC 61131-3:2013 Edition | IEC 61131-3:2003 Edition (2nd) | IEC 61131-3:2013 |
| **Language support** | ST only | ST, LD, FBD, SFC, IL, CFC | ST, IL, SFC (MatIEC v2) | ST, LD, FBD, SFC |
| **OOP support** | ✔ Class/Interface/Method/Property | ✔ (CODESYS V3.5 SP17+) | ✘ | ✔ |
| **Runtime** | None (outputs .so, self-managed) | CODESYS Control Runtime | MatIEC standalone runtime + OpenPLC Runtime | logi.RTS |
| **Hardware support** | LLVM targets × C interop | CODESYS Runtime Toolkit (12+ architectures) | Via HAL layer (OpenPLC) | Proprietary soft PLC |
| **IDE** | CLI + LSP (can integrate into VS Code etc.) | CODESYS Development System (.NET) | Beremiz IDE (Python/wxPython) | logi.CAD IDE |
| **Maturity** | Early (v1.0 just released) | Very mature (30-year history) | Medium maturity | Mature (24-year history) |
| **Ecosystem** | Limited (community-driven) | Very large (400+ OEM vendors, millions of nodes) | Small-medium (education/research-focused, OpenPLC growing recently) | Medium (Siemens I/O etc. integrations) |

### 5.2 RuSTy's Unique Positioning

RuSTy occupies a unique niche in the IEC 61131-3 compiler ecosystem:

1. **The only Rust + LLVM combination**: Rust provides memory safety for the compiler itself, while LLVM provides world-class optimization and multi-target support — no other ST compiler possesses both simultaneously
2. **The only one natively supporting IEC 61131-3:2025 Edition**: while CODESYS and other compilers are still adapting to the 2013 version, RuSTy has already migrated to the 2025 Edition syntax
3. **"Library rather than platform" philosophy**: CODESYS and Beremiz both provide complete IDE + Runtime platforms, while RuSTy only does the compiler — similar to the role of gcc/clang in the C world
4. **WGSL/WAST/WASM potential**: although RuSTy currently does not support ladder diagrams and function block diagrams, its LLVM→WASM path provides the possibility for browser-side industrial control (similar to TwinCAT HMI but more open)

### 5.3 Applicable Scenarios

| Scenario | RuSTy Suitability | Description |
|------|------------|------|
| **Embedded ST controller (custom hardware)** | ★★★★ | Compiled to native code + C interop is the ideal soft PLC mode |
| **Industrial PC deployment** | ★★★★ | Native Linux/Windows compilation, but lacks a ready-made runtime |
| **Education/research** | ★★★★ | Open source + LGPL + simple CLI is very suitable for teaching |
| **Browser-side simulation** | ★★★★ | The WASM target enables ST programs to run in the browser |
| **PLC vendor secondary development** | ★★★★ | LGPL permits commercial use (dynamic linking), can serve as the backend compiler for a proprietary IDE |
| **Large-scale DCS systems** | ★★ | Lacks distributed I/O management, redundancy, alarms and other platform features |
| **Existing PLC replacement** | ★ | No ready-made programming IDE, no rich library ecosystem, no certification |

---

## 6. Product Highlights

### 6.1 Rust Safety of the Compiler Itself

RuSTy is not merely "a tool that compiles ST" — it is itself written in Rust, which is one of its most important features. Traditional IEC 61131-3 compilers (CODESYS, MatIEC, logi.CAD) are all implemented in C/C++, which means the compiler itself may become a security attack surface.

In industrial control systems, the compiler is part of the **Trusted Computing Base (TCB)** — if the compiler is tampered with by an attacker or exploited for its vulnerabilities, the generated machine code may contain backdoors. Rust's memory safety and type safety fundamentally eliminate buffer overflows, use-after-free, null pointer dereferences and other common C/C++ vulnerabilities.

### 6.2 Cross-Architecture Advantages of the LLVM Backend

RuSTy's LLVM backend is its most strategically valuable technical choice:

| Architecture | Typical Devices | Compiler Path |
|------|---------|-----------|
| x86_64 | Intel/AMD IPC | `RuSTy → LLVM → x86_64 machine code` |
| ARM64 | Raspberry Pi, NVIDIA Jetson, Qualcomm embedded | `RuSTy → LLVM → ARM64 machine code` |
| RISC-V 64 | SiFive, StarFive and other RISC-V SoCs | `RuSTy → LLVM → RISC-V machine code` |
| WASM | Browser, Wasmtime, Wasmer, Edge Runtime | `RuSTy → LLVM → WASM bytecode` |

This cross-architecture capability means: the same ST source code can be compiled into an ARM controller on the shop floor, or into an x86 simulation environment in the cloud, or even into a Wasm demo in the browser — simply by switching the `--target` parameter.

### 6.3 Pioneer of IEC 61131-3:2025 Edition

IEC 61131-3:2025 Edition introduces several important changes, and RuSTy is one of the earliest compilers to adapt:

- **Formal Property syntax**: `PROPERTY_GET / PROPERTY_SET` replaced the previous non-standard custom syntax. RuSTy's PR #1688 (2026-04-21) completed this migration, involving modifications to 60 files
- **Pragmatic attitude towards property syntax adaptation**: the core team admits that the current implementation is "a Hack in some sense" — internally it still uses `PropertyBlock` to aggregate AST nodes, which demonstrates the balance between maintaining compatibility and rapid progress
- **CODESYS is also following up**: CODESYS File Based Storage v0.9.2 beta also supports the new property syntax

### 6.4 Lightweight "Library" Design

RuSTy has no runtime (Runtime); it is a pure code generator. This enables it to be embedded anywhere:

```bash
# Unix pipe-style usage
cat my_program.st | rusty compile -o my_program.so
gcc my_runtime.c -L. -lmy_program -o controller
./controller
```

This design is similar to the role of LLVM/Clang in the C world — it is not an operating system, but a tool that can be orchestrated and used by higher-level systems (such as the OpenDIADS Runtime).

### 6.5 Active and Pragmatic Community

Unlike many academic projects, RuSTy's community **explicitly targets the industrial level**. The core team openly invites commercial companies to use and contribute:
> "The more companies use our foundation, the better we can be compatible with various niche scenarios."

The community discussion quality is high; for example, in the #1556 AST→LLVM vs MIR discussion, the maintainers provided engineering advice based on actual experience (rather than pure theory), and accepted reasonable challenges from external contributors.

---

## 7. Reference Value for OpenDIADS

### 7.1 Compiler Backend Integration Architecture

If OpenDIADS in the future supports IEC 61131-3 ST language, RuSTy can be directly integrated as a **compiler backend**:

```
┌────────────────────────────────────────────────────────────┐
│              OpenDIADS Studio IDE                          │
│  ┌────────────────────────────────────────────────────────┐ │
│  │  ST Editor (IEC 61131-3 editor)                        │ │
│  │  • Syntax highlighting, auto-completion, diagnostics   │ │
│  │  • LSP client → plc-lsp                                │ │
│  └────────────────────────────────────────────────────────┘ │
│                          │                                  │
│                          ▼                                  │
│  ┌────────────────────────────────────────────────────────┐ │
│  │  ST Compiler Integration Layer                         │ │
│  │  ┌──────────────────────────────────────────────────┐  │ │
│  │  │  Compiler Backend Selector                       │  │ │
│  │  │  ┌──────────────┐  ┌───────────────────────────┐ │  │ │
│  │  │  │  RuSTy       │  │  Future: custom backend   │ │  │ │
│  │  │  │  (LLVM)      │  │  (HAL API native)         │ │  │ │
│  │  │  └──────────────┘  └───────────────────────────┘ │  │ │
│  │  └──────────────────────────────────────────────────┘  │ │
│  └────────────────────────────────────────────────────────┘ │
│                          │                                  │
│                          ▼                                  │
│  ┌────────────────────────────────────────────────────────┐ │
│  │  HAL Binding Generator                                 │ │
│  │  • Maps ST external functions to HAL Signal / RPC calls│ │
│  │  • Converts ST AT address bindings to HAL component addressing │ │
│  │  • Generates HAL adapter layer stub code (C ABI → HAL API) │ │
│  └────────────────────────────────────────────────────────┘ │
│                          │                                  │
│                          ▼                                  │
│  ┌────────────────────────────────────────────────────────┐ │
│  │  OpenDIADS Runtime                                     │ │
│  │  • Loads .so into the execution cycle of RT threads    │ │
│  │  • Periodically calls the ST program entry point       │ │
│  │  • Refreshes Signal I/O before and after calls         │ │
│  └────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────┘
```

### 7.2 ST Program to HAL Mapping Modes

The integration of ST programs compiled with RuSTy and the OpenDIADS HAL can adopt the following modes:

#### 7.2.1 Compile-Time Integration (Recommended)

```
┌─────────────┐     ┌─────────────────┐     ┌──────────────┐
│  ST Source  │────▶│  RuSTy Compiler │────▶│  .so File    │
│  (Logic)    │     │  + HAL Binding  │     │  + HAL Manifest │
└─────────────┘     │  Generator      │     └──────┬───────┘
                    └─────────────────┘            │
                                                   ▼
                    ┌─────────────────────────────────────┐
                    │  HAL Integration Manifests          │
                    │                                     │
                    │  Signals (from ST VAR/AT variables):│
                    │  • controller.sensor_value : INT    │
                    │  • controller.actuator_cmd : BOOL   │
                    │  • controller.alarm_flag : BOOL     │
                    │                                     │
                    │  RPC Methods (from ST FUNCTION):    │
                    │  • controller.config_setpoint()     │
                    │  • controller.calibrate()           │
                    │                                     │
                    │  Schedule:                          │
                    │  • Entry point: controller_main()   │
                    │  • Cycle: 10ms (RT thread)          │
                    │  • Input refresh → main() → Output  │
                    └─────────────────────────────────────┘
```

**ST code example**:
```pascal
PROGRAM MotorControl
VAR_EXTERNAL
    speed_feedback AT %IW0 : INT;      {input}
    speed_setpoint : INT := 1000;       {input}
    motor_enable AT %QW0 : BOOL;       {output}
    fault_flag : BOOL;                  {output}
END_VAR

VAR
    error : INT;
END_VAR

// Control logic
error := speed_setpoint - speed_feedback;
IF error > 50 THEN
    motor_enable := TRUE;
    fault_flag := FALSE;
ELSE
    motor_enable := FALSE;
    fault_flag := TRUE;
END_IF;
END_PROGRAM
```

**HAL Binding Generator output**:
```yaml
# Auto-generated HAL component manifest
component: motor_control
signals:
  - name: motor_control.speed_feedback
    type: INT
    direction: input
    source: ruSTy_program.MotorControl.speed_feedback
  - name: motor_control.speed_setpoint
    type: INT
    direction: input
    source: ruSTy_program.MotorControl.speed_setpoint
  - name: motor_control.motor_enable
    type: BOOL
    direction: output
    target: ruSTy_program.MotorControl.motor_enable
  - name: motor_control.fault_flag
    type: BOOL
    direction: output
    target: ruSTy_program.MotorControl.fault_flag

schedule:
  entry_point: MotorControl_main
  cycle: 10ms
  thread: RT
  io_update: read_inputs → call_MotorControl_main → write_outputs
```

#### 7.2.2 Runtime Adaption

RT thread's scheduling loop:

```
┌──────────────── each RT cycle ──────────────┐
│                                                │
│  1. read_inputs():                             │
│     speed_feedback := hal.read_signal(         │
│       "motor_control.speed_feedback")          │
│     speed_setpoint := hal.read_signal(         │
│       "motor_control.speed_setpoint")          │
│                                                │
│  2. MotorControl_main():                       │
│     executes ST control logic (.so compiled code) │
│                                                │
│  3. write_outputs():                           │
│     hal.publish_signal(                        │
│       "motor_control.motor_enable",            │
│       motor_enable)                            │
│     hal.publish_signal(                        │
│       "motor_control.fault_flag",              │
│       fault_flag)                              │
│                                                │
└────────────────────────────────────────────────┘
```

### 7.3 RuSTy's "No Runtime" Philosophy and Its Fit with OpenDIADS

RuSTy chose not to provide a runtime; this is precisely the value OpenDIADS can supplement:

| RuSTy Missing | OpenDIADS Provides | Combined Effect |
|-----------|-------------|---------|
| Cyclic scheduling loop | HAL RT thread + Signal cyclic refresh | ST program compiled by RuSTy is mounted into the RT thread for execution |
| I/O hardware abstraction | HAL 14 types + amw | ST program's `AT %IW0` etc. bindings implemented via HAL Signal |
| Distributed communication | HAL StreamChannel + RPC | ST program can read/write remote Signal, call remote RPC |
| Device discovery | HalDiscovery | External components referenced by ST program can be discovered and bound at runtime |
| QoS assurance | HalQoS (deadline/liveliness/security_domain) | Safety-critical ST program can configure deadline via HalQoS |

### 7.4 Compiler Integration Level Selection

OpenDIADS can choose different depths of RuSTy integration at different stages:

| Integration Level | Method | Pros | Cons | Recommended Phase |
|---------|------|------|------|---------|
| **Level 0: Standalone** | RuSTy compiles .so alone, OpenDIADS loads manually | Zero integration cost | Manual HAL interface mapping, no IDE integration | Prototype validation |
| **Level 1: HAL Binding Generator** | RuSTy compiles + post-processes to generate HAL manifest | Auto-generates Signal/RPC mapping | Requires maintaining generator code | Phase 2-3 |
| **Level 2: Embedded as library** | Calls RuSTy compiler API within OpenDIADS process via Rust FFI | Real-time compilation, IDE integration | RuSTy API may be unstable (v1.0 just started) | Phase 3-4 |
| **Level 3: Custom backend** | Writes a custom code generation backend for RuSTy, directly outputs HAL API calls | Zero-overhead integration | Huge maintenance cost | Phase 4+ (not recommended) |

**Recommended path**: Phase 2 implements Level 1 (HAL Binding Generator), Phase 3 pushes toward Level 2 as needed.

### 7.5 ST Execution in Simulator

The OpenDIADS Simulator can execute ST logic on the WASM target (leveraging RuSTy's WASM backend):

```
┌────────────────────────────────────────────────────┐
│  Simulator                                           │
│                                                      │
│  ┌──────────────────────────┐ ┌───────────────────┐ │
│  │ RT Simulation Thread     │ │ HMI / Web UI      │ │
│  │ (native x86_64 .so)      │ │                   │ │
│  │                          │ │ ┌───────────────┐ │ │
│  │ MotorControl.so ────────│─│▶│ WASM Instance │ │ │
│  │ (RuSTy x86_64 compiled)  │ │ │               │ │ │
│  │                          │ │ │ MotorControl  │ │ │
│  │ Efficient binary code    │ │ │ .wasm         │ │ │
│  │ for precise simulation   │ │ │               │ │ │
│  │                          │ │ │ browser-side simulation │ │ │
│  └──────────────────────────┘ │ └───────────────┘ │ │
│                                                      │
│  Two modes can run the same ST source code:         │
│  • RT mode: compiled to native .so, precise simulation │
│  • Display mode: compiled to .wasm, browser interactive demo │
└────────────────────────────────────────────────────┘
```

### 7.6 Compiler Certification Considerations for Safety-Critical Systems

If OpenDIADS needs to support safety-critical systems in the future (such as SIL3 functional safety), compiler certification is an unavoidable topic:

**RuSTy and Certification**:
- LGPL open-source code facilitates **auditing and verification** (compared to closed-source CODESYS compiler)
- A compiler written in Rust has a **higher memory safety baseline**, reducing the complexity of Trusted Computing Base (TCB) in certification
- However, RuSTy has **not yet passed any safety certification** (IEC 61508 SIL3 compiler certification, such as TÜV SÜD)
- LLVM itself has not passed safety certification — this is a common challenge for all LLVM backend compilers

**OpenDIADS's Path**:
- Non-safety applications: RuSTy directly as the compilation backend
- Safety-critical applications: the .so files compiled by RuSTy can undergo **independent binary verification** (disassembly → control flow graph verification → confirm conformity with expectations)
- Or use "Diverse Compilation": compile the same ST program with both RuSTy and another compiler, and compare outputs at runtime

### 7.7 ST Code to HAL Type System Mapping

| IEC 61131-3 Type | HAL 14 Type | Remarks |
|-----------------|-------------|---------|
| BOOL | Bool | Direct mapping |
| SINT/USINT | S8/U8 | 8-bit integer |
| INT/UINT | S16/U16 | 16-bit integer |
| DINT/UDINT | S32/U32 | 32-bit integer |
| LINT/ULINT | S64/U64 | 64-bit integer |
| REAL | F32 | 32-bit float |
| LREAL | F64 | 64-bit float |
| STRING | String | Variable-length string |
| WSTRING | String | UTF-8 conversion (WSTRING internally UTF-16) |
| DATE/TIME/TOD/DT | S64 | 64-bit nanosecond timestamp |
| ARRAY [n] OF T | Array\<T\> | Fixed-length array |
| STRUCT | Composed of multiple Signals | Structure members expanded into independent Signals |

> Note: STRUCT types in IEC 61131-3 may need to be expanded into multiple HAL Signals, because in the HAL type system each Signal is a value of a single type and does not support nested structures (unless using Blob serialization).

### 7.8 Summary: RuSTy's Strategic Value to OpenDIADS

1. **The most direct ST compiler backend**: no need to develop an IEC 61131-3 compiler from scratch; directly integrate the .so generated by RuSTy compilation
2. **Cross-architecture deployment**: the same ST logic can run on an x86_64 simulator or on an ARM64/RISC-V field device
3. **WASM empowerment**: the WASM target makes it possible to run ST logic in the browser, which is highly valuable for OpenDIADS Studio's online simulation features
4. **Type safety + memory safety**: a compiler written in Rust has inherent safety advantages over C/C++ compilers in the Trusted Computing Base (TCB)
5. **Community engagement**: by contributing to the RuSTy project (especially the OpenDIADS HAL binding generator), influence the development direction of the IEC 61131-3 open-source compiler ecosystem
6. **Stage adaptation**: from Level 0 (standalone) to Level 2 (embedded as library), OpenDIADS can choose the integration depth according to its development stage

---

> **Document Version**: v1.0
> **Date**: 2026-07-13
> **Source**: GitHub PLC-lang/rusty project (github.com/PLC-lang/rusty), RuSTy user documentation (plc-lang.github.io/rusty), GitHub Discussions #1556/#1406/#1688, PLC-lang community contributor discussions
> **Status**: Technical information is cross-verified against public GitHub repositories and documentation. Information marked "to be confirmed" requires further verification. Project statistics are approximate values as of July 2026.

### 7.9 IEC 61131-3 Compiler Certification and RuSTy's Challenges

When using an ST compiler for safety-critical systems (SIL2/SIL3), the compiler itself needs to be certified. Below is the analysis of RuSTy and certification:

| Certification Dimension | Traditional Closed-Source Compiler (CODESYS/Siemens) | RuSTy's Challenges and Opportunities |
|---------|--------------------------------|-------------------|
| **Compiler Verification** | In-house vendor analysis + TÜV certification (costs tens of thousands of euros) | Open source → community audit + independent verification possibility |
| **TCB (Trusted Computing Base)** | Closed-source binary, non-auditable | Source code visible, but LLVM itself is large |
| **Formal Verification** | Very limited (extremely high cost) | Theoretically Rust's formal verification toolchain is more mature (e.g., Kani, Creusot) |
| **Diverse Compilation** | Usually uses a single compiler | Can be paired with MatIEC to form dual-compiler verification |
| **Runtime Determinism** | Proprietary Runtime guarantees scheduling determinism | No Runtime → determinism guaranteed by the integrator (e.g., OpenDIADS) |
| **Test Coverage** | In-house test suite, coverage undisclosed | Open-source test suite visible (lit tests + unit tests), community can contribute |

**Impact on OpenDIADS**:
- **Non-safety applications**: RuSTy used directly, no certification burden
- **Safety applications (SIL2)**: RuSTy + OpenDIADS RT thread scheduling guarantees + independent binary verification
- **Safety applications (SIL3)**: recommend RuSTy + MatIEC dual compilation + runtime output comparison

### 7.10 Compiler Engineering Lessons Learned from RuSTy

For the OpenDIADS team, RuSTy's development process provides several key engineering insights:

1. **"Let the system compile first" philosophy**: RuSTy maintainers emphasize not over-designing from the start (e.g., MIR). This is highly consistent with OpenDIADS's Phase 1-2-3-4 progressive strategy — first get the most critical path running (Phase 1 InProc single-machine), then optimize layer by layer

2. **C ABI as a universal interface**: RuSTy binds hardware via C ABI, not a custom FFI. C ABI is the "universal language" across Rust/C++/ST — OpenDIADS can also use C ABI as an optional interface for the HAL API (in addition to the amw native API)

3. **Value of DWARF debug symbols**: RuSTy exposes ST variable symbols via DWARF for external protocols like Modbus to access. OpenDIADS's HalDiscovery can use DWARF to automatically discover IEC 61131-3 variables exposed in .so files

4. **Entry points for community contributions**: RuSTy maintainers explicitly point out that "documentation" is the area most in need of community contributions (especially hardware binding documentation). OpenDIADS can give back to the open-source community by contributing HAL binding documentation

5. **Pioneer advantage of IEC 61131-3:2025**: RuSTy's 2025 Edition Property syntax migration (#1688) demonstrates how to advance standard adaptation while maintaining backward compatibility — retaining PropertyBlock aggregation internally is a pragmatic transitional approach

6. **Commercial friendliness of LGPL license**: RuSTy's LGPL license allows OpenDIADS to use it for dynamic linking in commercial products — this is more flexible than GPL, and has more "contribution back" community stickiness than MIT/Apache

### 7.11 Appendix: RuSTy Related Resource Index

| Resource | URL | Remarks |
|------|-----|------|
| **GitHub Main Repository** | https://github.com/PLC-lang/rusty | Source code, Issues, PR, Discussions |
| **User Documentation** | https://plc-lang.github.io/rusty/ | Build and install, compilation usage, external functions, library support |
| **API Documentation (rustdoc)** | https://plc-lang.github.io/rusty/api/rusty/ | Auto-generated Rust crate API documentation |
| **LLVM Package** | https://github.com/PLC-lang/llvm-package-windows/releases/ | Precompiled LLVM for Windows platform |
| **Discussions #1556** | https://github.com/PLC-lang/rusty/discussions/1556 | AST→LLVM vs MIR architecture discussion |
| **Discussions #1406** | https://github.com/PLC-lang/rusty/discussions/1406 | Hardware support and actual PLC deployment discussion |
| **PR #1688** | https://github.com/PLC-lang/rusty/pull/1688 | IEC 61131-3:2025 Property syntax migration |
| **Academic Paper** | https://repositorio-aberto.up.pt/bitstream/10216/132765/2/411556.pdf | LLVM-based IEC 61131-3 Compiler paper |


### 7.12 Cross-References to Compiler-Related Content in Other OpenDIADS Reference Documents

| This Document (RuSTy) | Other Reference Documents | Cross-Reference Points |
|----------------|------------|-----------|
| RuSTy compiler architecture (AST→LLVM) | codesys.md (CODESYS Compiler Stack) | CODESYS C-implemented native code generator vs. RuSTy's Rust+LLVM backend comparison |
| RuSTy IEC 61131-3 ST language support | codesys.md (IEC 61131-3 Five Languages) | RuSTy supports only ST while CODESYS supports all 5+1 languages |
| C interoperability + no runtime | openplc.md (MatIEC + OpenPLC Runtime) | RuSTy has no runtime → users write their own scheduling loop vs. OpenPLC has a complete Runtime |
| WASM target | linuxcnc.md (HAL Component C Compilation) | RuSTy's WASM → browser simulation vs. LinuxCNC's C → native kernel module |
| LGPL license + community-driven | beckhoff.md (TwinCAT Proprietary) | Open-source PLC compiler vs. closed-source TwinCAT compiler |
| Property syntax (IEC 2025) | codesys.md (CODESYS V3.5) | Comparison of implementations of the new-generation IEC property syntax |


### 7.13 Conclusion

RuSTy represents a generational upgrade of IEC 61131-3 compiler technology — from the closed-source C/C++ compiler stacks of the 1990s to the open-source Rust+LLVM architecture of the 2020s. For OpenDIADS, RuSTy provides a "good enough and modern" ST compilation backend, and its LGPL license and active community make integration risk manageable.

OpenDIADS's integration strategy should follow "progressive adoption":
- Phase 1-2: Level 0/1 integration (standalone compilation + HAL manifest generation)
- Phase 3-4: Level 2 integration (embedded compilation + deep IDE integration)

This progressive strategy enables rapid validation of ST control logic's feasibility on the OpenDIADS Runtime in the early stages, and provides a complete IDE programming experience in later stages.